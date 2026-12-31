//! Whole numbers enter exactly or return an error that identifies the input.
#![cfg(test)]

#[cfg(feature = "alloc")]
use ricemath_uncertain::Uncertain;
use ricemath_uncertain::UncertainN;

#[test]
fn i64_exact_or_refused() {
    for value in [9_007_199_254_740_993_i64, -9_007_199_254_740_993, i64::MAX] {
        let error = UncertainN::<f64, 0>::exact_i64(value).unwrap_err();
        assert!(error.to_string().contains(&value.to_string()));
        #[cfg(feature = "alloc")]
        {
            let error = Uncertain::exact_i64(value).unwrap_err();
            assert!(error.to_string().contains(&value.to_string()));
        }
    }
    for (value, expected) in [
        (1_i64 << 53, 2_f64.powi(53)),
        (i64::MIN, -2_f64.powi(63)),
        (0, 0.0),
    ] {
        let fixed = UncertainN::<f64, 0>::exact_i64(value).unwrap();
        assert_eq!(fixed.nominal(), expected);
        assert_eq!(fixed.std_dev(), 0.0);
        #[cfg(feature = "alloc")]
        {
            let dynamic = Uncertain::exact_i64(value).unwrap();
            assert_eq!(dynamic.nominal(), expected);
            assert_eq!(dynamic.std_dev(), 0.0);
        }
    }
}

#[test]
fn i32_endpoints_need_no_cast() {
    for value in [i32::MIN, 0, i32::MAX] {
        let fixed = UncertainN::<f64, 2>::from(value);
        assert_eq!(fixed.nominal(), f64::from(value));
        assert_eq!(fixed.std_dev(), 0.0);
        #[cfg(feature = "alloc")]
        {
            let dynamic = Uncertain::from(value);
            assert_eq!(dynamic.nominal(), f64::from(value));
            assert_eq!(dynamic.std_dev(), 0.0);
        }
    }
}

#[test]
fn f32_checks_its_own_precision() {
    assert!(UncertainN::<f32, 0>::exact_i64((1 << 24) + 1).is_err());
    let value = UncertainN::<f32, 0>::exact_i64(1 << 53).unwrap();
    assert_eq!(value.nominal(), 2_f32.powi(53));
    assert_eq!(value.std_dev(), 0.0);
}
