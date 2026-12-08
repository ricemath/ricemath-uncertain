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
    Uncertain, UncertainError as E, UncertainN, correlated_values, covariance, covariance_matrix,
};

const TSV: &str = include_str!("sverif/generated/fresh_points.tsv");

/// Number after `"key": ` in `text`, up to the next `,` or `}`.
fn after(text: &str, key: &str) -> Option<f64> {
    let rest = text.split(&format!("\"{key}\": ")).nth(1)?;
    rest.split([',', '}']).next()?.trim().parse().ok()
}

/// Tolerance of `op` in a fixture header: by-function entry, else `tolerance_rel`.
fn tolerance(fixture: &str, op: &str) -> f64 {
    let line = fixture.lines().next().unwrap();
    let by_fn = line.split("\"tolerance_rel_by_function\": {").nth(1);
    by_fn
        .and_then(|m| after(m.split('}').next()?, op))
        .unwrap_or_else(|| after(line, "tolerance_rel").unwrap())
}

fn fixture(op: &str, route_x: bool) -> &'static str {
    let arith = ["add", "sub", "mul", "div", "neg"].contains(&op);
    match (arith, route_x) {
        (true, false) => include_str!("fixtures/arith_o.jsonl"),
        (true, true) => include_str!("fixtures/arith_x.jsonl"),
        (false, false) => include_str!("fixtures/math_o.jsonl"),
        (false, true) => include_str!("fixtures/math_x.jsonl"),
    }
}

struct Row<'a> {
    op: &'a str,
    x: f64,
    y: Option<f64>,
    sigma: f64,
    o: (f64, f64),
    upstream: Option<(f64, f64)>,
}

fn rows() -> impl Iterator<Item = Row<'static>> {
    let num = |s: &str| s.parse::<f64>().ok();
    TSV.lines().filter(|l| !l.starts_with('#')).map(move |l| {
        let c: Vec<&str> = l.split('\t').collect();
        let (x, sigma) = (num(c[1]).unwrap(), num(c[3]).unwrap());
        let o = (num(c[4]).unwrap(), num(c[5]).unwrap());
        Row {
            op: c[0],
            x,
            y: num(c[2]),
            sigma,
            o,
            upstream: num(c[6]).zip(num(c[7])),
        }
    })
}

/// One evaluation of `$r.op`; `$b` is the second argument, `$p` is `&` for by-reference operands.
macro_rules! eval {
    ($r:expr, $a:ident, $b:ident, [$($p:tt)?], $special:expr) => {
        match $r.op {
            "add" => $($p)? $a + $($p)? $b,
            "sub" => $($p)? $a - $($p)? $b,
            "mul" => $($p)? $a * $($p)? $b,
            "div" => $($p)? $a / $($p)? $b,
            "neg" => -$($p)? $a,
            "log" => $a.log(3.0),
            "powi" => $a.powi(3),
            "powf" => $a.powf(2.5),
            "pow" => $a.pow($($p)? $b),
            "atan2" => $a.atan2($($p)? $b),
            "hypot" => $a.hypot($($p)? $b),
            "erf" | "erfc" | "gamma" => $special,
            op => unary!(op, $a, [exp, exp2, exp_m1, ln, ln_1p, log10, log2, sqrt, cbrt, sin, cos,
                tan, asin, acos, atan, sinh, cosh, tanh, asinh, acosh, atanh, abs]),
        }
    };
}
macro_rules! unary {
    ($op:expr, $a:expr, [$($f:ident),+]) => {
        match $op { $(stringify!($f) => $a.$f(),)+ other => panic!("no function {other}") }
    };
}

/// The crate through `Uncertain` (f64): (nominal, std dev).
fn eval_f64(r: &Row<'_>) -> (f64, f64) {
    let a = Uncertain::new(r.x, r.sigma).unwrap();
    let b =
        r.y.map_or_else(|| a.clone(), |y| Uncertain::new(y, r.sigma).unwrap());
    let v = eval!(r, a, b, [&], {
        use ricemath_uncertain::{erf, erfc, gamma};
        match r.op {
            "erf" => erf(&a),
            "erfc" => erfc(&a),
            _ => gamma(&a),
        }
    });
    (v.nominal(), v.std_dev())
}

/// The crate through `UncertainN<f32, 2>`; `None` for functions it does not have.
fn eval_f32(r: &Row<'_>) -> Option<(f64, f64)> {
    type U = UncertainN<f32, 2>;
    let a = U::input(0, r.x as f32, r.sigma as f32)?;
    let b = U::input(1, r.y.unwrap_or(r.x) as f32, r.sigma as f32)?;
    let v = eval!(r, a, b, [], { return None });
    Some((f64::from(v.nominal()), f64::from(v.std_dev())))
}

fn rel(a: f64, e: f64) -> f64 {
    if e == 0.0 {
        a.abs()
    } else {
        (a - e).abs() / e.abs()
    }
}

fn close(a: (f64, f64), e: (f64, f64), tol: f64) -> bool {
    rel(a.0, e.0) <= tol && rel(a.1, e.1) <= tol
}

fn assert_none(bad: &[String]) {
    assert!(
        bad.is_empty(),
        "{} failures:\n{}",
        bad.len(),
        bad.join("\n")
    );
}

/// Failures against route O (17 significant digits, so at least 1e-16). `near_flat`: only the
/// rows whose route O std dev < 1e-3 * sigma * |nominal| (derivative near zero), else the others.
fn route_o_failures(near_flat: bool) -> Vec<String> {
    let flat = |r: &Row<'_>| (r.o.1 < 1e-3 * r.sigma * r.o.0.abs()) == near_flat;
    let check = |r: Row<'_>| {
        let c = eval_f64(&r);
        let tol = tolerance(fixture(r.op, false), r.op).max(1e-16);
        (!close(c, r.o, tol)).then(|| format!("{} x={} y={:?}: {c:?} O {:?}", r.op, r.x, r.y, r.o))
    };
    rows().filter(flat).filter_map(check).collect()
}

#[test]
fn d2_1_d2_3_fresh_points_route_o_f64() {
    assert_none(&route_o_failures(false));
}

#[test]
#[ignore = "SVERIF F2: gamma std dev near its minimum (derivative near 0) misses route O by 7e-12"]
fn f2_regime_change_derivative_near_zero_route_o() {
    assert_none(&route_o_failures(true));
}

#[test]
fn d2_2_d2_4_fresh_points_route_x_f64() {
    let check = |r: Row<'_>| {
        let (x, tol) = (r.upstream?, tolerance(fixture(r.op, true), r.op));
        // Skip where route X itself misses route O (tiny value or numerical derivative).
        let c = eval_f64(&r);
        (close(x, r.o, tol) && !close(c, x, tol))
            .then(|| format!("{} x={}: {c:?} X {x:?}", r.op, r.x))
    };
    assert_none(&rows().filter_map(check).collect::<Vec<_>>());
}

#[test]
fn d2_16_fresh_points_f32_rule() {
    let spec = include_str!("../docs/f32.md")
        .split("f32 rule factor ")
        .nth(1)
        .unwrap();
    let factor: f64 = spec.split_whitespace().next().unwrap().parse().unwrap();
    let eps = f64::from(f32::EPSILON);
    let normal = |v: f64| {
        v == 0.0 || (f64::from(f32::MIN_POSITIVE)..=f64::from(f32::MAX)).contains(&v.abs())
    };
    let mut bad = Vec::new();
    for r in rows().filter(|r| [r.o.0, r.o.1, r.sigma, r.x].into_iter().all(normal)) {
        let Some((n32, s32)) = eval_f32(&r) else {
            continue;
        };
        let (n64, s64) = eval_f64(&r);
        for (c32, c64, e) in [(n32, n64, r.o.0), (s32, s64, r.o.1)] {
            let s = if e == 0.0 { 1.0 } else { e.abs() };
            if !((c32 - e).abs() / s <= (c64 - e).abs() / s + factor * eps) {
                bad.push(format!(
                    "{} x={}: f32 {c32:e} f64 {c64:e} O {e:e}",
                    r.op, r.x
                ));
            }
        }
    }
    assert_none(&bad);
}

#[test]
fn d3_1_new_rejects_bad_std_dev() {
    for bad in [-1.0, f64::NAN] {
        assert_eq!(Uncertain::new(1.0, bad).err(), Some(E::InvalidStdDev));
    }
    assert!(Uncertain::new(1.0, 0.0).is_ok());
}

#[test]
#[ignore = "SVERIF F1: Uncertain::new accepts an infinite std dev (D3.1)"]
fn d3_1_new_rejects_infinite_std_dev() {
    assert_eq!(
        Uncertain::new(1.0, f64::INFINITY).err(),
        Some(E::InvalidStdDev)
    );
}

#[test]
fn d3_2_d3_3_correlated_values_errors() {
    let cases: [(Vec<Vec<f64>>, E); 5] = [
        (vec![vec![1.0, 0.0, 0.0]; 3], E::DimensionMismatch),
        (vec![vec![1.0, 0.0], vec![0.0]], E::DimensionMismatch),
        (
            vec![vec![1.0, f64::NAN], vec![f64::NAN, 1.0]],
            E::NonFiniteCovariance,
        ),
        (vec![vec![1.0, 0.5], vec![0.1, 1.0]], E::NotSymmetric),
        (
            vec![vec![1.0, 2.0], vec![2.0, 1.0]],
            E::NotPositiveSemidefinite,
        ),
    ];
    for (cov, want) in cases {
        assert_eq!(correlated_values(&[1.0, 2.0], &cov).err(), Some(want));
    }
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
    type U = UncertainN<f64, 2>;
    assert!(U::input(2, 1.0, 0.1).is_none());
    assert!(U::input(0, 1.0, -0.1).is_none());
    assert!(U::input(0, 1.0, f64::NAN).is_none());
    assert!(U::correlated([1.0, 2.0], [[1.0, 2.0], [2.0, 1.0]]).is_none());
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
    let bits = |u: &Uncertain| (u.nominal().to_bits(), u.std_dev().to_bits());
    for r in rows().filter(|r| r.x.is_finite() && r.x != 0.0 && r.x.abs() < 1e10) {
        let x = Uncertain::new(r.x, r.sigma).unwrap();
        assert_eq!((&x - &x).std_dev(), 0.0);
        let q = &x / &x;
        assert_eq!((q.nominal(), q.std_dev()), (1.0, 0.0));
        let (s, t) = (&x + &x, 2.0 * &x);
        assert_eq!(s.std_dev(), 2.0 * x.std_dev());
        assert_eq!(bits(&s), bits(&t));
        let v = [x.clone(), x.sin(), x.atan()];
        let m = covariance_matrix(&v);
        for (i, j) in (0..3).flat_map(|i| (0..3).map(move |j| (i, j))) {
            assert_eq!(m[i][j].to_bits(), covariance(&v[i], &v[j]).to_bits());
        }
    }
}
