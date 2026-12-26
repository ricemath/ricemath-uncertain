//! Exact fractions as inputs with no uncertainty.
#[cfg(feature = "alloc")]
use ricemath_uncertain::Uncertain;
use ricemath_uncertain::{Fraction, UncertainN};

fn frac(n: i128, d: i128) -> Fraction {
    Fraction::new(n, d).unwrap()
}

#[cfg(feature = "alloc")]
#[test]
fn third_times_measured_value() {
    let length = Uncertain::new(9.0, 0.3).unwrap();
    let third = Uncertain::from_fraction(frac(1, 3)).unwrap();
    assert_eq!(third.std_dev(), 0.0);
    assert_eq!(third.derivatives().len(), 0);
    let part = length * third;
    assert!((part.nominal() - 3.0).abs() < 1e-12);
    assert!((part.std_dev() - 0.1).abs() < 1e-12);
}

#[cfg(feature = "alloc")]
#[test]
fn negative_and_zero() {
    let neg = Uncertain::from_fraction(frac(-1, 4)).unwrap();
    assert_eq!(neg.nominal(), -0.25);
    let zero = Uncertain::from_fraction(frac(0, 5)).unwrap();
    assert_eq!(zero.nominal(), 0.0);
    assert_eq!(zero.std_dev(), 0.0);
}

#[test]
fn fixed_size_f64_and_f32() {
    let x = UncertainN::<f64, 1>::input(0, 9.0, 0.3).unwrap();
    let third = UncertainN::<f64, 1>::from_fraction(frac(1, 3)).unwrap();
    let part = x * third;
    assert!((part.std_dev() - 0.1).abs() < 1e-12);
    let y = UncertainN::<f32, 1>::from_fraction(frac(1, 3)).unwrap();
    assert_eq!(y.nominal(), 1.0_f32 / 3.0);
    assert_eq!(y.std_dev(), 0.0);
    let n = UncertainN::<f64, 1>::from_fraction(frac(-1, 4)).unwrap();
    assert_eq!(n.nominal(), -0.25);
    assert_eq!(
        UncertainN::<f32, 1>::from_fraction(frac(0, 1))
            .unwrap()
            .nominal(),
        0.0
    );
}

#[test]
fn out_of_f32_range_is_none() {
    let tiny = frac(1, i128::MAX);
    assert!(UncertainN::<f32, 1>::from_fraction(tiny).is_none());
    #[cfg(feature = "alloc")]
    assert!(Uncertain::from_fraction(tiny).is_some());
}
