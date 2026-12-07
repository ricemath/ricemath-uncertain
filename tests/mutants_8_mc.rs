//! Exact public-contract checks for the Monte Carlo mutation audit, row 8.
#![cfg(feature = "mc")]

use core::cell::Cell;
use ricemath_uncertain::{McResult, Uncertain, monte_carlo};

/// Runs `monte_carlo` with no inputs, so the callback supplies `values` in order.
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
        11,
    );
    (r, calls.get())
}

#[test]
fn negative_sample_summary_is_exact() {
    // Given {-7, -5, -3}: mean -5, squared deviations 4 + 0 + 4, divisor 2, so spread 2.
    let (r, calls) = summary_of(&[-3.0, -7.0, -5.0]);
    assert_eq!(calls, 3);
    assert_eq!(
        r,
        McResult {
            samples: 3,
            mean: -5.0,
            std_dev: 2.0,
            low: -7.0,
            high: -3.0
        }
    );
}

#[test]
fn two_samples_use_divisor_one_and_both_ends() {
    // Given {1, 5}: mean 3, squared deviations 4 + 4, divisor 1, so spread sqrt(8).
    let (r, calls) = summary_of(&[5.0, 1.0]);
    assert_eq!(calls, 2);
    assert_eq!((r.samples, r.mean, r.low, r.high), (2, 3.0, 1.0, 5.0));
    // Square root is correctly rounded in both libm and std.
    assert_eq!(r.std_dev.to_bits(), 8.0_f64.sqrt().to_bits());
}

#[test]
fn zero_spread_inputs_pass_their_nominal_values() {
    // A zero standard deviation gives a zero Cholesky factor: every draw is the nominal value.
    let inputs = [
        Uncertain::new(10.0, 0.0).unwrap(),
        Uncertain::new(-4.0, 0.0).unwrap(),
    ];
    let seen = Cell::new(0);
    let r = monte_carlo(
        &inputs,
        |v| {
            assert_eq!(v, [10.0, -4.0]);
            seen.set(seen.get() + 1);
            v[0] * v[1]
        },
        5,
        3,
    );
    assert_eq!(seen.get(), 5);
    assert_eq!(
        r,
        McResult {
            samples: 5,
            mean: -40.0,
            std_dev: 0.0,
            low: -40.0,
            high: -40.0
        }
    );
}

#[test]
fn draws_depend_on_the_seed_and_repeat_for_one_seed() {
    let x = [Uncertain::new(0.0, 1.0).unwrap()];
    let bits = |seed| {
        let r = monte_carlo(&x, |v| v[0], 64, seed);
        [r.mean, r.std_dev, r.low, r.high].map(f64::to_bits)
    };
    assert_eq!(bits(5), bits(5));
    assert_ne!(bits(5), bits(6));
    // Draws of a nondegenerate normal input are not all equal.
    let r = monte_carlo(&x, |v| v[0], 64, 5);
    assert!(r.std_dev > 0.0);
    assert!(r.low < r.high);
    assert!(r.low < 0.0 && r.high > 0.0);
}

#[test]
fn unit_normal_sample_has_unit_spread() {
    // A unit normal has mean 0 and spread 1; 20000 draws keep both within 0.05.
    let x = [Uncertain::new(2.0, 1.0).unwrap()];
    let r = monte_carlo(&x, |v| v[0], 20_000, 20_261_207);
    assert!((r.mean - 2.0).abs() < 0.05);
    assert!((r.std_dev - 1.0).abs() < 0.05);
    assert!(r.agrees_with(&x[0], 0.05));
    assert!(!r.agrees_with(&Uncertain::new(2.0, 2.0).unwrap(), 0.05));
}

#[test]
fn agreement_boundary_with_unequal_spreads() {
    // Given spread 4 and tolerance 0.5, the inclusive interval is [2, 6].
    let mc = McResult {
        samples: 4,
        mean: 0.0,
        std_dev: 4.0,
        low: 0.0,
        high: 0.0,
    };
    let below = f64::from_bits(0.5_f64.to_bits() - 1);
    for spread in [2.0, 6.0] {
        let linear = Uncertain::new(0.0, spread).unwrap();
        assert!(mc.agrees_with(&linear, 0.5));
        assert!(!mc.agrees_with(&linear, below));
    }
    assert!(!mc.agrees_with(&Uncertain::new(0.0, 6.5).unwrap(), 0.5));
}
