//! Line fits with intrinsic scatter and the Bayesian line fit, with a plain C ABI.
//!
//! Every function returns 0 or a fit status (1 to 9 as `FitError`, 100 for a null pointer) and
//! writes its numbers to `out`. A null `rho` means no correlation.

use super::{FIT_NULL_POINTER, doubles, fit_status};
use ricemath_uncertain::fit::FitError;
use ricemath_uncertain::line_bayes::{
    LineBayesData, LineBayesOptions, fit_line_bayes, line_bayes_work_len,
};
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

/// Reads the five data arrays, runs `f`, and writes its numbers to `out`. Returns 0, a fit
/// status, or `FIT_NULL_POINTER` when a required pointer is null.
///
/// # Safety
/// Each non-null pointer must be readable for `n` doubles; `out` writable for the numbers of `f`.
unsafe fn run(
    p: [*const f64; 5],
    n: usize,
    out: *mut f64,
    f: impl FnOnce(Data<'_>) -> Result<Vec<f64>, FitError>,
) -> i32 {
    // SAFETY: the caller guarantees each buffer for `n` doubles.
    let x = unsafe { doubles(p[0], n) };
    // SAFETY: as above.
    let y = unsafe { doubles(p[1], n) };
    // SAFETY: as above.
    let sx = unsafe { doubles(p[2], n) };
    // SAFETY: as above.
    let sy = unsafe { doubles(p[3], n) };
    // SAFETY: as above; a null `rho` gives None.
    let rho = unsafe { doubles(p[4], n) };
    let (Some(x), Some(y), Some(sx), Some(sy)) = (x, y, sx, sy) else {
        return FIT_NULL_POINTER;
    };
    if out.is_null() {
        return FIT_NULL_POINTER;
    }
    match f((x, y, sx, sy, rho)) {
        Err(e) => fit_status(e),
        Ok(v) => {
            // SAFETY: the caller supplies a writable `out` of this size.
            unsafe { core::slice::from_raw_parts_mut(out, v.len()) }.copy_from_slice(&v);
            0
        }
    }
}

/// Fixes the argument type of a closure for every lifetime.
fn hr<F: for<'a> FnOnce(Data<'a>) -> Result<Vec<f64>, FitError>>(f: F) -> F {
    f
}

fn pc(params: [f64; 2], cov: [f64; 4], tail: &[f64]) -> Vec<f64> {
    [params[0], params[1], cov[0], cov[1], cov[2], cov[3]]
        .into_iter()
        .chain(tail.iter().copied())
        .collect()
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
    let f = hr(|(x, y, sx, sy, rho)| {
        let line = match line {
            0 => BcesLine::YOnX,
            1 => BcesLine::XOnY,
            2 => BcesLine::Bisector,
            3 => BcesLine::Orthogonal,
            _ => return Err(FitError::InvalidUncertainty),
        };
        let (mut p, mut c) = ([0.0; 2], [0.0; 4]);
        let s = fit_line_bces(x, y, sx, sy, rho, line, &mut p, &mut c)?;
        Ok(pc(p, c, &[s.mean_x, s.mean_y, s.intrinsic_variance]))
    });
    // SAFETY: the caller guarantees the buffers.
    unsafe { run([x, y, sx, sy, rho], n, out, f) }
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
    let f = hr(|(x, y, sx, sy, rho)| line_chi2(x, y, sx, sy, rho, &[a, b], eps).map(|v| vec![v]));
    // SAFETY: the caller guarantees the buffers.
    unsafe { run([x, y, sx, sy, rho], n, out, f) }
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
    let f = hr(|(x, y, sx, sy, rho)| {
        line_ln_likelihood(x, y, sx, sy, rho, &[a, b], eps).map(|v| vec![v])
    });
    // SAFETY: the caller guarantees the buffers.
    unsafe { run([x, y, sx, sy, rho], n, out, f) }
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
    let f = hr(|(x, y, sx, sy, rho)| {
        let (mut p, mut c) = ([0.0; 2], [0.0; 4]);
        let f = fit_line_scatter(x, y, sx, sy, rho, &mut p, &mut c)?;
        Ok(pc(p, c, &[f.intrinsic_sd, f.chi2, count(f.dof)]))
    });
    // SAFETY: the caller guarantees the buffers.
    unsafe { run([x, y, sx, sy, rho], n, out, f) }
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
    let f = hr(|(x, y, sx, sy, rho)| {
        let (mut p, mut c) = ([0.0; 2], [0.0; 4]);
        let f = line_scatter_at_chi2(x, y, sx, sy, rho, target, &mut p, &mut c)?;
        Ok(pc(p, c, &[f.intrinsic_sd, f.chi2, count(f.dof)]))
    });
    // SAFETY: the caller guarantees the buffers.
    unsafe { run([x, y, sx, sy, rho], n, out, f) }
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
    let f = hr(|(x, y, sx, sy, rho)| {
        let (mut p, mut c) = ([0.0; 2], [0.0; 4]);
        let f = fit_line_scatter_ml(x, y, sx, sy, rho, &mut p, &mut c)?;
        let sd = f.intrinsic_variance_sd.unwrap_or(f64::NAN);
        Ok(pc(
            p,
            c,
            &[f.intrinsic_sd, f.intrinsic_variance, sd, f.ln_likelihood],
        ))
    });
    // SAFETY: the caller guarantees the buffers.
    unsafe { run([x, y, sx, sy, rho], n, out, f) }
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
    let f = hr(|(x, y, sx, sy, rho)| {
        // SAFETY: a null `upper` gives None; otherwise it is readable for `n` doubles.
        let upper = unsafe { doubles(upper, n) };
        let flags: Option<Vec<bool>> = upper.map(|u| u.iter().map(|&v| v != 0.0).collect());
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
        let mut work = vec![0.0; line_bayes_work_len(n, components)];
        let mut buffer = vec![
            0.0;
            if chain.is_null() {
                0
            } else {
                samples.saturating_mul(3)
            }
        ];
        let (mut p, mut c) = ([0.0; 2], [0.0; 4]);
        let slice = if chain.is_null() {
            None
        } else {
            Some(buffer.as_mut_slice())
        };
        let f = fit_line_bayes(&d, &o, &mut work, slice, &mut p, &mut c)?;
        if !chain.is_null() {
            // SAFETY: `chain` is writable for `3 * samples` doubles.
            unsafe { core::slice::from_raw_parts_mut(chain, buffer.len()) }
                .copy_from_slice(&buffer);
        }
        Ok(pc(p, c, &[f.scatter_mean, f.scatter_sd, count(f.samples)]))
    });
    // SAFETY: the caller guarantees the buffers.
    unsafe { run([x, y, sx, sy, rho], n, out, f) }
}
