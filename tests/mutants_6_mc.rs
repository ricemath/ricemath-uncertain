//! Exact public-contract checks for Monte Carlo mutation regressions.
#![cfg(feature = "mc")]

use core::cell::{Cell, RefCell};
use ricemath_uncertain::{McResult, Uncertain, monte_carlo};

#[test]
fn agreement_uses_mc_spread_and_includes_the_boundary() {
    // Given spread four, the inclusive 25% interval is [3, 5].
    let mc = McResult {
        samples: 2,
        mean: 0.0,
        std_dev: 4.0,
        low: 0.0,
        high: 0.0,
    };
    for spread in [3.0, 5.0] {
        let linear = Uncertain::new(0.0, spread).unwrap();
        assert!(mc.agrees_with(&linear, 0.25));
        assert!(!mc.agrees_with(&linear, f64::from_bits(0.25_f64.to_bits() - 1)));
    }
    assert!(!mc.agrees_with(&Uncertain::new(0.0, 6.0).unwrap(), 0.25));
}

#[test]
fn signed_outputs_have_exact_sample_spread_and_sorted_quantiles() {
    // Given outputs in descending order, mean -2 and sample variance 9
    // follow from the three equally spaced values, independently of sampling.
    let values = RefCell::new([1.0, -2.0, -5.0].into_iter());
    let calls = Cell::new(0);
    let result = monte_carlo(
        &[],
        |_| {
            calls.set(calls.get() + 1);
            values.borrow_mut().next().unwrap()
        },
        3,
        42,
    );
    assert_eq!(calls.get(), 3);
    assert_eq!(
        result,
        McResult {
            samples: 3,
            mean: -2.0,
            std_dev: 3.0,
            low: -5.0,
            high: 1.0,
        }
    );
}

#[test]
fn deterministic_inputs_preserve_order_and_signed_nominals() {
    let inputs = [
        Uncertain::new(-8.0, 0.0).unwrap(),
        Uncertain::new(3.0, 0.0).unwrap(),
    ];
    let calls = Cell::new(0);
    let result = monte_carlo(
        &inputs,
        |draw| {
            assert_eq!(draw, [-8.0, 3.0]);
            calls.set(calls.get() + 1);
            -7.0
        },
        4,
        u64::MAX,
    );
    assert_eq!(calls.get(), 4);
    assert_eq!(result.samples, 4);
    assert_eq!(result.mean.to_bits(), (-7.0_f64).to_bits());
    assert_eq!(result.std_dev.to_bits(), 0.0_f64.to_bits());
    assert_eq!((result.low, result.high), (-7.0, -7.0));
}
