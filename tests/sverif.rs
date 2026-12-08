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

/// Tolerance of `op` in the header of a fixture: by-function entry, else `tolerance_rel`.
fn tolerance(op: &str, route_x: bool) -> f64 {
    let arith = ["add", "sub", "mul", "div", "neg"].contains(&op);
    let fixture = match (arith, route_x) {
        (true, false) => include_str!("fixtures/arith_o.jsonl"),
        (true, true) => include_str!("fixtures/arith_x.jsonl"),
        (false, false) => include_str!("fixtures/math_o.jsonl"),
        (false, true) => include_str!("fixtures/math_x.jsonl"),
    };
    let line = fixture.lines().next().unwrap();
    let by_fn = line.split("\"tolerance_rel_by_function\": {").nth(1);
    let by_fn = by_fn.and_then(|m| after(m.split('}').next()?, op));
    by_fn.unwrap_or_else(|| after(line, "tolerance_rel").unwrap())
}

/// One tsv row: function, x, y, sigma, route O (nominal, std dev), route X (nominal, std dev).
struct Row(
    &'static str,
    f64,
    Option<f64>,
    f64,
    (f64, f64),
    Option<(f64, f64)>,
);

fn rows() -> impl Iterator<Item = Row> {
    let num = |s: &str| s.parse::<f64>().ok();
    TSV.lines().filter(|l| !l.starts_with('#')).map(move |l| {
        let c: Vec<&str> = l.split('\t').collect();
        let (x, sigma, o) = (num(c[1]), num(c[3]), num(c[4]).zip(num(c[5])));
        Row(
            c[0],
            x.unwrap(),
            num(c[2]),
            sigma.unwrap(),
            o.unwrap(),
            num(c[6]).zip(num(c[7])),
        )
    })
}

/// One evaluation of `$r.0`; `$b` is the second argument, `$p` is `&` for by-reference operands.
macro_rules! eval {
    ($r:expr, $a:ident, $b:ident, [$($p:tt)?], $special:expr) => {
        match $r.0 {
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
fn eval_f64(r: &Row) -> (f64, f64) {
    use ricemath_uncertain::{erf, erfc, gamma};
    let a = Uncertain::new(r.1, r.3).unwrap();
    let b =
        r.2.map_or_else(|| a.clone(), |y| Uncertain::new(y, r.3).unwrap());
    let f = [erf, erfc, gamma][usize::from(r.0 != "erf") + usize::from(r.0 == "gamma")];
    let v = eval!(r, a, b, [&], f(&a));
    (v.nominal(), v.std_dev())
}

/// The crate through `UncertainN<f32, 2>`; `None` for functions it does not have.
fn eval_f32(r: &Row) -> Option<(f64, f64)> {
    type U = UncertainN<f32, 2>;
    let a = U::input(0, r.1 as f32, r.3 as f32)?;
    let b = U::input(1, r.2.unwrap_or(r.1) as f32, r.3 as f32)?;
    let v = eval!(r, a, b, [], return None);
    Some((f64::from(v.nominal()), f64::from(v.std_dev())))
}

/// Relative error of `a` against `e` (absolute error when `e` is 0).
fn rel(a: f64, e: f64) -> f64 {
    (a - e).abs() / if e == 0.0 { 1.0 } else { e.abs() }
}

fn close(a: (f64, f64), e: (f64, f64), tol: f64) -> bool {
    rel(a.0, e.0) <= tol && rel(a.1, e.1) <= tol
}

fn assert_none(bad: &[String]) {
    let text = bad.join("\n");
    assert!(bad.is_empty(), "{} failures:\n{text}", bad.len());
}

/// Failures against route O (17 significant digits, so at least 1e-16). `near_flat`: only the
/// rows whose route O std dev < 1e-3 * sigma * |nominal| (derivative near zero), else the others.
fn route_o_failures(near_flat: bool) -> Vec<String> {
    let flat = |r: &Row| (r.4.1 < 1e-3 * r.3 * r.4.0.abs()) == near_flat;
    let check = |r: Row| {
        let (c, tol) = (eval_f64(&r), tolerance(r.0, false).max(1e-16));
        let text = format!("{} x={} y={:?}: crate {c:?} O {:?}", r.0, r.1, r.2, r.4);
        (!close(c, r.4, tol)).then_some(text)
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
    // Rows where route X itself misses route O (tiny value or numerical derivative) are skipped.
    let check = |r: Row| {
        let (x, tol, c) = (r.5?, tolerance(r.0, true), eval_f64(&r));
        let text = format!("{} x={}: crate {c:?} X {x:?}", r.0, r.1);
        (close(x, r.4, tol) && !close(c, x, tol)).then_some(text)
    };
    assert_none(&rows().filter_map(check).collect::<Vec<_>>());
}

#[test]
fn d2_16_fresh_points_f32_rule() {
    let spec = include_str!("../docs/f32.md")
        .split("f32 rule factor ")
        .nth(1);
    let factor: f64 = spec
        .unwrap()
        .split_whitespace()
        .next()
        .unwrap()
        .parse()
        .unwrap();
    let slack = factor * f64::from(f32::EPSILON);
    let range = f64::from(f32::MIN_POSITIVE)..=f64::from(f32::MAX);
    let normal = |v: f64| v == 0.0 || range.contains(&v.abs());
    let mut bad = Vec::new();
    for r in rows().filter(|r| [r.4.0, r.4.1, r.3, r.1].into_iter().all(normal)) {
        let (Some(c32), c64) = (eval_f32(&r), eval_f64(&r)) else {
            continue;
        };
        for (a, b, e) in [(c32.0, c64.0, r.4.0), (c32.1, c64.1, r.4.1)] {
            if !(rel(a, e) <= rel(b, e) + slack) {
                bad.push(format!("{} x={}: f32 {a:e} f64 {b:e} O {e:e}", r.0, r.1));
            }
        }
    }
    assert_none(&bad);
}

#[test]
#[ignore = "SVERIF F1: Uncertain::new accepts an infinite std dev (D3.1)"]
fn d3_1_new_rejects_infinite_std_dev() {
    let got = Uncertain::new(1.0, f64::INFINITY).err();
    assert_eq!(got, Some(E::InvalidStdDev));
}

/// D3.1, D3.2, D3.3, D3.10, D3.13, D3.16: error variants and edge inputs.
#[test]
fn d3_errors_and_edges() {
    let at = |v: f64| Uncertain::new(v, 0.1).unwrap();
    assert!(Uncertain::new(1.0, 0.0).is_ok());
    for bad in [-1.0, f64::NAN] {
        assert_eq!(Uncertain::new(1.0, bad).err(), Some(E::InvalidStdDev));
    }
    let m = |a: f64, b: f64| vec![vec![1.0, a], vec![b, 1.0]];
    let cases = [
        (vec![vec![1.0, 0.0, 0.0]; 3], E::DimensionMismatch),
        (vec![vec![1.0, 0.0], vec![0.0]], E::DimensionMismatch),
        (m(f64::NAN, f64::NAN), E::NonFiniteCovariance),
        (m(0.5, 0.1), E::NotSymmetric),
        (m(2.0, 2.0), E::NotPositiveSemidefinite),
    ];
    for (cov, want) in cases {
        assert_eq!(correlated_values(&[1.0, 2.0], &cov).err(), Some(want));
    }
    let nan = [
        at(-1.0).ln(),
        at(-1.0).sqrt(),
        at(2.0).asin(),
        at(0.5).acosh(),
        at(2.0).atanh(),
    ];
    assert!(
        nan.iter()
            .all(|u| u.nominal().is_nan() && u.std_dev().is_nan())
    );
    type U = UncertainN<f64, 2>;
    assert!(U::input(2, 1.0, 0.1).is_none() && U::input(0, 1.0, -0.1).is_none());
    assert!(U::input(0, 1.0, f64::NAN).is_none());
    assert!(U::correlated([1.0, 2.0], [[1.0, 2.0], [2.0, 1.0]]).is_none());
    let p = at(1.5).powi(0);
    assert_eq!((p.nominal(), p.std_dev()), (1.0, 0.0));
    let _ = at(1.5).powi(i32::MIN);
}

#[test]
fn d4_1_d4_3_d2_9_properties() {
    let bits = |u: &Uncertain| (u.nominal().to_bits(), u.std_dev().to_bits());
    for r in rows().filter(|r| r.1.is_finite() && r.1 != 0.0 && r.1.abs() < 1e10) {
        let x = Uncertain::new(r.1, r.3).unwrap();
        let (q, s, t) = (&x / &x, &x + &x, 2.0 * &x);
        assert_eq!(
            ((&x - &x).std_dev(), q.nominal(), q.std_dev()),
            (0.0, 1.0, 0.0)
        );
        assert_eq!((s.std_dev(), bits(&s)), (2.0 * x.std_dev(), bits(&t)));
        let v = [x.clone(), x.sin(), x.atan()];
        let m = covariance_matrix(&v);
        for (i, j) in (0..3).flat_map(|i| (0..3).map(move |j| (i, j))) {
            assert_eq!(m[i][j].to_bits(), covariance(&v[i], &v[j]).to_bits());
        }
    }
}
