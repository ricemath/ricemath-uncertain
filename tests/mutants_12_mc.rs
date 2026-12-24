//! Monte Carlo mutation audit, row 12.
//!
//! The library declares `mod mc` only with feature `mc`, which is not a default
//! feature, so a plain `cargo test` (the run of cargo-mutants) does not compile
//! `src/mc.rs`. This test crate compiles the source file itself through `#[path]`,
//! with small stand-ins for the crate-internal items it imports. A mutation of
//! `src/mc.rs` thus changes this test binary, and both the unit tests of the
//! file and the tests below run against the mutated code in every build.
//! Clippy does not build this file: in a test crate clippy does not report
//! `indexing_slicing`, so the `expect` of that lint at the top of `src/mc.rs`
//! would be unfulfilled. The library build of `src/mc.rs` is linted as usual.
#![cfg(all(feature = "alloc", not(clippy)))]

extern crate alloc;

/// Stand-ins for `crate::math`.
pub mod math {
    /// Square root through `libm`.
    pub fn sqrt(x: f64) -> f64 {
        libm::sqrt(x)
    }

    /// Box-Muller pair for uniforms in (0, 1].
    pub fn box_muller(u1: f64, u2: f64) -> (f64, f64) {
        let r = libm::sqrt(-2.0 * libm::log(u1));
        let t = 2.0 * core::f64::consts::PI * u2;
        (r * libm::cos(t), r * libm::sin(t))
    }
}

/// Stand-ins for `crate::uncertain`.
pub mod uncertain {
    use alloc::{vec, vec::Vec};

    pub use ricemath_uncertain::{Uncertain, covariance_matrix};

    /// Lower Cholesky factor; an error for a nonfinite or not positive definite matrix.
    pub fn cholesky(cov: &[Vec<f64>]) -> Result<Vec<Vec<f64>>, ()> {
        let n = cov.len();
        let mut lower = vec![vec![0.0; n]; n];
        for i in 0..n {
            for j in 0..=i {
                let mut residual = cov[i][j];
                for k in 0..j {
                    residual -= lower[i][k] * lower[j][k];
                }
                if !residual.is_finite() {
                    return Err(());
                }
                if i == j {
                    if residual < 0.0 {
                        return Err(());
                    }
                    lower[i][i] = libm::sqrt(residual);
                } else if lower[j][j] != 0.0 {
                    lower[i][j] = residual / lower[j][j];
                }
            }
        }
        Ok(lower)
    }
}

#[path = "../src/rng.rs"]
/// The shared generator that `src/mc.rs` imports.
pub mod rng;

#[path = "../src/mc.rs"]
/// The Monte Carlo source file under audit.
pub mod mc;

use core::cell::Cell;
use mc::{McResult, monte_carlo};
use ricemath_uncertain::Uncertain;

/// Runs `monte_carlo` with no inputs, so the callback returns `values` in order.
fn summary_of(values: &[f64]) -> (McResult, usize) {
    let calls = Cell::new(0);
    let r = monte_carlo(
        &[],
        |_| {
            let i = calls.get();
            calls.set(i + 1);
            values[i]
        },
        values.len(),
        1,
    );
    (r, calls.get())
}

#[test]
fn four_samples_have_exact_summary() {
    // Given 1, 2, 3, 6: the mean is 3, the squares sum to 4 + 1 + 0 + 9 = 14,
    // and 14 / 3 is the variance; ranks ceil(0.1) = 1 and ceil(3.9) = 4.
    let (r, calls) = summary_of(&[6.0, 1.0, 3.0, 2.0]);
    assert_eq!(calls, 4);
    assert_eq!(r.samples, 4);
    assert_eq!(r.mean.to_bits(), 3.0_f64.to_bits());
    assert_eq!(r.std_dev.to_bits(), libm::sqrt(14.0 / 3.0).to_bits());
    assert_eq!((r.low, r.high), (1.0, 6.0));
}

#[test]
fn zero_samples_and_bad_covariance_give_nan() {
    let (r, calls) = summary_of(&[]);
    assert_eq!((calls, r.samples), (0, 0));
    assert!(r.mean.is_nan() && r.std_dev.is_nan() && r.low.is_nan() && r.high.is_nan());
    let bad = Uncertain::new(1.0, f64::NAN);
    if let Ok(bad) = bad {
        let r = monte_carlo(&[bad], |v| v[0], 5, 3);
        assert_eq!(r.samples, 5);
        assert!(r.mean.is_nan() && r.high.is_nan());
    }
}

#[test]
fn draws_use_nominal_plus_scaled_normal() {
    // Given a zero spread, every draw is the nominal value exactly.
    let x = Uncertain::new(4.5, 0.0).unwrap();
    let r = monte_carlo(&[x], |v| v[0], 9, 11);
    assert_eq!((r.mean, r.std_dev, r.low, r.high), (4.5, 0.0, 4.5, 4.5));
    // Given scale 2 and scale 1 with the same seed, the draws differ by a factor 2
    // around the nominal, so the spreads have an exact ratio of two.
    let one = monte_carlo(
        &[Uncertain::new(10.0, 1.0).unwrap()],
        |v| v[0] - 10.0,
        64,
        5,
    );
    let two = monte_carlo(
        &[Uncertain::new(10.0, 2.0).unwrap()],
        |v| v[0] - 10.0,
        64,
        5,
    );
    assert!(one.std_dev > 0.1 && one.std_dev < 10.0);
    assert!((two.std_dev / one.std_dev - 2.0).abs() < 1e-12);
    assert!(one.low < 0.0 && one.high > 0.0);
}

#[test]
fn large_sample_matches_unit_normal() {
    // Given 20000 standard normal draws, the mean is near 0, the spread near 1,
    // and the 2.5 % and 97.5 % quantiles near -1.96 and 1.96.
    let r = monte_carlo(&[Uncertain::new(0.0, 1.0).unwrap()], |v| v[0], 20_000, 42);
    assert!(r.mean.abs() < 0.05, "{r:?}");
    assert!((r.std_dev - 1.0).abs() < 0.05, "{r:?}");
    assert!(
        (r.low + 1.96).abs() < 0.1 && (r.high - 1.96).abs() < 0.1,
        "{r:?}"
    );
    assert!(r.agrees_with(&Uncertain::new(0.0, 1.0).unwrap(), 0.05));
}

#[test]
fn agrees_with_boundary_is_inclusive() {
    let mc = McResult {
        samples: 2,
        mean: 0.0,
        std_dev: 4.0,
        low: 0.0,
        high: 0.0,
    };
    let at = |s: f64| Uncertain::new(0.0, s).unwrap();
    // |5 - 4| = 1 = 0.25 * 4 and |3 - 4| = 1: both exactly at the limit.
    assert!(mc.agrees_with(&at(5.0), 0.25));
    assert!(mc.agrees_with(&at(3.0), 0.25));
    assert!(!mc.agrees_with(&at(5.0), 0.125));
    assert!(!mc.agrees_with(&at(3.0), 0.125));
    assert!(mc.agrees_with(&at(4.0), 0.0));
    assert!(!mc.agrees_with(&at(8.5), 1.0));
    assert!(!mc.agrees_with(&at(4.0), f64::NAN));
}
