//! Tests that kill mutants of `McResult::agrees_with`.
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
fn agrees_when_std_devs_differ_within_tolerance() {
    let lin = Uncertain::new(0.0, 1.0).unwrap();
    assert!(mc(0.0, 1.0).agrees_with(&lin, 0.5));
    let lin = Uncertain::new(0.0, 1.3).unwrap();
    assert!(mc(0.0, 1.0).agrees_with(&lin, 0.5));
}

#[test]
fn disagrees_when_std_devs_differ_beyond_tolerance() {
    let lin = Uncertain::new(0.0, 1.6).unwrap();
    assert!(!mc(0.0, 1.0).agrees_with(&lin, 0.5));
    let lin = Uncertain::new(0.0, 0.4).unwrap();
    assert!(!mc(0.0, 1.0).agrees_with(&lin, 0.5));
}

#[test]
fn mean_difference_is_scaled_by_std_dev() {
    let lin = Uncertain::new(0.4, 1.0).unwrap();
    assert!(mc(0.0, 1.0).agrees_with(&lin, 0.5));
    let lin = Uncertain::new(0.6, 1.0).unwrap();
    assert!(!mc(0.0, 1.0).agrees_with(&lin, 0.5));
    let lin = Uncertain::new(3.0, 2.0).unwrap();
    assert!(!mc(0.0, 2.0).agrees_with(&lin, 1.0));
}
