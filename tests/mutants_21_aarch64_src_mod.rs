//! Tests that kill mutants of `McResult::agrees_with` (sign of the differences and the
//! tolerance scaling by the standard deviation).
#![cfg(feature = "mc")]
use ricemath_uncertain::{McResult, Uncertain};

fn mc(mean: f64, std_dev: f64) -> McResult {
    McResult {
        samples: 10,
        mean,
        std_dev,
        low: mean - 2.0,
        high: mean + 2.0,
    }
}

#[test]
fn equal_nonzero_means_agree() {
    let lin = Uncertain::new(3.0, 1.0).unwrap();
    assert!(mc(3.0, 1.0).agrees_with(&lin, 0.5));
}

#[test]
fn equal_std_devs_agree_with_small_tolerance() {
    let lin = Uncertain::new(0.0, 10.0).unwrap();
    assert!(mc(0.0, 10.0).agrees_with(&lin, 0.01));
}

#[test]
fn tolerance_scales_with_std_dev_not_added_to_it() {
    let lin = Uncertain::new(0.0, 17.0).unwrap();
    assert!(!mc(0.0, 10.0).agrees_with(&lin, 0.5));
    let lin = Uncertain::new(0.0, 14.0).unwrap();
    assert!(mc(0.0, 10.0).agrees_with(&lin, 0.5));
}

#[test]
fn mean_gap_beyond_scaled_tolerance_disagrees() {
    let lin = Uncertain::new(8.0, 10.0).unwrap();
    assert!(!mc(3.0, 10.0).agrees_with(&lin, 0.4));
    let lin = Uncertain::new(6.0, 10.0).unwrap();
    assert!(mc(3.0, 10.0).agrees_with(&lin, 0.4));
}
