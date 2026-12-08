//! The real fluid-twophase and roots crates, checked against `tests/fixtures/propagation.json`.
#![expect(clippy::unwrap_used, clippy::indexing_slicing, reason = "test code")]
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

fn case(name: &str) -> Value {
    let text = std::fs::read_to_string(format!("{ROOT}/tests/fixtures/propagation.json")).unwrap();
    let doc: Value = serde_json::from_str(&text).unwrap();
    doc["cases"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["name"] == name)
        .unwrap()
        .clone()
}

fn num(v: &Value) -> f64 {
    v.as_str().unwrap().parse().unwrap()
}

fn inputs(c: &Value) -> Vec<Uncertain> {
    let nominals: Vec<f64> = c["inputs"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| num(&i["nominal"]))
        .collect();
    let cov: Vec<Vec<f64>> = c["input_covariance"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r.as_array().unwrap().iter().map(num).collect())
        .collect();
    correlated_values(&nominals, &cov).unwrap()
}

/// `|got - want| <= rel * max(|want|, scale)`: relative, or the scaled limit near zero.
fn close(got: f64, want: f64, rel: f64, scale: f64, what: &str) {
    let tol = rel * want.abs().max(scale);
    assert!(
        (got - want).abs() <= tol,
        "{what}: {got} vs {want}, limit {tol}"
    );
}

/// Compares values, deviations and every output covariance with the fixture within `rel`.
fn compare(c: &Value, outputs: &[Uncertain], rel: f64) {
    let results = c["results"].as_array().unwrap();
    assert_eq!(results.len(), outputs.len());
    for (r, out) in results.iter().zip(outputs) {
        let name = r["name"].as_str().unwrap();
        close(
            out.nominal(),
            num(&r["value"]),
            rel,
            num(&r["tolerance"]["abs_scale"]),
            name,
        );
        close(
            out.std_dev(),
            num(&r["std_dev"]),
            rel,
            num(&r["tolerance"]["std_scale"]),
            name,
        );
    }
    let want = &c["result_covariance"];
    let scale = want
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|r| r.as_array().unwrap().iter().map(|v| num(v).abs()))
        .fold(0.0, f64::max);
    let got = covariance_matrix(outputs);
    for (i, row) in got.iter().enumerate() {
        for (j, g) in row.iter().enumerate() {
            close(
                *g,
                num(&want[i][j]),
                rel,
                scale,
                &format!("covariance {i},{j}"),
            );
        }
    }
}

fn six(v: &[Uncertain]) -> [&Uncertain; 6] {
    [&v[0], &v[1], &v[2], &v[3], &v[4], &v[5]]
}

#[test]
fn real_functions_preserve_correlated_uncertainty() {
    let c = case("steam_water");
    let v = inputs(&c);
    // Five uncertain inputs; the gas viscosity is exact; the densities are correlated 0.35.
    assert_eq!(v.iter().filter(|u| u.std_dev() > 0.0).count(), 5);
    assert!(v[4].std_dev() <= 0.0);
    assert!(covariance(&v[1], &v[2]) > 0.0);
    let out = steam_water_exact(six(&v)).unwrap();
    compare(&c, &out, 1e-12);
    // A function error is returned, not hidden: a quality above 1.
    let bad = Uncertain::new(1.5, 0.01).unwrap();
    let err = steam_water_exact([&bad, &v[1], &v[2], &v[3], &v[4], &v[5]]).unwrap_err();
    assert!(matches!(err, InteropError::Fluid(_)), "{err:?}");
}

#[test]
fn solved_root_preserves_shared_input_covariance() {
    let c = case("sqrt_p_shared_with_slip");
    let sw = case("steam_water");
    let mu = [
        num(&sw["inputs"][3]["nominal"]),
        num(&sw["inputs"][4]["nominal"]),
    ];
    let v = inputs(&c);
    let out = Uncertain::propagate_many([&v[0], &v[1], &v[2], &v[3]], |d| shared_p(d, mu)).unwrap();
    compare(&c, &out, 1e-12);
    // The derivative of the root with respect to p, from the real solver and attach_derivative.
    let p = Dual::<f64, 1>::variable(num(&c["inputs"][0]["nominal"]), 0).unwrap();
    let root = solved_root(p).unwrap();
    let want = num(&c["results"][0]["gradient"][0]);
    close(root.parts()[0], want, 1e-12, want.abs(), "d root / d p");
    let one = root_exact(&v[0]).unwrap();
    close(
        one.std_dev(),
        num(&c["results"][0]["std_dev"]),
        1e-12,
        0.0,
        "root std_dev",
    );
}

#[test]
fn numeric_and_exact_paths_agree_on_smooth_inputs() {
    let c = case("steam_water");
    let v = inputs(&c);
    let exact = steam_water_exact(six(&v)).unwrap();
    let numeric = steam_water_numeric(six(&v)).unwrap();
    let rel = 1e-7;
    let step = f64::EPSILON.cbrt();
    for ((e, n), r) in exact
        .iter()
        .zip(&numeric)
        .zip(c["results"].as_array().unwrap())
    {
        let scale = num(&r["tolerance"]["std_scale"]);
        #[expect(
            clippy::print_stdout,
            reason = "the task asks to print the step and limits"
        )]
        {
            println!(
                "{}: relative step {step:e}, limit {rel:e} * max(|exact|, {scale:e})",
                r["name"]
            );
        }
        close(n.nominal(), e.nominal(), rel, 0.0, "value");
        close(n.std_dev(), e.std_dev(), rel, scale, "std_dev");
    }
    let (ce, cn) = (covariance_matrix(&exact), covariance_matrix(&numeric));
    let scale = ce.iter().flatten().fold(0.0_f64, |a, b| a.max(b.abs()));
    for (re, rn) in ce.iter().zip(&cn) {
        for (e, n) in re.iter().zip(rn) {
            close(*n, *e, rel, scale, "covariance");
        }
    }
    let p = &inputs(&case("sqrt_p_shared_with_slip"))[0];
    let (e, n) = (root_exact(p).unwrap(), root_numeric(p, None).unwrap());
    close(n.std_dev(), e.std_dev(), rel, 0.0, "root std_dev");
}

#[test]
fn numeric_step_does_not_cross_the_input_range() {
    let c = case("undefined_derivative");
    let p = &inputs(&c)[0];
    let step = num(&c["inputs"][0]["std_dev"]);
    // p = 0 is the range end: the step p - h has no real root, so the real solver refuses it.
    let err = root_numeric(p, Some(step)).unwrap_err();
    assert!(
        matches!(
            err,
            NumericError::Function(InteropError::Roots(
                ricemath_roots::Error::NoSignChange { .. }
            ))
        ),
        "{err:?}"
    );
    // The exact derivative there is undefined, as the fixture marks it.
    assert_eq!(c["results"][0]["undefined"], true);
    assert_eq!(root_exact(p).unwrap_err(), InteropError::NoDerivative);
}

#[test]
fn real_crates_share_one_core_type() {
    let lock = std::fs::read_to_string(format!("{ROOT}/Cargo.lock")).unwrap();
    assert_eq!(lock.matches("name = \"ricemath-core\"\n").count(), 1);
    assert_eq!(lock.matches("name = \"libm\"\n").count(), 1);
    // One Dual type through all three crates, with no adapter.
    let c = case("sqrt_p_shared_with_slip");
    let sw = case("steam_water");
    let v = inputs(&c);
    let p = Dual::<f64, 1>::variable(v[0].nominal(), 0).unwrap();
    let fluid: [Dual<f64, 1>; 5] = steam_water([
        Dual::constant(v[1].nominal()),
        Dual::constant(v[2].nominal()),
        Dual::constant(v[3].nominal()),
        Dual::constant(num(&sw["inputs"][3]["nominal"])),
        Dual::constant(num(&sw["inputs"][4]["nominal"])),
        p,
    ])
    .unwrap();
    let x = Dual::constant(solved_root(p).unwrap().value());
    let solved: Dual<f64, 1> = attach_derivative(x.value(), x * x - p, 2.0 * x.value()).unwrap();
    let joint = Uncertain::propagate([&v[0]], |[q]| {
        Ok::<_, InteropError>(solved_root(q)? + Dual::constant(fluid[4].value()))
    })
    .unwrap();
    assert!(joint.std_dev() > 0.0 && solved.parts()[0] > 0.0 && fluid[4].parts()[0] < 0.0);
    for folder in ["num-core", "fluid-twophase", "roots"] {
        let ok = Command::new("python3")
            .args([
                "-I",
                "tools/check_core_snapshot.py",
                &format!("vendor/generated/{folder}"),
            ])
            .current_dir(ROOT)
            .status()
            .unwrap()
            .success();
        assert!(ok, "{folder}");
    }
}

#[test]
fn example_and_snapshots_are_not_packaged() {
    let out = Command::new(std::env::var("CARGO").unwrap_or_else(|_| "cargo".into()))
        .args([
            "package",
            "--list",
            "--offline",
            "--allow-dirty",
            "-p",
            "ricemath-uncertain",
        ])
        .current_dir(ROOT)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let list = String::from_utf8(out.stdout).unwrap();
    assert!(list.lines().any(|l| l == "src/lib.rs"));
    assert!(
        !list
            .lines()
            .any(|l| l.starts_with("tools/") || l.starts_with("vendor/")),
        "{list}"
    );
    let manifest =
        std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml")).unwrap();
    assert!(manifest.contains("\npublish = false\n"));
}
