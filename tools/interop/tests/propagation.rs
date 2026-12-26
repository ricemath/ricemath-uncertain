//! The real fluid-twophase and roots crates, checked against `tests/fixtures/propagation.json`.
use core::fmt::Debug;
use num_core::Dual;
use ricemath_interop_example::{
    InteropError, root_exact, root_numeric, shared_p, solved_root, steam_water, steam_water_exact,
    steam_water_numeric,
};
use ricemath_roots::{Error::NoSignChange, implicit::attach_derivative};
use ricemath_uncertain::{
    NumericError, Uncertain, correlated_values, covariance, covariance_matrix,
};
use serde_json::Value;
use std::process::Command;

mod tool_present;
use tool_present::tool_present;

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");

type R<T = ()> = Result<T, Box<dyn core::error::Error>>;
type Matrix = Vec<Vec<f64>>;

/// Turns an error without `core::error::Error` into a test failure.
fn ok<T, E: Debug>(r: Result<T, E>) -> R<T> {
    r.map_err(|e| format!("{e:?}").into())
}

fn case(name: &str) -> R<Value> {
    let text = std::fs::read_to_string(format!("{ROOT}/tests/fixtures/propagation.json"))?;
    let doc: Value = serde_json::from_str(&text)?;
    let cases = doc.get("cases").and_then(Value::as_array).ok_or("cases")?;
    Ok(cases
        .iter()
        .find(|c| c["name"] == name)
        .ok_or(name)?
        .clone())
}

fn num(v: &Value) -> R<f64> {
    Ok(v.as_str().ok_or("number text")?.parse()?)
}

fn nums(v: &Value) -> R<Vec<f64>> {
    v.as_array().ok_or("row")?.iter().map(num).collect()
}

fn rows(v: &Value) -> R<Matrix> {
    v.as_array().ok_or("matrix")?.iter().map(nums).collect()
}

fn inputs(c: &Value) -> R<Vec<Uncertain>> {
    let ins = c["inputs"].as_array().ok_or("inputs")?;
    let nominals = ins.iter().map(|i| num(&i["nominal"]));
    let nominals = nominals.collect::<R<Vec<_>>>()?;
    Ok(correlated_values(
        &nominals,
        &rows(&c["input_covariance"])?,
    )?)
}

fn refs<const N: usize>(v: &[Uncertain]) -> R<[&Uncertain; N]> {
    ok(<[&Uncertain; N]>::try_from(v.iter().collect::<Vec<_>>()))
}

/// `|got - want| <= rel * max(|want|, scale)`: relative, or the scaled limit near zero.
fn close(got: f64, want: f64, rel: f64, scale: f64, what: &str) -> R {
    let tol = rel * want.abs().max(scale);
    if (got - want).abs() <= tol {
        return Ok(());
    }
    Err(format!("{what}: {got} vs {want}, limit {tol}").into())
}

/// Compares every entry of two covariance matrices, scaled by the largest wanted entry.
fn same_cov(got: &Matrix, want: &Matrix, rel: f64) -> R {
    let shape = |m: &Matrix| m.iter().map(Vec::len).collect::<Vec<_>>();
    assert_eq!(shape(got), shape(want));
    let scale = want.iter().flatten().fold(0.0_f64, |a, b| a.max(b.abs()));
    for (g, w) in got.iter().flatten().zip(want.iter().flatten()) {
        close(*g, *w, rel, scale, "covariance")?;
    }
    Ok(())
}

/// Compares values, deviations and every output covariance with the fixture within `rel`.
fn compare(c: &Value, outputs: &[Uncertain], rel: f64) -> R {
    let results = c["results"].as_array().ok_or("results")?;
    assert_eq!(results.len(), outputs.len());
    for (r, out) in results.iter().zip(outputs) {
        let (n, t) = (r["name"].as_str().ok_or("name")?, &r["tolerance"]);
        let (v, s) = (num(&r["value"])?, num(&r["std_dev"])?);
        close(out.nominal(), v, rel, num(&t["abs_scale"])?, n)?;
        close(out.std_dev(), s, rel, num(&t["std_scale"])?, n)?;
    }
    let want = rows(&c["result_covariance"])?;
    same_cov(&covariance_matrix(outputs), &want, rel)
}

#[test]
fn real_functions_preserve_correlated_uncertainty() -> R {
    let c = case("steam_water")?;
    let v = inputs(&c)?;
    let [x, rho_l, rho_g, mu_l, mu_g, slip] = refs(&v)?;
    // Five uncertain inputs; the gas viscosity is exact; the densities are correlated 0.35.
    assert_eq!(v.iter().filter(|u| u.std_dev() > 0.0).count(), 5);
    assert!(mu_g.std_dev() <= 0.0 && covariance(rho_l, rho_g) > 0.0);
    let out = ok(steam_water_exact([x, rho_l, rho_g, mu_l, mu_g, slip]))?;
    compare(&c, &out, 1e-12)?;
    // A function error is returned, not hidden: a quality above 1.
    let bad = Uncertain::new(1.5, 0.01)?;
    let err = steam_water_exact([&bad, rho_l, rho_g, mu_l, mu_g, slip]);
    assert!(matches!(err, Err(InteropError::Fluid(_))), "{err:?}");
    Ok(())
}

#[test]
fn solved_root_preserves_shared_input_covariance() -> R {
    let (c, sw) = (case("sqrt_p_shared_with_slip")?, case("steam_water")?);
    let mu_l = num(&sw["inputs"][3]["nominal"])?;
    let mu = [mu_l, num(&sw["inputs"][4]["nominal"])?];
    let v = inputs(&c)?;
    let four: [&Uncertain; 4] = refs(&v)?;
    let out = ok(Uncertain::propagate_many(four, |d| shared_p(d, mu)))?;
    compare(&c, &out, 1e-12)?;
    // The derivative of the root with respect to p, from the real solver and attach_derivative.
    let p0 = num(&c["inputs"][0]["nominal"])?;
    let p = Dual::<f64, 1>::variable(p0, 0).ok_or("dual p")?;
    let [d] = *ok(solved_root(p))?.parts();
    let want = num(&c["results"][0]["gradient"][0])?;
    close(d, want, 1e-12, want.abs(), "d root / d p")?;
    let sd = num(&c["results"][0]["std_dev"])?;
    let root = ok(root_exact(four[0]))?;
    close(root.std_dev(), sd, 1e-12, 0.0, "root std_dev")
}

#[test]
fn numeric_and_exact_paths_agree_on_smooth_inputs() -> R {
    let c = case("steam_water")?;
    let v = inputs(&c)?;
    let exact = ok(steam_water_exact(refs(&v)?))?;
    let numeric = ok(steam_water_numeric(refs(&v)?))?;
    let (rel, step) = (1e-7, f64::EPSILON.cbrt());
    let results = c["results"].as_array().ok_or("results")?;
    for ((e, n), r) in exact.iter().zip(&numeric).zip(results) {
        let scale = num(&r["tolerance"]["std_scale"])?;
        let name = &r["name"];
        println!("{name}: relative step {step:e}, limit {rel:e} * max(|exact|, {scale:e})");
        close(n.nominal(), e.nominal(), rel, 0.0, "value")?;
        close(n.std_dev(), e.std_dev(), rel, scale, "std_dev")?;
    }
    let (ce, cn) = (covariance_matrix(&exact), covariance_matrix(&numeric));
    same_cov(&cn, &ce, rel)?;
    let shared = inputs(&case("sqrt_p_shared_with_slip")?)?;
    let p = shared.first().ok_or("p")?;
    let (e, n) = (ok(root_exact(p))?, ok(root_numeric(p, None))?);
    close(n.std_dev(), e.std_dev(), rel, 0.0, "root std_dev")
}

#[test]
fn numeric_step_does_not_cross_the_input_range() -> R {
    let c = case("undefined_derivative")?;
    let v = inputs(&c)?;
    let p = v.first().ok_or("p")?;
    // p = 0 is the range end: the step p - h has no real root, so the real solver refuses it.
    let err = root_numeric(p, Some(num(&c["inputs"][0]["std_dev"])?));
    let refused = |e: &NumericError<InteropError>| {
        matches!(
            e,
            NumericError::Function(InteropError::Roots(NoSignChange { .. }))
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
    let lock = std::fs::read_to_string(format!("{ROOT}/Cargo.lock"))?;
    assert_eq!(lock.matches("name = \"ricemath-core\"\n").count(), 1);
    assert_eq!(lock.matches("name = \"libm\"\n").count(), 1);
    // One Dual type through all three crates, with no adapter.
    let v = inputs(&case("sqrt_p_shared_with_slip")?)?;
    let w = inputs(&case("steam_water")?)?;
    let p0 = v.first().ok_or("p")?;
    let p = Dual::<f64, 1>::variable(p0.nominal(), 0).ok_or("dual p")?;
    let fixed = |u: &Uncertain| Dual::constant(u.nominal());
    let d = core::array::from_fn(|i| w.get(i).filter(|_| i < 5).map_or(p, fixed));
    let [.., slip_alpha] = ok(steam_water::<Dual<f64, 1>>(d))?;
    let x = Dual::constant(ok(solved_root(p))?.value());
    let solved = attach_derivative(x.value(), x * x - p, 2.0 * x.value());
    let solved: Dual<f64, 1> = solved.ok_or("derivative")?;
    let joint = ok(Uncertain::propagate([p0], |[q]| {
        Ok::<_, InteropError>(solved_root(q)? + Dual::constant(slip_alpha.value()))
    }))?;
    let ([ds], [da]) = (*solved.parts(), *slip_alpha.parts());
    assert!(joint.std_dev() > 0.0 && ds > 0.0 && da < 0.0);
    // The Rust checks above run first; the snapshot checker below needs python3.
    if !tool_present("python3", "--version") {
        return Ok(());
    }
    for folder in
        ["ricemath-core", "fluid-twophase", "roots"].map(|f| format!("vendor/generated/{f}"))
    {
        let mut check = Command::new("python3");
        check.args(["-I", "tools/check_core_snapshot.py", &folder]);
        assert!(check.current_dir(ROOT).status()?.success(), "{folder}");
    }
    Ok(())
}

#[test]
fn example_and_snapshots_are_not_packaged() -> R {
    let mut cargo = Command::new(std::env::var("CARGO").unwrap_or_else(|_| "cargo".into()));
    cargo.args("package --list --offline --allow-dirty -p ricemath-uncertain".split(' '));
    let out = cargo.current_dir(ROOT).output()?;
    assert!(out.status.success(), "{out:?}");
    let list = String::from_utf8(out.stdout)?;
    assert!(list.lines().any(|l| l == "src/lib.rs"));
    let outside = |l: &str| l.starts_with("tools/interop/") || l.starts_with("vendor/");
    assert!(!list.lines().any(outside), "{list}");
    let manifest = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml"))?;
    assert!(manifest.contains("\npublish = false\n"));
    Ok(())
}
