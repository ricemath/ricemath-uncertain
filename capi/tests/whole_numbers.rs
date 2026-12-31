//! Checked whole-number C inputs preserve outputs on refusal.
#![cfg(test)]
use core::ptr::null_mut;
use ricemath_uncertain_capi::*;

#[test]
fn integer_boundaries_and_null_output() {
    for value in [9_007_199_254_740_993_i64, -9_007_199_254_740_993, i64::MAX] {
        let mut out = null_mut();
        // SAFETY: out is a writable pointer slot; no input handle is used.
        assert_eq!(
            // SAFETY: pointer slots are writable; any handle is live and uniquely owned.
            unsafe { rm_uncertain_exact_i64(value, &raw mut out) },
            RM_UNCERTAIN_INEXACT_INTEGER
        );
        assert!(out.is_null());
    }
    // SAFETY: a null output is explicitly accepted and rejected with status 5.
    assert_eq!(
        // SAFETY: pointer slots are writable; any handle is live and uniquely owned.
        unsafe { rm_uncertain_exact_i64(0, null_mut()) },
        RM_UNCERTAIN_NULL_POINTER
    );
    for (value, expected) in [
        (1_i64 << 53, 2_f64.powi(53)),
        (i64::MIN, -2_f64.powi(63)),
        (i64::from(i32::MAX), f64::from(i32::MAX)),
    ] {
        let mut out = null_mut();
        // SAFETY: out is a writable pointer slot.
        assert_eq!(
            // SAFETY: pointer slots are writable; any handle is live and uniquely owned.
            unsafe { rm_uncertain_exact_i64(value, &raw mut out) },
            RM_UNCERTAIN_OK
        );
        let original = out;
        // SAFETY: out is writable and its previous handle remains owned as original.
        assert_eq!(
            // SAFETY: pointer slots are writable; any handle is live and uniquely owned.
            unsafe { rm_uncertain_exact_i64((1_i64 << 53) + 1, &raw mut out) },
            RM_UNCERTAIN_INEXACT_INTEGER
        );
        assert_eq!(out, original);
        let mut nominal = 0.0;
        let mut std_dev = -1.0;
        // SAFETY: out is live; nominal is writable.
        assert_eq!(
            // SAFETY: pointer slots are writable; any handle is live and uniquely owned.
            unsafe { rm_uncertain_nominal(out, &raw mut nominal) },
            RM_UNCERTAIN_OK
        );
        // SAFETY: out is live; std_dev is writable.
        assert_eq!(
            // SAFETY: pointer slots are writable; any handle is live and uniquely owned.
            unsafe { rm_uncertain_std_dev(out, &raw mut std_dev) },
            RM_UNCERTAIN_OK
        );
        assert_eq!(nominal, expected);
        assert_eq!(std_dev, 0.0);
        // SAFETY: out is uniquely owned and freed once after its last use.
        unsafe { rm_uncertain_free(out) };
    }
}
