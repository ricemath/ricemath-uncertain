//! Boundary outcomes of the guards of src/math.rs that the row 18 audit lists
//! (see docs/mutants/18-math.md). Reference values are exact mathematics:
//! d/dx x^1 = 1, d/dx |x| = -1 or 1 away from zero, gamma'(x) sign by gamma sign.

use ricemath_uncertain::UncertainN;

fn input(x: f64) -> UncertainN<f64, 1> {
    UncertainN::<f64, 1>::input(0, x, 1.0).unwrap()
}

#[test]
fn powf_exponent_one_and_zero_base() {
    let one = input(0.0).powf(1.0);
    assert_eq!(one.derivatives()[0], 1.0);
    assert!(input(0.0).powf(0.5).derivatives()[0].is_nan());
}

#[test]
fn abs_sign_and_zero_slope() {
    assert_eq!(input(2.5).abs().derivatives()[0], 1.0);
    assert_eq!(input(-2.5).abs().derivatives()[0], -1.0);
    assert!(input(0.0).abs().derivatives()[0].is_nan());
}

#[test]
fn gamma_slope_sign_follows_gamma_sign() {
    // Gamma(-0.5) < 0 and psi(-0.5) > 0, so Gamma'(-0.5) < 0; Gamma(2.5) > 0 and psi > 0.
    assert!(input(-0.5).gamma().derivatives()[0] < 0.0);
    assert!(input(2.5).gamma().derivatives()[0] > 0.0);
}

#[test]
fn gamma_poles_have_no_slope() {
    for x in [0.0, -1.0, -32.0] {
        assert!(input(x).gamma().derivatives()[0].is_nan());
    }
}
