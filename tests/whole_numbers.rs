//! Whole numbers go in exactly or are refused (rule LIB-NUM-04).
#![cfg(test)]

use ricemath_uncertain::{Uncertain, UncertainError, UncertainN};

const P53: i64 = 9_007_199_254_740_992;

#[test]
fn two_pow_53_is_exact() {
    for v in [P53, -P53] {
        let u = Uncertain::exact_i64(v).unwrap();
        assert_eq!(u.nominal(), v as f64);
        assert_eq!(u.std_dev(), 0.0);
        let n = UncertainN::<f64, 2>::exact_i64(v).unwrap();
        assert_eq!(n.nominal(), v as f64);
        assert_eq!(n.std_dev(), 0.0);
    }
}

#[test]
fn two_pow_53_plus_one_is_refused_and_named() {
    for v in [P53 + 1, -(P53 + 1)] {
        let e = Uncertain::exact_i64(v).unwrap_err();
        assert_eq!(e, UncertainError::InexactInteger(v));
        assert!(e.to_string().contains(&v.to_string()));
        let e = UncertainN::<f64, 1>::exact_i64(v).unwrap_err();
        assert_eq!(e, UncertainError::InexactInteger(v));
    }
}

#[test]
fn i64_ends_exact_or_refused() {
    // i64::MIN is -2^63, exact in an f64; i64::MAX is 2^63 - 1, refused.
    assert_eq!(Uncertain::exact_i64(i64::MIN).unwrap().nominal(), -(2f64.powi(63)));
    assert_eq!(UncertainN::<f64, 1>::exact_i64(i64::MIN).unwrap().std_dev(), 0.0);
    assert_eq!(
        Uncertain::exact_i64(i64::MAX).unwrap_err(),
        UncertainError::InexactInteger(i64::MAX)
    );
    assert!(UncertainN::<f64, 1>::exact_i64(i64::MAX).is_err());
}

#[test]
fn i32_ends_are_exact() {
    for v in [i32::MIN, i32::MAX, 0, -1] {
        let u = Uncertain::from(v);
        assert_eq!(u.nominal(), f64::from(v));
        assert_eq!(u.std_dev(), 0.0);
        let n = UncertainN::<f64, 1>::from(v);
        assert_eq!(n.nominal(), f64::from(v));
        assert_eq!(n.std_dev(), 0.0);
    }
}
