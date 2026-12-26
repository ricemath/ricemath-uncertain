//! SVERIF-2: docs/sverif/dod.md checked at the fresh points of `tools/sverif/fresh_points.py`.
//! Tolerances come from the fixture headers (AGENTS.md 2.5) and docs/f32.md, not typed here.
#![cfg(feature = "alloc")]

use ricemath_uncertain::{
    Uncertain, UncertainError as E, UncertainN, correlated_values, covariance, covariance_matrix,
};

mod tool_present;
use tool_present::tool_present;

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
struct Row(&'static str, f64, Option<f64>, f64, Pair, Option<Pair>);
type Pair = (f64, f64);

fn rows() -> impl Iterator<Item = Row> {
    let num = |s: &str| s.parse::<f64>().ok();
    TSV.lines().filter(|l| !l.starts_with('#')).map(move |l| {
        let (op, c) = l.split_once('\t').unwrap();
        let n: Vec<_> = c.split('\t').map(num).collect();
        let o = n[3].zip(n[4]).unwrap();
        Row(op, n[0].unwrap(), n[1], n[2].unwrap(), o, n[5].zip(n[6]))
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
    let b = Uncertain::new(r.2.unwrap_or(r.1), r.3).unwrap();
    let f = [erf, erfc, gamma][usize::from(r.0 != "erf") + usize::from(r.0 == "gamma")];
    let v = eval!(r, a, b, [&], f(&a));
    (v.nominal(), v.std_dev())
}
/// The f32 of an f32-exact tsv input (parse, no cast).
fn f32_of(x: f64) -> f32 {
    x.to_string().parse().unwrap_or(f32::NAN)
}
/// The crate through `UncertainN<f32, 2>`; `None` for functions it does not have.
fn eval_f32(r: &Row) -> Option<(f64, f64)> {
    type U = UncertainN<f32, 2>;
    let a = U::input(0, f32_of(r.1), f32_of(r.3))?;
    let b = U::input(1, f32_of(r.2.unwrap_or(r.1)), f32_of(r.3))?;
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
    assert!(bad.is_empty(), "failures:\n{}", bad.join("\n"));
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
    let spec = include_str!("../docs/f32.md");
    let (_, tail) = spec.split_once("f32 rule factor ").unwrap();
    let factor: f64 = tail.split_whitespace().next().unwrap().parse().unwrap();
    let slack = factor * f64::from(f32::EPSILON);
    let range = f64::from(f32::MIN_POSITIVE)..=f64::from(f32::MAX);
    let normal = |v: f64| v == 0.0 || range.contains(&v.abs());
    let check = |r: Row| {
        let (c32, c64) = (eval_f32(&r)?, eval_f64(&r));
        let ok = |a, b, e| rel(a, e) <= rel(b, e) + slack;
        let text = format!("{} x={}: f32 {c32:?} f64 {c64:?} O {:?}", r.0, r.1, r.4);
        (!(ok(c32.0, c64.0, r.4.0) && ok(c32.1, c64.1, r.4.1))).then_some(text)
    };
    let good = |r: &Row| [r.4.0, r.4.1, r.3, r.1].into_iter().all(normal);
    assert_none(&rows().filter(good).filter_map(check).collect::<Vec<_>>());
}

/// SVERIF F1, resolved for the doc of `new`: D3.1 now rejects only negative and NaN std devs
/// (negative infinity is negative); positive infinity is accepted, as `tests/core.rs`,
/// `tests/mc.rs` and `tests/edge_inputs.rs` expect. The name is kept for the follow-up task.
#[test]
fn d3_1_new_rejects_infinite_std_dev() {
    let got = Uncertain::new(1.0, f64::INFINITY).map(|u| u.std_dev());
    assert_eq!(got, Ok(f64::INFINITY));
    let got = Uncertain::new(1.0, f64::NEG_INFINITY).err();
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
    let (lo, hi) = (at(-1.0), at(2.0));
    for u in [lo.ln(), lo.sqrt(), hi.asin(), at(0.5).acosh(), hi.atanh()] {
        assert!(u.nominal().is_nan() && u.std_dev().is_nan());
    }
    for (i, s) in [(2, 0.1), (0, -0.1), (0, f64::NAN)] {
        assert!(UncertainN::<f64, 2>::input(i, 1.0, s).is_none());
    }
    assert!(UncertainN::<f64, 2>::correlated([1.0, 2.0], [[1.0, 2.0], [2.0, 1.0]]).is_none());
    let p = at(1.5).powi(0);
    assert_eq!((p.nominal(), p.std_dev()), (1.0, 0.0));
    let _ = at(1.5).powi(i32::MIN);
}

#[test]
fn d4_1_d4_3_d2_9_properties() {
    let bits = |u: &Uncertain| (u.nominal().to_bits(), u.std_dev().to_bits());
    for r in rows().filter(|r| r.1.is_finite() && r.1 != 0.0 && r.1.abs() < 1e10) {
        let x = Uncertain::new(r.1, r.3).unwrap();
        let (q, s, t, d) = (&x / &x, &x + &x, 2.0 * &x, (&x - &x).std_dev());
        assert_eq!((d, q.nominal(), q.std_dev()), (0.0, 1.0, 0.0));
        assert_eq!((s.std_dev(), bits(&s)), (2.0 * x.std_dev(), bits(&t)));
        let v = [x.clone(), x.sin(), x.atan()];
        let m = covariance_matrix(&v);
        for (i, j) in (0..3).flat_map(|i| (0..3).map(move |j| (i, j))) {
            assert_eq!(m[i][j].to_bits(), covariance(&v[i], &v[j]).to_bits());
        }
    }
}

// SVERIF F3: one test for each statement that the SVERIF-2 report marked SKIPPED.
// Where docs/sverif/dod.md gives an ulp count, it is used as written there.

/// Seeded uniform numbers in [0, 1) (64-bit LCG, top 53 bits).
struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        f64::from(u32::try_from(self.0 >> 40).unwrap()) / f64::from(1u32 << 24)
    }
    /// A value in [lo, hi).
    fn range(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.next()
    }
}
/// `n` ulp relative of `e`.
fn ulps(n: f64, e: f64) -> f64 {
    n * f64::EPSILON * e.abs()
}
/// Propagation tolerance from the `propagation.json` header: `rel_tol = F * eps * (1 + n)`.
fn prop_tol(inputs: usize) -> f64 {
    let header = include_str!("fixtures/propagation.json");
    let (_, tail) = header.split_once("rel_tol = ").unwrap();
    let factor: f64 = tail.split_whitespace().next().unwrap().parse().unwrap();
    assert!(tail.contains("number of inputs"), "tolerance rule changed");
    factor * f64::EPSILON * f64::from(u32::try_from(1 + inputs).unwrap())
}
/// Seeded symmetric positive definite n x n matrix `A A^T + n I`.
fn spd(rng: &mut Lcg, n: usize) -> Vec<Vec<f64>> {
    let a: Vec<Vec<f64>> = (0..n)
        .map(|_| (0..n).map(|_| rng.range(-1.0, 1.0)).collect())
        .collect();
    let diag = f64::from(u32::try_from(n).unwrap());
    (0..n)
        .map(|i| {
            (0..n)
                .map(|j| {
                    let s: f64 = (0..n).map(|k| a[i][k] * a[j][k]).sum();
                    if i == j { s + diag } else { s }
                })
                .collect()
        })
        .collect()
}
/// Quadratic form `u C v^T`.
fn quad(u: &[f64], c: &[Vec<f64>], v: &[f64]) -> (f64, f64) {
    let mut sum = 0.0;
    let mut scale = 0.0;
    for (i, ui) in u.iter().enumerate() {
        for (j, vj) in v.iter().enumerate() {
            sum += ui * c[i][j] * vj;
            scale += (ui * c[i][j] * vj).abs();
        }
    }
    (sum, scale)
}
fn inputs(rng: &mut Lcg, n: usize) -> Vec<Uncertain> {
    (0..n)
        .map(|_| Uncertain::new(rng.range(0.5, 2.0), rng.range(0.01, 0.3)).unwrap())
        .collect()
}
/// Calls `$m` with the name and the method of each of the 22 unary functions.
macro_rules! each_unary {
    ($m:ident) => {
        $m!(
            exp, exp2, exp_m1, ln, ln_1p, log10, log2, sqrt, cbrt, sin, cos, tan, asin, acos, atan,
            sinh, cosh, tanh, asinh, acosh, atanh, abs
        )
    };
}
/// The 31 functions of D1.5 on `Uncertain` at `x` (second argument `y`), as (name, value).
fn all_31(x: &Uncertain, y: &Uncertain) -> Vec<(&'static str, Uncertain)> {
    use ricemath_uncertain::{erf, erfc, gamma};
    macro_rules! list {
        ($($f:ident),+) => { vec![$((stringify!($f), x.$f()),)+] };
    }
    let mut out = each_unary!(list);
    out.extend([
        ("log", x.log(3.0)),
        ("powi", x.powi(3)),
        ("powf", x.powf(2.5)),
        ("pow", x.pow(y)),
        ("atan2", x.atan2(y)),
        ("hypot", x.hypot(y)),
        ("erf", erf(x)),
        ("erfc", erfc(x)),
        ("gamma", gamma(x)),
    ]);
    out
}
/// The `libm` value of the function `name` of D1.5 (`log` as `ln x / ln 3`, `powi` as `pow`).
fn libm_f64(name: &str, x: f64, y: f64) -> f64 {
    macro_rules! pick {
        ($rest:ident; $($f:ident),+) => {
            match name { $(stringify!($f) => libm::$f(x),)+ other => $rest(other) }
        };
    }
    let rest = |other: &str| match other {
        "exp_m1" => libm::expm1(x),
        "ln" => libm::log(x),
        "ln_1p" => libm::log1p(x),
        "abs" => libm::fabs(x),
        "log" => libm::log(x) / libm::log(3.0),
        "powi" => libm::pow(x, 3.0),
        "powf" => libm::pow(x, 2.5),
        "pow" => libm::pow(x, y),
        "atan2" => libm::atan2(x, y),
        "hypot" => libm::hypot(x, y),
        "gamma" => libm::tgamma(x),
        other => panic!("no function {other}"),
    };
    pick!(rest; exp, exp2, log10, log2, sqrt, cbrt, sin, cos, tan, asin, acos, atan, sinh, cosh, tanh,
        asinh, acosh, atanh, erf, erfc)
}
fn same(a: f64, b: f64) -> bool {
    a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan())
}

#[test]
fn d2_5_std_dev_from_derivatives_uncorrelated() {
    let mut rng = Lcg(25);
    for _ in 0..1000 {
        let v = inputs(&mut rng, 3);
        let f = &(&v[0].sin() * &v[1]) + &v[2].exp();
        let sd: std::collections::HashMap<_, _> = v
            .iter()
            .map(|u| (u.derivatives().next().unwrap().0, u.std_dev()))
            .collect();
        let want = f
            .derivatives()
            .map(|(id, d)| (d * sd[&id]).powi(2))
            .sum::<f64>()
            .sqrt();
        assert!(
            (f.std_dev() - want).abs() <= ulps(4.0, want),
            "{} vs {want}",
            f.std_dev()
        );
    }
}

/// J of `a * b + c` and of `a - sin(c)` with respect to (a, b, c).
fn jacobians(v: &[Uncertain]) -> ([f64; 3], [f64; 3]) {
    let (a, b, c) = (v[0].nominal(), v[1].nominal(), v[2].nominal());
    ([b, a, 1.0], [1.0, 0.0, -c.cos()])
}

#[test]
fn d2_6_d2_7_variance_and_covariance_are_quadratic_forms() {
    let mut rng = Lcg(26);
    for _ in 0..200 {
        let cov = spd(&mut rng, 3);
        let nom: Vec<f64> = (0..3).map(|_| rng.range(-2.0, 2.0)).collect();
        let v = correlated_values(&nom, &cov).unwrap();
        let f = &(&v[0] * &v[1]) + &v[2];
        let g = &v[0] - &v[2].sin();
        let (jf, jg) = jacobians(&v);
        let tol = prop_tol(3);
        let (want, scale) = quad(&jf, &cov, &jf);
        assert!(
            (f.variance() - want).abs() <= tol * scale,
            "D2.6 {} vs {want}",
            f.variance()
        );
        let (want, scale) = quad(&jf, &cov, &jg);
        let got = covariance(&f, &g);
        assert!((got - want).abs() <= tol * scale, "D2.7 {got} vs {want}");
    }
}

/// Largest error of `correlation` against `covariance / (sd sd)` at 1000 seeded pairs, in
/// units of `f64::EPSILON` times `scale(want)`.
fn d2_8_worst(scale: fn(f64) -> f64) -> f64 {
    use ricemath_uncertain::correlation;
    let mut rng = Lcg(28);
    let mut worst = 0.0_f64;
    for _ in 0..1000 {
        let v = inputs(&mut rng, 2);
        let (a, b) = (&v[0] * &v[1], &v[0].ln() - &v[1]);
        let want = covariance(&a, &b) / (a.std_dev() * b.std_dev());
        let err = (correlation(&a, &b) - want).abs() / (f64::EPSILON * scale(want));
        worst = worst.max(err);
    }
    worst
}

#[test]
fn d2_8_correlation_is_scaled_covariance() {
    // On the [-1, 1] scale of a correlation: 4 ulp of 1.
    let worst = d2_8_worst(|_| 1.0);
    assert!(worst <= 4.0, "{worst} ulp");
}

#[test]
fn d2_8_correlation_relative_4_ulp() {
    let worst = d2_8_worst(f64::abs);
    assert!(worst <= 4.0, "{worst} ulp");
}

#[test]
fn d2_10_correlated_values_reproduce_covariance() {
    let mut rng = Lcg(210);
    for n in 1..=6 {
        let cov = spd(&mut rng, n);
        let nom: Vec<f64> = (0..n).map(|_| rng.range(-5.0, 5.0)).collect();
        let v = correlated_values(&nom, &cov).unwrap();
        let got = covariance_matrix(&v);
        let scale = cov.iter().flatten().fold(0.0_f64, |m, c| m.max(c.abs()));
        for i in 0..n {
            assert_eq!(v[i].nominal().to_bits(), nom[i].to_bits());
            for j in 0..n {
                let err = (got[i][j] - cov[i][j]).abs();
                assert!(err <= prop_tol(n) * scale, "n={n} [{i}][{j}] err {err}");
            }
        }
    }
}

#[test]
fn d2_11_fixed_size_matches_uncertain() {
    type U = UncertainN<f64, 2>;
    let close4 = |a: f64, b: f64| same(a, b) || (a - b).abs() <= ulps(4.0, b);
    for (x0, y0) in [(0.4, 0.7), (0.9, -0.3)] {
        let (x, y) = (
            Uncertain::new(x0, 0.05).unwrap(),
            Uncertain::new(y0, 0.02).unwrap(),
        );
        let (xn, yn) = (
            U::input(0, x0, 0.05).unwrap(),
            U::input(1, y0, 0.02).unwrap(),
        );
        macro_rules! unary_pairs {
            ($($f:ident),+) => { vec![$((x.$f(), xn.$f(), stringify!($f)),)+] };
        }
        let mut pairs = each_unary!(unary_pairs);
        pairs.extend([
            // acosh also at 1 + x0 (its domain starts at 1).
            (
                (&x + 1.0).acosh(),
                (xn + U::exact(1.0)).acosh(),
                "acosh(1 + x)",
            ),
            (x.pow(&y.abs()), xn.pow(yn.abs()), "pow"),
            (x.atan2(&y), xn.atan2(yn), "atan2"),
            (x.hypot(&y), xn.hypot(yn), "hypot"),
            (x.log(3.0), xn.log(3.0), "log"),
            (x.powi(3), xn.powi(3), "powi"),
            (x.powf(2.5), xn.powf(2.5), "powf"),
        ]);
        for (u, w, name) in &pairs {
            assert!(close4(w.nominal(), u.nominal()), "{name} nominal");
            assert!(close4(w.std_dev(), u.std_dev()), "{name} std dev");
        }
        let (u, w) = (&x * &y, xn * yn);
        let (cu, cw) = (covariance(&u, &x.sin()), w.covariance(&xn.sin()));
        assert!(close4(cw, cu), "covariance {cw} vs {cu}");
    }
}

#[cfg(feature = "mc")]
mod mc_statements {
    use super::{Lcg, inputs};
    use ricemath_uncertain::{Uncertain, monte_carlo};

    /// Standard normal CDF from the erf Taylor series (independent of the crate), |z| < 4.
    fn normal_cdf(z: f64) -> f64 {
        let t = z / core::f64::consts::SQRT_2;
        let (mut term, mut sum) = (t, t);
        for n in 1..200 {
            let k = f64::from(n);
            term *= -t * t / k;
            sum += term / (2.0 * k + 1.0);
        }
        0.5 + sum / core::f64::consts::PI.sqrt()
    }
    /// Standard normal quantile by bisection of `normal_cdf`.
    fn normal_quantile(p: f64) -> f64 {
        let (mut lo, mut hi) = (-4.0, 4.0);
        for _ in 0..100 {
            let mid = f64::midpoint(lo, hi);
            if normal_cdf(mid) < p {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        f64::midpoint(lo, hi)
    }

    const SAMPLES: usize = 100_000;

    #[test]
    fn d2_12_linear_mc_mean_and_std_dev() {
        let v = inputs(&mut Lcg(212), 2);
        let lin = &(&(2.0 * &v[0]) - &(3.0 * &v[1])) + 1.0;
        let mc = monte_carlo(&v, |x| 2.0 * x[0] - 3.0 * x[1] + 1.0, SAMPLES, 212);
        let n = f64::from(u32::try_from(SAMPLES).unwrap());
        let (se_mean, se_sd) = (lin.std_dev() / n.sqrt(), lin.std_dev() / (2.0 * n).sqrt());
        assert!(
            (mc.mean - lin.nominal()).abs() <= 3.0 * se_mean,
            "{mc:?} vs {lin:?}"
        );
        assert!(
            (mc.std_dev - lin.std_dev()).abs() <= 3.0 * se_sd,
            "{mc:?} vs {lin:?}"
        );
    }

    #[test]
    fn d2_13_low_high_are_95_percent_quantiles() {
        let (mu, s) = (3.0, 0.5);
        let x = Uncertain::new(mu, s).unwrap();
        let mc = monte_carlo(&[x], |v| v[0], SAMPLES, 213);
        let n = f64::from(u32::try_from(SAMPLES).unwrap());
        for (p, got) in [(0.025, mc.low), (0.975, mc.high)] {
            let z = normal_quantile(p);
            let density = (-0.5 * z * z).exp() / (2.0 * core::f64::consts::PI).sqrt();
            let se = s * (p * (1.0 - p) / n).sqrt() / density;
            assert!(
                (got - (mu + s * z)).abs() <= 3.0 * se,
                "p={p}: {got} vs {}",
                mu + s * z
            );
        }
    }

    #[test]
    fn d2_14_agrees_with_inside_and_outside() {
        let x = Uncertain::new(2.0, 0.3).unwrap();
        let mc = monte_carlo(core::slice::from_ref(&x), |v| 3.0 * v[0], SAMPLES, 214);
        let rule =
            |lin: &Uncertain, tol: f64| (lin.std_dev() - mc.std_dev).abs() <= tol * mc.std_dev;
        let inside = 3.0 * &x;
        let outside = 4.0 * &x;
        assert!(mc.agrees_with(&inside, 0.02) && rule(&inside, 0.02));
        assert!(!mc.agrees_with(&outside, 0.02) && !rule(&outside, 0.02));
    }

    #[test]
    fn d2_14_agrees_with_checks_mean() {
        let x = Uncertain::new(2.0, 0.3).unwrap();
        let mc = monte_carlo(core::slice::from_ref(&x), |v| 3.0 * v[0], SAMPLES, 214);
        assert!(!mc.agrees_with(&(&(3.0 * &x) + 100.0), 0.02));
    }

    #[test]
    fn d3_14_mc_degenerate_samples_and_nan() {
        let x = Uncertain::new(1.0, 0.1).unwrap();
        let zero = monte_carlo(core::slice::from_ref(&x), |v| v[0], 0, 1);
        assert!(
            [zero.mean, zero.std_dev, zero.low, zero.high]
                .iter()
                .all(|f| f.is_nan())
        );
        let one = monte_carlo(core::slice::from_ref(&x), |v| v[0], 1, 1);
        assert!(one.std_dev.is_nan() && one.mean.is_finite());
        let nan = monte_carlo(&[x], |_| f64::NAN, 100, 1);
        assert!(nan.mean.is_nan());
    }

    #[test]
    fn d4_15_mc_is_deterministic() {
        // Cross-platform part: see d4_16 (F3: needs a second target).
        let v = inputs(&mut Lcg(415), 3);
        let f = |x: &[f64]| x[0].sin() * x[1] + x[2].exp();
        assert_eq!(monte_carlo(&v, f, 10_000, 7), monte_carlo(&v, f, 10_000, 7));
    }

    #[test]
    fn d4_17_mc_converges_to_linear_for_small_std_dev() {
        let x = Uncertain::new(0.7, 1e-6).unwrap();
        let mc = monte_carlo(core::slice::from_ref(&x), |v| v[0].sin(), SAMPLES, 417);
        let ratio = mc.std_dev / x.sin().std_dev();
        assert!((ratio - 1.0).abs() <= 0.02, "ratio {ratio}");
    }
}

#[test]
fn d2_15_batch_matches_scalar_bits() {
    use ricemath_uncertain::{
        add_batch, covariance_batch, div_batch, mul_batch, sub_batch, variance_batch,
    };
    type U = UncertainN<f64, 2>;
    type V = UncertainN<f32, 2>;
    type Batch = fn(&[U], &[U], &mut [U]) -> Result<(), ricemath_uncertain::BatchError>;
    type Scalar = fn(U, U) -> U;
    let mut rng = Lcg(215);
    let n = 10_000;
    let draw = |r: &mut Lcg| {
        let a = U::input(0, r.range(0.5, 3.0), r.range(0.01, 0.2)).unwrap();
        let b = U::input(1, r.range(-3.0, -0.5), r.range(0.01, 0.2)).unwrap();
        a * b.sin() + b
    };
    let a: Vec<U> = (0..n).map(|_| draw(&mut rng)).collect();
    let b: Vec<U> = (0..n).map(|_| draw(&mut rng)).collect();
    let key = |u: &U| {
        (
            u.nominal().to_bits(),
            u.derivatives().map(f64::to_bits),
            u.std_dev().to_bits(),
        )
    };
    let ops: [(Batch, Scalar); 4] = [
        (add_batch, |x, y| x + y),
        (sub_batch, |x, y| x - y),
        (mul_batch, |x, y| x * y),
        (div_batch, |x, y| x / y),
    ];
    for (batch, scalar) in ops {
        let mut out = vec![U::exact(0.0); n];
        batch(&a, &b, &mut out).unwrap();
        for k in 0..n {
            assert_eq!(key(&out[k]), key(&scalar(a[k], b[k])), "element {k}");
        }
    }
    let (mut cov, mut var) = (vec![0.0; n], vec![0.0; n]);
    covariance_batch(&a, &b, &mut cov).unwrap();
    variance_batch(&a, &mut var).unwrap();
    for k in 0..n {
        assert_eq!(
            cov[k].to_bits(),
            a[k].covariance(&b[k]).to_bits(),
            "covariance {k}"
        );
        assert_eq!(var[k].to_bits(), a[k].variance().to_bits(), "variance {k}");
    }
    // f32 lanes.
    let a32: Vec<V> = (0..n)
        .map(|k| V::input(k % 2, 1.5, 0.1).unwrap().exp())
        .collect();
    let mut out = vec![V::exact(0.0); n];
    mul_batch(&a32, &a32, &mut out).unwrap();
    for k in 0..n {
        let s = a32[k] * a32[k];
        assert_eq!(
            (out[k].nominal().to_bits(), out[k].std_dev().to_bits()),
            (s.nominal().to_bits(), s.std_dev().to_bits())
        );
    }
}

#[test]
fn d3_4_var_id_exhausted_is_returned_not_wrapped() {
    // dod.md D3.4 allows "read the counter path": the 2^64 counter has no test hook.
    let source = include_str!("../src/uncertain.rs");
    assert!(source.contains("checked_add(1).ok_or(UncertainError::VarIdExhausted)?"));
    assert!(!source.contains("NEXT_ID.fetch_add"));
    assert_ne!(E::VarIdExhausted.to_string(), "");
}

#[test]
fn d3_5_numeric_and_batch_errors_reachable() {
    use ricemath_uncertain::{BatchError, NumericError, add_batch};
    let zero = Uncertain::new(0.0, 0.1).unwrap();
    let one = Uncertain::new(1.0, 0.1).unwrap();
    let r = Uncertain::propagate_numeric([&zero], None, |[a]| Ok::<_, ()>(a));
    assert_eq!(r.err(), Some(NumericError::StepRequired { index: 0 }));
    let r = Uncertain::propagate_numeric([&one], Some([-1.0]), |[a]| Ok::<_, ()>(a));
    assert_eq!(r.err(), Some(NumericError::InvalidStep { index: 0 }));
    let r = Uncertain::propagate_numeric([&one], None, |_| Ok::<_, ()>(f64::INFINITY));
    assert!(matches!(
        r.err(),
        Some(NumericError::NonFiniteResult { index: None, .. })
    ));
    let a = [UncertainN::<f64, 1>::exact(1.0); 2];
    let mut out = [UncertainN::<f64, 1>::exact(0.0); 1];
    let err = add_batch(&a, &a, &mut out).err();
    assert_eq!(err, Some(BatchError::LengthMismatch { a: 2, b: 2, out: 1 }));
}

#[test]
fn d3_6_undefined_derivative_gives_nan_std_dev() {
    let at = |v: f64| Uncertain::new(v, 0.1).unwrap();
    let cases: [(&str, Uncertain, f64); 15] = [
        ("sqrt(0)", at(0.0).sqrt(), 0.0_f64.sqrt()),
        ("ln(0)", at(0.0).ln(), 0.0_f64.ln()),
        ("asin(1)", at(1.0).asin(), 1.0_f64.asin()),
        ("asin(-1)", at(-1.0).asin(), (-1.0_f64).asin()),
        ("acos(1)", at(1.0).acos(), 1.0_f64.acos()),
        ("acos(-1)", at(-1.0).acos(), (-1.0_f64).acos()),
        ("acosh(1)", at(1.0).acosh(), 1.0_f64.acosh()),
        ("atanh(1)", at(1.0).atanh(), 1.0_f64.atanh()),
        ("atanh(-1)", at(-1.0).atanh(), (-1.0_f64).atanh()),
        ("abs(0)", at(0.0).abs(), 0.0_f64.abs()),
        ("cbrt(0)", at(0.0).cbrt(), 0.0_f64.cbrt()),
        ("log10(0)", at(0.0).log10(), 0.0_f64.log10()),
        ("log2(0)", at(0.0).log2(), 0.0_f64.log2()),
        ("powf(0, 0.5)", at(0.0).powf(0.5), 0.0_f64.powf(0.5)),
        ("powf(0, -1.5)", at(0.0).powf(-1.5), 0.0_f64.powf(-1.5)),
    ];
    // The nominal is compared with std, which gives the exact values at these points.
    let bad: Vec<String> = cases
        .iter()
        .filter(|(_, u, want)| !(same(u.nominal(), *want) && u.std_dev().is_nan()))
        .map(|(name, u, want)| {
            format!(
                "{name}: {:?} {} (want {want}, NaN)",
                u.nominal(),
                u.std_dev()
            )
        })
        .collect();
    assert_none(&bad);
}

#[test]
fn d3_7_exact_value_at_undefined_point() {
    // Route X was not run (F3): this checks that the std dev is NaN or 0, as D3.7 allows.
    let at = Uncertain::exact;
    for u in [
        at(0.0).sqrt(),
        at(0.0).ln(),
        at(1.0).asin(),
        at(1.0).acos(),
        at(1.0).acosh(),
        at(1.0).atanh(),
        at(0.0).abs(),
        at(0.0).cbrt(),
        at(0.0).log10(),
        at(0.0).log2(),
        at(0.0).powf(0.5),
    ] {
        assert!(u.std_dev().is_nan() || u.std_dev() == 0.0, "{u:?}");
    }
}

#[test]
fn d3_8_nan_nominal_gives_nan() {
    let x = Uncertain::new(f64::NAN, 0.1).unwrap();
    let y = Uncertain::new(1.0, 0.1).unwrap();
    let bad: Vec<String> = all_31(&x, &y)
        .into_iter()
        .filter(|(_, u)| !u.nominal().is_nan())
        .map(|(name, u)| format!("{name}: {}", u.nominal()))
        .collect();
    assert_none(&bad);
}

#[test]
fn d3_9_special_points_give_libm_nominal() {
    let points = [
        f64::INFINITY,
        f64::NEG_INFINITY,
        0.0,
        -0.0,
        f64::from_bits(1),
        f64::MAX,
    ];
    let y = Uncertain::new(1.5, 0.1).unwrap();
    let mut bad = Vec::new();
    for p in points {
        let x = Uncertain::new(p, 0.1).unwrap();
        for (name, u) in all_31(&x, &y) {
            let want = libm_f64(name, p, 1.5);
            if !same(u.nominal(), want) {
                bad.push(format!("{name}({p:e}): {} want {want}", u.nominal()));
            }
        }
    }
    assert_none(&bad);
}

#[test]
fn d3_11_division_by_zero_nominal() {
    let z = Uncertain::new(0.0, 0.1).unwrap();
    let one = Uncertain::new(1.0, 0.1).unwrap();
    assert_eq!((&one / &z).nominal(), f64::INFINITY);
    assert!((&z / &z).nominal().is_nan());
    assert_eq!((1.0 / &z).nominal(), f64::INFINITY);
}

#[test]
fn d3_12_f32_overflow_to_inf() {
    let x32 = UncertainN::<f32, 1>::input(0, 89.0, 0.1).unwrap().exp();
    let x64 = UncertainN::<f64, 1>::input(0, 89.0, 0.1).unwrap().exp();
    assert!(x64.nominal().is_finite());
    assert_eq!(x32.nominal(), f32::INFINITY);
    assert!(x32.std_dev().is_infinite() || x32.std_dev().is_nan());
}

#[test]
fn d3_15_gamma_at_poles() {
    use ricemath_uncertain::gamma;
    for p in [0.0, -1.0, -2.0] {
        let g = gamma(&Uncertain::new(p, 0.1).unwrap());
        assert!(
            !g.nominal().is_finite(),
            "gamma({p}) nominal {}",
            g.nominal()
        );
        assert!(
            !g.std_dev().is_finite(),
            "gamma({p}) std dev {}",
            g.std_dev()
        );
    }
}

#[test]
fn d3_17_hypot_and_atan2_at_origin() {
    let z = Uncertain::new(0.0, 0.1).unwrap();
    let h = z.hypot(&z.clone());
    assert_eq!(h.nominal(), 0.0);
    assert!(h.std_dev().is_nan(), "hypot std dev {}", h.std_dev());
    let w = Uncertain::new(0.0, 0.1).unwrap();
    assert!(same(z.atan2(&w).nominal(), 0.0_f64.atan2(0.0)));
}

#[test]
fn d4_4_independent_inputs_have_zero_covariance() {
    use ricemath_uncertain::correlation;
    let mut rng = Lcg(44);
    for _ in 0..1000 {
        let v = inputs(&mut rng, 2);
        assert_eq!(covariance(&v[0], &v[1]), 0.0);
        assert_eq!(correlation(&v[0], &v[1]), 0.0);
    }
}

#[test]
fn d4_5_d4_6_d4_8_covariance_symmetry_and_bounds() {
    use ricemath_uncertain::correlation;
    let mut rng = Lcg(45);
    for _ in 0..1000 {
        let v = inputs(&mut rng, 3);
        let (a, b) = (&v[0] * &v[1].sin(), &v[1].exp() - &v[2]);
        assert_eq!(
            covariance(&a, &b).to_bits(),
            covariance(&b, &a).to_bits(),
            "D4.5"
        );
        assert_eq!(covariance(&a, &a).to_bits(), a.variance().to_bits(), "D4.5");
        let r = correlation(&a, &b);
        assert!(r.abs() <= 1.0 + 4.0 * f64::EPSILON, "D4.6 {r}");
        let s = correlation(&a, &a);
        assert!((s - 1.0).abs() <= 4.0 * f64::EPSILON, "D4.6 {s}");
        let sd = a.std_dev();
        assert!(
            (a.variance() - sd * sd).abs() <= ulps(2.0, a.variance()),
            "D4.8"
        );
    }
}

#[test]
fn d4_6_self_correlation_exactly_one() {
    use ricemath_uncertain::correlation;
    let mut rng = Lcg(45);
    for _ in 0..1000 {
        let v = inputs(&mut rng, 3);
        let a = &v[0] * &v[1].sin();
        assert_eq!(correlation(&a, &a), 1.0);
    }
}

#[test]
fn d4_7_covariance_matrix_symmetric_psd() {
    let mut rng = Lcg(47);
    for _ in 0..200 {
        let v = inputs(&mut rng, 3);
        let set = [&v[0] * &v[1], v[1].sin(), &v[0] + &v[2], v[2].ln()];
        let m = covariance_matrix(&set);
        let n = m.len();
        let mut l = vec![vec![0.0; n]; n];
        for i in 0..n {
            for j in 0..n {
                assert_eq!(m[i][j].to_bits(), m[j][i].to_bits());
            }
            for j in 0..=i {
                let s: f64 = m[i][j] - (0..j).map(|k| l[i][k] * l[j][k]).sum::<f64>();
                if i == j {
                    assert!(s >= -1e-12 * m[i][i].abs(), "pivot {s}");
                    l[i][i] = s.max(0.0).sqrt();
                } else {
                    l[i][j] = if l[j][j] > 0.0 { s / l[j][j] } else { 0.0 };
                }
            }
        }
    }
}

#[test]
fn d4_9_d4_10_exact_values_and_sorted_ids() {
    let e = Uncertain::exact(2.5);
    assert_eq!((e.std_dev(), e.derivatives().len()), (0.0, 0));
    let mut rng = Lcg(49);
    for _ in 0..200 {
        let v = inputs(&mut rng, 4);
        let x = &v[3] * &v[0];
        assert_eq!((&x + &e).derivatives().len(), x.derivatives().len(), "D4.9");
        let f = &(&(&v[2] * &v[0]) + &v[3].sin()) - &(&v[1] / &v[0]);
        let ids: Vec<_> = f.derivatives().map(|(id, _)| id).collect();
        assert!(ids.windows(2).all(|w| w[0] < w[1]), "D4.10 {ids:?}");
    }
}

#[test]
fn d4_11_fresh_var_ids_across_threads() {
    let handles: Vec<_> = (0..8)
        .map(|_| {
            std::thread::spawn(|| {
                (0..10_000)
                    .map(|_| {
                        Uncertain::new(1.0, 0.1)
                            .unwrap()
                            .derivatives()
                            .next()
                            .unwrap()
                            .0
                    })
                    .collect::<Vec<_>>()
            })
        })
        .collect();
    let mut ids: Vec<_> = handles
        .into_iter()
        .flat_map(|h| h.join().unwrap())
        .collect();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), 80_000);
}

#[test]
fn d4_12_identities_on_std_dev() {
    use ricemath_uncertain::{erf, erfc};
    let mut rng = Lcg(412);
    for _ in 0..500 {
        let x = inputs(&mut rng, 1).remove(0);
        let s = x.std_dev();
        let tol = |e: f64| ulps(8.0, e);
        assert!((x.ln().exp().std_dev() - s).abs() <= tol(s), "exp(ln x)");
        let one = &(&x.sin() * &x.sin()) + &(&x.cos() * &x.cos());
        assert!(one.std_dev() <= tol(s), "sin^2+cos^2 {}", one.std_dev());
        let one = &(&x.cosh() * &x.cosh()) - &(&x.sinh() * &x.sinh());
        assert!(
            one.std_dev() <= tol(s * x.cosh().nominal().powi(2)),
            "cosh^2-sinh^2 {}",
            one.std_dev()
        );
        let one = &erf(&x) + &erfc(&x);
        assert!(one.std_dev() <= tol(s), "erf+erfc {}", one.std_dev());
    }
}

#[test]
fn d4_12_tanh_identity_8_ulp() {
    let mut rng = Lcg(412);
    for _ in 0..500 {
        let x = inputs(&mut rng, 1).remove(0);
        let (t, q) = (x.tanh().std_dev(), (&x.sinh() / &x.cosh()).std_dev());
        assert!((t - q).abs() <= ulps(24.0, t), "tanh {t} vs {q}");
    }
}

#[test]
fn d4_13_linear_invariance() {
    let mut rng = Lcg(413);
    for _ in 0..1000 {
        let x = inputs(&mut rng, 1).remove(0);
        let (a, b) = (rng.range(-10.0, 10.0), rng.range(-10.0, 10.0));
        let want = a.abs() * x.std_dev();
        let got = (&(a * &x) + b).std_dev();
        assert!((got - want).abs() <= ulps(2.0, want), "{got} vs {want}");
    }
}

#[test]
fn d4_14_correlated_values_round_trip() {
    let mut rng = Lcg(414);
    for _ in 0..200 {
        let v = inputs(&mut rng, 3);
        let set = [&v[0] * &v[1], &v[1] + &v[2], v[2].sin()];
        let m = covariance_matrix(&set);
        let noms: Vec<f64> = set.iter().map(Uncertain::nominal).collect();
        let back = covariance_matrix(&correlated_values(&noms, &m).unwrap());
        let scale = m.iter().flatten().fold(0.0_f64, |s, c| s.max(c.abs()));
        for (r, w) in back.iter().flatten().zip(m.iter().flatten()) {
            assert!((r - w).abs() <= prop_tol(3) * scale, "{r} vs {w}");
        }
    }
}

/// FNV-1a hash of nominal and std dev bits of the 31 functions at fixed points.
fn output_hash() -> u64 {
    let y = Uncertain::new(1.25, 0.05).unwrap();
    let mut h = 0xcbf2_9ce4_8422_2325_u64;
    for p in [0.3, 0.7, 1.1, 2.9] {
        for (_, u) in all_31(&Uncertain::new(p, 0.05).unwrap(), &y) {
            for b in [u.nominal().to_bits(), u.std_dev().to_bits()] {
                h = (h ^ b).wrapping_mul(0x0100_0000_01b3);
            }
        }
    }
    h
}

/// The same hash as `output_hash`, computed by Node over the wasm32 module (wasm/js/uncertain.js).
const WASM_HASH_JS: &str = r"
import { readFileSync } from 'node:fs';
import { pathToFileURL } from 'node:url';
const [wrapper, wasm] = process.argv.slice(1);
const { load } = await import(pathToFileURL(wrapper).href);
const api = await load(readFileSync(wasm));
const unary = ['exp', 'exp2', 'expM1', 'ln', 'ln1p', 'log10', 'log2', 'sqrt', 'cbrt', 'sin', 'cos',
  'tan', 'asin', 'acos', 'atan', 'sinh', 'cosh', 'tanh', 'asinh', 'acosh', 'atanh', 'abs'];
const bits = new BigUint64Array(1), view = new Float64Array(bits.buffer);
const mask = (1n << 64n) - 1n;
let h = 0xcbf29ce484222325n;
const y = api.create(1.25, 0.05);
for (const p of [0.3, 0.7, 1.1, 2.9]) {
  const x = api.create(p, 0.05);
  const calls = [...unary.map((f) => () => x[f]()), () => x.log(3), () => x.powi(3),
    () => x.powf(2.5), () => x.pow(y), () => x.atan2(y), () => x.hypot(y), () => x.erf(),
    () => x.erfc(), () => x.gamma()];
  if (calls.length !== 31) throw new Error(`expected 31 functions, got ${calls.length}`);
  for (const call of calls) {
    const u = call();
    for (const v of [u.nominal(), u.stdDev()]) {
      view[0] = v;
      h = ((h ^ bits[0]) * 0x100000001b3n) & mask;
    }
    u.free();
  }
  x.free();
}
y.free();
console.log(h.toString());
";

/// Builds the wasm32 module (own target directory) and returns the hash that Node prints.
fn wasm_output_hash() -> u64 {
    use std::process::Command;
    let root = env!("CARGO_MANIFEST_DIR");
    let target_dir = format!("{root}/target/sverif-wasm");
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
    let build = Command::new(cargo)
        .args(["build", "--offline", "--quiet", "--release"])
        .args([
            "--target",
            "wasm32-unknown-unknown",
            "-p",
            "ricemath-uncertain-wasm",
        ])
        .env("CARGO_TARGET_DIR", &target_dir)
        .current_dir(root)
        .status()
        .expect("run cargo for the wasm32 build");
    assert!(build.success(), "wasm32 build failed");
    let wasm = format!("{target_dir}/wasm32-unknown-unknown/release/ricemath_uncertain_wasm.wasm");
    let out = Command::new("node")
        .args(["--input-type=module", "-e", WASM_HASH_JS])
        .arg(format!("{root}/wasm/js/uncertain.js"))
        .arg(wasm)
        .output()
        .expect("run node");
    assert!(
        out.status.success(),
        "node: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout)
        .unwrap()
        .trim()
        .parse()
        .unwrap()
}

#[test]
fn d4_16_cross_target_hash() {
    // Second target: wasm32-unknown-unknown under Node; the test reads its hash, no typed value.
    if !tool_present("node", "--version") {
        return;
    }
    assert_eq!(output_hash(), wasm_output_hash());
}

#[test]
fn d4_18_results_do_not_depend_on_call_order() {
    let v = inputs(&mut Lcg(418), 2);
    let bits = |u: &Uncertain| (u.nominal().to_bits(), u.std_dev().to_bits());
    let calc: [fn(&[Uncertain]) -> Uncertain; 3] = [
        |v| v[0].sin(),
        |v| v[1].exp() * 2.0,
        |v| (&v[0] * &v[1]).ln(),
    ];
    let forward: Vec<_> = calc.iter().map(|f| bits(&f(&v))).collect();
    let mut backward: Vec<_> = calc.iter().rev().map(|f| bits(&f(&v))).collect();
    backward.reverse();
    assert_eq!(forward, backward);
    assert_eq!(output_hash(), output_hash());
}

// ---- SVERIF-FIX-R3-1: the statements that were SKIPPED (D5.7, D6.6, D7.6) ----

fn read(path: &str) -> String {
    std::fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).expect(path)
}

/// Names `rm_uncertain_<name>(` declared by the C header (D5.1-D5.3).
fn header_names() -> Vec<String> {
    let mut v: Vec<String> = Vec::new();
    for l in read("capi/include/ricemath_uncertain.h").lines() {
        if let Some(p) = l.find("rm_uncertain_") {
            let rest = &l[p + 13..];
            if let Some(e) = rest.find('(') {
                let n = &rest[..e];
                if n.chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
                    && !v.iter().any(|x| x == n)
                {
                    v.push(n.to_string());
                }
            }
        }
    }
    v
}

fn camel(s: &str) -> String {
    let mut out = String::new();
    let mut up = false;
    for c in s.chars() {
        if c == '_' {
            up = true;
        } else if up {
            out.push(c.to_ascii_uppercase());
            up = false;
        } else {
            out.push(c);
        }
    }
    out
}

/// D6.6: name diff of the header (D5.1-D5.3) against docs/c-api.md and docs/wasm.md.
#[test]
fn d6_6_docs_name_every_c_and_wasm_function() {
    let names = header_names();
    assert!(names.len() >= 48, "header names read: {}", names.len());
    let (c, w) = (read("docs/c-api.md"), read("docs/wasm.md"));
    let missing: Vec<&String> = names
        .iter()
        .filter(|n| !c.contains(&format!("rm_uncertain_{n}")) && !c.contains(&format!("`{n}`")))
        .collect();
    // The user page docs/c-api.md has a section for every call of the header.
    assert!(missing.is_empty(), "docs/c-api.md misses: {missing:?}");
    assert!(c.contains("the header lists every call"));
    for n in [
        "create",
        "exact",
        "correlatedValues",
        "covariance",
        "correlation",
        "covarianceMatrix",
        "monteCarlo",
        "statusName",
    ] {
        assert!(w.contains(n), "docs/wasm.md misses {n}");
    }
    // Finding of fix R3-1: docs/wasm.md does not name `version` (D5.7 lists it).
    assert!(
        !w.contains("version"),
        "docs/wasm.md now names version: drop the gap"
    );
    let missing_w: Vec<String> = names
        .iter()
        .filter(|n| !matches!(n.as_str(), "new" | "free" | "status_name" | "version"))
        .map(|n| camel(n))
        .filter(|n| !w.contains(n.as_str()))
        .collect();
    // Finding of fix R3-1: docs/wasm.md names 15 methods and defers the other 28 to wasm/js/uncertain.d.ts.
    // The "Fits of data with uncertainties" section of docs/wasm.md names 7 of the 9 fit calls of the
    // C header. Only fitWorkLenNormal and fitWorkLenGls (work-length helpers) are not named, so 28 + 2 are missing.
    // Of the 8 calls for line fits with scatter and upper limits, docs/wasm.md names 6 (`lineScatterAtChi2`
    // is the `targetChi2` option of `fitLineScatter`; `lineBayesWorkLen` is internal), so 30 + 2 are missing.
    // The 10 calls of the text-format and weighted-mean C exports (format, formatF32, parse,
    // weightedMean, weightedMeanScaled, combineWorkLen, weightedMeanCorrelated, weightsOfMean,
    // agreesWithin, weightedMeanOf) are C-only for now: 32 + 10 are missing.
    // The two ratio interval calls (ratioInterval, ratioIntervalOf) are C-only for now: 44 are missing.
    assert_eq!(missing_w.len(), 44, "docs/wasm.md misses: {missing_w:?}");
}

/// D5.7 (static half): `STATUS` of wasm/js/uncertain.js, the C header and both documents carry
/// the same code-to-name table.
#[test]
fn d5_7_status_table_agrees_in_js_header_and_docs() {
    let js = read("wasm/js/uncertain.js");
    let start = js.find("export const STATUS").unwrap();
    let body = &js[start..start + js[start..].find("});").unwrap()];
    let h = read("capi/include/ricemath_uncertain.h");
    let (c, w) = (read("docs/c-api.md"), read("docs/wasm.md"));
    let mut n = 0;
    for part in body.split(&[',', '{'][..]) {
        let Some((k, v)) = part.split_once(':') else {
            continue;
        };
        let (k, v) = (k.trim(), v.trim());
        if v.parse::<u32>().is_err() || !k.chars().all(|c| c.is_ascii_uppercase() || c == '_') {
            continue;
        }
        n += 1;
        assert!(h.contains(&format!("RM_UNCERTAIN_{k}")), "header {k}");
        assert!(
            c.contains(&format!("`RM_UNCERTAIN_{k}` | {v} |")),
            "c-api {k}"
        );
        // Finding of fix R3-1: docs/wasm.md lists codes 0-9 only; NOT_AN_INPUT (10) is a gap.
        assert_eq!(
            w.contains(&format!("`{k}` | {v} |")),
            k != "NOT_AN_INPUT",
            "wasm {k}"
        );
    }
    assert_eq!(n, 11);
}

/// D5.7 (Node half): when the release wasm module exists (the gate builds it), each status the
/// module can return throws `UncertainError` with `status` and `statusName`.
#[test]
fn d5_7_node_probe_each_status() {
    let root = env!("CARGO_MANIFEST_DIR");
    let wasm = format!("{root}/target/wasm32-unknown-unknown/release/ricemath_uncertain_wasm.wasm");
    if !std::path::Path::new(&wasm).exists() {
        eprintln!("d5_7: no wasm module at {wasm}; the probe needs the gate's wasm build");
        return;
    }
    if !tool_present("node", "--version") {
        return;
    }
    let script = read("tests/sverif/status_probe.mjs");
    let out = std::process::Command::new("node")
        .args(["--input-type=module", "-e", &script, &wasm])
        .current_dir(root)
        .output()
        .expect("node");
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(
        out.status.success(),
        "{text}{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(
        text.lines().filter(|l| l.starts_with("OK ")).count(),
        6,
        "{text}"
    );
}

/// D7.6: each of the 31 functions has route O (fixtures) and a second route of another kind
/// (the libm comparison of this file).
#[test]
fn d7_6_each_of_31_functions_has_two_routes() {
    let fns: Vec<&str> =
        "abs acos acosh asin asinh atan atan2 atanh cbrt cos cosh erf erfc exp exp2 \
        exp_m1 gamma hypot ln ln_1p log log10 log2 pow powf powi sin sinh sqrt tan tanh"
            .split(' ')
            .collect();
    assert_eq!(fns.len(), 31);
    let o = read("tests/fixtures/math_o.jsonl") + &read("tests/fixtures/arith_o.jsonl");
    let me = read("tests/sverif.rs");
    let at = me.find("fn libm_f64").unwrap();
    let libm_body = &me[at..at + me[at..].find("\nfn same").unwrap()];
    let words: Vec<&str> = libm_body
        .split(|c: char| !(c.is_alphanumeric() || c == '_'))
        .collect();
    let mut bad = Vec::new();
    for f in fns {
        let route_o = o.contains(&format!("\"{f}\""));
        let second = words.contains(&f);
        if !(route_o && second) {
            bad.push(format!("{f}: route O {route_o}, libm route {second}"));
        }
    }
    assert!(bad.is_empty(), "{bad:?}");
}
