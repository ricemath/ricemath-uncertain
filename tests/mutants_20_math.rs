//! Boundary outcomes of the guards of src/math.rs listed in docs/mutants/20-math.md.
//! Reference values are exact mathematics: x^1 has slope 1, |x| has slope -1 or 1 away
//! from zero, atan2 and |x| have no slope at the origin, gamma has no slope at its poles.

use ricemath_uncertain::UncertainN;

fn input(x: f64) -> UncertainN<f64, 1> {
    UncertainN::<f64, 1>::input(0, x, 1.0).unwrap()
}

#[test]
fn powf_exponent_one_has_slope_one_at_any_base() {
    for x in [-2.0, 0.0, 3.0] {
        assert_eq!(input(x).powf(1.0).derivatives()[0], 1.0);
    }
    assert!(input(0.0).powf(0.5).derivatives()[0].is_nan());
}

#[test]
fn atan2_origin_and_negative_axis_have_no_slope() {
    let y = input(0.0);
    let x = UncertainN::<f64, 1>::input(0, 0.0, 1.0).unwrap();
    assert!(y.atan2(&x).derivatives()[0].is_nan());
    assert!(input(0.0).atan2(&input(-2.0)).derivatives()[0].is_nan());
}

#[test]
fn abs_sign_and_zero_slope() {
    assert_eq!(input(2.5).abs().derivatives()[0], 1.0);
    assert_eq!(input(-2.5).abs().derivatives()[0], -1.0);
    assert_eq!(input(-0.0).abs().value().to_bits(), 0.0_f64.to_bits());
    assert!(input(0.0).abs().derivatives()[0].is_nan());
    assert!(input(-0.0).abs().derivatives()[0].is_nan());
}

#[test]
fn gamma_slope_at_poles_and_sign_by_gamma_sign() {
    for x in [0.0, -1.0, -32.0] {
        assert!(input(x).gamma().derivatives()[0].is_nan());
    }
    assert!(input(-0.5).gamma().derivatives()[0] < 0.0);
    assert!(input(2.5).gamma().derivatives()[0] > 0.0);
}
