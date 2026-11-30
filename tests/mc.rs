//! Monte Carlo mode against the linear method and against closed forms.
#![cfg(feature = "mc")]

use ricemath_uncertain::{McResult, Uncertain, correlated_values, monte_carlo};

// Tolerance, sample counts and seed: docs/monte-carlo.md.
const SPEC: &str = include_str!("../docs/monte-carlo.md");
fn spec<T: core::str::FromStr>(marker: &str) -> T {
    let word = SPEC.split(marker).nth(1).unwrap().split_whitespace().next();
    word.unwrap()
        .trim_matches(['`', ',', '.'])
        .parse()
        .ok()
        .unwrap()
}
fn report(name: &str, mc: &McResult, linear: f64) {
    eprintln!(
        "{name}: samples {} mean {:.6} mc std {:.6} linear std {linear:.6} ratio {:.4} q025 {:.6} q975 {:.6}",
        mc.samples,
        mc.mean,
        mc.std_dev,
        mc.std_dev / linear,
        mc.low,
        mc.high
    );
}

#[test]
fn linear_function_agrees_with_linear_method() {
    let tolerance: f64 = spec("agreement tolerance ");
    let a = Uncertain::new(2.0, 0.3).unwrap();
    let cov = vec![vec![0.04, 0.012], vec![0.012, 0.09]];
    let bc = correlated_values(&[1.0, -0.5], &cov).unwrap();
    let inputs = [a.clone(), bc[0].clone(), bc[1].clone()];
    let linear = 3.0 * &a - 2.0 * &bc[0] + 0.5 * &bc[1] + 1.0;
    let f = |v: &[f64]| 3.0 * v[0] - 2.0 * v[1] + 0.5 * v[2] + 1.0;
    let mc = monte_carlo(
        &inputs,
        f,
        spec("linear sample count "),
        spec("seed value "),
    );
    report("linear", &mc, linear.std_dev());
    assert!(mc.agrees_with(&linear, tolerance));
    assert!((mc.mean - linear.nominal()).abs() <= tolerance * linear.std_dev());
    assert!(mc.low < linear.nominal() && linear.nominal() < mc.high);
}

#[test]
fn exp_shows_linear_underestimate() {
    let tolerance: f64 = spec("agreement tolerance ");
    let (mu, sigma) = (1.0, 0.5);
    let x = Uncertain::new(mu, sigma).unwrap();
    let linear = x.exp();
    let f = |v: &[f64]| libm::exp(v[0]);
    let mc = monte_carlo(&[x], f, spec("exp sample count "), spec("seed value "));
    report("exp", &mc, linear.std_dev());
    // Closed form of the log-normal distribution.
    let mean = libm::exp(mu + sigma * sigma / 2.0);
    let std_dev = mean * libm::sqrt(libm::expm1(sigma * sigma));
    assert!((mc.std_dev / std_dev - 1.0).abs() <= tolerance);
    assert!((mc.mean / mean - 1.0).abs() <= tolerance);
    assert!(!mc.agrees_with(&linear, tolerance));
    assert!(linear.std_dev() < mc.std_dev / (1.0 + tolerance));
}

#[test]
fn same_seed_gives_same_bits() {
    let inputs = [
        Uncertain::new(1.0, 0.2).unwrap(),
        Uncertain::new(-3.0, 1.5).unwrap(),
    ];
    let f = |v: &[f64]| libm::sin(v[0]) * v[1];
    let bits = |seed| {
        let r = monte_carlo(&inputs, f, 10_000, seed);
        [r.mean, r.std_dev, r.low, r.high].map(f64::to_bits)
    };
    assert_eq!(bits(7), bits(7));
    assert_ne!(bits(7), bits(8));
}

#[test]
fn degenerate_inputs() {
    let constant = monte_carlo(&[], |_| 4.0, 100, 1);
    assert_eq!((constant.mean, constant.std_dev), (4.0, 0.0));
    assert_eq!((constant.low, constant.high), (4.0, 4.0));
    assert!(monte_carlo(&[], |_| 4.0, 0, 1).mean.is_nan());
    let infinite = Uncertain::new(0.0, f64::INFINITY).unwrap();
    let r = monte_carlo(core::slice::from_ref(&infinite), |v| v[0], 100, 1);
    assert!(r.std_dev.is_nan() && !r.agrees_with(&infinite, 0.5));
}
