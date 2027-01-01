//! C interface with opaque, caller-owned uncertainty handles.
//!
//! Outputs are written only on success, after reading inputs. An output may
//! replace an input pointer variable; retain the original handle to free it.
//! Clones preserve correlations. Free handles once, synchronized with all uses.
//! Core calls catch unwinding panics;
//! invalid deviations and identity exhaustion return errors. Floating-point
//! domain errors can yield NaN or infinity. Failed allocations stop the process.

use core::ffi::{CStr, c_char, c_void};
use core::panic::AssertUnwindSafe;
use ricemath_uncertain::combine::{self, CombineError, CombineResult};
use ricemath_uncertain::fit::{self, FitError, FitStats};
use ricemath_uncertain::format::{
    self, Digits, Exponent, FormatError, FormatOptions, ParseError, ParseErrorKind, ParseOptions,
    Style,
};
use ricemath_uncertain::ratio::{self, RatioError, RatioInterval};
use ricemath_uncertain::{
    Uncertain, UncertainError, correlation, covariance, covariance_matrix, monte_carlo,
};
use ricemath_uncertain::{line_bayes, line_scatter};
use std::panic::catch_unwind;

/// Opaque C handle owning a value and its correlation information.
#[derive(Debug)]
pub struct RmUncertain(Uncertain);

/// Callback evaluating one draw; `x` is valid only during the call.
pub type RmUncertainMcFn =
    unsafe extern "C" fn(x: *const f64, n: usize, user_data: *mut c_void) -> f64;

/// Summary of Monte Carlo propagation through a C callback.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmUncertainMcResult {
    /// Sample mean of the output.
    pub mean: f64,
    /// Sample standard deviation (divisor `samples - 1`).
    pub std_dev: f64,
    /// The 2.5 % quantile of the output.
    pub low: f64,
    /// The 97.5 % quantile of the output.
    pub high: f64,
    /// Number of output samples.
    pub samples: usize,
}

macro_rules! statuses {
    ($($name:ident = $value:literal, $text:expr, $doc:literal $(=> $error:ident)?;)*) => {
        $(#[doc = $doc] pub const $name: i32 = $value;)*
        fn error_status(error: UncertainError) -> i32 {
            match error {
                $($(UncertainError::$error => $name,)?)*
                UncertainError::InexactInteger(_) => RM_UNCERTAIN_INEXACT_INTEGER,
                _ => RM_UNCERTAIN_UNKNOWN_ERROR,
            }
        }
        /// Returns immutable, NUL-terminated status text valid for the library's lifetime.
        #[unsafe(no_mangle)]
        pub extern "C" fn rm_uncertain_status_name(status: i32) -> *const c_char {
            match status { $($name => $text,)* _ => c"unknown" }.as_ptr()
        }
    };
}
statuses! {
    RM_UNCERTAIN_OK = 0, c"ok", "The operation succeeded.";
    RM_UNCERTAIN_INVALID_STD_DEV = 1, c"invalid_std_dev", "Negative or NaN standard deviation." => InvalidStdDev;
    RM_UNCERTAIN_DIMENSION_MISMATCH = 2, c"dimension_mismatch", "Covariance dimensions differ." => DimensionMismatch;
    RM_UNCERTAIN_NON_FINITE_COVARIANCE = 3, c"non_finite_covariance", "Nonfinite covariance entry." => NonFiniteCovariance;
    RM_UNCERTAIN_NOT_SYMMETRIC = 4, c"not_symmetric", "Asymmetric covariance matrix." => NotSymmetric;
    RM_UNCERTAIN_NULL_POINTER = 5, c"null_pointer", "Null input or output pointer.";
    RM_UNCERTAIN_PANIC = 6, c"panic", "A Rust panic was caught.";
    RM_UNCERTAIN_UNKNOWN_ERROR = 7, c"unknown_error", "Unrecognized core error.";
    RM_UNCERTAIN_NOT_POSITIVE_SEMIDEFINITE = 8, c"not_positive_semidefinite", "Indefinite covariance matrix." => NotPositiveSemidefinite;
    RM_UNCERTAIN_VAR_ID_EXHAUSTED = 9, c"var_id_exhausted", "Input identities exhausted." => VarIdExhausted;
    RM_UNCERTAIN_NOT_AN_INPUT = 10, c"not an input", "Value does not depend on exactly one independent input.";
    RM_UNCERTAIN_FIT_TOO_FEW_POINTS = 11, c"fit_too_few_points", "A fit has fewer points than parameters.";
    RM_UNCERTAIN_FIT_NON_FINITE = 12, c"fit_non_finite", "A fit input is NaN or infinite.";
    RM_UNCERTAIN_FIT_INVALID_UNCERTAINTY = 13, c"fit_invalid_uncertainty", "A fit uncertainty is not positive and finite, or a correlation is outside (-1, 1).";
    RM_UNCERTAIN_FIT_SINGULAR = 14, c"fit_singular", "The normal equations have no unique solution.";
    RM_UNCERTAIN_FIT_NOT_POSITIVE_DEFINITE = 15, c"fit_not_positive_definite", "The data covariance matrix is not positive definite.";
    RM_UNCERTAIN_FIT_WORK_TOO_SMALL = 16, c"fit_work_too_small", "The work buffer is shorter than required.";
    RM_UNCERTAIN_FIT_NO_DEGREES_OF_FREEDOM = 17, c"fit_no_degrees_of_freedom", "Scaling by reduced chi squared needs one degree of freedom.";
    RM_UNCERTAIN_FIT_NO_CONVERGENCE = 18, c"fit_no_convergence", "The York iteration did not converge.";
    RM_UNCERTAIN_FORMAT_NEGATIVE_UNCERTAINTY = 19, c"format_negative_uncertainty", "The uncertainty to format is negative.";
    RM_UNCERTAIN_FORMAT_FAILED = 20, c"format_failed", "The number has too many digits or the writer failed.";
    RM_UNCERTAIN_PARSE_ERROR = 21, c"parse_error", "The text is not a value with an uncertainty.";
    RM_UNCERTAIN_COMBINE_EMPTY = 22, c"combine_empty", "A combination has no input.";
    RM_UNCERTAIN_COMBINE_NON_FINITE = 23, c"combine_non_finite", "A value to combine is NaN or infinite.";
    RM_UNCERTAIN_COMBINE_INVALID_UNCERTAINTY = 24, c"combine_invalid_uncertainty", "A standard deviation, correlation or factor is invalid.";
    RM_UNCERTAIN_COMBINE_NOT_POSITIVE_DEFINITE = 25, c"combine_not_positive_definite", "The covariance matrix is not positive definite.";
    RM_UNCERTAIN_COMBINE_WORK_TOO_SMALL = 26, c"combine_work_too_small", "The work buffer is shorter than required.";
    RM_UNCERTAIN_INVALID_OPTION = 27, c"invalid_option", "An option code is outside its range.";
    RM_UNCERTAIN_RATIO_NON_FINITE = 28, c"ratio_non_finite", "A ratio interval input is NaN or infinite.";
    RM_UNCERTAIN_RATIO_NEGATIVE_STD_DEV = 29, c"ratio_negative_std_dev", "A ratio interval standard deviation is negative.";
    RM_UNCERTAIN_RATIO_INVALID_CORRELATION = 30, c"ratio_invalid_correlation", "The ratio interval correlation is outside [-1, 1].";
    RM_UNCERTAIN_RATIO_INVALID_FACTOR = 31, c"ratio_invalid_factor", "The ratio interval factor k is not above 0.";
    RM_UNCERTAIN_RATIO_ZERO_DENOMINATOR = 32, c"ratio_zero_denominator", "The denominator is 0 with standard deviation 0.";
    RM_UNCERTAIN_INEXACT_INTEGER = 33, c"inexact_integer", "A whole number is not exact in an f64.";
}

fn guarded<T>(operation: impl FnOnce() -> T) -> Result<T, i32> {
    catch_unwind(AssertUnwindSafe(operation)).map_err(|payload| {
        // Panic payloads can panic on drop; forget them to prevent a second unwind.
        core::mem::forget(payload);
        RM_UNCERTAIN_PANIC
    })
}

fn handle(value: Uncertain) -> *mut RmUncertain {
    Box::into_raw(Box::new(RmUncertain(value)))
}

// Caller provides writable output; operation finishes input reads, core calls and allocations.
unsafe fn output<T>(out: *mut T, operation: impl FnOnce() -> Result<T, UncertainError>) -> i32 {
    if out.is_null() {
        return RM_UNCERTAIN_NULL_POINTER;
    }
    match guarded(operation) {
        Ok(Ok(value)) => {
            // SAFETY: out is aligned and writable; all input borrows have ended.
            unsafe { out.write(value) };
            RM_UNCERTAIN_OK
        }
        Ok(Err(error)) => error_status(error),
        Err(status) => status,
    }
}

/// Derivative of `value` with respect to `input`, which must depend on exactly one
/// independent input with a nonzero sensitivity; otherwise status 10 is returned.
/// Errors and caught panics leave output unchanged; null pointers return status 5.
/// # Safety
/// Pointers must be null or live handles; output must be null or aligned and writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_uncertain_derivative(
    value: *const RmUncertain,
    input: *const RmUncertain,
    out: *mut f64,
) -> i32 {
    if value.is_null() || input.is_null() || out.is_null() {
        return RM_UNCERTAIN_NULL_POINTER;
    }
    // SAFETY: handles are live for the call; output write happens after borrows end.
    let result = guarded(|| {
        // SAFETY: the caller keeps the non-null value handle live.
        let value = unsafe { &(*value).0 };
        // SAFETY: the caller keeps the non-null input handle live.
        let input = unsafe { &(*input).0 };
        let mut pairs = input.derivatives();
        let (Some((id, d)), 1) = (pairs.next(), pairs.len() + 1) else {
            return Err(RM_UNCERTAIN_NOT_AN_INPUT);
        };
        if d == 0.0 {
            return Err(RM_UNCERTAIN_NOT_AN_INPUT);
        }
        let partial = value
            .derivatives()
            .find(|(key, _)| *key == id)
            .map_or(0.0, |(_, derivative)| derivative);
        Ok(partial / d)
    });
    match result {
        Ok(Ok(derivative)) => {
            // SAFETY: out is non-null, aligned and writable.
            unsafe { out.write(derivative) };
            RM_UNCERTAIN_OK
        }
        Ok(Err(status)) | Err(status) => status,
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
            // SAFETY: inputs are live; output delays its write until input borrows end.
            unsafe { output(out, || Ok(($op)($(&(*$input).0,)+ $($arg),*))) }
        }
    };
}
macro_rules! unary {
    ($name:ident, $result:ty, $op:expr $(, $arg:ident: $ty:ty)?; $doc:literal) => {
        export!($name, $result, [x], [$($arg: $ty)?], $op, $doc);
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

/// Creates a value with no uncertainty from a 64-bit whole number that an `f64`
/// holds exactly. Status 33 (`inexact_integer`) refuses 2^53 + 1 and every other
/// value that would round. Errors leave `out` unchanged.
///
/// # Safety
/// `out` must be null or aligned and writable for one handle pointer.
/// The caller owns a successful output and must free it exactly once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_uncertain_exact_i64(value: i64, out: *mut *mut RmUncertain) -> i32 {
    // SAFETY: out satisfies output's contract by the caller's contract.
    unsafe { output(out, || Uncertain::exact_i64(value).map(handle)) }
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

// Math wrappers share the checked handle boundary and core domain semantics.
macro_rules! math_unary {
    ($($name:ident => $op:path),* $(,)?) => {$(
        unary!($name, *mut RmUncertain, |x: &Uncertain| handle($op(x));
            "Applies the core math function. An undefined derivative gives a NaN standard deviation (U4).");
    )*};
}
math_unary! {
    rm_uncertain_exp => Uncertain::exp,
    rm_uncertain_exp2 => Uncertain::exp2,
    rm_uncertain_exp_m1 => Uncertain::exp_m1,
    rm_uncertain_ln => Uncertain::ln,
    rm_uncertain_ln_1p => Uncertain::ln_1p,
    rm_uncertain_log10 => Uncertain::log10,
    rm_uncertain_log2 => Uncertain::log2,
    rm_uncertain_sqrt => Uncertain::sqrt,
    rm_uncertain_cbrt => Uncertain::cbrt,
    rm_uncertain_sin => Uncertain::sin,
    rm_uncertain_cos => Uncertain::cos,
    rm_uncertain_tan => Uncertain::tan,
    rm_uncertain_asin => Uncertain::asin,
    rm_uncertain_acos => Uncertain::acos,
    rm_uncertain_atan => Uncertain::atan,
    rm_uncertain_sinh => Uncertain::sinh,
    rm_uncertain_cosh => Uncertain::cosh,
    rm_uncertain_tanh => Uncertain::tanh,
    rm_uncertain_asinh => Uncertain::asinh,
    rm_uncertain_acosh => Uncertain::acosh,
    rm_uncertain_atanh => Uncertain::atanh,
    rm_uncertain_abs => Uncertain::abs,
    rm_uncertain_erf => ricemath_uncertain::erf,
    rm_uncertain_erfc => ricemath_uncertain::erfc,
    rm_uncertain_gamma => ricemath_uncertain::gamma,
}
unary!(rm_uncertain_log, *mut RmUncertain, |x: &Uncertain, base| handle(x.log(base)), base: f64;
    "Computes the logarithm in the given base; undefined derivatives give NaN deviation.");
unary!(rm_uncertain_powf, *mut RmUncertain, |x: &Uncertain, exponent| handle(x.powf(exponent)), exponent: f64;
    "Raises a value to a real exponent; undefined derivatives give NaN deviation.");
unary!(rm_uncertain_powi, *mut RmUncertain, |x: &Uncertain, exponent| handle(x.powi(exponent)), exponent: i32;
    "Raises a value to an integer exponent; undefined derivatives give NaN deviation.");
binary!(rm_uncertain_pow, *mut RmUncertain, |a: &Uncertain, b: &Uncertain| handle(a.pow(b));
    "Raises a value to an uncertain exponent, preserving correlations.");
binary!(rm_uncertain_atan2, *mut RmUncertain, |a: &Uncertain, b: &Uncertain| handle(a.atan2(b));
    "Computes atan2(a, b), preserving correlations.");
binary!(rm_uncertain_hypot, *mut RmUncertain, |a: &Uncertain, b: &Uncertain| handle(a.hypot(b));
    "Computes the hypotenuse, preserving correlations.");

/// Creates correlated inputs from `n` nominals and a row-major `n * n` covariance matrix.
/// Null pointers return status 5, including when `n` is zero. Oversized dimensions
/// return status 2. Core covariance errors retain their status codes (3, 4, 8, 9).
/// Errors and caught panics leave every output unchanged.
///
/// # Safety
/// Non-null inputs must be aligned and readable for `n` and `n * n` doubles.
/// Non-null `out` must be aligned and writable for `n` handle pointers.
/// The caller owns each successful handle and must free each exactly once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_uncertain_correlated_values(
    nominals: *const f64,
    cov: *const f64,
    n: usize,
    out: *mut *mut RmUncertain,
) -> i32 {
    if nominals.is_null() || cov.is_null() || out.is_null() {
        return RM_UNCERTAIN_NULL_POINTER;
    }
    let Some(entries) = n.checked_mul(n) else {
        return RM_UNCERTAIN_DIMENSION_MISMATCH;
    };
    if entries > isize::MAX as usize / size_of::<f64>()
        || n > isize::MAX as usize / size_of::<*mut RmUncertain>()
    {
        return RM_UNCERTAIN_DIMENSION_MISMATCH;
    }
    let result = guarded(|| {
        // SAFETY: caller supplies `n` readable nominals; the byte size was checked.
        let nominals = unsafe { core::slice::from_raw_parts(nominals, n) };
        // SAFETY: caller supplies `n * n` readable entries; the byte size was checked.
        let cov = unsafe { core::slice::from_raw_parts(cov, entries) };
        // For n == 0, cov is empty; max(1) avoids a zero chunk size.
        let matrix: Vec<Vec<f64>> = cov.chunks_exact(n.max(1)).map(<[f64]>::to_vec).collect();
        ricemath_uncertain::correlated_values(nominals, &matrix).map(|values| {
            values
                .into_iter()
                .map(|x| Box::new(RmUncertain(x)))
                .collect::<Vec<_>>()
        })
    });
    match result {
        Ok(Ok(handles)) => {
            for (i, value) in handles.into_iter().enumerate() {
                // SAFETY: out has n slots and i is less than n.
                let slot = unsafe { out.add(i) };
                // SAFETY: the slot is writable; input reads and allocations have ended.
                unsafe { slot.write(Box::into_raw(value)) };
            }
            RM_UNCERTAIN_OK
        }
        Ok(Err(error)) => error_status(error),
        Err(status) => status,
    }
}

/// Writes the row-major `n * n` covariance matrix of `n` handles.
/// Null pointers (including elements) return status 5, even for zero dimensions.
/// Oversized dimensions return status 2. Errors and caught panics leave output unchanged.
///
/// # Safety
/// Non-null `values` must be aligned and readable for `n` handle pointers.
/// Each non-null element must be a live handle for the entire call.
/// Non-null `out` must be aligned and writable for `n * n` doubles.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_uncertain_covariance_matrix(
    values: *const *mut RmUncertain,
    n: usize,
    out: *mut f64,
) -> i32 {
    if values.is_null() || out.is_null() {
        return RM_UNCERTAIN_NULL_POINTER;
    }
    let Some(entries) = n.checked_mul(n) else {
        return RM_UNCERTAIN_DIMENSION_MISMATCH;
    };
    if entries > isize::MAX as usize / size_of::<f64>()
        || n > isize::MAX as usize / size_of::<*mut RmUncertain>()
    {
        return RM_UNCERTAIN_DIMENSION_MISMATCH;
    }
    let result = guarded(|| {
        // SAFETY: caller supplies a readable array; its byte size was checked.
        let pointers = unsafe { core::slice::from_raw_parts(values, n) };
        if pointers.iter().any(|value| value.is_null()) {
            return Err(RM_UNCERTAIN_NULL_POINTER);
        }
        let values: Vec<Uncertain> = pointers
            .iter()
            .map(|&value| {
                // SAFETY: null elements were rejected and the caller keeps handles live.
                unsafe { (*value).0.clone() }
            })
            .collect();
        Ok(covariance_matrix(&values))
    });
    match result {
        Ok(Ok(matrix)) => {
            for (i, value) in matrix.into_iter().flatten().enumerate() {
                // SAFETY: out has n*n entries and i is less than n*n.
                let slot = unsafe { out.add(i) };
                // SAFETY: the slot is writable; input reads and core calls ended.
                unsafe { slot.write(value) };
            }
            RM_UNCERTAIN_OK
        }
        Ok(Err(status)) | Err(status) => status,
    }
}

/// Propagates inputs through a C callback using the core Monte Carlo mode.
/// Null `inputs`, `f` or `out` returns status 5, even for `n == 0`, before
/// oversized `n` returns status 2. A null element returns status 5.
/// Errors and caught panics leave `out` unchanged. Zero samples or a covariance
/// matrix that cannot be factored gives NaN fields with status 0.
/// Otherwise `f` is called exactly `samples` times on the calling thread, one
/// call at a time. `user_data` is passed unchanged and is never read by the library.
/// The callback may call other functions of this library.
///
/// # Safety
/// Non-null `inputs` must be aligned and readable for `n` pointers to live handles.
/// Non-null `out` must be aligned and writable for one result.
/// `f` must not unwind and must accept `x` pointing to `n` doubles, valid only
/// during that callback call. The caller must supply any data required by `f`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_uncertain_monte_carlo(
    inputs: *const *mut RmUncertain,
    n: usize,
    f: Option<RmUncertainMcFn>,
    user_data: *mut c_void,
    samples: usize,
    seed: u64,
    out: *mut RmUncertainMcResult,
) -> i32 {
    if inputs.is_null() || out.is_null() {
        return RM_UNCERTAIN_NULL_POINTER;
    }
    let Some(f) = f else {
        return RM_UNCERTAIN_NULL_POINTER;
    };
    if n > isize::MAX as usize / size_of::<*mut RmUncertain>() {
        return RM_UNCERTAIN_DIMENSION_MISMATCH;
    }
    let result = guarded(|| {
        // SAFETY: caller supplies a readable array; its byte size was checked.
        let pointers = unsafe { core::slice::from_raw_parts(inputs, n) };
        if pointers.iter().any(|value| value.is_null()) {
            return Err(RM_UNCERTAIN_NULL_POINTER);
        }
        let values: Vec<Uncertain> = pointers
            .iter()
            .map(|&value| {
                // SAFETY: null elements were rejected; caller keeps handles live.
                unsafe { (*value).0.clone() }
            })
            .collect();
        let result = monte_carlo(
            &values,
            |x| {
                // SAFETY: x lives for this call; caller supplies a valid callback and data.
                unsafe { f(x.as_ptr(), x.len(), user_data) }
            },
            samples,
            seed,
        );
        Ok(RmUncertainMcResult {
            mean: result.mean,
            std_dev: result.std_dev,
            low: result.low,
            high: result.high,
            samples: result.samples,
        })
    });
    match result {
        Ok(Ok(value)) => {
            // SAFETY: out is writable; all input reads and callback calls have ended.
            unsafe { out.write(value) };
            RM_UNCERTAIN_OK
        }
        Ok(Err(status)) | Err(status) => status,
    }
}

/// Chi squared, degrees of freedom and covariance scale factor of one fit.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmUncertainFitStats {
    /// Weighted sum of squared residuals.
    pub chi2: f64,
    /// Number of data points minus number of parameters.
    pub dof: usize,
    /// Factor applied to the covariance (1 unless scaling was asked for).
    pub scale: f64,
}

fn fit_status(error: FitError) -> i32 {
    match error {
        FitError::TooFewPoints => RM_UNCERTAIN_FIT_TOO_FEW_POINTS,
        FitError::DimensionMismatch => RM_UNCERTAIN_DIMENSION_MISMATCH,
        FitError::NonFinite => RM_UNCERTAIN_FIT_NON_FINITE,
        FitError::InvalidUncertainty => RM_UNCERTAIN_FIT_INVALID_UNCERTAINTY,
        FitError::Singular => RM_UNCERTAIN_FIT_SINGULAR,
        FitError::NotPositiveDefinite => RM_UNCERTAIN_FIT_NOT_POSITIVE_DEFINITE,
        FitError::WorkTooSmall => RM_UNCERTAIN_FIT_WORK_TOO_SMALL,
        FitError::NoDegreesOfFreedom => RM_UNCERTAIN_FIT_NO_DEGREES_OF_FREEDOM,
        FitError::NoConvergence => RM_UNCERTAIN_FIT_NO_CONVERGENCE,
        _ => RM_UNCERTAIN_UNKNOWN_ERROR,
    }
}

type FitOutcome = Result<Result<(FitStats, Vec<f64>, Vec<f64>), FitError>, i32>;

// Largest element count of a caller array that can be a slice.
const MAX_ELEMENTS: usize = isize::MAX as usize / size_of::<f64>();

// Caller supplies a readable array of `n` doubles; null and oversize are checked here.
unsafe fn read_slice<'a>(pointer: *const f64, n: usize) -> Result<&'a [f64], i32> {
    if pointer.is_null() {
        return Err(RM_UNCERTAIN_NULL_POINTER);
    }
    if n > MAX_ELEMENTS {
        return Err(RM_UNCERTAIN_DIMENSION_MISMATCH);
    }
    // SAFETY: non-null, size checked; the caller guarantees alignment and readability.
    Ok(unsafe { core::slice::from_raw_parts(pointer, n) })
}

// Caller supplies a writable array of `n` doubles.
unsafe fn write_slice<'a>(pointer: *mut f64, n: usize) -> Result<&'a mut [f64], i32> {
    if pointer.is_null() {
        return Err(RM_UNCERTAIN_NULL_POINTER);
    }
    if n > MAX_ELEMENTS {
        return Err(RM_UNCERTAIN_DIMENSION_MISMATCH);
    }
    // SAFETY: non-null, size checked; the caller guarantees alignment and writability.
    Ok(unsafe { core::slice::from_raw_parts_mut(pointer, n) })
}

// Writes the results only after success, so an error leaves every output unchanged.
unsafe fn fit_emit(
    outcome: FitOutcome,
    params: *mut f64,
    cov: *mut f64,
    stats: *mut RmUncertainFitStats,
) -> i32 {
    match outcome {
        Ok(Ok((s, p, c))) => {
            // SAFETY: the callers checked these buffers for the lengths of `p` and `c`.
            unsafe { core::ptr::copy_nonoverlapping(p.as_ptr(), params, p.len()) };
            // SAFETY: as above, for the covariance buffer.
            unsafe { core::ptr::copy_nonoverlapping(c.as_ptr(), cov, c.len()) };
            // SAFETY: the callers checked that `stats` is non-null and writable.
            unsafe {
                stats.write(RmUncertainFitStats {
                    chi2: s.chi2,
                    dof: s.dof,
                    scale: s.scale,
                });
            }
            RM_UNCERTAIN_OK
        }
        Ok(Err(error)) => fit_status(error),
        Err(code) => code,
    }
}

macro_rules! fit_read {
    ($pointer:expr, $n:expr) => {
        // SAFETY: the caller meets the documented sizes; the helper checks null and size.
        match unsafe { read_slice($pointer, $n) } {
            Ok(value) => value,
            Err(status) => return status,
        }
    };
}

macro_rules! fit_write {
    ($pointer:expr, $n:expr) => {
        // SAFETY: the caller meets the documented sizes; the helper checks null and size.
        match unsafe { write_slice($pointer, $n) } {
            Ok(value) => value,
            Err(status) => return status,
        }
    };
}

/// Work length in doubles that the polynomial and linear-model fits need for `p` parameters.
/// # Safety
/// `out` must be null or aligned and writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_uncertain_fit_work_len_normal(p: usize, out: *mut usize) -> i32 {
    if out.is_null() {
        return RM_UNCERTAIN_NULL_POINTER;
    }
    let Some(len) = p.checked_mul(p).filter(|&l| l <= MAX_ELEMENTS) else {
        return RM_UNCERTAIN_DIMENSION_MISMATCH;
    };
    // SAFETY: out is non-null, aligned and writable.
    unsafe { out.write(len) };
    RM_UNCERTAIN_OK
}

/// Work length in doubles that the generalised least squares fit needs.
/// # Safety
/// `out` must be null or aligned and writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_uncertain_fit_work_len_gls(n: usize, p: usize, out: *mut usize) -> i32 {
    if out.is_null() {
        return RM_UNCERTAIN_NULL_POINTER;
    }
    let len = n
        .checked_mul(n)
        .and_then(|nn| nn.checked_add(n.checked_mul(p)?))
        .and_then(|s| s.checked_add(n))
        .and_then(|s| s.checked_add(p.checked_mul(p)?))
        .filter(|&l| l <= MAX_ELEMENTS);
    let Some(len) = len else {
        return RM_UNCERTAIN_DIMENSION_MISMATCH;
    };
    // SAFETY: out is non-null, aligned and writable.
    unsafe { out.write(len) };
    RM_UNCERTAIN_OK
}

/// Weighted straight-line fit `y = a + b x`; `params` has 2, `cov` has 4 (row-major) doubles.
/// `scale` nonzero multiplies `cov` by chi2 / dof. Errors leave all outputs unchanged.
/// # Safety
/// `x`, `y`, `sy` must be readable for `n` doubles; outputs writable for their sizes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_uncertain_fit_line_weighted(
    x: *const f64,
    y: *const f64,
    sy: *const f64,
    n: usize,
    scale: i32,
    params: *mut f64,
    cov: *mut f64,
    stats: *mut RmUncertainFitStats,
) -> i32 {
    let (x, y, sy) = (fit_read!(x, n), fit_read!(y, n), fit_read!(sy, n));
    if params.is_null() || cov.is_null() || stats.is_null() {
        return RM_UNCERTAIN_NULL_POINTER;
    }
    let outcome = guarded(|| {
        let (mut p, mut c) = ([0.0; 2], [0.0; 4]);
        fit::fit_line_weighted(x, y, sy, scale != 0, &mut p, &mut c)
            .map(|s| (s, p.to_vec(), c.to_vec()))
    });
    // SAFETY: outputs are non-null and sized by the contract.
    unsafe { fit_emit(outcome, params, cov, stats) }
}

/// Straight-line fit with uncertainty in both coordinates (York). `rho` may be null
/// (no correlation) or hold `n` correlations. Outputs as `rm_uncertain_fit_line_weighted`.
/// # Safety
/// Inputs readable for `n` doubles (`rho` null or `n`); outputs writable for their sizes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_uncertain_fit_line_york(
    x: *const f64,
    y: *const f64,
    sx: *const f64,
    sy: *const f64,
    rho: *const f64,
    n: usize,
    scale: i32,
    params: *mut f64,
    cov: *mut f64,
    stats: *mut RmUncertainFitStats,
) -> i32 {
    let (x, y, sx, sy, rho) = (
        fit_read!(x, n),
        fit_read!(y, n),
        fit_read!(sx, n),
        fit_read!(sy, n),
        if rho.is_null() {
            None
        } else {
            Some(fit_read!(rho, n))
        },
    );
    if params.is_null() || cov.is_null() || stats.is_null() {
        return RM_UNCERTAIN_NULL_POINTER;
    }
    let outcome = guarded(|| {
        let (mut p, mut c) = ([0.0; 2], [0.0; 4]);
        fit::fit_line_york(x, y, sx, sy, rho, scale != 0, &mut p, &mut c)
            .map(|s| (s, p.to_vec(), c.to_vec()))
    });
    // SAFETY: outputs are non-null and sized by the contract.
    unsafe { fit_emit(outcome, params, cov, stats) }
}

/// Result of `rm_uncertain_fit_line_bces`: the means and the intrinsic variance.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmUncertainBcesStats {
    /// Mean of `x`.
    pub mean_x: f64,
    /// Mean of `y`.
    pub mean_y: f64,
    /// Intrinsic variance in `y` squared; it can be negative.
    pub intrinsic_variance: f64,
}

/// Result of the scatter fits with a chi squared target.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmUncertainLineScatterFit {
    /// Standard deviation of the intrinsic scatter.
    pub intrinsic_sd: f64,
    /// Chi squared at this scatter.
    pub chi2: f64,
    /// Points minus 2.
    pub dof: usize,
}

/// Result of `rm_uncertain_fit_line_scatter_ml`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmUncertainLineScatterMlFit {
    /// Standard deviation of the intrinsic scatter.
    pub intrinsic_sd: f64,
    /// Variance of the intrinsic scatter.
    pub intrinsic_variance: f64,
    /// Standard deviation of the variance; NaN when Rust gives `None`.
    pub intrinsic_variance_sd: f64,
    /// Natural logarithm of the likelihood at the maximum.
    pub ln_likelihood: f64,
}

/// Options of `rm_uncertain_fit_line_bayes` (same fields as the Rust struct).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RmUncertainLineBayesOptions {
    /// Number of mixture components.
    pub components: usize,
    /// Sweeps dropped first.
    pub burn_in: usize,
    /// Sweeps kept.
    pub samples: usize,
    /// Keep every `thin`-th sweep.
    pub thin: usize,
    /// Seed of the generator.
    pub seed: u64,
}

/// Result of `rm_uncertain_fit_line_bayes`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmUncertainLineBayesFit {
    /// Posterior mean of the scatter standard deviation.
    pub scatter_mean: f64,
    /// Posterior standard deviation of the scatter standard deviation.
    pub scatter_sd: f64,
    /// Kept sweeps.
    pub samples: usize,
}

// Reads the five data arrays; `rho` may be null.
macro_rules! scatter_data {
    ($x:expr, $y:expr, $sx:expr, $sy:expr, $rho:expr, $n:expr) => {
        (
            fit_read!($x, $n),
            fit_read!($y, $n),
            fit_read!($sx, $n),
            fit_read!($sy, $n),
            if $rho.is_null() {
                None
            } else {
                Some(fit_read!($rho, $n))
            },
        )
    };
}

type ScatterFit<T> = Result<(T, [f64; 2], [f64; 4]), FitError>;

// Writes the two fit outputs and the result struct after success only.
unsafe fn scatter_emit<T: Copy>(
    outcome: Result<ScatterFit<T>, i32>,
    params: *mut f64,
    cov: *mut f64,
    out: *mut T,
) -> i32 {
    match outcome {
        Ok(Ok((r, p, c))) => {
            // SAFETY: the callers checked that params is non-null and holds 2 doubles.
            unsafe { core::ptr::copy_nonoverlapping(p.as_ptr(), params, 2) };
            // SAFETY: the callers checked that cov is non-null and holds 4 doubles.
            unsafe { core::ptr::copy_nonoverlapping(c.as_ptr(), cov, 4) };
            // SAFETY: the callers checked that out is non-null and writable.
            unsafe { out.write(r) };
            RM_UNCERTAIN_OK
        }
        Ok(Err(error)) => fit_status(error),
        Err(code) => code,
    }
}

/// BCES line fit. `line`: 0 Y on X, 1 X on Y, 2 bisector, 3 orthogonal (else status 2).
/// `rho` may be null. `params` has 2, `cov` 4 doubles. Errors leave outputs unchanged.
/// # Safety
/// Inputs readable for `n` doubles (`rho` null or `n`); outputs writable for their sizes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_uncertain_fit_line_bces(
    x: *const f64,
    y: *const f64,
    sx: *const f64,
    sy: *const f64,
    rho: *const f64,
    n: usize,
    line: i32,
    params: *mut f64,
    cov: *mut f64,
    stats: *mut RmUncertainBcesStats,
) -> i32 {
    let (x, y, sx, sy, rho) = scatter_data!(x, y, sx, sy, rho, n);
    if params.is_null() || cov.is_null() || stats.is_null() {
        return RM_UNCERTAIN_NULL_POINTER;
    }
    let line = match line {
        0 => line_scatter::BcesLine::YOnX,
        1 => line_scatter::BcesLine::XOnY,
        2 => line_scatter::BcesLine::Bisector,
        3 => line_scatter::BcesLine::Orthogonal,
        _ => return RM_UNCERTAIN_DIMENSION_MISMATCH,
    };
    let outcome = guarded(|| {
        let (mut p, mut c) = ([0.0; 2], [0.0; 4]);
        line_scatter::fit_line_bces(x, y, sx, sy, rho, line, &mut p, &mut c).map(|s| {
            (
                RmUncertainBcesStats {
                    mean_x: s.mean_x,
                    mean_y: s.mean_y,
                    intrinsic_variance: s.intrinsic_variance,
                },
                p,
                c,
            )
        })
    });
    // SAFETY: outputs are non-null and sized by the contract.
    unsafe { scatter_emit(outcome, params, cov, stats) }
}

/// Chi squared of the line `params` (2 doubles) with intrinsic scatter `intrinsic_sd`.
/// # Safety
/// Inputs readable for `n` doubles (`rho` null or `n`); `params` readable for 2; `out` writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_uncertain_line_chi2(
    x: *const f64,
    y: *const f64,
    sx: *const f64,
    sy: *const f64,
    rho: *const f64,
    n: usize,
    params: *const f64,
    intrinsic_sd: f64,
    out: *mut f64,
) -> i32 {
    let (x, y, sx, sy, rho) = scatter_data!(x, y, sx, sy, rho, n);
    let params = fit_read!(params, 2);
    if out.is_null() {
        return RM_UNCERTAIN_NULL_POINTER;
    }
    let &[slope, intercept] = params else {
        return RM_UNCERTAIN_NULL_POINTER;
    };
    let line = [slope, intercept];
    match guarded(|| line_scatter::line_chi2(x, y, sx, sy, rho, &line, intrinsic_sd)) {
        Ok(Ok(v)) => {
            // SAFETY: out is non-null and writable.
            unsafe { out.write(v) };
            RM_UNCERTAIN_OK
        }
        Ok(Err(error)) => fit_status(error),
        Err(code) => code,
    }
}

/// Natural logarithm of the likelihood of the line `params` with scatter `intrinsic_sd`.
/// # Safety
/// As `rm_uncertain_line_chi2`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_uncertain_line_ln_likelihood(
    x: *const f64,
    y: *const f64,
    sx: *const f64,
    sy: *const f64,
    rho: *const f64,
    n: usize,
    params: *const f64,
    intrinsic_sd: f64,
    out: *mut f64,
) -> i32 {
    let (x, y, sx, sy, rho) = scatter_data!(x, y, sx, sy, rho, n);
    let params = fit_read!(params, 2);
    if out.is_null() {
        return RM_UNCERTAIN_NULL_POINTER;
    }
    let &[slope, intercept] = params else {
        return RM_UNCERTAIN_NULL_POINTER;
    };
    let line = [slope, intercept];
    match guarded(|| line_scatter::line_ln_likelihood(x, y, sx, sy, rho, &line, intrinsic_sd)) {
        Ok(Ok(v)) => {
            // SAFETY: out is non-null and writable.
            unsafe { out.write(v) };
            RM_UNCERTAIN_OK
        }
        Ok(Err(error)) => fit_status(error),
        Err(code) => code,
    }
}

/// Line fit with the intrinsic scatter set so that chi squared per degree of freedom is 1.
/// # Safety
/// Inputs readable for `n` doubles (`rho` null or `n`); outputs writable for their sizes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_uncertain_fit_line_scatter(
    x: *const f64,
    y: *const f64,
    sx: *const f64,
    sy: *const f64,
    rho: *const f64,
    n: usize,
    params: *mut f64,
    cov: *mut f64,
    out: *mut RmUncertainLineScatterFit,
) -> i32 {
    let (x, y, sx, sy, rho) = scatter_data!(x, y, sx, sy, rho, n);
    if params.is_null() || cov.is_null() || out.is_null() {
        return RM_UNCERTAIN_NULL_POINTER;
    }
    let outcome = guarded(|| {
        let (mut p, mut c) = ([0.0; 2], [0.0; 4]);
        line_scatter::fit_line_scatter(x, y, sx, sy, rho, &mut p, &mut c).map(|s| {
            (
                RmUncertainLineScatterFit {
                    intrinsic_sd: s.intrinsic_sd,
                    chi2: s.chi2,
                    dof: s.dof,
                },
                p,
                c,
            )
        })
    });
    // SAFETY: outputs are non-null and sized by the contract.
    unsafe { scatter_emit(outcome, params, cov, out) }
}

/// Line fit with the intrinsic scatter set so that chi squared equals `target_chi2`.
/// # Safety
/// As `rm_uncertain_fit_line_scatter`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_uncertain_line_scatter_at_chi2(
    x: *const f64,
    y: *const f64,
    sx: *const f64,
    sy: *const f64,
    rho: *const f64,
    n: usize,
    target_chi2: f64,
    params: *mut f64,
    cov: *mut f64,
    out: *mut RmUncertainLineScatterFit,
) -> i32 {
    let (x, y, sx, sy, rho) = scatter_data!(x, y, sx, sy, rho, n);
    if params.is_null() || cov.is_null() || out.is_null() {
        return RM_UNCERTAIN_NULL_POINTER;
    }
    let outcome = guarded(|| {
        let (mut p, mut c) = ([0.0; 2], [0.0; 4]);
        line_scatter::line_scatter_at_chi2(x, y, sx, sy, rho, target_chi2, &mut p, &mut c).map(
            |s| {
                (
                    RmUncertainLineScatterFit {
                        intrinsic_sd: s.intrinsic_sd,
                        chi2: s.chi2,
                        dof: s.dof,
                    },
                    p,
                    c,
                )
            },
        )
    });
    // SAFETY: outputs are non-null and sized by the contract.
    unsafe { scatter_emit(outcome, params, cov, out) }
}

/// Maximum-likelihood line fit with intrinsic scatter.
/// # Safety
/// As `rm_uncertain_fit_line_scatter`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_uncertain_fit_line_scatter_ml(
    x: *const f64,
    y: *const f64,
    sx: *const f64,
    sy: *const f64,
    rho: *const f64,
    n: usize,
    params: *mut f64,
    cov: *mut f64,
    out: *mut RmUncertainLineScatterMlFit,
) -> i32 {
    let (x, y, sx, sy, rho) = scatter_data!(x, y, sx, sy, rho, n);
    if params.is_null() || cov.is_null() || out.is_null() {
        return RM_UNCERTAIN_NULL_POINTER;
    }
    let outcome = guarded(|| {
        let (mut p, mut c) = ([0.0; 2], [0.0; 4]);
        line_scatter::fit_line_scatter_ml(x, y, sx, sy, rho, &mut p, &mut c).map(|s| {
            (
                RmUncertainLineScatterMlFit {
                    intrinsic_sd: s.intrinsic_sd,
                    intrinsic_variance: s.intrinsic_variance,
                    intrinsic_variance_sd: s.intrinsic_variance_sd.unwrap_or(f64::NAN),
                    ln_likelihood: s.ln_likelihood,
                },
                p,
                c,
            )
        })
    });
    // SAFETY: outputs are non-null and sized by the contract.
    unsafe { scatter_emit(outcome, params, cov, out) }
}

/// Work length in doubles of `rm_uncertain_fit_line_bayes` for `n` points and `components`.
/// # Safety
/// `out` must be null or aligned and writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_uncertain_line_bayes_work_len(
    n: usize,
    components: usize,
    out: *mut usize,
) -> i32 {
    if out.is_null() {
        return RM_UNCERTAIN_NULL_POINTER;
    }
    let len = n
        .checked_mul(4)
        .and_then(|a| a.checked_add(components.checked_mul(7)?))
        .filter(|&l| l <= MAX_ELEMENTS);
    let Some(len) = len else {
        return RM_UNCERTAIN_DIMENSION_MISMATCH;
    };
    // SAFETY: out is non-null, aligned and writable.
    unsafe { out.write(len) };
    RM_UNCERTAIN_OK
}

/// Bayesian line fit with errors in both variables and upper limits. `rho` and `upper_limit`
/// (one byte per point, nonzero is an upper limit) may be null. `work` has `work_len` doubles
/// (at least `rm_uncertain_line_bayes_work_len`); `chain` may be null, else `chain_len`
/// doubles (at least 3 * samples). `params` has 2, `cov` 4 doubles.
/// # Safety
/// Inputs readable for `n` elements; outputs and buffers writable for their sizes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_uncertain_fit_line_bayes(
    x: *const f64,
    y: *const f64,
    sx: *const f64,
    sy: *const f64,
    rho: *const f64,
    upper_limit: *const u8,
    n: usize,
    options: *const RmUncertainLineBayesOptions,
    work: *mut f64,
    work_len: usize,
    chain: *mut f64,
    chain_len: usize,
    params: *mut f64,
    cov: *mut f64,
    out: *mut RmUncertainLineBayesFit,
) -> i32 {
    let (x, y, sx, sy, rho) = scatter_data!(x, y, sx, sy, rho, n);
    if options.is_null() || params.is_null() || cov.is_null() || out.is_null() {
        return RM_UNCERTAIN_NULL_POINTER;
    }
    let work = fit_write!(work, work_len);
    let chain = if chain.is_null() {
        None
    } else {
        Some(fit_write!(chain, chain_len))
    };
    let limits: Option<Vec<bool>> = if upper_limit.is_null() {
        None
    } else if n > MAX_ELEMENTS {
        return RM_UNCERTAIN_DIMENSION_MISMATCH;
    } else {
        // SAFETY: non-null; the caller guarantees `n` readable bytes.
        let bytes = unsafe { core::slice::from_raw_parts(upper_limit, n) };
        Some(bytes.iter().map(|&b| b != 0).collect())
    };
    // SAFETY: options is non-null; the caller guarantees an aligned readable struct.
    let o = unsafe { *options };
    let options = line_bayes::LineBayesOptions {
        components: o.components,
        burn_in: o.burn_in,
        samples: o.samples,
        thin: o.thin,
        seed: o.seed,
    };
    let outcome = guarded(|| {
        let data = line_bayes::LineBayesData {
            x,
            y,
            sx,
            sy,
            rho,
            upper_limit: limits.as_deref(),
        };
        let (mut p, mut c) = ([0.0; 2], [0.0; 4]);
        line_bayes::fit_line_bayes(&data, &options, work, chain, &mut p, &mut c).map(|s| {
            (
                RmUncertainLineBayesFit {
                    scatter_mean: s.scatter_mean,
                    scatter_sd: s.scatter_sd,
                    samples: s.samples,
                },
                p,
                c,
            )
        })
    });
    // SAFETY: outputs are non-null and sized by the contract.
    unsafe { scatter_emit(outcome, params, cov, out) }
}

/// Polynomial fit of `degree`: `params` has `degree + 1`, `cov` has `(degree + 1)^2` doubles,
/// `work` has `work_len` doubles (at least `rm_uncertain_fit_work_len_normal(degree + 1)`).
/// # Safety
/// Inputs readable for `n` doubles; outputs and `work` writable for their sizes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_uncertain_fit_polynomial(
    x: *const f64,
    y: *const f64,
    sy: *const f64,
    n: usize,
    degree: usize,
    scale: i32,
    params: *mut f64,
    cov: *mut f64,
    work: *mut f64,
    work_len: usize,
    stats: *mut RmUncertainFitStats,
) -> i32 {
    let Some(p) = degree.checked_add(1) else {
        return RM_UNCERTAIN_DIMENSION_MISMATCH;
    };
    let Some(pp) = p.checked_mul(p).filter(|&l| l <= MAX_ELEMENTS) else {
        return RM_UNCERTAIN_DIMENSION_MISMATCH;
    };
    let (x, y, sy, work) = (
        fit_read!(x, n),
        fit_read!(y, n),
        fit_read!(sy, n),
        fit_write!(work, work_len),
    );
    if params.is_null() || cov.is_null() || stats.is_null() {
        return RM_UNCERTAIN_NULL_POINTER;
    }
    let outcome = guarded(|| {
        let (mut pv, mut cv) = (vec![0.0; p], vec![0.0; pp]);
        fit::fit_polynomial(x, y, sy, degree, scale != 0, &mut pv, &mut cv, work)
            .map(|s| (s, pv, cv))
    });
    // SAFETY: outputs are non-null and sized by the contract.
    unsafe { fit_emit(outcome, params, cov, stats) }
}

/// Linear-model fit: `design` is row-major `n` by `p`; `params` has `p`, `cov` `p * p`,
/// `work` at least `rm_uncertain_fit_work_len_normal(p)` doubles.
/// # Safety
/// Inputs readable for their sizes; outputs and `work` writable for their sizes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_uncertain_fit_linear_model(
    design: *const f64,
    p: usize,
    y: *const f64,
    sy: *const f64,
    n: usize,
    scale: i32,
    params: *mut f64,
    cov: *mut f64,
    work: *mut f64,
    work_len: usize,
    stats: *mut RmUncertainFitStats,
) -> i32 {
    let (Some(np), Some(pp)) = (
        n.checked_mul(p).filter(|&l| l <= MAX_ELEMENTS),
        p.checked_mul(p).filter(|&l| l <= MAX_ELEMENTS),
    ) else {
        return RM_UNCERTAIN_DIMENSION_MISMATCH;
    };
    let (design, y, sy, work) = (
        fit_read!(design, np),
        fit_read!(y, n),
        fit_read!(sy, n),
        fit_write!(work, work_len),
    );
    if params.is_null() || cov.is_null() || stats.is_null() {
        return RM_UNCERTAIN_NULL_POINTER;
    }
    let outcome = guarded(|| {
        let (mut pv, mut cv) = (vec![0.0; p], vec![0.0; pp]);
        fit::fit_linear_model(design, p, y, sy, scale != 0, &mut pv, &mut cv, work)
            .map(|s| (s, pv, cv))
    });
    // SAFETY: outputs are non-null and sized by the contract.
    unsafe { fit_emit(outcome, params, cov, stats) }
}

/// Generalised least squares: `cov_y` is the row-major `n` by `n` data covariance;
/// `work` has at least `rm_uncertain_fit_work_len_gls(n, p)` doubles.
/// # Safety
/// Inputs readable for their sizes; outputs and `work` writable for their sizes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_uncertain_fit_gls(
    design: *const f64,
    p: usize,
    y: *const f64,
    cov_y: *const f64,
    n: usize,
    scale: i32,
    params: *mut f64,
    cov: *mut f64,
    work: *mut f64,
    work_len: usize,
    stats: *mut RmUncertainFitStats,
) -> i32 {
    let (Some(np), Some(nn), Some(pp)) = (
        n.checked_mul(p).filter(|&l| l <= MAX_ELEMENTS),
        n.checked_mul(n).filter(|&l| l <= MAX_ELEMENTS),
        p.checked_mul(p).filter(|&l| l <= MAX_ELEMENTS),
    ) else {
        return RM_UNCERTAIN_DIMENSION_MISMATCH;
    };
    let (design, y, cov_y, work) = (
        fit_read!(design, np),
        fit_read!(y, n),
        fit_read!(cov_y, nn),
        fit_write!(work, work_len),
    );
    if params.is_null() || cov.is_null() || stats.is_null() {
        return RM_UNCERTAIN_NULL_POINTER;
    }
    let outcome = guarded(|| {
        let (mut pv, mut cv) = (vec![0.0; p], vec![0.0; pp]);
        fit::fit_gls(design, p, y, cov_y, scale != 0, &mut pv, &mut cv, work).map(|s| (s, pv, cv))
    });
    // SAFETY: outputs are non-null and sized by the contract.
    unsafe { fit_emit(outcome, params, cov, stats) }
}

/// Predicts `a + b x` and its standard deviation from a line fit (`params` 2, `cov` 4 doubles).
/// # Safety
/// Inputs readable and outputs writable for one or two doubles as stated.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_uncertain_line_predict(
    params: *const f64,
    cov: *const f64,
    x: f64,
    value: *mut f64,
    std_dev: *mut f64,
) -> i32 {
    if params.is_null() || cov.is_null() || value.is_null() || std_dev.is_null() {
        return RM_UNCERTAIN_NULL_POINTER;
    }
    // SAFETY: non-null; the caller supplies 2 readable doubles for `params`.
    let line_params = unsafe { params.cast::<[f64; 2]>().read_unaligned() };
    // SAFETY: non-null; the caller supplies 4 readable doubles for `cov`.
    let line_cov = unsafe { cov.cast::<[f64; 4]>().read_unaligned() };
    match guarded(|| fit::line_predict(&line_params, &line_cov, x)) {
        Ok((v, s)) => {
            // SAFETY: outputs are non-null and writable.
            unsafe { value.write(v) };
            // SAFETY: as above.
            unsafe { std_dev.write(s) };
            RM_UNCERTAIN_OK
        }
        Err(status) => status,
    }
}

/// Turns `p` fitted parameters and their row-major covariance into `p` correlated handles.
/// Status codes as `rm_uncertain_correlated_values`. The caller frees each handle once.
/// # Safety
/// `params` readable for `p`, `cov` for `p * p` doubles; `out` writable for `p` pointers.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_uncertain_fit_parameters(
    params: *const f64,
    cov: *const f64,
    p: usize,
    out: *mut *mut RmUncertain,
) -> i32 {
    if out.is_null() {
        return RM_UNCERTAIN_NULL_POINTER;
    }
    let Some(pp) = p.checked_mul(p).filter(|&l| l <= MAX_ELEMENTS) else {
        return RM_UNCERTAIN_DIMENSION_MISMATCH;
    };
    let (params, cov) = (fit_read!(params, p), fit_read!(cov, pp));
    match guarded(|| fit::fit_parameters(params, cov)) {
        Ok(Ok(values)) => {
            for (i, value) in values.into_iter().enumerate() {
                let new_handle = handle(value);
                // SAFETY: out has p slots and i is less than p.
                let slot = unsafe { out.add(i) };
                // SAFETY: the slot is inside the caller's array and writable.
                unsafe { slot.write(new_handle) };
            }
            RM_UNCERTAIN_OK
        }
        Ok(Err(error)) => error_status(error),
        Err(status) => status,
    }
}

/// Options of the text functions; every field is an integer code (see the header).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RmUncertainFormatOptions {
    /// Significant digits of the uncertainty: 1, 2 or 3.
    pub digits: i32,
    /// 0 plus-minus, 1 plus-minus sign, 2 parenthesis, 3 LaTeX, 4 percent.
    pub style: i32,
    /// 0 auto, 1 never, 2 always, 3 engineering.
    pub exponent: i32,
    /// Nonzero writes a plus sign for values of 0 or more.
    pub always_sign: i32,
}

/// Result of a weighted mean.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmUncertainCombineResult {
    /// The combined value.
    pub mean: f64,
    /// Uncertainty from the input uncertainties alone.
    pub u_internal: f64,
    /// Chi squared of the inputs about the mean.
    pub chi2: f64,
    /// Degrees of freedom.
    pub dof: usize,
    /// Birge ratio.
    pub birge_ratio: f64,
    /// Uncertainty to quote.
    pub u_external: f64,
}

fn format_options(o: &RmUncertainFormatOptions) -> Result<FormatOptions, i32> {
    Ok(FormatOptions {
        digits: match o.digits {
            1 => Digits::One,
            2 => Digits::Two,
            3 => Digits::Three,
            _ => return Err(RM_UNCERTAIN_INVALID_OPTION),
        },
        style: match o.style {
            0 => Style::PlusMinus,
            1 => Style::PlusMinusSign,
            2 => Style::Parenthesis,
            3 => Style::Latex,
            4 => Style::Percent,
            _ => return Err(RM_UNCERTAIN_INVALID_OPTION),
        },
        exponent: match o.exponent {
            0 => Exponent::Auto,
            1 => Exponent::Never,
            2 => Exponent::Always,
            3 => Exponent::Engineering,
            _ => return Err(RM_UNCERTAIN_INVALID_OPTION),
        },
        always_sign: o.always_sign != 0,
    })
}

fn format_status(error: FormatError) -> i32 {
    match error {
        FormatError::NegativeUncertainty => RM_UNCERTAIN_FORMAT_NEGATIVE_UNCERTAINTY,
        _ => RM_UNCERTAIN_FORMAT_FAILED,
    }
}

// Copies `text` to the caller buffer when it and a NUL fit; always reports the length.
unsafe fn emit_text(text: &str, buf: *mut u8, cap: usize, needed: *mut usize) -> i32 {
    // SAFETY: needed is non-null and writable (checked by the caller).
    unsafe { needed.write(text.len()) };
    if text.len() < cap && !buf.is_null() {
        // SAFETY: buf has cap bytes, and text.len() + 1 <= cap.
        unsafe { core::ptr::copy_nonoverlapping(text.as_ptr(), buf, text.len()) };
        // SAFETY: the NUL goes at index text.len() < cap.
        let end = unsafe { buf.add(text.len()) };
        // SAFETY: end is inside the buffer.
        unsafe { end.write(0) };
    }
    RM_UNCERTAIN_OK
}

/// Writes `value` and `uncertainty` as UTF-8 text with a final NUL into `buf` (`cap` bytes).
/// `*needed` gets the text length without the NUL. The buffer is written only when
/// `*needed < cap`; otherwise call again with a buffer of `*needed + 1` bytes. `buf` may be null.
/// # Safety
/// `options` and `needed` must be readable and writable; `buf` null or writable for `cap` bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_uncertain_format(
    value: f64,
    uncertainty: f64,
    options: *const RmUncertainFormatOptions,
    buf: *mut u8,
    cap: usize,
    needed: *mut usize,
) -> i32 {
    if options.is_null() || needed.is_null() {
        return RM_UNCERTAIN_NULL_POINTER;
    }
    // SAFETY: non-null; the caller supplies a readable struct.
    let o = match format_options(unsafe { &*options }) {
        Ok(o) => o,
        Err(status) => return status,
    };
    match guarded(|| format::format_uncertain(value, uncertainty, &o)) {
        // SAFETY: needed is non-null; buf as documented.
        Ok(Ok(text)) => unsafe { emit_text(&text, buf, cap, needed) },
        Ok(Err(error)) => format_status(error),
        Err(status) => status,
    }
}

/// As `rm_uncertain_format` for `float` value and uncertainty.
/// # Safety
/// As `rm_uncertain_format`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_uncertain_format_f32(
    value: f32,
    uncertainty: f32,
    options: *const RmUncertainFormatOptions,
    buf: *mut u8,
    cap: usize,
    needed: *mut usize,
) -> i32 {
    if options.is_null() || needed.is_null() {
        return RM_UNCERTAIN_NULL_POINTER;
    }
    // SAFETY: non-null; the caller supplies a readable struct.
    let o = match format_options(unsafe { &*options }) {
        Ok(o) => o,
        Err(status) => return status,
    };
    match guarded(|| format::format_uncertain_f32(value, uncertainty, &o)) {
        // SAFETY: needed is non-null; buf as documented.
        Ok(Ok(text)) => unsafe { emit_text(&text, buf, cap, needed) },
        Ok(Err(error)) => format_status(error),
        Err(status) => status,
    }
}

/// Reads `len` bytes of UTF-8 text as a value with an uncertainty. On a parse error the status
/// is 21, `*err_kind` gets the kind (0 empty, 1 no digits, 2 two points, 3 bad exponent,
/// 4 missing parenthesis, 5 negative uncertainty, 6 unexpected character, 7 trailing text,
/// 8 too long, 9 invalid uncertainty) and `*err_pos` the byte position. `err_kind` and
/// `err_pos` may be null. Text that is not UTF-8 gives kind 6 at the first bad byte.
/// # Safety
/// `text` readable for `len` bytes; outputs writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_uncertain_parse(
    text: *const u8,
    len: usize,
    implied_last_digit: i32,
    value: *mut f64,
    uncertainty: *mut f64,
    err_kind: *mut i32,
    err_pos: *mut usize,
) -> i32 {
    if text.is_null() || value.is_null() || uncertainty.is_null() {
        return RM_UNCERTAIN_NULL_POINTER;
    }
    if len > isize::MAX as usize {
        return RM_UNCERTAIN_DIMENSION_MISMATCH;
    }
    // SAFETY: non-null, size checked; the caller guarantees readability.
    let bytes = unsafe { core::slice::from_raw_parts(text, len) };
    let o = ParseOptions {
        implied_last_digit: implied_last_digit != 0,
    };
    let outcome = guarded(|| match core::str::from_utf8(bytes) {
        Ok(s) => format::parse_uncertain(s, &o),
        Err(e) => Err(ParseError {
            kind: ParseErrorKind::UnexpectedChar,
            pos: e.valid_up_to(),
        }),
    });
    match outcome {
        Ok(Ok((v, u))) => {
            // SAFETY: outputs are non-null and writable.
            unsafe { value.write(v) };
            // SAFETY: as above.
            unsafe { uncertainty.write(u) };
            RM_UNCERTAIN_OK
        }
        Ok(Err(error)) => {
            let kind = match error.kind {
                ParseErrorKind::Empty => 0,
                ParseErrorKind::NoDigits => 1,
                ParseErrorKind::TwoDecimalPoints => 2,
                ParseErrorKind::BadExponent => 3,
                ParseErrorKind::MissingCloseParen => 4,
                ParseErrorKind::NegativeUncertainty => 5,
                ParseErrorKind::UnexpectedChar => 6,
                ParseErrorKind::TrailingText => 7,
                ParseErrorKind::TooLong => 8,
                ParseErrorKind::InvalidUncertainty => 9,
            };
            if !err_kind.is_null() {
                // SAFETY: non-null and writable.
                unsafe { err_kind.write(kind) };
            }
            if !err_pos.is_null() {
                // SAFETY: non-null and writable.
                unsafe { err_pos.write(error.pos) };
            }
            RM_UNCERTAIN_PARSE_ERROR
        }
        Err(status) => status,
    }
}

fn combine_status(error: CombineError) -> i32 {
    match error {
        CombineError::Empty => RM_UNCERTAIN_COMBINE_EMPTY,
        CombineError::DimensionMismatch => RM_UNCERTAIN_DIMENSION_MISMATCH,
        CombineError::NonFinite => RM_UNCERTAIN_COMBINE_NON_FINITE,
        CombineError::InvalidUncertainty => RM_UNCERTAIN_COMBINE_INVALID_UNCERTAINTY,
        CombineError::NotPositiveDefinite => RM_UNCERTAIN_COMBINE_NOT_POSITIVE_DEFINITE,
        CombineError::WorkTooSmall => RM_UNCERTAIN_COMBINE_WORK_TOO_SMALL,
        _ => RM_UNCERTAIN_UNKNOWN_ERROR,
    }
}

fn combine_out(r: CombineResult) -> RmUncertainCombineResult {
    RmUncertainCombineResult {
        mean: r.mean,
        u_internal: r.u_internal,
        chi2: r.chi2,
        dof: r.dof,
        birge_ratio: r.birge_ratio,
        u_external: r.u_external,
    }
}

unsafe fn combine_emit(
    outcome: Result<Result<CombineResult, CombineError>, i32>,
    out: *mut RmUncertainCombineResult,
) -> i32 {
    match outcome {
        Ok(Ok(r)) => {
            // SAFETY: out is non-null and writable (checked by the callers).
            unsafe { out.write(combine_out(r)) };
            RM_UNCERTAIN_OK
        }
        Ok(Err(error)) => combine_status(error),
        Err(status) => status,
    }
}

/// Inverse-variance weighted mean of `n` values with standard deviations `u`.
/// The quoted uncertainty is `u_internal * birge_ratio`. Errors leave `out` unchanged.
/// # Safety
/// `values` and `u` readable for `n` doubles; `out` writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_uncertain_weighted_mean(
    values: *const f64,
    u: *const f64,
    n: usize,
    out: *mut RmUncertainCombineResult,
) -> i32 {
    let (values, u) = (fit_read!(values, n), fit_read!(u, n));
    if out.is_null() {
        return RM_UNCERTAIN_NULL_POINTER;
    }
    // SAFETY: out is non-null and writable.
    unsafe { combine_emit(guarded(|| combine::weighted_mean(values, u)), out) }
}

/// As `rm_uncertain_weighted_mean`, with the quoted uncertainty `u_internal * max(1, birge_ratio)`.
/// # Safety
/// As `rm_uncertain_weighted_mean`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_uncertain_weighted_mean_scaled(
    values: *const f64,
    u: *const f64,
    n: usize,
    out: *mut RmUncertainCombineResult,
) -> i32 {
    let (values, u) = (fit_read!(values, n), fit_read!(u, n));
    if out.is_null() {
        return RM_UNCERTAIN_NULL_POINTER;
    }
    // SAFETY: out is non-null and writable.
    unsafe { combine_emit(guarded(|| combine::weighted_mean_scaled(values, u)), out) }
}

/// Work length in doubles of `rm_uncertain_weighted_mean_correlated`: `n*n + 2*n`.
/// # Safety
/// `out` must be null or aligned and writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_uncertain_combine_work_len(n: usize, out: *mut usize) -> i32 {
    if out.is_null() {
        return RM_UNCERTAIN_NULL_POINTER;
    }
    let Some(len) = n
        .checked_mul(n)
        .and_then(|s| s.checked_add(n.checked_mul(2)?))
        .filter(|&l| l <= MAX_ELEMENTS)
    else {
        return RM_UNCERTAIN_DIMENSION_MISMATCH;
    };
    // SAFETY: out is non-null and writable.
    unsafe { out.write(len) };
    RM_UNCERTAIN_OK
}

/// Weighted mean of `n` values with the row-major `n*n` covariance matrix `cov`.
/// `work` has `work_len` doubles (at least `n*n + 2*n`).
/// # Safety
/// Inputs readable and `work` writable for the stated sizes; `out` writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_uncertain_weighted_mean_correlated(
    values: *const f64,
    cov: *const f64,
    n: usize,
    work: *mut f64,
    work_len: usize,
    out: *mut RmUncertainCombineResult,
) -> i32 {
    let Some(nn) = n.checked_mul(n).filter(|&l| l <= MAX_ELEMENTS) else {
        return RM_UNCERTAIN_DIMENSION_MISMATCH;
    };
    let (values, cov) = (fit_read!(values, n), fit_read!(cov, nn));
    let work = fit_write!(work, work_len);
    if out.is_null() {
        return RM_UNCERTAIN_NULL_POINTER;
    }
    // SAFETY: out is non-null and writable.
    unsafe {
        combine_emit(
            guarded(|| combine::weighted_mean_correlated(values, cov, work)),
            out,
        )
    }
}

/// Weights of the inverse-variance mean (`weights[i]` sums to 1), `n` doubles.
/// # Safety
/// `u` readable and `weights` writable for `n` doubles.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_uncertain_weights_of_mean(
    u: *const f64,
    n: usize,
    weights: *mut f64,
) -> i32 {
    let u = fit_read!(u, n);
    let w = fit_write!(weights, n);
    match guarded(|| combine::weights_of_mean(u, w)) {
        Ok(Ok(())) => RM_UNCERTAIN_OK,
        Ok(Err(error)) => combine_status(error),
        Err(status) => status,
    }
}

/// Writes 1 to `*agrees` when `|a - b| <= k * sigma` of the difference, else 0.
/// # Safety
/// `agrees` must be writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_uncertain_agrees_within(
    a: f64,
    u_a: f64,
    b: f64,
    u_b: f64,
    correlation: f64,
    k: f64,
    agrees: *mut i32,
) -> i32 {
    if agrees.is_null() {
        return RM_UNCERTAIN_NULL_POINTER;
    }
    match guarded(|| combine::agrees_within(a, u_a, b, u_b, correlation, k)) {
        Ok(Ok(yes)) => {
            // SAFETY: agrees is non-null and writable.
            unsafe { agrees.write(i32::from(yes)) };
            RM_UNCERTAIN_OK
        }
        Ok(Err(error)) => combine_status(error),
        Err(status) => status,
    }
}

/// Weighted mean of `n` handles (first-order propagation). `out` gets a new handle and
/// `stats` (may be null) the statistics. The caller frees the handle once.
/// # Safety
/// `values` readable for `n` live handles; outputs writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_uncertain_weighted_mean_of(
    values: *const *const RmUncertain,
    n: usize,
    out: *mut *mut RmUncertain,
    stats: *mut RmUncertainCombineResult,
) -> i32 {
    if values.is_null() || out.is_null() {
        return RM_UNCERTAIN_NULL_POINTER;
    }
    if n > MAX_ELEMENTS {
        return RM_UNCERTAIN_DIMENSION_MISMATCH;
    }
    // SAFETY: non-null; the caller supplies n readable pointers.
    let pointers = unsafe { core::slice::from_raw_parts(values, n) };
    if pointers.iter().any(|p| p.is_null()) {
        return RM_UNCERTAIN_NULL_POINTER;
    }
    let outcome = guarded(|| {
        // SAFETY: each pointer is a live handle.
        let list: Vec<Uncertain> = pointers
            .iter()
            .map(|p| unsafe { (**p).0.clone() })
            .collect();
        combine::weighted_mean_of(&list)
    });
    match outcome {
        Ok(Ok((value, r))) => {
            // SAFETY: out is non-null and writable.
            unsafe { out.write(handle(value)) };
            if !stats.is_null() {
                // SAFETY: stats is non-null and writable.
                unsafe { stats.write(combine_out(r)) };
            }
            RM_UNCERTAIN_OK
        }
        Ok(Err(error)) => combine_status(error),
        Err(code) => code,
    }
}

const CORE_VERSION: &CStr = c"0.1.2";

/// Returns immutable, NUL-terminated core version text valid for the library's lifetime.
#[unsafe(no_mangle)]
pub extern "C" fn rm_uncertain_version() -> *const c_char {
    CORE_VERSION.as_ptr()
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::{
        rm_uncertain_nominal as nominal, rm_uncertain_std_dev as deviation,
        rm_uncertain_variance as variance,
    };
    use core::ptr::{null, null_mut};

    // Each invocation supplies live handles; the macro provides writable output.
    macro_rules! call {
        ($op:ident($($arg:expr),*)) => {{
            let mut out = Default::default();
            // SAFETY: tests supply valid inputs, and out is a writable local.
            assert_eq!(unsafe { $op($($arg,)* &mut out) }, 0);
            out
        }};
    }
    #[derive(Debug)]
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
            call!(nominal(x.0)),
            call!(deviation(x.0)),
            call!(variance(x.0)),
        ]
    }
    unsafe extern "C" fn linear(x: *const f64, n: usize, user_data: *mut c_void) -> f64 {
        assert_eq!(n, 3);
        // SAFETY: tests pass three doubles and a writable, exclusively used counter.
        unsafe { *user_data.cast::<usize>() += 1 };
        // SAFETY: tests pass three readable doubles.
        let x = unsafe { core::slice::from_raw_parts(x, n) };
        3.0 * x[0] - 2.0 * x[1] + 0.5 * x[2] + 1.0
    }

    fn mc_sentinel() -> RmUncertainMcResult {
        RmUncertainMcResult {
            mean: 1.0,
            std_dev: 2.0,
            low: 3.0,
            high: 4.0,
            samples: 5,
        }
    }

    #[test]
    fn monte_carlo_matches_core_bits_and_counts_calls() {
        let a = new(2.0, 0.3);
        let nominals = [1.0, -0.5];
        let cov = [0.04, 0.012, 0.012, 0.09];
        let mut bc = [null_mut(); 2];
        // SAFETY: input arrays and output slots have the required extents.
        assert_eq!(
            // SAFETY: the nominal/covariance arrays and output slots have extents 2, 4 and 2.
            unsafe {
                rm_uncertain_correlated_values(nominals.as_ptr(), cov.as_ptr(), 2, bc.as_mut_ptr())
            },
            0
        );
        let bc = bc.map(Handle);
        let inputs = [a.0, bc[0].0, bc[1].0];
        let core_bc = ricemath_uncertain::correlated_values(
            &nominals,
            &[cov[..2].to_vec(), cov[2..].to_vec()],
        )
        .unwrap();
        let core_inputs = [
            Uncertain::new(2.0, 0.3).unwrap(),
            core_bc[0].clone(),
            core_bc[1].clone(),
        ];
        let expected = monte_carlo(
            &core_inputs,
            |v| 3.0 * v[0] - 2.0 * v[1] + 0.5 * v[2] + 1.0,
            2000,
            20_261_129,
        );
        let mut count = 0usize;
        let mut out = mc_sentinel();
        // SAFETY: handles remain live, and callback data and result are writable locals.
        unsafe {
            assert_eq!(
                rm_uncertain_monte_carlo(
                    inputs.as_ptr(),
                    3,
                    Some(linear),
                    (&raw mut count).cast(),
                    2000,
                    20_261_129,
                    &raw mut out
                ),
                0
            );
        }
        assert_eq!(
            [out.mean, out.std_dev, out.low, out.high].map(f64::to_bits),
            [expected.mean, expected.std_dev, expected.low, expected.high].map(f64::to_bits)
        );
        assert_eq!(out.samples, expected.samples);
        assert_eq!(count, 2000);
        count = 0;
        // SAFETY: same valid arguments; zero samples must skip the callback.
        unsafe {
            assert_eq!(
                rm_uncertain_monte_carlo(
                    inputs.as_ptr(),
                    3,
                    Some(linear),
                    (&raw mut count).cast(),
                    0,
                    20_261_129,
                    &raw mut out
                ),
                0
            );
        }
        assert_eq!(out.samples, 0);
        assert!(
            [out.mean, out.std_dev, out.low, out.high]
                .iter()
                .all(|x| x.is_nan())
        );
        assert_eq!(count, 0);
    }

    #[test]
    fn monte_carlo_nulls_and_oversized_input_preserve_output() {
        let a = new(2.0, 0.3);
        let inputs = [a.0, null_mut(), a.0];
        let mut out = mc_sentinel();
        let mut count = 0usize;
        let data = (&raw mut count).cast();
        // SAFETY: nulls and oversized dimensions must be rejected before use;
        // the null element prevents invoking the callback for n=3.
        for n in [0, 3, usize::MAX] {
            assert_eq!(
                // SAFETY: nulls, null handles and oversized n are rejected before access; other pointers are live locals.
                unsafe {
                    rm_uncertain_monte_carlo(null(), n, Some(linear), data, 1, 7, &raw mut out)
                },
                5
            );
            assert_eq!(
                // SAFETY: nulls, null handles and oversized n are rejected before access; other pointers are live locals.
                unsafe {
                    rm_uncertain_monte_carlo(inputs.as_ptr(), n, None, data, 1, 7, &raw mut out)
                },
                5
            );
            assert_eq!(
                // SAFETY: nulls, null handles and oversized n are rejected before access; other pointers are live locals.
                unsafe {
                    rm_uncertain_monte_carlo(
                        inputs.as_ptr(),
                        n,
                        Some(linear),
                        data,
                        1,
                        7,
                        null_mut(),
                    )
                },
                5
            );
            assert_eq!(out, mc_sentinel());
        }
        assert_eq!(
            // SAFETY: nulls, null handles and oversized n are rejected before access; other pointers are live locals.
            unsafe {
                rm_uncertain_monte_carlo(inputs.as_ptr(), 3, Some(linear), data, 1, 7, &raw mut out)
            },
            5
        );
        assert_eq!(out, mc_sentinel());
        let oversized = isize::MAX as usize / size_of::<*mut RmUncertain>() + 1;
        assert_eq!(
            // SAFETY: nulls, null handles and oversized n are rejected before access; other pointers are live locals.
            unsafe {
                rm_uncertain_monte_carlo(
                    inputs.as_ptr(),
                    oversized,
                    Some(linear),
                    data,
                    1,
                    7,
                    &raw mut out,
                )
            },
            2
        );
        assert_eq!(out, mc_sentinel());
        assert_eq!(count, 0);
    }

    type Scalar = unsafe extern "C" fn(*const RmUncertain, f64, *mut *mut RmUncertain) -> i32;
    type CoreBinary = fn(&Uncertain, &Uncertain) -> Uncertain;
    type Binary =
        unsafe extern "C" fn(*const RmUncertain, *const RmUncertain, *mut *mut RmUncertain) -> i32;
    const BINARY: [Binary; 4] = [
        rm_uncertain_add,
        rm_uncertain_sub,
        rm_uncertain_mul,
        rm_uncertain_div,
    ];

    type Unary = unsafe extern "C" fn(*const RmUncertain, *mut *mut RmUncertain) -> i32;
    type UnaryCase = (Unary, fn(&Uncertain) -> Uncertain, f64, f64, f64);
    const MATH: [UnaryCase; 25] = [
        (rm_uncertain_exp, Uncertain::exp, 0.0, 1.0, 0.5),
        (rm_uncertain_exp2, Uncertain::exp2, 0.0, 1.0, 0.5),
        (rm_uncertain_exp_m1, Uncertain::exp_m1, 0.0, 0.0, 0.5),
        (rm_uncertain_ln, Uncertain::ln, 1.0, 0.0, 0.5),
        (rm_uncertain_ln_1p, Uncertain::ln_1p, 0.0, 0.0, 0.5),
        (rm_uncertain_log10, Uncertain::log10, 1.0, 0.0, 0.5),
        (rm_uncertain_log2, Uncertain::log2, 1.0, 0.0, 0.5),
        (rm_uncertain_sqrt, Uncertain::sqrt, 1.0, 1.0, 0.5),
        (rm_uncertain_cbrt, Uncertain::cbrt, 1.0, 1.0, 0.5),
        (rm_uncertain_sin, Uncertain::sin, 0.0, 0.0, 0.5),
        (rm_uncertain_cos, Uncertain::cos, 0.0, 1.0, 0.5),
        (rm_uncertain_tan, Uncertain::tan, 0.0, 0.0, 0.5),
        (rm_uncertain_asin, Uncertain::asin, 0.0, 0.0, 0.5),
        (rm_uncertain_acos, Uncertain::acos, 1.0, 0.0, 0.5),
        (rm_uncertain_atan, Uncertain::atan, 0.0, 0.0, 0.5),
        (rm_uncertain_sinh, Uncertain::sinh, 0.0, 0.0, 0.5),
        (rm_uncertain_cosh, Uncertain::cosh, 0.0, 1.0, 0.5),
        (rm_uncertain_tanh, Uncertain::tanh, 0.0, 0.0, 0.5),
        (rm_uncertain_asinh, Uncertain::asinh, 0.0, 0.0, 0.5),
        (rm_uncertain_acosh, Uncertain::acosh, 1.0, 0.0, 1.5),
        (rm_uncertain_atanh, Uncertain::atanh, 0.0, 0.0, 0.5),
        (rm_uncertain_abs, Uncertain::abs, -1.0, 1.0, 0.5),
        (rm_uncertain_erf, ricemath_uncertain::erf, 0.0, 0.0, 0.5),
        (rm_uncertain_erfc, ricemath_uncertain::erfc, 0.0, 1.0, 0.5),
        (rm_uncertain_gamma, ricemath_uncertain::gamma, 1.0, 1.0, 0.5),
    ];

    fn matches_core(actual: &Handle, expected: &Uncertain) {
        assert_eq!(
            values(actual).map(f64::to_bits),
            [expected.nominal(), expected.std_dev(), expected.variance()].map(f64::to_bits)
        );
    }

    #[test]
    fn unary_math_matches_core_identities_and_null_contract() {
        for (op, core, point, expected, input) in MATH {
            let x = new(input, 0.1);
            matches_core(
                &Handle(call!(op(x.0))),
                &core(&Uncertain::new(input, 0.1).unwrap()),
            );
            let x = exact(point);
            assert_eq!(values(&Handle(call!(op(x.0)))), [expected, 0.0, 0.0]);
            let mut out = x.0;
            // SAFETY: x is live and out is writable; nulls test rejection.
            assert_eq!(unsafe { op(null(), &raw mut out) }, 5);
            assert_eq!(out, x.0);
            // SAFETY: x is live; null output is rejected before writing.
            assert_eq!(unsafe { op(x.0, null_mut()) }, 5);
        }
        let zero = new(0.0, 0.1);
        let result = Handle(call!(rm_uncertain_sqrt(zero.0)));
        assert_eq!(call!(nominal(result.0)), 0.0);
        assert!(call!(deviation(result.0)).is_nan());
    }

    #[test]
    fn scalar_math_matches_core_identities_and_null_contract() {
        let x = new(0.5, 0.1);
        let core = Uncertain::new(0.5, 0.1).unwrap();
        let operations: [(Scalar, Uncertain, f64); 2] = [
            (rm_uncertain_log, core.log(2.0), 0.0),
            (rm_uncertain_powf, core.powf(2.0), 1.0),
        ];
        for (op, expected, identity) in operations {
            matches_core(&Handle(call!(op(x.0, 2.0))), &expected);
            let one = exact(1.0);
            assert_eq!(values(&Handle(call!(op(one.0, 2.0)))), [identity, 0.0, 0.0]);
            let mut out = x.0;
            // SAFETY: x is live and out is writable; nulls test rejection.
            assert_eq!(unsafe { op(null(), 2.0, &raw mut out) }, 5);
            assert_eq!(out, x.0);
            // SAFETY: x is live; null input or output is rejected before access.
            assert_eq!(unsafe { op(x.0, 2.0, null_mut()) }, 5);
        }
        matches_core(&Handle(call!(rm_uncertain_powi(x.0, -2))), &core.powi(-2));
        assert_eq!(
            values(&Handle(call!(rm_uncertain_powi(x.0, 0)))),
            [1.0, 0.0, 0.0]
        );
        let mut out = x.0;
        // SAFETY: x is live and out is writable; nulls test rejection.
        assert_eq!(unsafe { rm_uncertain_powi(null(), 2, &raw mut out) }, 5);
        assert_eq!(out, x.0);
        // SAFETY: x is live; null input or output is rejected before access.
        assert_eq!(unsafe { rm_uncertain_powi(x.0, 2, null_mut()) }, 5);
    }

    #[test]
    fn binary_math_matches_core_identities_and_null_contract() {
        let (x, y) = (new(0.5, 0.1), new(2.0, 0.2));
        let (a, b) = (
            Uncertain::new(0.5, 0.1).unwrap(),
            Uncertain::new(2.0, 0.2).unwrap(),
        );
        let operations: [(Binary, CoreBinary, f64, f64); 3] = [
            (rm_uncertain_pow, Uncertain::pow, 1.0, 1.0),
            (rm_uncertain_atan2, Uncertain::atan2, 0.0, 0.0),
            (rm_uncertain_hypot, Uncertain::hypot, 0.0, 1.0),
        ];
        for (op, core, point, expected) in operations {
            matches_core(&Handle(call!(op(x.0, y.0))), &core(&a, &b));
            matches_core(&Handle(call!(op(x.0, x.0))), &core(&a, &a));
            let (left, right) = (exact(point), exact(1.0));
            assert_eq!(
                values(&Handle(call!(op(left.0, right.0)))),
                [expected, 0.0, 0.0]
            );
            let mut out = x.0;
            // SAFETY: handles are live and out writable; nulls test rejection.
            assert_eq!(unsafe { op(null(), y.0, &raw mut out) }, 5);
            assert_eq!(out, x.0);
            // SAFETY: non-null handles are live, out is writable; null arguments are rejected.
            assert_eq!(unsafe { op(x.0, null(), &raw mut out) }, 5);
            assert_eq!(out, x.0);
            // SAFETY: non-null handles are live, out is writable; null arguments are rejected.
            assert_eq!(unsafe { op(x.0, y.0, null_mut()) }, 5);
        }
    }

    #[test]
    fn covariance_matrix_matches_core_bits_and_symmetry() {
        let (x, y) = (new(3.0, 0.4), new(2.0, 0.3));
        let z = Handle(call!(rm_uncertain_mul(x.0, y.0)));
        let handles = [x.0, y.0, z.0];
        let (a, b) = (
            Uncertain::new(3.0, 0.4).unwrap(),
            Uncertain::new(2.0, 0.3).unwrap(),
        );
        let product = &a * &b;
        let expected = covariance_matrix(&[a, b, product]);
        let mut out = [123.0; 9];
        // SAFETY: all three handles are live; out has nine writable entries.
        assert_eq!(
            // SAFETY: all three handles are live and out contains nine writable entries.
            unsafe { rm_uncertain_covariance_matrix(handles.as_ptr(), 3, out.as_mut_ptr()) },
            0
        );
        for i in 0..3 {
            for j in 0..3 {
                assert_eq!(out[i * 3 + j].to_bits(), expected[i][j].to_bits());
                assert_eq!(out[i * 3 + j].to_bits(), out[j * 3 + i].to_bits());
            }
        }
    }

    #[test]
    fn covariance_matrix_errors_empty_and_overflow_preserve_outputs() {
        let x = new(3.0, 0.4);
        let handles = [x.0, null_mut()];
        let mut out = [123.0; 4];
        // SAFETY: nulls and oversized dimensions are rejected before access;
        // otherwise arrays have the required extents, and x remains live.
        for n in [0, 2, usize::MAX] {
            assert_eq!(
                // SAFETY: nulls and oversized n are rejected before access; n=2 has two slots and n=0 accesses none.
                unsafe { rm_uncertain_covariance_matrix(null(), n, out.as_mut_ptr()) },
                5
            );
            assert_eq!(
                // SAFETY: nulls and oversized n are rejected before access; n=2 has two slots and n=0 accesses none.
                unsafe { rm_uncertain_covariance_matrix(handles.as_ptr(), n, null_mut()) },
                5
            );
            assert_eq!(out, [123.0; 4]);
        }
        assert_eq!(
            // SAFETY: nulls and oversized n are rejected before access; n=2 has two slots and n=0 accesses none.
            unsafe { rm_uncertain_covariance_matrix(handles.as_ptr(), 2, out.as_mut_ptr()) },
            5
        );
        assert_eq!(out, [123.0; 4]);
        for n in [usize::MAX, 1usize << (usize::BITS / 2 - 1)] {
            assert_eq!(
                // SAFETY: nulls and oversized n are rejected before access; n=2 has two slots and n=0 accesses none.
                unsafe { rm_uncertain_covariance_matrix(handles.as_ptr(), n, out.as_mut_ptr()) },
                2
            );
            assert_eq!(out, [123.0; 4]);
        }
        assert_eq!(
            // SAFETY: nulls and oversized n are rejected before access; n=2 has two slots and n=0 accesses none.
            unsafe { rm_uncertain_covariance_matrix(handles.as_ptr(), 0, out.as_mut_ptr()) },
            0
        );
        assert_eq!(out, [123.0; 4]);
    }

    #[test]
    fn correlated_inputs_match_core_and_analytic_covariance() {
        let nominals = [1.0, 2.0];
        let cov = [0.04, 0.01, 0.01, 0.09];
        let mut out = [null_mut(); 2];
        // SAFETY: inputs contain 2 and 4 entries; out has 2 writable slots.
        assert_eq!(
            // SAFETY: nominals, covariance and out have extents 2, 4 and 2.
            unsafe {
                rm_uncertain_correlated_values(nominals.as_ptr(), cov.as_ptr(), 2, out.as_mut_ptr())
            },
            0
        );
        let handles = out.map(Handle);
        let core = ricemath_uncertain::correlated_values(
            &nominals,
            &[cov[..2].to_vec(), cov[2..].to_vec()],
        )
        .unwrap();
        for i in 0..2 {
            matches_core(&handles[i], &core[i]);
            for j in 0..2 {
                assert_eq!(
                    call!(rm_uncertain_covariance(handles[i].0, handles[j].0)).to_bits(),
                    covariance(&core[i], &core[j]).to_bits()
                );
            }
        }
        let cov = [1.0, 0.5, 0.5, 1.25];
        // SAFETY: the same valid array extents apply to this analytic case.
        assert_eq!(
            // SAFETY: nominals, covariance and out have extents 2, 4 and 2.
            unsafe {
                rm_uncertain_correlated_values(nominals.as_ptr(), cov.as_ptr(), 2, out.as_mut_ptr())
            },
            0
        );
        let handles = out.map(Handle);
        assert_eq!(
            call!(rm_uncertain_covariance(handles[0].0, handles[1].0)),
            0.5
        );
        assert_eq!(call!(variance(handles[1].0)), 1.25);
    }

    #[test]
    fn correlated_errors_empty_and_overflow_preserve_outputs() {
        let x = exact(7.0);
        let nominals = [1.0, 2.0];
        let mut out = [x.0; 2];
        // SAFETY: arrays have the required extents for n=2; null and oversized
        // dimensions must be rejected before reading; n=0 reads no entries.
        for (cov, status) in [
            ([1.0, 0.5, 0.0, 1.0], 4),
            ([1.0, 2.0, 2.0, 1.0], 8),
            ([1.0, f64::NAN, f64::NAN, 1.0], 3),
        ] {
            assert_eq!(
                // SAFETY: n=2 has valid array extents; nulls and oversized n are rejected first and n=0 accesses none.
                unsafe {
                    rm_uncertain_correlated_values(
                        nominals.as_ptr(),
                        cov.as_ptr(),
                        2,
                        out.as_mut_ptr(),
                    )
                },
                status
            );
            assert_eq!(out, [x.0; 2]);
        }
        for n in [0, 2] {
            assert_eq!(
                // SAFETY: n=2 has valid array extents; nulls and oversized n are rejected first and n=0 accesses none.
                unsafe {
                    rm_uncertain_correlated_values(null(), nominals.as_ptr(), n, out.as_mut_ptr())
                },
                5
            );
            assert_eq!(
                // SAFETY: n=2 has valid array extents; nulls and oversized n are rejected first and n=0 accesses none.
                unsafe {
                    rm_uncertain_correlated_values(nominals.as_ptr(), null(), n, out.as_mut_ptr())
                },
                5
            );
            assert_eq!(
                // SAFETY: n=2 has valid array extents; nulls and oversized n are rejected first and n=0 accesses none.
                unsafe {
                    rm_uncertain_correlated_values(
                        nominals.as_ptr(),
                        nominals.as_ptr(),
                        n,
                        null_mut(),
                    )
                },
                5
            );
            assert_eq!(out, [x.0; 2]);
        }
        assert_eq!(
            // SAFETY: n=2 has valid array extents; nulls and oversized n are rejected first and n=0 accesses none.
            unsafe {
                rm_uncertain_correlated_values(
                    nominals.as_ptr(),
                    nominals.as_ptr(),
                    usize::MAX,
                    out.as_mut_ptr(),
                )
            },
            2
        );
        assert_eq!(out, [x.0; 2]);
        assert_eq!(
            // SAFETY: n=2 has valid array extents; nulls and oversized n are rejected first and n=0 accesses none.
            unsafe {
                rm_uncertain_correlated_values(
                    nominals.as_ptr(),
                    nominals.as_ptr(),
                    0,
                    out.as_mut_ptr(),
                )
            },
            0
        );
        assert_eq!(out, [x.0; 2]);
    }

    #[test]
    fn arithmetic_matches_core_and_analytic_results() {
        let (x, y) = (new(3.0, 0.4), new(2.0, 0.3));
        let a = Uncertain::new(3.0, 0.4).unwrap();
        let b = Uncertain::new(2.0, 0.3).unwrap();
        for (op, expected) in BINARY.into_iter().zip([&a + &b, &a - &b, &a * &b, &a / &b]) {
            let actual = values(&Handle(call!(op(x.0, y.0))));
            let expected = [expected.nominal(), expected.std_dev(), expected.variance()];
            assert_eq!(actual.map(f64::to_bits), expected.map(f64::to_bits));
        }
        let neg = Handle(call!(rm_uncertain_neg(x.0)));
        let expected = -&a;
        let expected = [expected.nominal(), expected.std_dev(), expected.variance()];
        assert_eq!(values(&neg).map(f64::to_bits), expected.map(f64::to_bits));
        let (x, two) = (new(4.0, 1.0), exact(2.0));
        for (op, expected) in BINARY.into_iter().zip([
            [6.0, 1.0, 1.0],
            [2.0, 1.0, 1.0],
            [8.0, 2.0, 4.0],
            [2.0, 0.5, 0.25],
        ]) {
            assert_eq!(values(&Handle(call!(op(x.0, two.0)))), expected);
        }
        let neg = Handle(call!(rm_uncertain_neg(x.0)));
        assert_eq!(values(&neg), [-4.0, 1.0, 1.0]);
    }

    #[test]
    fn correlations_and_replacing_input_pointer_variables() {
        let (x, y, one) = (new(3.0, 0.4), new(2.0, 0.3), exact(1.0));
        assert_eq!(values(&Handle(call!(rm_uncertain_sub(x.0, x.0))))[1], 0.0);
        let mut cloned = x.0;
        // SAFETY: x stays live and cloned is a writable pointer variable.
        assert_eq!(unsafe { rm_uncertain_clone(cloned, &raw mut cloned) }, 0);
        let clone = Handle(cloned);
        let difference = Handle(call!(rm_uncertain_sub(clone.0, x.0)));
        assert_eq!(values(&difference)[1], 0.0);
        let mut out = x.0;
        // SAFETY: inputs stay live and out is a writable pointer variable.
        assert_eq!(unsafe { rm_uncertain_add(out, y.0, &raw mut out) }, 0);
        assert_eq!(values(&Handle(out))[0], 5.0);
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
        // SAFETY: non-null arguments are live handles or writable locals;
        // null arguments exercise the documented rejection paths.
        for deviation in [-1.0, f64::NAN] {
            // SAFETY: non-null handles are live and out is writable; null arguments are rejected before access.
            assert_eq!(unsafe { rm_uncertain_new(1.0, deviation, &raw mut out) }, 1);
            assert_eq!(out, x.0);
        }
        // SAFETY: non-null handles are live and out is writable; null arguments are rejected before access.
        assert_eq!(unsafe { rm_uncertain_new(1.0, 1.0, null_mut()) }, 5);
        // SAFETY: non-null handles are live and out is writable; null arguments are rejected before access.
        assert_eq!(unsafe { rm_uncertain_exact(1.0, null_mut()) }, 5);
        for op in [rm_uncertain_clone, rm_uncertain_neg] {
            // SAFETY: non-null handles are live and out is writable; null arguments are rejected before access.
            assert_eq!(unsafe { op(null(), &raw mut out) }, 5);
            assert_eq!(out, x.0);
            // SAFETY: non-null handles are live and out is writable; null arguments are rejected before access.
            assert_eq!(unsafe { op(x.0, null_mut()) }, 5);
        }
        for op in BINARY {
            // SAFETY: non-null handles are live and out is writable; null arguments are rejected before access.
            assert_eq!(unsafe { op(null(), x.0, &raw mut out) }, 5);
            assert_eq!(out, x.0);
            // SAFETY: non-null handles are live and out is writable; null arguments are rejected before access.
            assert_eq!(unsafe { op(x.0, null(), &raw mut out) }, 5);
            assert_eq!(out, x.0);
            // SAFETY: non-null handles are live and out is writable; null arguments are rejected before access.
            assert_eq!(unsafe { op(x.0, x.0, null_mut()) }, 5);
        }
    }

    #[test]
    fn scalar_null_pointers_do_not_write() {
        let x = new(3.0, 0.4);
        let mut scalar = 123.0;
        for op in [nominal, deviation, variance] {
            // SAFETY: x is live and scalar is writable; null arguments are rejected, and freeing null is supported.
            assert_eq!(unsafe { op(null(), &raw mut scalar) }, 5);
            assert_eq!(scalar, 123.0);
            // SAFETY: x is live and scalar is writable; null arguments are rejected, and freeing null is supported.
            assert_eq!(unsafe { op(x.0, null_mut()) }, 5);
        }
        for op in [rm_uncertain_covariance, rm_uncertain_correlation] {
            // SAFETY: x is live and scalar is writable; null arguments are rejected, and freeing null is supported.
            assert_eq!(unsafe { op(null(), x.0, &raw mut scalar) }, 5);
            assert_eq!(scalar, 123.0);
            // SAFETY: x is live and scalar is writable; null arguments are rejected, and freeing null is supported.
            assert_eq!(unsafe { op(x.0, null(), &raw mut scalar) }, 5);
            assert_eq!(scalar, 123.0);
            // SAFETY: x is live and scalar is writable; null arguments are rejected, and freeing null is supported.
            assert_eq!(unsafe { op(x.0, x.0, null_mut()) }, 5);
        }
        // SAFETY: x is live and scalar is writable; null arguments are rejected, and freeing null is supported.
        unsafe { rm_uncertain_free(null_mut()) };
    }

    #[test]
    fn exact_i64_accepts_2_pow_53_and_refuses_the_next_whole_number() {
        let ok = Handle(call!(rm_uncertain_exact_i64(9_007_199_254_740_992)));
        assert_eq!(values(&ok)[0], 9_007_199_254_740_992.0);
        assert_eq!(values(&ok)[1], 0.0);
        let mut out: *mut RmUncertain = null_mut();
        // SAFETY: out is writable for one handle pointer.
        let status = unsafe { rm_uncertain_exact_i64(9_007_199_254_740_993, &raw mut out) };
        assert_eq!(status, RM_UNCERTAIN_INEXACT_INTEGER);
        assert!(out.is_null());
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
            assert_eq!(unsafe { output(&raw mut out, || Err(error)) }, status);
            assert_eq!(out, 123.0);
        }
        // SAFETY: out is writable; the panic is guarded before any write.
        assert_eq!(
            // SAFETY: out is writable; the guarded operation panics before producing a value.
            unsafe { output(&raw mut out, || panic!("boundary probe")) },
            6
        );
        assert_eq!(out, 123.0);
    }

    #[test]
    fn floating_point_edges_and_metadata() {
        let (one, zero) = (exact(1.0), exact(0.0));
        let quotient = Handle(call!(rm_uncertain_div(one.0, zero.0)));
        assert_eq!(values(&quotient)[0], f64::INFINITY);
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
            let name = unsafe { CStr::from_ptr(rm_uncertain_status_name(status)) };
            assert_eq!(name.to_bytes(), expected.as_bytes());
        }
        // SAFETY: version returns static NUL-terminated text.
        let version = unsafe { CStr::from_ptr(rm_uncertain_version()) };
        assert_eq!(version, CORE_VERSION);
        assert_eq!(version.to_str().unwrap(), ricemath_uncertain::VERSION);
    }
}

/// Kind of a ratio interval: every `r` with `low <= r <= high`.
pub const RM_UNCERTAIN_RATIO_BOUNDED: i32 = 0;
/// Kind of a ratio interval: every `r <= low` or `r >= high` (the denominator may be 0).
pub const RM_UNCERTAIN_RATIO_OUTSIDE: i32 = 1;
/// Kind of a ratio interval: every `r <= high`; `low` is NaN.
pub const RM_UNCERTAIN_RATIO_AT_MOST: i32 = 2;
/// Kind of a ratio interval: every `r >= low`; `high` is NaN.
pub const RM_UNCERTAIN_RATIO_AT_LEAST: i32 = 3;
/// Kind of a ratio interval: every `r`; `low` and `high` are NaN.
pub const RM_UNCERTAIN_RATIO_UNLIMITED: i32 = 4;

/// Ratio interval: a kind and two limits. A limit that does not exist is NaN.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmUncertainRatioResult {
    /// One of the `RM_UNCERTAIN_RATIO_*` kinds.
    pub kind: i32,
    /// The lower limit (see the kind); NaN when absent.
    pub low: f64,
    /// The upper limit (see the kind); NaN when absent.
    pub high: f64,
}

fn ratio_status(error: RatioError) -> i32 {
    match error {
        RatioError::NonFinite => RM_UNCERTAIN_RATIO_NON_FINITE,
        RatioError::NegativeStdDev => RM_UNCERTAIN_RATIO_NEGATIVE_STD_DEV,
        RatioError::InvalidCorrelation => RM_UNCERTAIN_RATIO_INVALID_CORRELATION,
        RatioError::InvalidFactor => RM_UNCERTAIN_RATIO_INVALID_FACTOR,
        RatioError::ZeroDenominator => RM_UNCERTAIN_RATIO_ZERO_DENOMINATOR,
        _ => RM_UNCERTAIN_UNKNOWN_ERROR,
    }
}

fn ratio_view(interval: RatioInterval<f64>) -> RmUncertainRatioResult {
    let (kind, low, high) = match interval {
        RatioInterval::Bounded { lower, upper } => (RM_UNCERTAIN_RATIO_BOUNDED, lower, upper),
        RatioInterval::Outside { at_most, at_least } => {
            (RM_UNCERTAIN_RATIO_OUTSIDE, at_most, at_least)
        }
        RatioInterval::AtMost(x) => (RM_UNCERTAIN_RATIO_AT_MOST, f64::NAN, x),
        RatioInterval::AtLeast(x) => (RM_UNCERTAIN_RATIO_AT_LEAST, x, f64::NAN),
        _ => (RM_UNCERTAIN_RATIO_UNLIMITED, f64::NAN, f64::NAN),
    };
    RmUncertainRatioResult { kind, low, high }
}

// Writes the view of a finished core call; `out` is non-null, aligned and writable.
unsafe fn ratio_write(
    out: *mut RmUncertainRatioResult,
    result: Result<Result<RatioInterval<f64>, RatioError>, i32>,
) -> i32 {
    match result {
        Ok(Ok(interval)) => {
            // SAFETY: out is non-null, aligned and writable; all input borrows have ended.
            unsafe { out.write(ratio_view(interval)) };
            RM_UNCERTAIN_OK
        }
        Ok(Err(error)) => ratio_status(error),
        Err(status) => status,
    }
}

/// Interval of `a / b` at the factor `k` (the ratio interval of the core). The result has a
/// kind and two limits; a limit that does not exist is NaN. Errors leave `out` unchanged;
/// a null `out` returns status 5; invalid input returns status 28 to 32.
/// # Safety
/// `out` must be null or aligned and writable for one result.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_uncertain_ratio_interval(
    a: f64,
    u_a: f64,
    b: f64,
    u_b: f64,
    correlation: f64,
    k: f64,
    out: *mut RmUncertainRatioResult,
) -> i32 {
    if out.is_null() {
        return RM_UNCERTAIN_NULL_POINTER;
    }
    let result = guarded(|| ratio::ratio_interval(a, u_a, b, u_b, correlation, k));
    // SAFETY: out is non-null and writable by the caller's contract.
    unsafe { ratio_write(out, result) }
}

/// The same interval for two handles; the correlation comes from their shared inputs.
/// Errors leave `out` unchanged; null pointers return status 5.
/// # Safety
/// `a` and `b` must be null or live handles for the call; `out` must be null or aligned and
/// writable for one result.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_uncertain_ratio_interval_of(
    a: *const RmUncertain,
    b: *const RmUncertain,
    k: f64,
    out: *mut RmUncertainRatioResult,
) -> i32 {
    if a.is_null() || b.is_null() || out.is_null() {
        return RM_UNCERTAIN_NULL_POINTER;
    }
    let result = guarded(|| {
        // SAFETY: the caller keeps the non-null handle live for the call.
        let a = unsafe { &(*a).0 };
        // SAFETY: the caller keeps the non-null handle live for the call.
        let b = unsafe { &(*b).0 };
        ratio::ratio_interval_of(a, b, k)
    });
    // SAFETY: out is non-null and writable; the borrows ended.
    unsafe { ratio_write(out, result) }
}
