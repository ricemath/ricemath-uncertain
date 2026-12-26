//! WebAssembly build of the C library with a plain C ABI.
//!
//! On wasm32-unknown-unknown, pointers and `size_t` are 32-bit offsets into
//! the exported `memory`. A Rust panic stops the call with a WebAssembly trap,
//! so status 6 does not return to the caller.

// The re-export links capi, so this cdylib exports its C functions.
pub use ricemath_uncertain_capi as capi;

pub mod scatter;

use core::alloc::Layout;
use ricemath_uncertain::fit;
use std::alloc::{alloc, dealloc};

/// Allocates `size` bytes aligned to 8, returning null for zero size, an invalid
/// layout, or a failed allocation. Free a successful allocation with
/// `rm_wasm_free`, passing the same size.
#[unsafe(no_mangle)]
pub extern "C" fn rm_wasm_alloc(size: usize) -> *mut u8 {
    if size == 0 {
        return core::ptr::null_mut();
    }
    let Ok(layout) = Layout::from_size_align(size, 8) else {
        return core::ptr::null_mut();
    };
    // SAFETY: layout has nonzero size and valid alignment.
    unsafe { alloc(layout) }
}

/// Frees a buffer from `rm_wasm_alloc`. A null pointer does nothing.
/// A non-null pointer with a size that forms no valid layout stops the process
/// (a trap in WebAssembly).
///
/// # Safety
/// A non-null `ptr` must be a live allocation returned by `rm_wasm_alloc`,
/// with `size` equal to that allocation's requested size. Free it exactly once,
/// with no remaining references or concurrent access to the buffer.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_wasm_free(ptr: *mut u8, size: usize) {
    if ptr.is_null() {
        return;
    }
    // No allocation has an invalid layout, so this size breaks the contract.
    let Ok(layout) = Layout::from_size_align(size, 8) else {
        std::process::abort();
    };
    // SAFETY: the caller supplies a live allocation and its original layout.
    unsafe { dealloc(ptr, layout) };
}

#[cfg(target_arch = "wasm32")]
#[link(wasm_import_module = "env")]
unsafe extern "C" {
    fn rm_wasm_host_call(callback: u32, x: *const f64, n: usize) -> f64;
}

#[cfg(target_arch = "wasm32")]
unsafe extern "C" fn trampoline(x: *const f64, n: usize, user_data: *mut core::ffi::c_void) -> f64 {
    // The address is the u32 callback id, so the conversion does not fail.
    let Ok(callback) = u32::try_from(user_data.addr()) else {
        return f64::NAN;
    };
    // SAFETY: the host accepts the registered callback id and the live sample slice.
    unsafe { rm_wasm_host_call(callback, x, n) }
}

/// Runs Monte Carlo through a registered host callback, writing mean, standard
/// deviation, low and high quantiles. Null output returns status 5; errors leave
/// output unchanged. Other statuses follow `capi::rm_uncertain_monte_carlo`.
///
/// # Safety
/// Non-null `inputs` must be aligned and readable for `n` live handles; non-null
/// `out` must be aligned and writable for four doubles. The host must accept
/// `callback` and copy the sample slice during each call without unwinding.
#[cfg(target_arch = "wasm32")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_wasm_monte_carlo(
    inputs: *const *mut capi::RmUncertain,
    n: usize,
    callback: u32,
    samples: usize,
    seed: u64,
    out: *mut f64,
) -> i32 {
    if out.is_null() {
        return capi::RM_UNCERTAIN_NULL_POINTER;
    }
    let mut result = capi::RmUncertainMcResult {
        mean: 0.0,
        std_dev: 0.0,
        low: 0.0,
        high: 0.0,
        samples: 0,
    };
    // SAFETY: caller supplies the input array and registered host callback;
    // result is a live writable result and user_data carries only the callback id.
    let status = unsafe {
        capi::rm_uncertain_monte_carlo(
            inputs,
            n,
            Some(trampoline),
            core::ptr::without_provenance_mut(callback as usize),
            samples,
            seed,
            &raw mut result,
        )
    };
    if status == capi::RM_UNCERTAIN_OK {
        for (i, value) in [result.mean, result.std_dev, result.low, result.high]
            .into_iter()
            .enumerate()
        {
            // SAFETY: caller supplies four doubles and i is less than four.
            let slot = unsafe { out.add(i) };
            // SAFETY: the slot is writable; input reads have ended.
            unsafe { slot.write(value) };
        }
    }
    status
}

/// Returns the exponential through the core's portable libm implementation.
#[unsafe(no_mangle)]
pub extern "C" fn rm_wasm_libm_exp(x: f64) -> f64 {
    libm::exp(x)
}

/// Returns the natural logarithm through the core's portable libm implementation.
#[unsafe(no_mangle)]
pub extern "C" fn rm_wasm_libm_ln(x: f64) -> f64 {
    libm::log(x)
}

/// Returns the sine through the core's portable libm implementation.
#[unsafe(no_mangle)]
pub extern "C" fn rm_wasm_libm_sin(x: f64) -> f64 {
    libm::sin(x)
}

/// Returns the cosine through the core's portable libm implementation.
#[unsafe(no_mangle)]
pub extern "C" fn rm_wasm_libm_cos(x: f64) -> f64 {
    libm::cos(x)
}

/// Status of a fit: 0 for success, 1 to 9 for the variants of `FitError` in declaration
/// order, 100 for a null pointer.
const FIT_NULL_POINTER: i32 = 100;

fn fit_status(error: fit::FitError) -> i32 {
    use fit::FitError as E;
    match error {
        E::TooFewPoints => 1,
        E::DimensionMismatch => 2,
        E::NonFinite => 3,
        E::InvalidUncertainty => 4,
        E::Singular => 5,
        E::NotPositiveDefinite => 6,
        E::WorkTooSmall => 7,
        E::NoDegreesOfFreedom => 8,
        _ => 9,
    }
}

/// Reads `n` doubles; a null pointer gives `None`.
///
/// # Safety
/// A non-null `p` must be aligned and readable for `n` doubles for the whole call.
unsafe fn doubles<'a>(p: *const f64, n: usize) -> Option<&'a [f64]> {
    if p.is_null() {
        None
    } else {
        // SAFETY: the caller guarantees `n` readable, aligned doubles.
        Some(unsafe { core::slice::from_raw_parts(p, n) })
    }
}

/// Writes parameters, the row-major covariance and chi2, dof, scale to `out`
/// (`p + p * p + 3` doubles) and returns the status.
///
/// # Safety
/// A non-null `out` must be aligned and writable for `p + p * p + 3` doubles.
unsafe fn fit_write(
    result: Result<fit::FitStats, fit::FitError>,
    params: &[f64],
    cov: &[f64],
    out: *mut f64,
) -> i32 {
    match result {
        Err(e) => fit_status(e),
        Ok(stats) => {
            let p = params.len();
            // SAFETY: the caller supplies a writable `p + p * p + 3` double buffer.
            let dst = unsafe { core::slice::from_raw_parts_mut(out, p + p * p + 3) };
            let (head, tail) = dst.split_at_mut(p);
            head.copy_from_slice(params);
            let (c, rest) = tail.split_at_mut(p * p);
            c.copy_from_slice(cov);
            let dof = f64::from(u32::try_from(stats.dof).unwrap_or(u32::MAX));
            rest.copy_from_slice(&[stats.chi2, dof, stats.scale]);
            0
        }
    }
}

/// Weighted straight-line fit; `out` holds 2 + 4 + 3 doubles, see `fit_write`.
/// Nonzero `scale` multiplies the covariance by chi2 / dof.
///
/// # Safety
/// Non-null `x`, `y`, `sy` must be readable for `n` doubles and `out` writable for 9 doubles.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_wasm_fit_line_weighted(
    x: *const f64,
    y: *const f64,
    sy: *const f64,
    n: usize,
    scale: u32,
    out: *mut f64,
) -> i32 {
    // SAFETY: the caller guarantees the buffers.
    let (Some(x), Some(y), Some(sy)) =
        (unsafe { doubles(x, n) }, unsafe { doubles(y, n) }, unsafe {
            doubles(sy, n)
        })
    else {
        return FIT_NULL_POINTER;
    };
    if out.is_null() {
        return FIT_NULL_POINTER;
    }
    let (mut p, mut c) = ([0.0; 2], [0.0; 4]);
    let r = fit::fit_line_weighted(x, y, sy, scale != 0, &mut p, &mut c);
    // SAFETY: `out` is writable for 9 doubles.
    unsafe { fit_write(r, &p, &c, out) }
}

/// Straight-line fit with uncertainty in both coordinates; a null `rho` means zero
/// correlation. `out` holds 9 doubles.
///
/// # Safety
/// Non-null `x`, `y`, `sx`, `sy`, `rho` must be readable for `n` doubles and `out` writable for 9.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_wasm_fit_line_york(
    x: *const f64,
    y: *const f64,
    sx: *const f64,
    sy: *const f64,
    rho: *const f64,
    n: usize,
    scale: u32,
    out: *mut f64,
) -> i32 {
    // SAFETY: the caller guarantees the buffers.
    let (Some(x), Some(y), Some(sx), Some(sy)) = (
        unsafe { doubles(x, n) },
        unsafe { doubles(y, n) },
        unsafe { doubles(sx, n) },
        unsafe { doubles(sy, n) },
    ) else {
        return FIT_NULL_POINTER;
    };
    if out.is_null() {
        return FIT_NULL_POINTER;
    }
    // SAFETY: a null `rho` gives None; otherwise it is readable for `n` doubles.
    let rho = unsafe { doubles(rho, n) };
    let (mut p, mut c) = ([0.0; 2], [0.0; 4]);
    let r = fit::fit_line_york(x, y, sx, sy, rho, scale != 0, &mut p, &mut c);
    // SAFETY: `out` is writable for 9 doubles.
    unsafe { fit_write(r, &p, &c, out) }
}

/// Polynomial fit; `out` holds `p + p * p + 3` doubles with `p = degree + 1`.
///
/// # Safety
/// Non-null `x`, `y`, `sy` must be readable for `n` doubles and `out` writable for the size above.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_wasm_fit_polynomial(
    x: *const f64,
    y: *const f64,
    sy: *const f64,
    n: usize,
    degree: usize,
    scale: u32,
    out: *mut f64,
) -> i32 {
    // SAFETY: the caller guarantees the buffers.
    let (Some(x), Some(y), Some(sy)) =
        (unsafe { doubles(x, n) }, unsafe { doubles(y, n) }, unsafe {
            doubles(sy, n)
        })
    else {
        return FIT_NULL_POINTER;
    };
    if out.is_null() {
        return FIT_NULL_POINTER;
    }
    let p = degree + 1;
    let (mut params, mut cov) = (vec![0.0; p], vec![0.0; p * p]);
    let mut work = vec![0.0; fit::work_len_normal(p)];
    let r = fit::fit_polynomial(
        x,
        y,
        sy,
        degree,
        scale != 0,
        &mut params,
        &mut cov,
        &mut work,
    );
    // SAFETY: `out` is writable for `p + p * p + 3` doubles.
    unsafe { fit_write(r, &params, &cov, out) }
}

/// Linear-model fit with row-major `design` of `n` rows and `p` columns.
///
/// # Safety
/// Non-null `design` must be readable for `n * p` doubles, `y` and `sy` for `n`, and `out`
/// writable for `p + p * p + 3` doubles.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_wasm_fit_linear_model(
    design: *const f64,
    p: usize,
    y: *const f64,
    sy: *const f64,
    n: usize,
    scale: u32,
    out: *mut f64,
) -> i32 {
    let Some(len) = n.checked_mul(p) else {
        return fit_status(fit::FitError::DimensionMismatch);
    };
    // SAFETY: the caller guarantees the buffers.
    let (Some(d), Some(y), Some(sy)) = (
        unsafe { doubles(design, len) },
        unsafe { doubles(y, n) },
        unsafe { doubles(sy, n) },
    ) else {
        return FIT_NULL_POINTER;
    };
    if out.is_null() {
        return FIT_NULL_POINTER;
    }
    let (mut params, mut cov) = (vec![0.0; p], vec![0.0; p * p]);
    let mut work = vec![0.0; fit::work_len_normal(p)];
    let r = fit::fit_linear_model(d, p, y, sy, scale != 0, &mut params, &mut cov, &mut work);
    // SAFETY: `out` is writable for `p + p * p + 3` doubles.
    unsafe { fit_write(r, &params, &cov, out) }
}

/// Generalised least squares with the row-major `n` by `n` data covariance `cov_y`.
///
/// # Safety
/// Non-null `design` must be readable for `n * p` doubles, `y` for `n`, `cov_y` for `n * n`, and
/// `out` writable for `p + p * p + 3` doubles.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_wasm_fit_gls(
    design: *const f64,
    p: usize,
    y: *const f64,
    cov_y: *const f64,
    n: usize,
    scale: u32,
    out: *mut f64,
) -> i32 {
    let (Some(len), Some(nn)) = (n.checked_mul(p), n.checked_mul(n)) else {
        return fit_status(fit::FitError::DimensionMismatch);
    };
    // SAFETY: the caller guarantees the buffers.
    let (Some(d), Some(y), Some(cy)) = (
        unsafe { doubles(design, len) },
        unsafe { doubles(y, n) },
        unsafe { doubles(cov_y, nn) },
    ) else {
        return FIT_NULL_POINTER;
    };
    if out.is_null() {
        return FIT_NULL_POINTER;
    }
    let (mut params, mut cov) = (vec![0.0; p], vec![0.0; p * p]);
    let mut work = vec![0.0; fit::work_len_gls(n, p)];
    let r = fit::fit_gls(d, p, y, cy, scale != 0, &mut params, &mut cov, &mut work);
    // SAFETY: `out` is writable for `p + p * p + 3` doubles.
    unsafe { fit_write(r, &params, &cov, out) }
}

/// Writes the value and standard deviation of a fitted line at `x` (2 doubles to `out`).
///
/// # Safety
/// Non-null `params` must be readable for 2 doubles, `cov` for 4, and `out` writable for 2.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_wasm_line_predict(
    params: *const f64,
    cov: *const f64,
    x: f64,
    out: *mut f64,
) -> i32 {
    // SAFETY: the caller guarantees the buffers.
    let (Some(p), Some(c)) = (unsafe { doubles(params, 2) }, unsafe { doubles(cov, 4) }) else {
        return FIT_NULL_POINTER;
    };
    if out.is_null() {
        return FIT_NULL_POINTER;
    }
    let (Ok(p), Ok(c)) = (<&[f64; 2]>::try_from(p), <&[f64; 4]>::try_from(c)) else {
        return fit_status(fit::FitError::DimensionMismatch);
    };
    let (v, s) = fit::line_predict(p, c, x);
    // SAFETY: `out` is writable for 2 doubles.
    unsafe { out.write(v) };
    // SAFETY: as above, the second slot is in range.
    let second = unsafe { out.add(1) };
    // SAFETY: the slot is writable.
    unsafe { second.write(s) };
    0
}

/// Status of a ratio interval call: 0 for success, 1 to 5 for the variants of `RatioError` in
/// declaration order, 100 for a null pointer.
const RATIO_NULL_POINTER: i32 = 100;

fn ratio_status(error: ricemath_uncertain::ratio::RatioError) -> i32 {
    use ricemath_uncertain::ratio::RatioError as E;
    match error {
        E::NonFinite => 1,
        E::NegativeStdDev => 2,
        E::InvalidCorrelation => 3,
        E::InvalidFactor => 4,
        E::ZeroDenominator => 5,
        _ => 6,
    }
}

/// Ratio interval of `a / b`. `out` holds 5 doubles: the kind (1 `Bounded`, 2 `Outside`, 3 `AtMost`,
/// 4 `AtLeast`, 5 `Unlimited`), then `lower`, `upper`, `at_most`, `at_least`. A limit that does not exist
/// for the kind is NaN.
///
/// # Safety
/// A non-null `out` must be aligned and writable for 5 doubles.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_wasm_ratio_interval(
    a: f64,
    u_a: f64,
    b: f64,
    u_b: f64,
    correlation: f64,
    k: f64,
    out: *mut f64,
) -> i32 {
    use ricemath_uncertain::ratio::{RatioInterval as I, ratio_interval};
    if out.is_null() {
        return RATIO_NULL_POINTER;
    }
    let n = f64::NAN;
    let row = match ratio_interval(a, u_a, b, u_b, correlation, k) {
        Err(e) => return ratio_status(e),
        Ok(I::Bounded { lower, upper }) => [1.0, lower, upper, n, n],
        Ok(I::Outside { at_most, at_least }) => [2.0, n, n, at_most, at_least],
        Ok(I::AtMost(x)) => [3.0, n, n, x, n],
        Ok(I::AtLeast(x)) => [4.0, n, n, n, x],
        Ok(_) => [5.0, n, n, n, n],
    };
    // SAFETY: `out` is writable for 5 doubles.
    unsafe { core::slice::from_raw_parts_mut(out, 5) }.copy_from_slice(&row);
    0
}

#[cfg(test)]
mod tests {
    use super::{rm_wasm_alloc, rm_wasm_free};

    #[test]
    fn libm_exports_match_bits() {
        for x in [-1.5, 0.5, 3.0] {
            assert_eq!(super::rm_wasm_libm_exp(x).to_bits(), libm::exp(x).to_bits());
            assert_eq!(super::rm_wasm_libm_ln(x).to_bits(), libm::log(x).to_bits());
            assert_eq!(super::rm_wasm_libm_sin(x).to_bits(), libm::sin(x).to_bits());
            assert_eq!(super::rm_wasm_libm_cos(x).to_bits(), libm::cos(x).to_bits());
        }
    }

    #[test]
    fn allocation_is_aligned_and_holds_three_f64_values() {
        let ptr = rm_wasm_alloc(24);
        assert!(!ptr.is_null());
        assert_eq!(ptr as usize % 8, 0);
        // SAFETY: ptr owns 24 writable bytes; initialize them before forming a slice.
        unsafe { ptr.write_bytes(0, 24) };
        // SAFETY: ptr owns 24 initialized bytes and no other references exist.
        let bytes = unsafe { core::slice::from_raw_parts_mut(ptr, 24) };
        // SAFETY: every bit pattern is valid for f64; the allocation is exclusive.
        let (prefix, values, suffix) = unsafe { bytes.align_to_mut::<f64>() };
        assert_eq!(prefix, []);
        assert_eq!(suffix, []);
        assert_eq!(values.len(), 3);
        for (index, value) in [3.0, 0.4, -2.0].into_iter().enumerate() {
            let slot = values.get_mut(index).unwrap();
            *slot = value;
            assert_eq!(*slot, value);
        }
        // SAFETY: ptr is the live allocation returned with size 24, freed once.
        unsafe { rm_wasm_free(ptr, 24) };
    }

    #[test]
    fn zero_size_and_invalid_layout_return_null() {
        assert!(rm_wasm_alloc(0).is_null());
        assert!(rm_wasm_alloc(usize::MAX).is_null());
    }

    #[test]
    fn freeing_null_does_nothing() {
        // SAFETY: a null pointer is accepted for any size.
        unsafe { rm_wasm_free(core::ptr::null_mut(), 0) };
    }
}
