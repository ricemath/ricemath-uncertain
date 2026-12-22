//! Exact propagation with core dual numbers, checked against `tests/fixtures/propagation.json`.
use core::cell::Cell;
use num_core::{Dual, Scalar};
use ricemath_uncertain::UncertainN;
#[cfg(feature = "alloc")]
use ricemath_uncertain::{Uncertain, correlated_values, covariance};
use serde_json::Value;
use std::process::Command;

#[cfg(feature = "alloc")]
type D<const K: usize> = Dual<f64, K>;

fn case(name: &str) -> Value {
    let path = format!(
        "{}/tests/fixtures/propagation.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let doc: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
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

fn nominals(c: &Value) -> Vec<f64> {
    c["inputs"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| num(&i["nominal"]))
        .collect()
}

fn cov_matrix(c: &Value) -> Vec<Vec<f64>> {
    c["input_covariance"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r.as_array().unwrap().iter().map(num).collect())
        .collect()
}

/// Compares values, standard deviations and the output covariance matrix with the oracle.
#[cfg(feature = "alloc")]
fn compare(c: &Value, outputs: &[Uncertain]) {
    let results = c["results"].as_array().unwrap();
    assert_eq!(results.len(), outputs.len());
    let rel = num(&results[0]["tolerance"]["rel_tol_f64"]);
    let rc = &c["result_covariance"];
    let scale = rc
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|r| r.as_array().unwrap().iter().map(|v| num(v).abs()))
        .fold(1e-300, f64::max);
    for (r, out) in results.iter().zip(outputs) {
        let tol = rel * num(&r["tolerance"]["abs_scale"]).max(1.0);
        assert!(
            (out.nominal() - num(&r["value"])).abs() <= tol,
            "{}",
            r["name"]
        );
        let sd = num(&r["std_dev"]);
        assert!(
            (out.std_dev() - sd).abs() <= 8.0 * rel * sd.max(num(&r["tolerance"]["std_scale"]))
        );
    }
    for (a, out_a) in outputs.iter().enumerate() {
        for (b, out_b) in outputs.iter().enumerate() {
            let want = num(&rc[a][b]);
            assert!(
                (covariance(out_a, out_b) - want).abs() <= 8.0 * rel * scale,
                "cov {a} {b}"
            );
        }
    }
}

#[cfg(feature = "alloc")]
fn inputs_of(c: &Value) -> Vec<Uncertain> {
    correlated_values(&nominals(c), &cov_matrix(c)).unwrap()
}

#[cfg(feature = "alloc")]
#[test]
fn exact_propagation_matches_values_gradients_and_covariances() {
    let c = case("product_quotient");
    let v = inputs_of(&c);
    let out =
        Uncertain::propagate_many([&v[0], &v[1]], |[x, y]| Ok::<_, ()>([x * y, x / y])).unwrap();
    compare(&c, &out);

    let c = case("independent_and_correlated");
    let v = inputs_of(&c);
    let out = Uncertain::propagate_many([&v[0], &v[1], &v[2]], |[x, y, z]| {
        Ok::<_, ()>([x + y, x * y * z])
    })
    .unwrap();
    compare(&c, &out);

    let c = case("chained_functions");
    let v = inputs_of(&c);
    let out = Uncertain::propagate_many([&v[0], &v[1]], |[x, y]| {
        let xy = x * y;
        Ok::<_, ()>([x.sin().exp() * y, (D::constant(1.0) + xy * xy).ln()])
    })
    .unwrap();
    compare(&c, &out);

    let c = case("zero_derivative");
    let v = inputs_of(&c);
    let out = Uncertain::propagate_many([&v[0], &v[1]], |[x, y]| Ok::<_, ()>([x.cos(), x * x + y]))
        .unwrap();
    compare(&c, &out);

    let c = case("input_passed_twice");
    let v = inputs_of(&c);
    let out =
        Uncertain::propagate_many([&v[0], &v[0]], |[a, b]| Ok::<_, ()>([a * b, a - b, a / b]))
            .unwrap();
    compare(&c, &out);
    assert_eq!(out[1].derivatives().len(), 0, "x - x is exactly zero");
}

#[test]
fn fixed_size_propagation_matches_the_oracle() {
    let c = case("product_quotient");
    let n = nominals(&c);
    let m = cov_matrix(&c);
    let v =
        UncertainN::<f64, 2>::correlated([n[0], n[1]], [[m[0][0], m[0][1]], [m[1][0], m[1][1]]])
            .unwrap();
    let [p, q] =
        UncertainN::propagate_many([&v[0], &v[1]], |[x, y]| Ok::<_, ()>([x * y, x / y])).unwrap();
    let results = c["results"].as_array().unwrap();
    let rel = num(&results[0]["tolerance"]["rel_tol_f64"]);
    for (r, out) in results.iter().zip([p, q]) {
        let sd = num(&r["std_dev"]);
        assert!(
            (out.std_dev() - sd).abs() <= 8.0 * rel * sd.max(num(&r["tolerance"]["std_scale"]))
        );
        assert!(
            (out.nominal() - num(&r["value"])).abs() <= rel * num(&r["tolerance"]["abs_scale"])
        );
    }
    let want = num(&c["result_covariance"][0][1]);
    assert!((p.covariance(&q) - want).abs() <= 8.0 * rel * 0.6);

    let c = case("product_quotient_f32");
    let n = nominals(&c);
    let m = cov_matrix(&c);
    let cv = |i: usize, j: usize| f32::from_f64(m[i][j]);
    let v = UncertainN::<f32, 2>::correlated(
        [f32::from_f64(n[0]), f32::from_f64(n[1])],
        [[cv(0, 0), cv(0, 1)], [cv(1, 0), cv(1, 1)]],
    )
    .unwrap();
    let out =
        UncertainN::propagate_many([&v[0], &v[1]], |[x, y]| Ok::<_, ()>([x / y, x * y])).unwrap();
    for (r, o) in c["results"].as_array().unwrap().iter().zip(out) {
        let rel = num(&r["tolerance"]["rel_tol_f32"]);
        let sd = num(&r["std_dev"]);
        let scale = sd.max(num(&r["tolerance"]["std_scale"]));
        assert!(
            (f64::from(o.std_dev()) - sd).abs() <= 8.0 * rel * scale,
            "{}",
            r["name"]
        );
        assert!(
            (f64::from(o.nominal()) - num(&r["value"])).abs()
                <= rel * num(&r["tolerance"]["abs_scale"])
        );
    }
    // K may differ from N: one input of a three-input space.
    let w = UncertainN::<f64, 3>::input(2, 2.0, 0.5).unwrap();
    let y = UncertainN::propagate([&w], |[a]| Ok::<_, ()>(a * a)).unwrap();
    assert_eq!(y.derivatives(), &[0.0, 0.0, 4.0]);
}

#[test]
fn input_identity_and_output_covariance_are_preserved() {
    #[cfg(feature = "alloc")]
    {
        let x = Uncertain::new(3.0, 0.1).unwrap();
        let y = Uncertain::new(2.0, 0.2).unwrap();
        let a = &x + &y;
        let b = &x - &y;
        let [p, s] =
            Uncertain::propagate_many([&a, &b], |[u, w]| Ok::<_, ()>([u * w, u + w])).unwrap();
        // p = x^2 - y^2 and s = 2x, so cov(p, s) = 2x * 2x * var(x).
        assert!((covariance(&p, &s) - 6.0 * 2.0 * 0.01).abs() < 1e-12);
        assert!((p.variance() - (36.0 * 0.01 + 16.0 * 0.04)).abs() < 1e-12);
        let sq = Uncertain::propagate([&x, &x], |[u, w]| Ok::<_, ()>(u * w)).unwrap();
        assert_eq!(sq.derivatives().len(), 1);
        assert!((sq.std_dev() - 0.6).abs() < 1e-12);
        let ids: Vec<_> = p.derivatives().map(|(id, _)| id).collect();
        assert!(ids.windows(2).all(|w| w[0] < w[1]), "sorted by identity");
    }

    let fx = UncertainN::<f64, 2>::input(0, 3.0, 0.1).unwrap();
    let fy = UncertainN::<f64, 2>::input(1, 2.0, 0.2).unwrap();
    let [fp, fs] = UncertainN::propagate_many([&(fx + fy), &(fx - fy)], |[u, w]| {
        Ok::<_, ()>([u * w, u + w])
    })
    .unwrap();
    assert!((fp.covariance(&fs) - 0.12).abs() < 1e-12);
}

#[test]
fn inactive_gradients_do_not_create_or_hide_nan() {
    #[cfg(feature = "alloc")]
    {
        let x = Uncertain::new(0.0, 0.1).unwrap();
        let wild = x.ln(); // derivative is not finite at zero
        assert!(wild.derivatives().any(|(_, d)| !d.is_finite()));
        let z = Uncertain::new(1.5, 0.1).unwrap();
        let r = Uncertain::propagate([&z, &wild], |[a, _]| Ok::<_, ()>(a * a)).unwrap();
        assert!(r.derivatives().all(|(_, d)| d.is_finite()));
        assert!((r.std_dev() - 0.3).abs() < 1e-12);

        let neg = Uncertain::new(-1.0, 0.1).unwrap();
        let r = Uncertain::propagate([&z, &neg], |[a, b]| Ok::<_, ()>(a + b.sqrt())).unwrap();
        assert!(r.nominal().is_nan());
        let nan_count = r.derivatives().filter(|(_, d)| d.is_nan()).count();
        assert_eq!(nan_count, 1, "only the undefined argument's input is NaN");
        assert!(
            r.derivatives()
                .any(|(_, d)| d.partial_cmp(&1.0) == Some(core::cmp::Ordering::Equal))
        );
    }

    let fz = UncertainN::<f64, 2>::input(0, 1.5, 0.1).unwrap();
    let fneg = UncertainN::<f64, 2>::input(1, -1.0, 0.1).unwrap();
    let fr = UncertainN::propagate([&fz, &fneg], |[a, b]| Ok::<_, ()>(a + b.sqrt())).unwrap();
    assert_eq!(fr.derivatives()[0], 1.0);
    assert!(fr.derivatives()[1].is_nan());
}

#[test]
fn propagation_returns_function_errors_and_calls_once() {
    let calls = Cell::new(0);
    #[cfg(feature = "alloc")]
    {
        let x = Uncertain::new(1.0, 0.1).unwrap();
        let err = Uncertain::propagate([&x], |_| Err::<D<1>, _>("domain")).unwrap_err();
        assert_eq!(err, "domain");
        let err = Uncertain::propagate_many([&x], |_| Err::<[D<1>; 2], _>(7_u8)).unwrap_err();
        assert_eq!(err, 7);
        let out = Uncertain::propagate_many([&x], |[a]| {
            calls.set(calls.get() + 1);
            Ok::<_, ()>([a, a * a])
        })
        .unwrap();
        assert_eq!((calls.get(), out.len()), (1, 2));
    }

    let fx = UncertainN::<f32, 1>::input(0, 1.0, 0.1).unwrap();
    calls.set(0);
    let r = UncertainN::propagate([&fx], |[a]| {
        calls.set(calls.get() + 1);
        Ok::<_, ()>(a + a)
    })
    .unwrap();
    assert_eq!(calls.get(), 1);
    assert_eq!(r.derivatives(), &[2.0]);
    assert!(UncertainN::propagate([&fx], |_| Err::<Dual<f32, 1>, _>(1_i32)).is_err());
}

fn checker(args: &[&str]) -> bool {
    Command::new("python3")
        .arg("-I")
        .arg("tools/check_core_snapshot.py")
        .args(args)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .status()
        .unwrap()
        .success()
}

#[test]
fn core_snapshot_is_valid_and_has_one_package() {
    if let Err(error) = Command::new("python3").arg("--version").output() {
        eprintln!("SKIP: python3 cannot start: {error}");
        return;
    }
    assert!(checker(&[]));
    assert!(checker(&["--self-test"]));
    // A changed copy under target/ must fail.
    let dir = format!(
        "{}/target/propagate_snapshot_copy",
        env!("CARGO_MANIFEST_DIR")
    );
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let src = format!("{}/vendor/generated/num-core", env!("CARGO_MANIFEST_DIR"));
    for entry in std::fs::read_dir(&src).unwrap() {
        let path = entry.unwrap().path();
        if path.is_file() {
            std::fs::copy(
                &path,
                format!("{dir}/{}", path.file_name().unwrap().to_str().unwrap()),
            )
            .unwrap();
        }
    }
    std::fs::create_dir_all(format!("{dir}/src")).unwrap();
    for entry in std::fs::read_dir(format!("{src}/src")).unwrap() {
        let path = entry.unwrap().path();
        std::fs::copy(
            &path,
            format!("{dir}/src/{}", path.file_name().unwrap().to_str().unwrap()),
        )
        .unwrap();
    }
    assert!(checker(&[&dir]), "an unchanged copy passes");
    std::fs::write(format!("{dir}/NOTICE"), "changed").unwrap();
    assert!(!checker(&[&dir]), "a changed copy fails");
    std::fs::remove_dir_all(&dir).unwrap();
    let lock =
        std::fs::read_to_string(format!("{}/Cargo.lock", env!("CARGO_MANIFEST_DIR"))).unwrap();
    assert_eq!(lock.matches("name = \"ricemath-core\"").count(), 1);
}
