//! C interface with opaque, caller-owned uncertainty handles.
//!
//! Output pointers are written only on success. Inputs are read before outputs
//! are written, so an output may replace the pointer variable holding an input;
//! the caller must retain and free the original handle separately. Cloning keeps
//! correlations. Each successful handle output must be freed exactly once.
//!
//! Core calls are guarded against unwinding panics. Invalid deviations and input
//! identity exhaustion return errors; floating-point domain errors may yield NaN
//! or infinity. Failed allocations stop the process, as in the Rust default.
//! Callers must synchronize freeing a handle with every use of that handle.

use ricemath_uncertain::{Uncertain, UncertainError, correlation, covariance};
use std::ffi::{CStr, c_char};
use std::panic::{AssertUnwindSafe, catch_unwind};

/// Opaque C handle owning a value and its correlation information.
pub struct RmUncertain(ricemath_uncertain::Uncertain);

/// The operation succeeded.
pub const RM_UNCERTAIN_OK: i32 = 0;
/// The standard deviation is negative or NaN.
pub const RM_UNCERTAIN_INVALID_STD_DEV: i32 = 1;
/// Covariance dimensions do not match the nominal values.
pub const RM_UNCERTAIN_DIMENSION_MISMATCH: i32 = 2;
/// A covariance entry is not finite.
pub const RM_UNCERTAIN_NON_FINITE_COVARIANCE: i32 = 3;
/// The covariance matrix is not symmetric.
pub const RM_UNCERTAIN_NOT_SYMMETRIC: i32 = 4;
/// An input or output pointer is null.
pub const RM_UNCERTAIN_NULL_POINTER: i32 = 5;
/// A Rust panic was caught.
pub const RM_UNCERTAIN_PANIC: i32 = 6;
/// An unrecognized core error occurred.
pub const RM_UNCERTAIN_UNKNOWN_ERROR: i32 = 7;
/// The covariance matrix is not positive semidefinite.
pub const RM_UNCERTAIN_NOT_POSITIVE_SEMIDEFINITE: i32 = 8;
/// All independent input identities have been used.
pub const RM_UNCERTAIN_VAR_ID_EXHAUSTED: i32 = 9;

fn error_status(error: UncertainError) -> i32 {
    match error {
        UncertainError::InvalidStdDev => RM_UNCERTAIN_INVALID_STD_DEV,
        UncertainError::DimensionMismatch => RM_UNCERTAIN_DIMENSION_MISMATCH,
        UncertainError::NonFiniteCovariance => RM_UNCERTAIN_NON_FINITE_COVARIANCE,
        UncertainError::NotSymmetric => RM_UNCERTAIN_NOT_SYMMETRIC,
        UncertainError::NotPositiveSemidefinite => RM_UNCERTAIN_NOT_POSITIVE_SEMIDEFINITE,
        UncertainError::VarIdExhausted => RM_UNCERTAIN_VAR_ID_EXHAUSTED,
        _ => RM_UNCERTAIN_UNKNOWN_ERROR,
    }
}

fn guarded<T>(operation: impl FnOnce() -> T) -> Result<T, i32> {
    catch_unwind(AssertUnwindSafe(operation)).map_err(|payload| {
        // A user panic payload can itself panic on drop. Retain it rather than
        // risking a second unwind across the C boundary.
        std::mem::forget(payload);
        RM_UNCERTAIN_PANIC
    })
}

fn handle(value: Uncertain) -> *mut RmUncertain {
    Box::into_raw(Box::new(RmUncertain(value)))
}

// Caller guarantees out is null or valid for a write, and operation reads all
// inputs before returning. All core calls and handle allocations occur in it.
unsafe fn output<T>(out: *mut T, operation: impl FnOnce() -> Result<T, UncertainError>) -> i32 {
    if out.is_null() {
        return RM_UNCERTAIN_NULL_POINTER;
    }
    match guarded(operation) {
        Ok(Ok(value)) => {
            // SAFETY: the caller guarantees writable, aligned output storage;
            // the operation has finished borrowing all input handles.
            unsafe { out.write(value) };
            RM_UNCERTAIN_OK
        }
        Ok(Err(error)) => error_status(error),
        Err(status) => status,
    }
}

// Shared boundary for unary, binary, and future scalar-argument operations.
macro_rules! export {
    ($name:ident, $result:ty, [$($input:ident),+], [$($arg:ident: $ty:ty),*], $op:expr, $doc:literal) => {
        #[doc = $doc]
        /// Errors and caught panics leave output unchanged; null pointers return status 5.
        /// # Safety
        /// Input pointers must be null or live handles for the entire call.
        /// Output must be null or aligned and writable for one result.
        /// The caller owns any returned handle and must free it exactly once.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($input: *const RmUncertain,)+ $($arg: $ty,)* out: *mut $result) -> i32 {
            if $( $input.is_null() || )+ out.is_null() {
                return RM_UNCERTAIN_NULL_POINTER;
            }
            // SAFETY: callers guarantee live inputs and writable output;
            // output writes only after all input borrows have ended.
            unsafe { output(out, || Ok(($op)($(&(*$input).0,)+ $($arg),*))) }
        }
    };
}
macro_rules! unary {
    ($name:ident, $result:ty, $op:expr; $doc:literal) => {
        export!($name, $result, [x], [], $op, $doc);
    };
    ($name:ident, $result:ty, $arg:ident: $ty:ty, $op:expr; $doc:literal) => {
        export!($name, $result, [x], [$arg: $ty], $op, $doc);
    };
}
macro_rules! binary {
    ($name:ident, $result:ty, $op:expr; $doc:literal) => {
        export!($name, $result, [a, b], [], $op, $doc);
    };
}

/// Creates an independent input; invalid deviations return status 1 and
/// exhausted input identities return status 9. Errors leave `out` unchanged.
///
/// # Safety
/// `out` must be null or aligned and writable for one handle pointer.
/// The caller owns a successful output and must free it exactly once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_uncertain_new(
    nominal: f64,
    std_dev: f64,
    out: *mut *mut RmUncertain,
) -> i32 {
    // SAFETY: out satisfies output's contract by the caller's contract.
    unsafe { output(out, || Uncertain::new(nominal, std_dev).map(handle)) }
}

/// Creates a value with no uncertainty. Errors leave `out` unchanged.
///
/// # Safety
/// `out` must be null or aligned and writable for one handle pointer.
/// The caller owns a successful output and must free it exactly once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_uncertain_exact(value: f64, out: *mut *mut RmUncertain) -> i32 {
    // SAFETY: out satisfies output's contract by the caller's contract.
    unsafe { output(out, || Ok(handle(Uncertain::exact(value)))) }
}

/// Frees a handle. A null pointer does nothing.
///
/// # Safety
/// A non-null `x` must be an owned handle returned by this library, used here
/// exactly once. No reference or concurrent use of the handle may remain.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_uncertain_free(x: *mut RmUncertain) {
    if !x.is_null() {
        let _ = guarded(|| {
            // SAFETY: the caller transfers sole ownership of this allocation.
            unsafe { drop(Box::from_raw(x)) };
        });
    }
}

unary!(rm_uncertain_clone, *mut RmUncertain, |x: &Uncertain| handle(x.clone());
    "Clones a handle, preserving correlations.");
unary!(rm_uncertain_neg, *mut RmUncertain, |x: &Uncertain| handle(-x); "Negates a value.");
binary!(rm_uncertain_add, *mut RmUncertain, |a: &Uncertain, b: &Uncertain| handle(a + b);
    "Adds two values.");
binary!(rm_uncertain_sub, *mut RmUncertain, |a: &Uncertain, b: &Uncertain| handle(a - b);
    "Subtracts two values.");
binary!(rm_uncertain_mul, *mut RmUncertain, |a: &Uncertain, b: &Uncertain| handle(a * b);
    "Multiplies two values.");
binary!(rm_uncertain_div, *mut RmUncertain, |a: &Uncertain, b: &Uncertain| handle(a / b);
    "Divides two values using floating-point domain behavior.");
unary!(rm_uncertain_nominal, f64, Uncertain::nominal; "Returns the nominal value.");
unary!(rm_uncertain_std_dev, f64, Uncertain::std_dev; "Returns the standard deviation.");
unary!(rm_uncertain_variance, f64, Uncertain::variance; "Returns the variance.");
binary!(rm_uncertain_covariance, f64, covariance; "Returns the covariance of two values.");
binary!(rm_uncertain_correlation, f64, correlation;
    "Returns correlation, or NaN if either deviation is zero.");

/// Returns immutable, NUL-terminated status text valid for the library's lifetime.
#[unsafe(no_mangle)]
pub extern "C" fn rm_uncertain_status_name(status: i32) -> *const c_char {
    match status {
        RM_UNCERTAIN_OK => c"ok",
        RM_UNCERTAIN_INVALID_STD_DEV => c"invalid_std_dev",
        RM_UNCERTAIN_DIMENSION_MISMATCH => c"dimension_mismatch",
        RM_UNCERTAIN_NON_FINITE_COVARIANCE => c"non_finite_covariance",
        RM_UNCERTAIN_NOT_SYMMETRIC => c"not_symmetric",
        RM_UNCERTAIN_NULL_POINTER => c"null_pointer",
        RM_UNCERTAIN_PANIC => c"panic",
        RM_UNCERTAIN_UNKNOWN_ERROR => c"unknown_error",
        RM_UNCERTAIN_NOT_POSITIVE_SEMIDEFINITE => c"not_positive_semidefinite",
        RM_UNCERTAIN_VAR_ID_EXHAUSTED => c"var_id_exhausted",
        _ => c"unknown",
    }
    .as_ptr()
}

const CORE_VERSION: &CStr = c"0.1.0";

/// Returns immutable, NUL-terminated core version text valid for the library's lifetime.
#[unsafe(no_mangle)]
pub extern "C" fn rm_uncertain_version() -> *const c_char {
    CORE_VERSION.as_ptr()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ptr::{null, null_mut};

    // Each invocation supplies live handles; the macro provides writable output.
    macro_rules! call {
        ($op:ident($($arg:expr),*)) => {{
            let mut out = Default::default();
            // SAFETY: tests supply valid inputs, and out is a writable local.
            assert_eq!(unsafe { $op($($arg,)* &mut out) }, 0);
            out
        }};
    }
    struct Handle(*mut RmUncertain);
    impl Drop for Handle {
        fn drop(&mut self) {
            // SAFETY: the wrapper owns this handle and frees it exactly once.
            unsafe { rm_uncertain_free(self.0) };
        }
    }
    fn new(value: f64, deviation: f64) -> Handle {
        Handle(call!(rm_uncertain_new(value, deviation)))
    }
    fn exact(value: f64) -> Handle {
        Handle(call!(rm_uncertain_exact(value)))
    }
    fn values(x: &Handle) -> [f64; 3] {
        [
            call!(rm_uncertain_nominal(x.0)),
            call!(rm_uncertain_std_dev(x.0)),
            call!(rm_uncertain_variance(x.0)),
        ]
    }
    type Binary =
        unsafe extern "C" fn(*const RmUncertain, *const RmUncertain, *mut *mut RmUncertain) -> i32;
    const BINARY: [Binary; 4] = [
        rm_uncertain_add,
        rm_uncertain_sub,
        rm_uncertain_mul,
        rm_uncertain_div,
    ];

    #[test]
    fn arithmetic_matches_core_and_analytic_results() {
        let (x, y) = (new(3.0, 0.4), new(2.0, 0.3));
        let (a, b) = (
            Uncertain::new(3.0, 0.4).unwrap(),
            Uncertain::new(2.0, 0.3).unwrap(),
        );
        for (op, expected) in BINARY.into_iter().zip([&a + &b, &a - &b, &a * &b, &a / &b]) {
            let actual = values(&Handle(call!(op(x.0, y.0))));
            let expected = [expected.nominal(), expected.std_dev(), expected.variance()];
            assert_eq!(actual.map(f64::to_bits), expected.map(f64::to_bits));
        }
        let neg = values(&Handle(call!(rm_uncertain_neg(x.0))));
        assert_eq!(
            neg.map(f64::to_bits),
            [(-&a).nominal(), (-&a).std_dev(), a.variance()].map(f64::to_bits)
        );
        let (x, two) = (new(4.0, 1.0), exact(2.0));
        for (op, expected) in BINARY.into_iter().zip([
            [6.0, 1.0, 1.0],
            [2.0, 1.0, 1.0],
            [8.0, 2.0, 4.0],
            [2.0, 0.5, 0.25],
        ]) {
            assert_eq!(values(&Handle(call!(op(x.0, two.0)))), expected);
        }
        assert_eq!(
            values(&Handle(call!(rm_uncertain_neg(x.0)))),
            [-4.0, 1.0, 1.0]
        );
    }

    #[test]
    fn correlations_and_replacing_input_pointer_variables() {
        let (x, y, one) = (new(3.0, 0.4), new(2.0, 0.3), exact(1.0));
        assert_eq!(values(&Handle(call!(rm_uncertain_sub(x.0, x.0))))[1], 0.0);
        let mut cloned = x.0;
        // SAFETY: inputs remain live; pointer variables are writable, separately owned locals.
        unsafe {
            assert_eq!(rm_uncertain_clone(cloned, &mut cloned), 0);
            let clone = Handle(cloned);
            assert_eq!(
                values(&Handle(call!(rm_uncertain_sub(clone.0, x.0))))[1],
                0.0
            );
            let mut out = x.0;
            assert_eq!(rm_uncertain_add(out, y.0, &mut out), 0);
            assert_eq!(values(&Handle(out))[0], 5.0);
        }
        assert_eq!(call!(rm_uncertain_covariance(x.0, x.0)), values(&x)[2]);
        assert_eq!(call!(rm_uncertain_correlation(x.0, y.0)), 0.0);
        assert_eq!(call!(rm_uncertain_correlation(x.0, x.0)), 1.0);
        assert!(call!(rm_uncertain_correlation(x.0, one.0)).is_nan());
        assert_eq!(values(&one), [1.0, 0.0, 0.0]);
    }

    #[test]
    fn errors_and_null_pointers_do_not_write() {
        let x = new(3.0, 0.4);
        let mut out = x.0;
        let mut scalar = 123.0;
        // SAFETY: non-null arguments are live handles or writable locals;
        // null arguments exercise the documented rejection paths.
        unsafe {
            for deviation in [-1.0, f64::NAN] {
                assert_eq!(rm_uncertain_new(1.0, deviation, &mut out), 1);
                assert_eq!(out, x.0);
            }
            assert_eq!(rm_uncertain_new(1.0, 1.0, null_mut()), 5);
            assert_eq!(rm_uncertain_exact(1.0, null_mut()), 5);
            for op in [rm_uncertain_clone, rm_uncertain_neg] {
                assert_eq!(op(null(), &mut out), 5);
                assert_eq!(out, x.0);
                assert_eq!(op(x.0, null_mut()), 5);
            }
            for op in BINARY {
                assert_eq!(op(null(), x.0, &mut out), 5);
                assert_eq!(out, x.0);
                assert_eq!(op(x.0, null(), &mut out), 5);
                assert_eq!(out, x.0);
                assert_eq!(op(x.0, x.0, null_mut()), 5);
            }
            for op in [
                rm_uncertain_nominal,
                rm_uncertain_std_dev,
                rm_uncertain_variance,
            ] {
                assert_eq!(op(null(), &mut scalar), 5);
                assert_eq!(scalar, 123.0);
                assert_eq!(op(x.0, null_mut()), 5);
            }
            for op in [rm_uncertain_covariance, rm_uncertain_correlation] {
                assert_eq!(op(null(), x.0, &mut scalar), 5);
                assert_eq!(scalar, 123.0);
                assert_eq!(op(x.0, null(), &mut scalar), 5);
                assert_eq!(scalar, 123.0);
                assert_eq!(op(x.0, x.0, null_mut()), 5);
            }
            rm_uncertain_free(null_mut());
        }
    }

    #[test]
    fn guarded_errors_and_panics_preserve_output() {
        let mut out = 123.0;
        for (error, status) in [
            (UncertainError::InvalidStdDev, 1),
            (UncertainError::DimensionMismatch, 2),
            (UncertainError::NonFiniteCovariance, 3),
            (UncertainError::NotSymmetric, 4),
            (UncertainError::NotPositiveSemidefinite, 8),
            (UncertainError::VarIdExhausted, 9),
        ] {
            // SAFETY: out is writable; the operation produces no output value.
            assert_eq!(unsafe { output(&mut out, || Err(error)) }, status);
            assert_eq!(out, 123.0);
        }
        // SAFETY: out is writable; the panic is guarded before any write.
        assert_eq!(unsafe { output(&mut out, || panic!("boundary probe")) }, 6);
        assert_eq!(out, 123.0);
    }

    #[test]
    fn floating_point_edges_and_metadata() {
        let (one, zero) = (exact(1.0), exact(0.0));
        assert_eq!(
            values(&Handle(call!(rm_uncertain_div(one.0, zero.0))))[0],
            f64::INFINITY
        );
        assert!(values(&Handle(call!(rm_uncertain_div(zero.0, zero.0))))[0].is_nan());
        assert!(values(&exact(f64::NAN))[0].is_nan());
        assert_eq!(values(&new(f64::INFINITY, f64::INFINITY))[1], f64::INFINITY);
        assert_eq!(values(&new(1.0, -0.0))[1], 0.0);
        for (status, expected) in [
            (0, "ok"),
            (1, "invalid_std_dev"),
            (2, "dimension_mismatch"),
            (3, "non_finite_covariance"),
            (4, "not_symmetric"),
            (5, "null_pointer"),
            (6, "panic"),
            (7, "unknown_error"),
            (8, "not_positive_semidefinite"),
            (9, "var_id_exhausted"),
            (99, "unknown"),
            (-1, "unknown"),
        ] {
            // SAFETY: status_name returns static NUL-terminated text.
            assert_eq!(
                unsafe { CStr::from_ptr(rm_uncertain_status_name(status)) }
                    .to_str()
                    .unwrap(),
                expected
            );
        }
        // SAFETY: version returns static NUL-terminated text.
        let version = unsafe { CStr::from_ptr(rm_uncertain_version()) };
        assert_eq!(version, CORE_VERSION);
        assert_eq!(version.to_str().unwrap(), ricemath_uncertain::VERSION);
    }
}
