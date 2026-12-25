//! Line fits with intrinsic scatter and the Bayesian line fit, with a plain C ABI.
//!
//! Every function returns 0 or a fit status (1 to 9 as `FitError`, 100 for a null pointer) and
//! writes its numbers to `out`. A null `rho` means no correlation.

use super::{FIT_NULL_POINTER, doubles, fit_status};
use ricemath_uncertain::line_bayes::{LineBayesData, LineBayesOptions, fit_line_bayes};
use ricemath_uncertain::line_scatter::{
    BcesLine, fit_line_bces, fit_line_scatter, fit_line_scatter_ml, line_chi2, line_ln_likelihood,
    line_scatter_at_chi2,
};

type Data<'a> = (
    &'a [f64],
    &'a [f64],
    &'a [f64],
    &'a [f64],
    Option<&'a [f64]>,
);

/// Reads the five data arrays; `None` when a required pointer is null.
///
/// # Safety
/// Each non-null pointer must be readable for `n` doubles.
unsafe fn data<'a>(
    x: *const f64,
    y: *const f64,
    sx: *const f64,
    sy: *const f64,
    rho: *const f64,
    n: usize,
) -> Option<Data<'a>> {
    // SAFETY: the caller guarantees each buffer for `n` doubles.
    let x = unsafe { doubles(x, n) }?;
    // SAFETY: as above.
    let y = unsafe { doubles(y, n) }?;
    // SAFETY: as above.
    let sx = unsafe { doubles(sx, n) }?;
    // SAFETY: as above.
    let sy = unsafe { doubles(sy, n) }?;
    // SAFETY: a null `rho` gives None; otherwise it is readable for `n` doubles.
    let rho = unsafe { doubles(rho, n) };
    Some((x, y, sx, sy, rho))
}

/// Writes `values` to `out`.
///
/// # Safety
/// `out` must be writable for `values.len()` doubles.
unsafe fn put(out: *mut f64, values: &[f64]) {
    // SAFETY: the caller supplies a writable buffer of this size.
    let dst = unsafe { core::slice::from_raw_parts_mut(out, values.len()) };
    dst.copy_from_slice(values);
}

fn pc(params: [f64; 2], cov: [f64; 4]) -> [f64; 6] {
    [params[0], params[1], cov[0], cov[1], cov[2], cov[3]]
}

fn with_tail<const N: usize>(head: [f64; 6], tail: [f64; N]) -> Vec<f64> {
    head.into_iter().chain(tail).collect()
}

fn count(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap_or(u32::MAX))
}

/// BCES fit. `line`: 0 y on x, 1 x on y, 2 bisector, 3 orthogonal. `out` holds 9 doubles:
/// `a, b, var a, cov ab, cov ab, var b, mean x, mean y, intrinsic variance`.
///
/// # Safety
/// Non-null `x`, `y`, `sx`, `sy`, `rho` must be readable for `n` doubles; `out` writable for 9.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_wasm_fit_line_bces(
    x: *const f64,
    y: *const f64,
    sx: *const f64,
    sy: *const f64,
    rho: *const f64,
    n: usize,
    line: u32,
    out: *mut f64,
) -> i32 {
    // SAFETY: the caller guarantees the buffers.
    let Some((x, y, sx, sy, rho)) = (unsafe { data(x, y, sx, sy, rho, n) }) else {
        return FIT_NULL_POINTER;
    };
    if out.is_null() {
        return FIT_NULL_POINTER;
    }
    let line = match line {
        0 => BcesLine::YOnX,
        1 => BcesLine::XOnY,
        2 => BcesLine::Bisector,
        3 => BcesLine::Orthogonal,
        _ => return fit_status(ricemath_uncertain::fit::FitError::InvalidUncertainty),
    };
    let (mut p, mut c) = ([0.0; 2], [0.0; 4]);
    match fit_line_bces(x, y, sx, sy, rho, line, &mut p, &mut c) {
        Err(e) => fit_status(e),
        Ok(s) => {
            let v = with_tail(pc(p, c), [s.mean_x, s.mean_y, s.intrinsic_variance]);
            // SAFETY: `out` is writable for 9 doubles.
            unsafe { put(out, &v) };
            0
        }
    }
}

/// Chi squared of the line `a + b x` at the scatter `eps`; `out` holds 1 double.
///
/// # Safety
/// As `rm_wasm_fit_line_bces`, with `out` writable for 1 double.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_wasm_line_chi2(
    x: *const f64,
    y: *const f64,
    sx: *const f64,
    sy: *const f64,
    rho: *const f64,
    n: usize,
    a: f64,
    b: f64,
    eps: f64,
    out: *mut f64,
) -> i32 {
    // SAFETY: the caller guarantees the buffers.
    let Some((x, y, sx, sy, rho)) = (unsafe { data(x, y, sx, sy, rho, n) }) else {
        return FIT_NULL_POINTER;
    };
    if out.is_null() {
        return FIT_NULL_POINTER;
    }
    match line_chi2(x, y, sx, sy, rho, &[a, b], eps) {
        Err(e) => fit_status(e),
        Ok(v) => {
            // SAFETY: `out` is writable for 1 double.
            unsafe { put(out, &[v]) };
            0
        }
    }
}

/// Natural logarithm of the likelihood of the line `a + b x` at the scatter `eps`; `out` holds 1 double.
///
/// # Safety
/// As `rm_wasm_line_chi2`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_wasm_line_ln_likelihood(
    x: *const f64,
    y: *const f64,
    sx: *const f64,
    sy: *const f64,
    rho: *const f64,
    n: usize,
    a: f64,
    b: f64,
    eps: f64,
    out: *mut f64,
) -> i32 {
    // SAFETY: the caller guarantees the buffers.
    let Some((x, y, sx, sy, rho)) = (unsafe { data(x, y, sx, sy, rho, n) }) else {
        return FIT_NULL_POINTER;
    };
    if out.is_null() {
        return FIT_NULL_POINTER;
    }
    match line_ln_likelihood(x, y, sx, sy, rho, &[a, b], eps) {
        Err(e) => fit_status(e),
        Ok(v) => {
            // SAFETY: `out` is writable for 1 double.
            unsafe { put(out, &[v]) };
            0
        }
    }
}

/// Scatter for a reduced chi squared of 1. `out` holds 9 doubles:
/// `a, b, var a, cov ab, cov ab, var b, eps, chi2, dof`.
///
/// # Safety
/// As `rm_wasm_fit_line_bces`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_wasm_fit_line_scatter(
    x: *const f64,
    y: *const f64,
    sx: *const f64,
    sy: *const f64,
    rho: *const f64,
    n: usize,
    out: *mut f64,
) -> i32 {
    // SAFETY: the caller guarantees the buffers.
    let Some((x, y, sx, sy, rho)) = (unsafe { data(x, y, sx, sy, rho, n) }) else {
        return FIT_NULL_POINTER;
    };
    if out.is_null() {
        return FIT_NULL_POINTER;
    }
    let (mut p, mut c) = ([0.0; 2], [0.0; 4]);
    match fit_line_scatter(x, y, sx, sy, rho, &mut p, &mut c) {
        Err(e) => fit_status(e),
        Ok(f) => {
            let v = with_tail(pc(p, c), [f.intrinsic_sd, f.chi2, count(f.dof)]);
            // SAFETY: `out` is writable for 9 doubles.
            unsafe { put(out, &v) };
            0
        }
    }
}

/// Scatter for a target chi squared; `out` as `rm_wasm_fit_line_scatter`.
///
/// # Safety
/// As `rm_wasm_fit_line_bces`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_wasm_line_scatter_at_chi2(
    x: *const f64,
    y: *const f64,
    sx: *const f64,
    sy: *const f64,
    rho: *const f64,
    n: usize,
    target: f64,
    out: *mut f64,
) -> i32 {
    // SAFETY: the caller guarantees the buffers.
    let Some((x, y, sx, sy, rho)) = (unsafe { data(x, y, sx, sy, rho, n) }) else {
        return FIT_NULL_POINTER;
    };
    if out.is_null() {
        return FIT_NULL_POINTER;
    }
    let (mut p, mut c) = ([0.0; 2], [0.0; 4]);
    match line_scatter_at_chi2(x, y, sx, sy, rho, target, &mut p, &mut c) {
        Err(e) => fit_status(e),
        Ok(f) => {
            let v = with_tail(pc(p, c), [f.intrinsic_sd, f.chi2, count(f.dof)]);
            // SAFETY: `out` is writable for 9 doubles.
            unsafe { put(out, &v) };
            0
        }
    }
}

/// Maximum-likelihood line with scatter. `out` holds 10 doubles:
/// `a, b, var a, cov ab, cov ab, var b, eps, eps^2, sd of eps^2 (NaN when absent), ln likelihood`.
///
/// # Safety
/// As `rm_wasm_fit_line_bces`, with `out` writable for 10 doubles.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_wasm_fit_line_scatter_ml(
    x: *const f64,
    y: *const f64,
    sx: *const f64,
    sy: *const f64,
    rho: *const f64,
    n: usize,
    out: *mut f64,
) -> i32 {
    // SAFETY: the caller guarantees the buffers.
    let Some((x, y, sx, sy, rho)) = (unsafe { data(x, y, sx, sy, rho, n) }) else {
        return FIT_NULL_POINTER;
    };
    if out.is_null() {
        return FIT_NULL_POINTER;
    }
    let (mut p, mut c) = ([0.0; 2], [0.0; 4]);
    match fit_line_scatter_ml(x, y, sx, sy, rho, &mut p, &mut c) {
        Err(e) => fit_status(e),
        Ok(f) => {
            let tail = [
                f.intrinsic_sd,
                f.intrinsic_variance,
                f.intrinsic_variance_sd.unwrap_or(f64::NAN),
                f.ln_likelihood,
            ];
            // SAFETY: `out` is writable for 10 doubles.
            unsafe { put(out, &with_tail(pc(p, c), tail)) };
            0
        }
    }
}

/// Bayesian line fit with upper limits. `upper` is null or `n` doubles (nonzero: upper limit).
/// `chain` is null or writable for `3 * samples` doubles (alpha, beta, sigma^2 per sample).
/// `out` holds 9 doubles: `alpha, beta, var alpha, cov, cov, var beta, mean sigma, sd sigma, samples`.
///
/// # Safety
/// As `rm_wasm_fit_line_bces`; a non-null `upper` is readable for `n` doubles.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_wasm_fit_line_bayes(
    x: *const f64,
    y: *const f64,
    sx: *const f64,
    sy: *const f64,
    rho: *const f64,
    upper: *const f64,
    n: usize,
    components: usize,
    burn_in: usize,
    samples: usize,
    thin: usize,
    seed: u64,
    chain: *mut f64,
    out: *mut f64,
) -> i32 {
    // SAFETY: the caller guarantees the buffers.
    let Some((x, y, sx, sy, rho)) = (unsafe { data(x, y, sx, sy, rho, n) }) else {
        return FIT_NULL_POINTER;
    };
    if out.is_null() {
        return FIT_NULL_POINTER;
    }
    // SAFETY: a null `upper` gives None; otherwise it is readable for `n` doubles.
    let flags: Option<Vec<bool>> =
        unsafe { doubles(upper, n) }.map(|u| u.iter().map(|&v| v != 0.0).collect());
    let d = LineBayesData {
        x,
        y,
        sx,
        sy,
        rho,
        upper_limit: flags.as_deref(),
    };
    let o = LineBayesOptions {
        components,
        burn_in,
        samples,
        thin,
        seed,
    };
    let mut work = vec![0.0; ricemath_uncertain::line_bayes::line_bayes_work_len(n, components)];
    let mut buffer = vec![
        0.0;
        if chain.is_null() {
            0
        } else {
            samples.saturating_mul(3)
        }
    ];
    let (mut p, mut c) = ([0.0; 2], [0.0; 4]);
    let chain_slice = if chain.is_null() {
        None
    } else {
        Some(buffer.as_mut_slice())
    };
    match fit_line_bayes(&d, &o, &mut work, chain_slice, &mut p, &mut c) {
        Err(e) => fit_status(e),
        Ok(f) => {
            if !chain.is_null() {
                // SAFETY: `chain` is writable for `3 * samples` doubles.
                unsafe { put(chain, &buffer) };
            }
            let v = with_tail(pc(p, c), [f.scatter_mean, f.scatter_sd, count(f.samples)]);
            // SAFETY: `out` is writable for 9 doubles.
            unsafe { put(out, &v) };
            0
        }
    }
}
