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

// The scalar-argument form also covers the planned log, powf, and powi calls.
macro_rules! unary {
    ($name:ident, $result:ty, $operation:expr, $doc:literal) => {
        unary!(@impl $name, $result, [], $operation, $doc);
    };
    ($name:ident, $result:ty, $arg:ident: $arg_type:ty, $operation:expr, $doc:literal) => {
        unary!(@impl $name, $result, [$arg: $arg_type], $operation, $doc);
    };
    (@impl $name:ident, $result:ty, [$($arg:ident: $arg_type:ty),*], $operation:expr, $doc:literal) => {
        #[doc = $doc]
        ///
        /// Returns null-pointer status without writing if either pointer is null.
        /// Errors and caught panics leave the output unchanged.
        ///
        /// # Safety
        /// `x` must be null or point to a live handle. `out` must be null or
        /// aligned and writable for one result. The handle must remain live
        /// for this call. A returned handle is owned by the caller.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(x: *const RmUncertain, $($arg: $arg_type,)* out: *mut $result) -> i32 {
            if x.is_null() || out.is_null() {
                return RM_UNCERTAIN_NULL_POINTER;
            }
            // SAFETY: non-null x is live and out is writable by the caller's
            // contract; output delays its write until this borrow has ended.
            unsafe { output(out, || Ok(($operation)(&(*x).0 $(, $arg)*))) }
        }
    };
}

macro_rules! binary {
    ($name:ident, $result:ty, $operation:expr, $doc:literal) => {
        #[doc = $doc]
        ///
        /// Returns null-pointer status without writing if any pointer is null.
        /// Errors and caught panics leave the output unchanged.
        ///
        /// # Safety
        /// `a` and `b` must be null or point to live handles. `out` must be null
        /// or aligned and writable for one result. Both handles must remain
        /// live for this call. A returned handle is owned by the caller.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            a: *const RmUncertain,
            b: *const RmUncertain,
            out: *mut $result,
        ) -> i32 {
            if a.is_null() || b.is_null() || out.is_null() {
                return RM_UNCERTAIN_NULL_POINTER;
            }
            // SAFETY: non-null inputs are live and out is writable by the
            // caller's contract; both input borrows end before the output write.
            unsafe { output(out, || Ok(($operation)(&(*a).0, &(*b).0))) }
        }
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

unary!(
    rm_uncertain_clone,
    *mut RmUncertain,
    |x: &Uncertain| handle(x.clone()),
    "Clones a handle, preserving correlations."
);
unary!(
    rm_uncertain_neg,
    *mut RmUncertain,
    |x: &Uncertain| handle(-x),
    "Negates a value."
);
binary!(
    rm_uncertain_add,
    *mut RmUncertain,
    |a: &Uncertain, b: &Uncertain| handle(a + b),
    "Adds two values."
);
binary!(
    rm_uncertain_sub,
    *mut RmUncertain,
    |a: &Uncertain, b: &Uncertain| handle(a - b),
    "Subtracts two values."
);
binary!(
    rm_uncertain_mul,
    *mut RmUncertain,
    |a: &Uncertain, b: &Uncertain| handle(a * b),
    "Multiplies two values."
);
binary!(
    rm_uncertain_div,
    *mut RmUncertain,
    |a: &Uncertain, b: &Uncertain| handle(a / b),
    "Divides two values using floating-point domain behavior."
);
unary!(
    rm_uncertain_nominal,
    f64,
    Uncertain::nominal,
    "Returns the nominal value."
);
unary!(
    rm_uncertain_std_dev,
    f64,
    Uncertain::std_dev,
    "Returns the standard deviation."
);
unary!(
    rm_uncertain_variance,
    f64,
    Uncertain::variance,
    "Returns the variance."
);
binary!(
    rm_uncertain_covariance,
    f64,
    covariance,
    "Returns the covariance of two values."
);
binary!(
    rm_uncertain_correlation,
    f64,
    correlation,
    "Returns correlation, or NaN if either deviation is zero."
);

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

    type Binary =
        unsafe extern "C" fn(*const RmUncertain, *const RmUncertain, *mut *mut RmUncertain) -> i32;
    type Unary = unsafe extern "C" fn(*const RmUncertain, *mut *mut RmUncertain) -> i32;
    type Query = unsafe extern "C" fn(*const RmUncertain, *mut f64) -> i32;
    type PairQuery = unsafe extern "C" fn(*const RmUncertain, *const RmUncertain, *mut f64) -> i32;
    const BINARY: [Binary; 4] = [
        rm_uncertain_add,
        rm_uncertain_sub,
        rm_uncertain_mul,
        rm_uncertain_div,
    ];
    const UNARY: [Unary; 2] = [rm_uncertain_clone, rm_uncertain_neg];
    const QUERY: [Query; 3] = [
        rm_uncertain_nominal,
        rm_uncertain_std_dev,
        rm_uncertain_variance,
    ];
    const PAIR_QUERY: [PairQuery; 2] = [rm_uncertain_covariance, rm_uncertain_correlation];

    struct Handle(*mut RmUncertain);
    impl Handle {
        fn new(nominal: f64, deviation: f64) -> Self {
            let mut out = null_mut();
            // SAFETY: out is writable and owns the returned handle.
            assert_eq!(unsafe { rm_uncertain_new(nominal, deviation, &mut out) }, 0);
            Self(out)
        }
        fn exact(value: f64) -> Self {
            let mut out = null_mut();
            // SAFETY: out is writable and owns the returned handle.
            assert_eq!(unsafe { rm_uncertain_exact(value, &mut out) }, 0);
            Self(out)
        }
        fn unary(&self, op: Unary) -> Self {
            let mut out = null_mut();
            // SAFETY: self is live and out is writable.
            assert_eq!(unsafe { op(self.0, &mut out) }, 0);
            Self(out)
        }
        fn binary(&self, other: &Self, op: Binary) -> Self {
            let mut out = null_mut();
            // SAFETY: both inputs are live and out is writable.
            assert_eq!(unsafe { op(self.0, other.0, &mut out) }, 0);
            Self(out)
        }
        fn query(&self, op: Query) -> f64 {
            let mut out = f64::NAN;
            // SAFETY: self is live and out is writable.
            assert_eq!(unsafe { op(self.0, &mut out) }, 0);
            out
        }
        fn pair_query(&self, other: &Self, op: PairQuery) -> f64 {
            let mut out = f64::NAN;
            // SAFETY: both inputs are live and out is writable.
            assert_eq!(unsafe { op(self.0, other.0, &mut out) }, 0);
            out
        }
    }
    impl Drop for Handle {
        fn drop(&mut self) {
            // SAFETY: this wrapper uniquely owns the handle and drops it once.
            unsafe { rm_uncertain_free(self.0) };
        }
    }

    #[test]
    fn arithmetic_matches_core_bits() {
        let (x, y) = (Handle::new(3.0, 0.4), Handle::new(2.0, 0.3));
        let (a, b) = (
            Uncertain::new(3.0, 0.4).unwrap(),
            Uncertain::new(2.0, 0.3).unwrap(),
        );
        let expected = [&a + &b, &a - &b, &a * &b, &a / &b];
        for (op, expected) in BINARY.into_iter().zip(expected) {
            let actual = x.binary(&y, op);
            assert_eq!(
                actual.query(rm_uncertain_nominal).to_bits(),
                expected.nominal().to_bits()
            );
            assert_eq!(
                actual.query(rm_uncertain_std_dev).to_bits(),
                expected.std_dev().to_bits()
            );
        }
        let neg = x.unary(rm_uncertain_neg);
        assert_eq!(
            neg.query(rm_uncertain_nominal).to_bits(),
            (-&a).nominal().to_bits()
        );
        assert_eq!(
            neg.query(rm_uncertain_std_dev).to_bits(),
            (-&a).std_dev().to_bits()
        );
    }

    #[test]
    fn arithmetic_matches_analytic_exact_scale() {
        let (x, two) = (Handle::new(4.0, 1.0), Handle::exact(2.0));
        for (op, nominal, deviation) in [
            (rm_uncertain_add as Binary, 6.0, 1.0),
            (rm_uncertain_sub, 2.0, 1.0),
            (rm_uncertain_mul, 8.0, 2.0),
            (rm_uncertain_div, 2.0, 0.5),
        ] {
            let result = x.binary(&two, op);
            assert_eq!(result.query(rm_uncertain_nominal), nominal);
            assert_eq!(result.query(rm_uncertain_std_dev), deviation);
            assert_eq!(result.query(rm_uncertain_variance), deviation * deviation);
        }
        let neg = x.unary(rm_uncertain_neg);
        assert_eq!(neg.query(rm_uncertain_nominal), -4.0);
        assert_eq!(neg.query(rm_uncertain_std_dev), 1.0);
    }

    #[test]
    fn correlations_survive_clone_and_queries() {
        let (x, y, exact) = (
            Handle::new(3.0, 0.4),
            Handle::new(2.0, 0.3),
            Handle::exact(1.0),
        );
        assert_eq!(
            x.binary(&x, rm_uncertain_sub).query(rm_uncertain_std_dev),
            0.0
        );
        assert_eq!(
            x.unary(rm_uncertain_clone)
                .binary(&x, rm_uncertain_sub)
                .query(rm_uncertain_std_dev),
            0.0
        );
        assert_eq!(
            x.pair_query(&x, rm_uncertain_covariance),
            x.query(rm_uncertain_variance)
        );
        assert_eq!(x.pair_query(&y, rm_uncertain_correlation), 0.0);
        assert_eq!(x.pair_query(&x, rm_uncertain_correlation), 1.0);
        assert!(x.pair_query(&exact, rm_uncertain_correlation).is_nan());
        assert_eq!(exact.query(rm_uncertain_nominal), 1.0);
        assert_eq!(exact.query(rm_uncertain_std_dev), 0.0);
    }

    #[test]
    fn errors_and_null_pointers_do_not_write() {
        let x = Handle::new(3.0, 0.4);
        let mut out = x.0;
        let mut scalar = 123.0;
        // SAFETY: non-null arguments refer to live handles and writable locals;
        // null arguments deliberately exercise the documented rejection paths.
        unsafe {
            for deviation in [-1.0, f64::NAN] {
                assert_eq!(rm_uncertain_new(1.0, deviation, &mut out), 1);
                assert_eq!(out, x.0);
            }
            assert_eq!(rm_uncertain_new(1.0, 1.0, null_mut()), 5);
            assert_eq!(rm_uncertain_exact(1.0, null_mut()), 5);
            for op in UNARY {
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
            for op in QUERY {
                assert_eq!(op(null(), &mut scalar), 5);
                assert_eq!(scalar, 123.0);
                assert_eq!(op(x.0, null_mut()), 5);
            }
            for op in PAIR_QUERY {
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
    fn output_may_replace_input_pointer_variable() {
        let x = Handle::new(3.0, 0.4);
        let y = Handle::new(2.0, 0.3);
        let mut out = x.0;
        // SAFETY: inputs stay live; out is a separate writable pointer variable.
        assert_eq!(unsafe { rm_uncertain_add(out, y.0, &mut out) }, 0);
        let result = Handle(out);
        assert_eq!(result.query(rm_uncertain_nominal), 5.0);
        let mut cloned = x.0;
        // SAFETY: x stays live and cloned is a writable pointer variable.
        assert_eq!(unsafe { rm_uncertain_clone(cloned, &mut cloned) }, 0);
        let cloned = Handle(cloned);
        assert_eq!(
            cloned
                .binary(&x, rm_uncertain_sub)
                .query(rm_uncertain_std_dev),
            0.0
        );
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
            // SAFETY: out is a writable local; the operation returns no value.
            assert_eq!(unsafe { output(&mut out, || Err(error)) }, status);
            assert_eq!(out, 123.0);
        }
        // SAFETY: out is writable; the guarded operation panics before writing.
        assert_eq!(unsafe { output(&mut out, || panic!("boundary probe")) }, 6);
        assert_eq!(out, 123.0);
        // SAFETY: null is explicitly accepted and checked before the operation.
        assert_eq!(
            unsafe { output::<f64>(null_mut(), || panic!("must not run")) },
            5
        );

        struct PanicOnDrop;
        impl Drop for PanicOnDrop {
            fn drop(&mut self) {
                panic!("panic payload must not be dropped at the boundary");
            }
        }
        assert_eq!(guarded(|| std::panic::panic_any(PanicOnDrop)), Err(6));
    }

    #[test]
    fn floating_point_edges_return_values_without_unwinding() {
        let one = Handle::exact(1.0);
        let zero = Handle::exact(0.0);
        assert_eq!(
            one.binary(&zero, rm_uncertain_div)
                .query(rm_uncertain_nominal),
            f64::INFINITY
        );
        assert!(
            zero.binary(&zero, rm_uncertain_div)
                .query(rm_uncertain_nominal)
                .is_nan()
        );
        let nan = Handle::exact(f64::NAN);
        assert!(nan.query(rm_uncertain_nominal).is_nan());
        assert_eq!(nan.query(rm_uncertain_std_dev), 0.0);
        let infinite = Handle::new(f64::INFINITY, f64::INFINITY);
        assert_eq!(infinite.query(rm_uncertain_nominal), f64::INFINITY);
        assert_eq!(infinite.query(rm_uncertain_std_dev), f64::INFINITY);
        assert_eq!(Handle::new(1.0, -0.0).query(rm_uncertain_std_dev), 0.0);
    }

    #[test]
    fn status_names_and_version() {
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
            // SAFETY: the function returns a static NUL-terminated string.
            assert_eq!(
                unsafe { CStr::from_ptr(rm_uncertain_status_name(status)) }
                    .to_str()
                    .unwrap(),
                expected
            );
        }
        // SAFETY: version returns a static NUL-terminated string.
        assert_eq!(
            unsafe { CStr::from_ptr(rm_uncertain_version()) }
                .to_str()
                .unwrap(),
            ricemath_uncertain::VERSION
        );
        assert_eq!(CORE_VERSION.to_str().unwrap(), ricemath_uncertain::VERSION);
    }
}
