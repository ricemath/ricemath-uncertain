//! Observable behavior at the equality cases of the remaining math comparisons.

use ricemath_uncertain::UncertainN;

#[test]
fn zero_base_power_shortcuts_precede_the_domain_guard() {
    for zero in [0.0_f64, -0.0] {
        let x = UncertainN::<f64, 1>::input(0, zero, 1.0).unwrap();
        let identity = x.powf(1.0);
        assert_eq!(identity.nominal().to_bits(), zero.to_bits());
        assert_eq!(identity.std_dev(), 1.0);
        assert_eq!(x.powf(0.0).nominal(), 1.0);
        assert_eq!(x.powf(0.0).std_dev(), 0.0);
        assert_eq!(x.powf(2.0).std_dev(), 0.0);
        assert!(x.powf(0.5).std_dev().is_nan());
    }
}

#[test]
fn signed_zero_absolute_value_and_atan2_origin_have_undefined_slopes() {
    for y in [0.0_f64, -0.0] {
        let input = UncertainN::<f64, 1>::input(0, y, 1.0).unwrap();
        assert_eq!(input.abs().nominal().to_bits(), 0.0_f64.to_bits());
        assert!(input.abs().std_dev().is_nan());
        for x in [0.0_f64, -0.0, -1.0] {
            assert!(input.atan2(UncertainN::exact(x)).std_dev().is_nan());
        }
        assert_eq!(input.atan2(UncertainN::exact(1.0)).std_dev(), 1.0);
    }
}

#[test]
fn single_precision_equality_guards_match_their_double_precision_domains() {
    for zero in [0.0_f32, -0.0] {
        let x = UncertainN::<f32, 1>::input(0, zero, 1.0).unwrap();
        assert_eq!(x.powf(1.0).nominal().to_bits(), zero.to_bits());
        assert_eq!(x.powf(1.0).std_dev(), 1.0);
        assert!(x.powf(0.5).std_dev().is_nan());
        assert_eq!(x.abs().nominal().to_bits(), 0.0_f32.to_bits());
        assert!(x.abs().std_dev().is_nan());
        assert!(x.atan2(UncertainN::exact(zero)).std_dev().is_nan());
    }
    let pole = UncertainN::<f32, 1>::input(0, -32.0, 1.0).unwrap();
    assert!(pole.gamma().std_dev().is_nan());
}
