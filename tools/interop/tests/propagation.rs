//! The real fluid-twophase and roots crates, checked against `tests/fixtures/propagation.json`.
use core::fmt::Debug;
use num_core::Dual;
use ricemath_interop_example::{
    InteropError, root_exact, root_numeric, shared_p, solved_root, steam_water, steam_water_exact,
    steam_water_numeric,
};
use ricemath_roots::implicit::attach_derivative;
use ricemath_uncertain::{
    NumericError, Uncertain, correlated_values, covariance, covariance_matrix,
};
use serde_json::Value;
use std::process::Command;

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");

type R = Result<(), String>;

/// Turns any error into a test failure message.
fn ok<T, E: Debug>(r: Result<T, E>) -> Result<T, String> {
    r.map_err(|e| format!("{e:?}"))
}

/// Turns a missing value into a test failure message.
fn some<T>(o: Option<T>, what: &str) -> Result<T, String> {
    o.ok_or_else(|| format!("missing {what}"))
}

fn array<'a>(v: &'a Value, what: &str) -> Result<&'a Vec<Value>, String> {
    some(v.as_array(), what)
}

fn case(name: &str) -> Result<Value, String> {
    let text = ok(std::fs::read_to_string(format!(
        "{ROOT}/tests/fixtures/propagation.json"
    )))?;
    let doc: Value = ok(serde_json::from_str(&text))?;
    let found = array(&doc["cases"], "cases")?
        .iter()
        .find(|c| c["name"] == name);
    some(found, name).cloned()
}

fn num(v: &Value) -> Result<f64, String> {
    ok(some(v.as_str(), "number text")?.parse())
}

fn nums(v: &Value) -> Result<Vec<f64>, String> {
    array(v, "row")?.iter().map(num).collect()
}

fn inputs(c: &Value) -> Result<Vec<Uncertain>, String> {
    let ins = array(&c["inputs"], "inputs")?;
    let nominals = ins
        .iter()
        .map(|i| num(&i["nominal"]))
        .collect::<Result<Vec<_>, _>>()?;
    let cov = array(&c["input_covariance"], "cov")?
        .iter()
        .map(nums)
        .collect::<Result<Vec<_>, _>>()?;
    ok(correlated_values(&nominals, &cov))
}

/// `|got - want| <= rel * max(|want|, scale)`: relative, or the scaled limit near zero.
fn close(got: f64, want: f64, rel: f64, scale: f64, what: &str) -> R {
    let tol = rel * want.abs().max(scale);
    let fine = (got - want).abs() <= tol;
    fine.then_some(())
        .ok_or_else(|| format!("{what}: {got} vs {want}, limit {tol}"))
}

/// Largest absolute entry of a matrix, the scaled limit of its covariances.
fn peak(m: &[Vec<f64>]) -> f64 {
    m.iter().flatten().fold(0.0_f64, |a, b| a.max(b.abs()))
}

/// Compares every entry of two covariance matrices.
fn same_cov(got: &[Vec<f64>], want: &[Vec<f64>], rel: f64) -> R {
    assert_eq!(got.len(), want.len());
    assert_eq!(got.iter().flatten().count(), want.iter().flatten().count());
    let scale = peak(want);
    for (i, (g, w)) in got.iter().flatten().zip(want.iter().flatten()).enumerate() {
        close(*g, *w, rel, scale, &format!("covariance entry {i}"))?;
    }
    Ok(())
}

/// Compares values, deviations and every output covariance with the fixture within `rel`.
fn compare(c: &Value, outputs: &[Uncertain], rel: f64) -> R {
    let results = array(&c["results"], "results")?;
    assert_eq!(results.len(), outputs.len());
    for (r, out) in results.iter().zip(outputs) {
        let (name, tol) = (some(r["name"].as_str(), "name")?, &r["tolerance"]);
        close(
            out.nominal(),
            num(&r["value"])?,
            rel,
            num(&tol["abs_scale"])?,
            name,
        )?;
        close(
            out.std_dev(),
            num(&r["std_dev"])?,
            rel,
            num(&tol["std_scale"])?,
            name,
        )?;
    }
    let want = array(&c["result_covariance"], "result_covariance")?
        .iter()
        .map(nums);
    same_cov(
        &covariance_matrix(outputs),
        &want.collect::<Result<Vec<_>, _>>()?,
        rel,
    )
}

fn refs<const N: usize>(v: &[Uncertain]) -> Result<[&Uncertain; N], String> {
    ok(<[&Uncertain; N]>::try_from(v.iter().collect::<Vec<_>>()))
}

#[test]
fn real_functions_preserve_correlated_uncertainty() -> R {
    let c = case("steam_water")?;
    let v = inputs(&c)?;
    let [x, rho_l, rho_g, mu_l, mu_g, slip] = refs(&v)?;
    // Five uncertain inputs; the gas viscosity is exact; the densities are correlated 0.35.
    assert_eq!(v.iter().filter(|u| u.std_dev() > 0.0).count(), 5);
    assert!(mu_g.std_dev() <= 0.0 && covariance(rho_l, rho_g) > 0.0);
    compare(
        &c,
        &ok(steam_water_exact([x, rho_l, rho_g, mu_l, mu_g, slip]))?,
        1e-12,
    )?;
    // A function error is returned, not hidden: a quality above 1.
    let bad = ok(Uncertain::new(1.5, 0.01))?;
    let err = steam_water_exact([&bad, rho_l, rho_g, mu_l, mu_g, slip]);
    assert!(matches!(err, Err(InteropError::Fluid(_))), "{err:?}");
    Ok(())
}

#[test]
fn solved_root_preserves_shared_input_covariance() -> R {
    let (c, sw) = (case("sqrt_p_shared_with_slip")?, case("steam_water")?);
    let mu = [
        num(&sw["inputs"][3]["nominal"])?,
        num(&sw["inputs"][4]["nominal"])?,
    ];
    let v = inputs(&c)?;
    let four: [&Uncertain; 4] = refs(&v)?;
    compare(
        &c,
        &ok(Uncertain::propagate_many(four, |d| shared_p(d, mu)))?,
        1e-12,
    )?;
    // The derivative of the root with respect to p, from the real solver and attach_derivative.
    let p = some(
        Dual::<f64, 1>::variable(num(&c["inputs"][0]["nominal"])?, 0),
        "dual p",
    )?;
    let [d] = *ok(solved_root(p))?.parts();
    let want = num(&c["results"][0]["gradient"][0])?;
    close(d, want, 1e-12, want.abs(), "d root / d p")?;
    let sd = num(&c["results"][0]["std_dev"])?;
    close(
        ok(root_exact(four[0]))?.std_dev(),
        sd,
        1e-12,
        0.0,
        "root std_dev",
    )
}

#[test]
fn numeric_and_exact_paths_agree_on_smooth_inputs() -> R {
    let c = case("steam_water")?;
    let v = inputs(&c)?;
    let exact = ok(steam_water_exact(refs(&v)?))?;
    let numeric = ok(steam_water_numeric(refs(&v)?))?;
    let (rel, step) = (1e-7, f64::EPSILON.cbrt());
    for ((e, n), r) in exact
        .iter()
        .zip(&numeric)
        .zip(array(&c["results"], "results")?)
    {
        let scale = num(&r["tolerance"]["std_scale"])?;
        println!(
            "{}: relative step {step:e}, limit {rel:e} * max(|exact|, {scale:e})",
            r["name"]
        );
        close(n.nominal(), e.nominal(), rel, 0.0, "value")?;
        close(n.std_dev(), e.std_dev(), rel, scale, "std_dev")?;
    }
    same_cov(
        &covariance_matrix(&numeric),
        &covariance_matrix(&exact),
        rel,
    )?;
    let shared = inputs(&case("sqrt_p_shared_with_slip")?)?;
    let p = some(shared.first(), "p")?;
    let (e, n) = (ok(root_exact(p))?, ok(root_numeric(p, None))?);
    close(n.std_dev(), e.std_dev(), rel, 0.0, "root std_dev")
}

#[test]
fn numeric_step_does_not_cross_the_input_range() -> R {
    let c = case("undefined_derivative")?;
    let v = inputs(&c)?;
    let p = some(v.first(), "p")?;
    // p = 0 is the range end: the step p - h has no real root, so the real solver refuses it.
    let err = root_numeric(p, Some(num(&c["inputs"][0]["std_dev"])?));
    let refused = |e: &NumericError<InteropError>| {
        matches!(
            e,
            NumericError::Function(InteropError::Roots(
                ricemath_roots::Error::NoSignChange { .. }
            ))
        )
    };
    assert!(err.as_ref().is_err_and(refused), "{err:?}");
    // The exact derivative there is undefined, as the fixture marks it.
    assert_eq!(c["results"][0]["undefined"], true);
    assert!(matches!(root_exact(p), Err(InteropError::NoDerivative)));
    Ok(())
}

#[test]
fn real_crates_share_one_core_type() -> R {
    let lock = ok(std::fs::read_to_string(format!("{ROOT}/Cargo.lock")))?;
    assert_eq!(lock.matches("name = \"ricemath-core\"\n").count(), 1);
    assert_eq!(lock.matches("name = \"libm\"\n").count(), 1);
    // One Dual type through all three crates, with no adapter.
    let (v, w) = (
        inputs(&case("sqrt_p_shared_with_slip")?)?,
        inputs(&case("steam_water")?)?,
    );
    let p0 = some(v.first(), "p")?;
    let p = some(Dual::<f64, 1>::variable(p0.nominal(), 0), "dual p")?;
    let d = core::array::from_fn(|i| {
        w.get(i)
            .filter(|_| i < 5)
            .map_or(p, |u| Dual::constant(u.nominal()))
    });
    let [.., slip_alpha] = ok(steam_water::<Dual<f64, 1>>(d))?;
    let x = Dual::constant(ok(solved_root(p))?.value());
    let solved: Dual<f64, 1> = some(
        attach_derivative(x.value(), x * x - p, 2.0 * x.value()),
        "derivative",
    )?;
    let joint = ok(Uncertain::propagate([p0], |[q]| {
        Ok::<_, InteropError>(solved_root(q)? + Dual::constant(slip_alpha.value()))
    }))?;
    let ([ds], [da]) = (*solved.parts(), *slip_alpha.parts());
    assert!(joint.std_dev() > 0.0 && ds > 0.0 && da < 0.0);
    for folder in ["num-core", "fluid-twophase", "roots"].map(|f| format!("vendor/generated/{f}")) {
        let mut check = Command::new("python3");
        check
            .args(["-I", "tools/check_core_snapshot.py", &folder])
            .current_dir(ROOT);
        assert!(ok(check.status())?.success(), "{folder}");
    }
    Ok(())
}

#[test]
fn example_and_snapshots_are_not_packaged() -> R {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
    let args = "package --list --offline --allow-dirty -p ricemath-uncertain".split(' ');
    let out = ok(Command::new(cargo).args(args).current_dir(ROOT).output())?;
    assert!(out.status.success(), "{out:?}");
    let list = ok(String::from_utf8(out.stdout))?;
    assert!(list.lines().any(|l| l == "src/lib.rs"));
    let outside = |l: &str| l.starts_with("tools/interop/") || l.starts_with("vendor/");
    assert!(!list.lines().any(outside), "{list}");
    let manifest = ok(std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/Cargo.toml"
    )))?;
    assert!(manifest.contains("\npublish = false\n"));
    Ok(())
}
