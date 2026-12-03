//! Public-API checks that kill mutants of `src/mc.rs` (exact cases, no copied formulas).
#![cfg(feature = "mc")]

use core::cell::Cell;
use ricemath_uncertain::{McResult, Uncertain, monte_carlo};

#[test]
fn agrees_with_is_exact_at_the_tolerance() {
    let mc = McResult {
        samples: 3,
        mean: 0.0,
        std_dev: 2.0,
        low: -2.0,
        high: 2.0,
    };
    let below = f64::from_bits(0.5f64.to_bits() - 1);
    for sd in [1.0, 3.0] {
        let linear = Uncertain::new(0.0, sd).unwrap();
        assert!(mc.agrees_with(&linear, 0.5));
        assert!(!mc.agrees_with(&linear, below));
    }
    assert!(!mc.agrees_with(&Uncertain::new(0.0, 2.0).unwrap(), f64::NAN));
}

#[test]
fn exact_summary_and_call_count() {
    let calls = Cell::new(0);
    let r = monte_carlo(
        &[],
        |_| {
            let i = calls.get();
            calls.set(i + 1);
            [-1.0, 1.0, 3.0][i]
        },
        3,
        0,
    );
    assert_eq!(calls.get(), 3);
    assert_eq!(
        r,
        McResult {
            samples: 3,
            mean: 1.0,
            std_dev: 2.0,
            low: -1.0,
            high: 3.0
        }
    );
}

#[test]
fn zero_samples_never_calls_f_and_one_sample_calls_once() {
    let calls = Cell::new(0);
    let f = |_: &[f64]| {
        calls.set(calls.get() + 1);
        7.0
    };
    let r = monte_carlo(&[], f, 0, 0);
    assert_eq!(calls.get(), 0);
    assert!(r.mean.is_nan() && r.std_dev.is_nan());
    let r = monte_carlo(&[], f, 1, 0);
    assert_eq!(calls.get(), 1);
    assert_eq!((r.mean, r.low, r.high), (7.0, 7.0, 7.0));
    assert!(r.std_dev.is_nan());
}

#[test]
fn degenerate_input_gives_exact_output() {
    let r = monte_carlo(
        &[Uncertain::new(3.0, 0.0).unwrap()],
        |v| 2.0 * v[0] - 1.0,
        3,
        0,
    );
    assert_eq!((r.mean, r.std_dev, r.low, r.high), (5.0, 0.0, 5.0, 5.0));
}

#[test]
fn stream_bits_for_a_linear_output() {
    let r = monte_carlo(
        &[Uncertain::new(3.0, 2.0).unwrap()],
        |v| 2.0 * v[0] - 1.0,
        16,
        0,
    );
    assert_eq!(
        [r.mean, r.std_dev, r.low, r.high].map(f64::to_bits),
        [
            4_616_819_066_177_229_073,
            4_616_652_582_634_672_326,
            13_835_921_801_444_590_892,
            4_623_282_062_780_088_271
        ],
    );
}
