//! Statistical specification: UNCERTAIN-MC-STATISTICAL-PROPERTY-TESTS, revision 1.
//! Bounds are the packet's large-sample five-standard-error approximations,
//! evaluated for fixed seeds; they are not simultaneous confidence guarantees.
#![cfg(feature = "mc")]

use ricemath_uncertain::{Uncertain, correlated_values, monte_carlo};

const SAMPLES: u32 = 200_000;

// Given a normal input, when its identity is sampled for seeds 1 through 6,
// then the mean is within five standard errors of the population mean.
#[test]
fn normal_mean_within_five_standard_errors() {
    let m = f64::from(SAMPLES);
    let samples = usize::try_from(SAMPLES).unwrap();
    for (mu, sigma) in [(0.0, 1.0), (-7.5, 2.0), (12.0, 0.125)] {
        let input = Uncertain::new(mu, sigma).unwrap();
        let bound = 5.0 * sigma / libm::sqrt(m);
        for seed in 1..=6 {
            let mc = monte_carlo(core::slice::from_ref(&input), |v| v[0], samples, seed);
            let error = (mc.mean - mu).abs();
            assert!(
                error <= bound,
                "seed={seed}, mu={mu}, sigma={sigma}, mean={}, error={error}, bound={bound}",
                mc.mean
            );
        }
    }
}

// Given a normal input, when its identity is sampled for seeds 1 through 6,
// then its relative spread error satisfies the normal-theory bound.
#[test]
fn normal_spread_within_five_standard_errors() {
    let m = f64::from(SAMPLES);
    let samples = usize::try_from(SAMPLES).unwrap();
    let bound = 5.0 * libm::sqrt(1.0 / (2.0 * (m - 1.0))) + 1e-12;
    for (mu, sigma) in [(0.0, 1.0), (-7.5, 2.0), (12.0, 0.125)] {
        let input = Uncertain::new(mu, sigma).unwrap();
        for seed in 1..=6 {
            let mc = monte_carlo(core::slice::from_ref(&input), |v| v[0], samples, seed);
            let error = (mc.std_dev / sigma - 1.0).abs();
            assert!(
                error <= bound,
                "seed={seed}, mu={mu}, sigma={sigma}, std_dev={}, error={error}, bound={bound}",
                mc.std_dev
            );
        }
    }
}

// Given a standard normal, when both tail quantiles are sampled,
// then their CDF values satisfy the binomial bound plus one rank.
#[test]
fn normal_quantiles_within_five_standard_errors_and_one_rank() {
    let m = f64::from(SAMPLES);
    let samples = usize::try_from(SAMPLES).unwrap();
    let input = Uncertain::new(0.0, 1.0).unwrap();
    for seed in 1..=6 {
        let mc = monte_carlo(core::slice::from_ref(&input), |v| v[0], samples, seed);
        for (quantile, p) in [(mc.low, 0.025), (mc.high, 0.975)] {
            let cdf = libm::erfc(-quantile / core::f64::consts::SQRT_2) / 2.0;
            let bound = 5.0 * libm::sqrt(p * (1.0 - p) / m) + 1.0 / m;
            let error = (cdf - p).abs();
            assert!(
                error <= bound,
                "seed={seed}, p={p}, quantile={quantile}, cdf={cdf}, error={error}, bound={bound}"
            );
        }
    }
}

// Given negative, zero, or positive input correlation and relative spreads 1e-3,
// when sums and products are sampled, then their spreads agree with linear ones.
#[test]
fn correlated_sum_and_small_spread_product_match_linear_spreads() {
    let m = f64::from(SAMPLES);
    let samples = usize::try_from(SAMPLES).unwrap();
    let sum_bound = 5.0 * libm::sqrt(2.0 / m);
    let product_bound = sum_bound + 1e-5;
    let (mu_x, mu_y) = (2.0, 3.0);
    let (sigma_x, sigma_y) = (mu_x * 1e-3, mu_y * 1e-3);
    for rho in [-0.9, 0.0, 0.5] {
        let covariance = rho * sigma_x * sigma_y;
        let inputs = correlated_values(
            &[mu_x, mu_y],
            &[
                vec![sigma_x * sigma_x, covariance],
                vec![covariance, sigma_y * sigma_y],
            ],
        )
        .unwrap();
        let sum = &inputs[0] + &inputs[1];
        let product = &inputs[0] * &inputs[1];
        for seed in 1..=6 {
            let mc_sum = monte_carlo(&inputs, |v| v[0] + v[1], samples, seed);
            let error = (mc_sum.std_dev / sum.std_dev() - 1.0).abs();
            assert!(
                error <= sum_bound,
                "sum: seed={seed}, rho={rho}, mc={}, linear={}, error={error}, bound={sum_bound}",
                mc_sum.std_dev,
                sum.std_dev()
            );
            let mc_product = monte_carlo(&inputs, |v| v[0] * v[1], samples, seed);
            let error = (mc_product.std_dev / product.std_dev() - 1.0).abs();
            assert!(
                error <= product_bound,
                "product: seed={seed}, rho={rho}, mc={}, linear={}, error={error}, bound={product_bound}",
                mc_product.std_dev,
                product.std_dev()
            );
        }
    }
}

// Given affine functions with mixed signs, an offset, and several correlations,
// when sampled for each seed, then agrees_with accepts the stated relative bound.
#[test]
fn affine_functions_agree_with_linear_at_statistical_tolerance() {
    let m = f64::from(SAMPLES);
    let samples = usize::try_from(SAMPLES).unwrap();
    let bound = 5.0 * libm::sqrt(2.0 / m);
    for (rho, a, b, c) in [
        (-0.9, 1.0, 1.0, 0.0),
        (0.0, -2.0, 0.5, 4.0),
        (0.5, 0.25, -3.0, -7.0),
    ] {
        let covariance = rho * 0.4 * 0.7;
        let inputs = correlated_values(
            &[2.0, -3.0],
            &[vec![0.4 * 0.4, covariance], vec![covariance, 0.7 * 0.7]],
        )
        .unwrap();
        let linear = a * &inputs[0] + b * &inputs[1] + c;
        for seed in 1..=6 {
            let mc = monte_carlo(&inputs, |v| a * v[0] + b * v[1] + c, samples, seed);
            assert!(
                mc.agrees_with(&linear, bound),
                "seed={seed}, rho={rho}, a={a}, b={b}, c={c}, mc={}, linear={}, bound={bound}",
                mc.std_dev,
                linear.std_dev()
            );
        }
    }
}
