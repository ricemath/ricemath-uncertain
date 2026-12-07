//! Tests of numerical propagation against the oracle fixture and exact propagation.
#![cfg(feature = "alloc")]
use ricemath_uncertain::{NumericError, Uncertain, correlated_values, covariance};
use serde_json::Value;

fn num(v: &Value) -> f64 {
    v.as_str().expect("string").parse().expect("number")
}

fn fixture(case: &str, result: &str) -> (Vec<f64>, Vec<Vec<f64>>, Vec<f64>, Value) {
    let path = format!(
        "{}/tests/fixtures/propagation.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let doc: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let c = doc["cases"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["name"] == case)
        .unwrap();
    let r = c["results"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["name"] == result)
        .unwrap();
    let nom = c["inputs"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| num(&i["nominal"]))
        .collect();
    let cov = c["input_covariance"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| row.as_array().unwrap().iter().map(num).collect())
        .collect();
    let g = r["gradient"].as_array().unwrap().iter().map(num).collect();
    (nom, cov, g, r.clone())
}

fn close(got: f64, want: f64, scale: f64, what: &str) {
    let limit = if want == 0.0 { scale } else { want.abs() };
    assert!(
        (got - want).abs() <= 1e-7 * limit,
        "{what}: {got} vs {want}"
    );
}

type Func = fn([f64; 2]) -> Result<f64, ()>;

fn check(case: &str, result: &str, f: Func) {
    let (nom, cov, grad, r) = fixture(case, result);
    let v = correlated_values(&nom, &cov).unwrap();
    let y = Uncertain::propagate_numeric([&v[0], &v[1]], None, f).unwrap();
    let scale = num(&r["tolerance"]["abs_scale"]);
    close(y.nominal(), num(&r["value"]), scale, "value");
    close(
        y.std_dev(),
        num(&r["std_dev"]),
        num(&r["tolerance"]["std_scale"]),
        "std_dev",
    );
    for (i, input) in v.iter().enumerate() {
        let want: f64 = (0..2).map(|j| grad[j] * cov[j][i]).sum();
        close(
            covariance(&y, input),
            want,
            grad[0].abs() * cov[0][0].abs().max(cov[1][1]),
            "cov",
        );
    }
}

#[test]
fn numeric_propagation_matches_smooth_oracle_cases() {
    check("product_quotient", "x_times_y", |[x, y]| Ok(x * y));
    check("product_quotient", "x_over_y", |[x, y]| Ok(x / y));
    check("chained_functions", "exp_sin_x_times_y", |[x, y]| {
        Ok(x.sin().exp() * y)
    });
    check("chained_functions", "log_of_1_plus_xy_squared", |[x, y]| {
        Ok((1.0 + (x * y).powi(2)).ln())
    });
    // Closed-form square root and a user step.
    let x = Uncertain::new(4.0, 0.02).unwrap();
    let y = Uncertain::propagate_numeric([&x], Some([1e-4]), |[a]| Ok::<_, ()>(a.sqrt())).unwrap();
    assert!((y.std_dev() - 0.02 / 4.0).abs() <= 1e-7 * 0.005);
    // A smooth function a Dual-only trait could not call.
    let z = Uncertain::new(1.3, 0.01).unwrap();
    let w = Uncertain::propagate_numeric([&z], None, |[a]| Ok::<_, ()>(libm_like(a))).unwrap();
    assert!(w.std_dev() > 0.0);
}

fn libm_like(a: f64) -> f64 {
    f64::from_bits(a.to_bits()).mul_add(a, 1.0).sqrt().atan()
}

#[test]
fn numeric_propagation_keeps_correlations() {
    let v = correlated_values(&[2.0, 3.0], &[vec![0.04, 0.012], vec![0.012, 0.09]]).unwrap();
    let f = |[a, b]: [f64; 2]| Ok::<_, ()>(a * b + a * a * a);
    let num_y = Uncertain::propagate_numeric([&v[0], &v[1]], None, f).unwrap();
    let ex_y =
        Uncertain::propagate([&v[0], &v[1]], |[a, b]| Ok::<_, ()>(a * b + a * a * a)).unwrap();
    close(num_y.std_dev(), ex_y.std_dev(), 0.0, "std");
    close(
        covariance(&num_y, &v[0]),
        covariance(&ex_y, &v[0]),
        0.0,
        "cov",
    );
    // Repeated input.
    let x = Uncertain::new(2.5, 0.05).unwrap();
    let n = Uncertain::propagate_numeric([&x, &x], None, |[a, b]| Ok::<_, ()>(a * b)).unwrap();
    close(n.std_dev(), 0.25, 0.0, "repeat");
}

#[test]
fn invalid_numeric_steps_are_reported() {
    let x = Uncertain::new(2.0, 0.1).unwrap();
    let z = Uncertain::new(0.0, 0.1).unwrap();
    let f = |[a, b]: [f64; 2]| Ok::<_, ()>(a + b);
    assert_eq!(
        Uncertain::propagate_numeric([&x, &z], None, f).unwrap_err(),
        NumericError::StepRequired { index: 1 }
    );
    for bad in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert_eq!(
            Uncertain::propagate_numeric([&x, &z], Some([1e-3, bad]), f).unwrap_err(),
            NumericError::InvalidStep { index: 1 }
        );
    }
    // Too small: does not move the input.
    assert_eq!(
        Uncertain::propagate_numeric([&x, &z], Some([1e-30, 1e-3]), f).unwrap_err(),
        NumericError::InvalidStep { index: 0 }
    );
    // Overflowing distance.
    let big = Uncertain::new(1e308, 1e300).unwrap();
    assert_eq!(
        Uncertain::propagate_numeric([&z, &big], Some([1e-3, 1.7e308]), f).unwrap_err(),
        NumericError::InvalidStep { index: 1 }
    );
}

#[test]
fn numeric_domain_ends_return_the_function_error() {
    let x = Uncertain::new(1.0, 0.1).unwrap();
    // Error on the lower side only, then on the upper side only.
    let low =
        Uncertain::propagate_numeric(
            [&x],
            Some([1e-3]),
            |[a]| if a < 1.0 { Err("low") } else { Ok(a) },
        );
    assert_eq!(low.unwrap_err(), NumericError::Function("low"));
    let high = Uncertain::propagate_numeric([&x], Some([1e-3]), |[a]| {
        if a > 1.0 { Err("high") } else { Ok(a) }
    });
    assert_eq!(high.unwrap_err(), NumericError::Function("high"));
    let nan = Uncertain::propagate_numeric([&x], Some([1e-3]), |[a]| {
        Ok::<_, ()>(if a > 1.0 { f64::NAN } else { a })
    });
    assert_eq!(
        nan.unwrap_err(),
        NumericError::NonFiniteResult {
            index: Some(0),
            upper: true
        }
    );
    let centre = Uncertain::propagate_numeric([&x], None, |_| Ok::<_, ()>(f64::INFINITY));
    assert_eq!(
        centre.unwrap_err(),
        NumericError::NonFiniteResult {
            index: None,
            upper: false
        }
    );
}

#[test]
fn numeric_call_count_and_order_are_documented() {
    let a = Uncertain::new(2.0, 0.1).unwrap();
    let c = Uncertain::exact(5.0);
    let b = Uncertain::new(3.0, 0.1).unwrap();
    let mut seen: Vec<[f64; 3]> = Vec::new();
    let y = Uncertain::propagate_numeric([&a, &c, &b], None, |p| {
        seen.push(p);
        Ok::<_, ()>(p[0] + p[1] + p[2])
    })
    .unwrap();
    assert_eq!(seen.len(), 5);
    assert_eq!(seen[0], [2.0, 5.0, 3.0]);
    assert!(
        seen[1][0] < 2.0
            && seen[2][0] > 2.0
            && seen[1][1].to_bits() == 5.0_f64.to_bits()
            && seen[1][2].to_bits() == 3.0_f64.to_bits()
    );
    assert!(seen[3][2] < 3.0 && seen[4][2] > 3.0 && seen[3][0].to_bits() == 2.0_f64.to_bits());
    assert_eq!(y.nominal().to_bits(), 10.0_f64.to_bits());
    let all_exact = Uncertain::propagate_numeric([&c], None, |[v]| Ok::<_, ()>(v)).unwrap();
    assert_eq!(all_exact.std_dev(), 0.0);
}
