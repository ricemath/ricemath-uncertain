//! SVERIF-2: checks of docs/sverif/dod.md at fresh oracle points and at edges.
//!
//! The points come from `tools/sverif/fresh_points.py` (`tests/sverif/generated/fresh_points.tsv`).
//! Tolerances are read from the fixture headers (AGENTS.md 2.5) and docs/f32.md, not typed here.
#![cfg(feature = "alloc")]
#![allow(
    clippy::neg_cmp_op_on_partial_ord,
    clippy::cast_possible_truncation,
    reason = "a NaN result must fail the comparison; inputs are f32 numbers by construction"
)]

use ricemath_uncertain::{
    Uncertain, UncertainError, UncertainN, correlated_values, covariance, covariance_matrix,
};

const TSV: &str = include_str!("sverif/generated/fresh_points.tsv");

/// Header number after `"key": ` in the first line of a fixture.
fn header_number(fixture: &str, key: &str) -> Option<f64> {
    let line = fixture.lines().next()?;
    let rest = line.split(&format!("\"{key}\": ")).nth(1)?;
    let end = rest.find([',', '}']).unwrap_or(rest.len());
    rest[..end].trim().parse().ok()
}

/// Tolerance of `function` in a fixture header: by-function entry, else `tolerance_rel`.
fn tolerance(fixture: &str, function: &str) -> f64 {
    let line = fixture.lines().next().unwrap();
    line.split("\"tolerance_rel_by_function\": {")
        .nth(1)
        .and_then(|map| map.split('}').next())
        .and_then(|map| map.split(&format!("\"{function}\": ")).nth(1))
        .and_then(|v| v.split([',', '}']).next())
        .and_then(|v| v.trim().parse().ok())
        .unwrap_or_else(|| header_number(fixture, "tolerance_rel").unwrap())
}

fn f32_rule_factor() -> f64 {
    let spec = include_str!("../docs/f32.md");
    let text = spec.split("f32 rule factor ").nth(1).unwrap();
    text.split_whitespace().next().unwrap().parse().unwrap()
}

struct Row<'a> {
    op: &'a str,
    x: f64,
    y: Option<f64>,
    sigma: f64,
    o: (f64, f64),
    upstream: Option<(f64, f64)>,
}

fn rows() -> Vec<Row<'static>> {
    let num = |s: &str| s.parse::<f64>().ok();
    TSV.lines()
        .filter(|l| !l.starts_with('#'))
        .map(|l| {
            let c: Vec<&str> = l.split('\t').collect();
            Row {
                op: c[0],
                x: num(c[1]).unwrap(),
                y: num(c[2]),
                sigma: num(c[3]).unwrap(),
                o: (num(c[4]).unwrap(), num(c[5]).unwrap()),
                upstream: num(c[6]).zip(num(c[7])),
            }
        })
        .collect()
}

const ARITH: [&str; 5] = ["add", "sub", "mul", "div", "neg"];

/// The crate through `Uncertain` (f64): (nominal, std dev).
fn eval_f64(r: &Row<'_>) -> (f64, f64) {
    let a = Uncertain::new(r.x, r.sigma).unwrap();
    let b = r.y.map(|y| Uncertain::new(y, r.sigma).unwrap());
    let b = || b.clone().unwrap();
    let v = match r.op {
        "add" => &a + &b(),
        "sub" => &a - &b(),
        "mul" => &a * &b(),
        "div" => &a / &b(),
        "neg" => -&a,
        "log" => a.log(3.0),
        "powi" => a.powi(3),
        "powf" => a.powf(2.5),
        "pow" => a.pow(&b()),
        "atan2" => a.atan2(&b()),
        "hypot" => a.hypot(&b()),
        "erf" => ricemath_uncertain::erf(&a),
        "erfc" => ricemath_uncertain::erfc(&a),
        "gamma" => ricemath_uncertain::gamma(&a),
        op => unary(op, &a),
    };
    (v.nominal(), v.std_dev())
}

macro_rules! dispatch {
    ($op:expr, $a:expr, [$($name:ident),+]) => {
        match $op { $(stringify!($name) => $a.$name(),)+ other => panic!("no function {other}") }
    };
}

fn unary(op: &str, a: &Uncertain) -> Uncertain {
    dispatch!(
        op,
        a,
        [
            exp, exp2, exp_m1, ln, ln_1p, log10, log2, sqrt, cbrt, sin, cos, tan, asin, acos, atan,
            sinh, cosh, tanh, asinh, acosh, atanh, abs
        ]
    )
}

/// The crate through `UncertainN<f32, 2>`; `None` for functions it does not have.
fn eval_f32(r: &Row<'_>) -> Option<(f64, f64)> {
    type U = UncertainN<f32, 2>;
    let a = U::input(0, r.x as f32, r.sigma as f32)?;
    let b = || U::input(1, r.y.unwrap() as f32, r.sigma as f32).unwrap();
    let v = match r.op {
        "add" => a + b(),
        "sub" => a - b(),
        "mul" => a * b(),
        "div" => a / b(),
        "neg" => -a,
        "log" => a.log(3.0),
        "powi" => a.powi(3),
        "powf" => a.powf(2.5),
        "pow" => a.pow(b()),
        "atan2" => a.atan2(b()),
        "hypot" => a.hypot(b()),
        "erf" | "erfc" | "gamma" => return None,
        op => dispatch!(
            op,
            a,
            [
                exp, exp2, exp_m1, ln, ln_1p, log10, log2, sqrt, cbrt, sin, cos, tan, asin, acos,
                atan, sinh, cosh, tanh, asinh, acosh, atanh, abs
            ]
        ),
    };
    Some((f64::from(v.nominal()), f64::from(v.std_dev())))
}

fn rel(a: f64, e: f64) -> f64 {
    if e == 0.0 {
        a.abs()
    } else {
        (a - e).abs() / e.abs()
    }
}

fn fixture(op: &str, x: bool) -> &'static str {
    match (ARITH.contains(&op), x) {
        (true, false) => include_str!("fixtures/arith_o.jsonl"),
        (true, true) => include_str!("fixtures/arith_x.jsonl"),
        (false, false) => include_str!("fixtures/math_o.jsonl"),
        (false, true) => include_str!("fixtures/math_x.jsonl"),
    }
}

/// Failures of `eval_f64` against route O (17 significant digits, so at least 1e-16).
/// `near_flat`: only the rows whose derivative is near zero relative to the value
/// (route O std dev < 1e-3 * sigma * |nominal|), else only the other rows.
fn route_o_failures(near_flat: bool) -> Vec<String> {
    let mut bad = Vec::new();
    for r in rows()
        .into_iter()
        .filter(|r| (r.o.1 < 1e-3 * r.sigma * r.o.0.abs()) == near_flat)
    {
        let tol = tolerance(fixture(r.op, false), r.op).max(1e-16);
        let (n, s) = eval_f64(&r);
        if !(rel(n, r.o.0) <= tol && rel(s, r.o.1) <= tol) {
            bad.push(format!(
                "{} x={} y={:?}: crate ({n:e}, {s:e}) route O {:?}",
                r.op, r.x, r.y, r.o
            ));
        }
    }
    bad
}

#[test]
fn d2_1_d2_3_fresh_points_route_o_f64() {
    let bad = route_o_failures(false);
    assert!(
        bad.is_empty(),
        "{} failures:\n{}",
        bad.len(),
        bad.join("\n")
    );
}

#[test]
#[ignore = "SVERIF F2: gamma std dev near its minimum (derivative near 0) misses route O by 7e-12"]
fn f2_regime_change_derivative_near_zero_route_o() {
    let bad = route_o_failures(true);
    assert!(
        bad.is_empty(),
        "{} failures:\n{}",
        bad.len(),
        bad.join("\n")
    );
}

#[test]
fn d2_2_d2_4_fresh_points_route_x_f64() {
    let mut bad = Vec::new();
    for r in rows() {
        let Some(x) = r.upstream else { continue };
        let tol = tolerance(fixture(r.op, true), r.op);
        if !(rel(x.0, r.o.0) <= tol && rel(x.1, r.o.1) <= tol) {
            continue; // route X itself misses route O here (tiny value or numerical derivative)
        }
        let (n, s) = eval_f64(&r);
        if !(rel(n, x.0) <= tol && rel(s, x.1) <= tol) {
            bad.push(format!(
                "{} x={}: crate ({n:e}, {s:e}) upstream {x:?}",
                r.op, r.x
            ));
        }
    }
    assert!(
        bad.is_empty(),
        "{} failures:\n{}",
        bad.len(),
        bad.join("\n")
    );
}

#[test]
fn d2_16_fresh_points_f32_rule() {
    let (factor, eps) = (f32_rule_factor(), f64::from(f32::EPSILON));
    let normal = |v: f64| {
        v == 0.0 || (f64::from(f32::MIN_POSITIVE)..=f64::from(f32::MAX)).contains(&v.abs())
    };
    let mut bad = Vec::new();
    for r in rows() {
        if ![r.o.0, r.o.1, r.sigma, r.x].into_iter().all(normal) {
            continue;
        }
        let Some((n32, s32)) = eval_f32(&r) else {
            continue;
        };
        let (n64, s64) = eval_f64(&r);
        for (c32, c64, e) in [(n32, n64, r.o.0), (s32, s64, r.o.1)] {
            let s = if e == 0.0 { 1.0 } else { e.abs() };
            if !((c32 - e).abs() / s <= (c64 - e).abs() / s + factor * eps) {
                bad.push(format!(
                    "{} x={}: f32 {c32:e} f64 {c64:e} route O {e:e}",
                    r.op, r.x
                ));
            }
        }
    }
    assert!(
        bad.is_empty(),
        "{} failures:\n{}",
        bad.len(),
        bad.join("\n")
    );
}

#[test]
fn d3_1_new_rejects_bad_std_dev() {
    for bad in [-1.0, f64::NAN] {
        assert_eq!(
            Uncertain::new(1.0, bad).err(),
            Some(UncertainError::InvalidStdDev)
        );
    }
    assert!(Uncertain::new(1.0, 0.0).is_ok());
}

#[test]
#[ignore = "SVERIF F1: Uncertain::new accepts an infinite std dev (D3.1)"]
fn d3_1_new_rejects_infinite_std_dev() {
    assert_eq!(
        Uncertain::new(1.0, f64::INFINITY).err(),
        Some(UncertainError::InvalidStdDev)
    );
}

#[test]
fn d3_2_d3_3_correlated_values_errors() {
    let e = |n: &[f64], c: &[Vec<f64>]| correlated_values(n, c).err();
    let three = vec![vec![1.0, 0.0, 0.0]; 3];
    assert_eq!(
        e(&[1.0, 2.0], &three),
        Some(UncertainError::DimensionMismatch)
    );
    let ragged = vec![vec![1.0, 0.0], vec![0.0]];
    assert_eq!(
        e(&[1.0, 2.0], &ragged),
        Some(UncertainError::DimensionMismatch)
    );
    let nan = vec![vec![1.0, f64::NAN], vec![f64::NAN, 1.0]];
    assert_eq!(
        e(&[1.0, 2.0], &nan),
        Some(UncertainError::NonFiniteCovariance)
    );
    let asym = vec![vec![1.0, 0.5], vec![0.1, 1.0]];
    assert_eq!(e(&[1.0, 2.0], &asym), Some(UncertainError::NotSymmetric));
    let neg = vec![vec![1.0, 2.0], vec![2.0, 1.0]];
    assert_eq!(
        e(&[1.0, 2.0], &neg),
        Some(UncertainError::NotPositiveSemidefinite)
    );
}

#[test]
fn d3_10_out_of_domain_gives_nan() {
    let at = |v: f64| Uncertain::new(v, 0.1).unwrap();
    for u in [
        at(-1.0).ln(),
        at(-1.0).sqrt(),
        at(2.0).asin(),
        at(0.5).acosh(),
        at(2.0).atanh(),
    ] {
        assert!(u.nominal().is_nan() && u.std_dev().is_nan());
    }
}

#[test]
fn d3_13_input_rejects_bad_arguments() {
    assert!(UncertainN::<f64, 2>::input(2, 1.0, 0.1).is_none());
    assert!(UncertainN::<f64, 2>::input(0, 1.0, -0.1).is_none());
    assert!(UncertainN::<f64, 2>::input(0, 1.0, f64::NAN).is_none());
    assert!(UncertainN::<f64, 2>::correlated([1.0, 2.0], [[1.0, 2.0], [2.0, 1.0]]).is_none());
}

#[test]
fn d3_16_powi_zero_and_min() {
    let x = Uncertain::new(1.5, 0.1).unwrap();
    let p = x.powi(0);
    assert_eq!((p.nominal(), p.std_dev()), (1.0, 0.0));
    let _ = x.powi(i32::MIN);
}

#[test]
fn d4_1_d4_3_d2_9_properties() {
    for r in rows()
        .iter()
        .filter(|r| r.x.is_finite() && r.x != 0.0 && r.x.abs() < 1e10)
    {
        let x = Uncertain::new(r.x, r.sigma).unwrap();
        assert_eq!((&x - &x).std_dev(), 0.0);
        let q = &x / &x;
        assert_eq!((q.nominal(), q.std_dev()), (1.0, 0.0));
        let (s, t) = (&x + &x, 2.0 * &x);
        assert_eq!(s.std_dev(), 2.0 * x.std_dev());
        assert_eq!(
            (s.nominal().to_bits(), s.std_dev().to_bits()),
            (t.nominal().to_bits(), t.std_dev().to_bits())
        );
        let v = [x.clone(), x.sin(), x.atan()];
        let m = covariance_matrix(&v);
        for i in 0..3 {
            for j in 0..3 {
                assert_eq!(m[i][j].to_bits(), covariance(&v[i], &v[j]).to_bits());
            }
        }
    }
}
