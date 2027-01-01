//! Least-squares fits of data with uncertainties.
//!
//! Every fit gives the parameters, the covariance matrix of the parameters, chi squared and
//! the degrees of freedom. The covariance matrix keeps the correlation between the
//! parameters; `fit_parameters` turns the result into `Uncertain`
//! values, so that the correlation goes on into later calculations.
//!
//! The core uses `f64` only, no allocation and no standard library: the caller gives the
//! output slices and the work memory. Square roots go through the `libm` boundary of the crate.
//! The equations come from the least-squares condition, derived in `docs/expansion/fit-with-uncertainties-rs.md`.
//! Method names: weighted least squares, effective-variance straight-line fit with
//! uncertainties in both coordinates (the York equations), generalised least squares.

#[cfg(feature = "alloc")]
use alloc::vec::Vec;
use core::fmt;

/// Error of a fit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum FitError {
    /// There are fewer points than parameters.
    TooFewPoints,
    /// Slice lengths do not match each other.
    DimensionMismatch,
    /// A value is NaN or infinite.
    NonFinite,
    /// A standard deviation is zero, negative or not finite, or a correlation is not inside (-1, 1).
    InvalidUncertainty,
    /// The normal equations have no unique solution (for example all x equal).
    Singular,
    /// The covariance matrix of the data is not positive definite.
    NotPositiveDefinite,
    /// The work slice is shorter than the documented length.
    WorkTooSmall,
    /// Scaling by the reduced chi squared needs at least one degree of freedom.
    NoDegreesOfFreedom,
    /// The iteration of the York fit did not converge.
    NoConvergence,
}

impl fmt::Display for FitError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::TooFewPoints => "fewer points than parameters",
            Self::DimensionMismatch => "slice lengths do not match",
            Self::NonFinite => "a value is not finite",
            Self::InvalidUncertainty => "invalid standard deviation or correlation",
            Self::Singular => "the normal equations are singular",
            Self::NotPositiveDefinite => "the data covariance is not positive definite",
            Self::WorkTooSmall => "the work slice is too short",
            Self::NoDegreesOfFreedom => "no degrees of freedom to scale by",
            Self::NoConvergence => "the iteration did not converge",
        })
    }
}

#[cfg(feature = "std")]
impl core::error::Error for FitError {}

/// Goodness-of-fit numbers of a fit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FitStats {
    /// Chi squared of the fitted parameters, before any scaling (dimensionless).
    pub chi2: f64,
    /// Degrees of freedom: points minus parameters.
    pub dof: usize,
    /// Factor applied to the covariance matrix: 1 when scaling is off, else chi2 / dof.
    pub scale: f64,
}

const MAX_ITER: usize = 1000;
const TOL: f64 = 1e-14;

fn positive(s: f64) -> Result<(), FitError> {
    if s.is_finite() && s > 0.0 {
        Ok(())
    } else {
        Err(FitError::InvalidUncertainty)
    }
}

fn all_finite(v: &[f64]) -> Result<(), FitError> {
    if v.iter().all(|a| a.is_finite()) {
        Ok(())
    } else {
        Err(FitError::NonFinite)
    }
}

fn ipow(x: f64, n: usize) -> f64 {
    let mut r = 1.0;
    for _ in 0..n {
        r *= x;
    }
    r
}

/// Applies the optional scaling by chi2 / dof and builds the statistics.
fn finish(
    chi2: f64,
    n: usize,
    p: usize,
    scale: bool,
    cov: &mut [f64],
) -> Result<FitStats, FitError> {
    let dof = n - p;
    let mut factor = 1.0;
    if scale {
        if dof == 0 {
            return Err(FitError::NoDegreesOfFreedom);
        }
        // `dof` is far below 2^53 for any slice, so the conversion is exact.
        factor = chi2 / f64::from(u32::try_from(dof).map_err(|_| FitError::DimensionMismatch)?);
        for c in cov.iter_mut() {
            *c *= factor;
        }
    }
    Ok(FitStats {
        chi2,
        dof,
        scale: factor,
    })
}

/// Element `i` of `s`; NaN when `i` is out of range, which the length checks of every caller rule out.
fn at(s: &[f64], i: usize) -> f64 {
    s.get(i).copied().unwrap_or(f64::NAN)
}

/// Sets element `i` of `s` to `v`; an index out of range changes nothing (the callers check the lengths).
fn put(s: &mut [f64], i: usize, v: f64) {
    if let Some(e) = s.get_mut(i) {
        *e = v;
    }
}

/// Adds `v` to element `i` of `s`; an index out of range changes nothing.
fn add(s: &mut [f64], i: usize, v: f64) {
    if let Some(e) = s.get_mut(i) {
        *e += v;
    }
}

/// Cholesky factor in place (lower triangle of the `n` by `n` row-major `a`).
fn cholesky(a: &mut [f64], n: usize) -> bool {
    for i in 0..n {
        for j in 0..=i {
            let mut s = at(a, i * n + j);
            for k in 0..j {
                s -= at(a, i * n + k) * at(a, j * n + k);
            }
            if i == j {
                if !(s > 0.0 && s.is_finite()) {
                    return false;
                }
                put(a, i * n + i, crate::math::sqrt(s));
            } else {
                put(a, i * n + j, s / at(a, j * n + j));
            }
        }
    }
    true
}

/// Solves `L L^T x = v` in place for the Cholesky factor `l`.
fn chol_solve(l: &[f64], n: usize, v: &mut [f64]) {
    for i in 0..n {
        let mut s = at(v, i);
        for k in 0..i {
            s -= at(l, i * n + k) * at(v, k);
        }
        put(v, i, s / at(l, i * n + i));
    }
    for i in (0..n).rev() {
        let mut s = at(v, i);
        for k in (i + 1)..n {
            s -= at(l, k * n + i) * at(v, k);
        }
        put(v, i, s / at(l, i * n + i));
    }
}

/// Solves the normal equations `a x = params` (the right side is in `params`) and writes
/// the inverse of `a` into `cov`. `a` is destroyed.
fn solve_normal(
    a: &mut [f64],
    p: usize,
    params: &mut [f64],
    cov: &mut [f64],
) -> Result<(), FitError> {
    if !cholesky(a, p) {
        return Err(FitError::Singular);
    }
    chol_solve(a, p, params);
    for (j, row) in cov.chunks_mut(p.max(1)).enumerate().take(p) {
        row.fill(0.0);
        put(row, j, 1.0);
        chol_solve(a, p, row);
    }
    if params.iter().chain(cov.iter()).all(|v| v.is_finite()) {
        Ok(())
    } else {
        Err(FitError::Singular)
    }
}

/// Work length (in `f64`) of [`fit_polynomial`] (with `p = degree + 1`) and [`fit_linear_model`].
///
/// # Usage
/// Allocate a slice of this length and pass it as `work`. `p` is the number of parameters.
///
/// # Examples
/// ```
/// assert_eq!(ricemath_uncertain::fit::work_len_normal(3), 9);
/// ```
///
/// # See also
/// - [`fit_polynomial`]: uses it.
/// - [`fit_linear_model`]: uses it.
/// - [`work_len_gls`]: the length for the full covariance fit.
///
/// # References
/// Method: `docs/methods/fit.md#work_len_normal` (kind: definition).
/// - No outside source: the section gives the definition or the derivation.
#[must_use]
pub const fn work_len_normal(p: usize) -> usize {
    p * p
}

/// Work length (in `f64`) of [`fit_gls`] for `n` points and `p` parameters.
///
/// # Usage
/// Allocate a slice of this length and pass it as `work`.
///
/// # Examples
/// ```
/// assert_eq!(ricemath_uncertain::fit::work_len_gls(6, 2), 36 + 12 + 6 + 4);
/// ```
///
/// # See also
/// - [`fit_gls`]: uses it.
/// - [`work_len_normal`]: the length for the diagonal fits.
///
/// # References
/// Method: `docs/methods/fit.md#work_len_gls` (kind: definition).
/// - No outside source: the section gives the definition or the derivation.
#[must_use]
pub const fn work_len_gls(n: usize, p: usize) -> usize {
    n * n + n * p + n + p * p
}

/// Fits the straight line `y = a + b x` with uncertainty in `y` only (weighted least squares).
///
/// `params` gets `[a, b]` (`a` in the unit of `y`, `b` in the unit of `y` per unit of `x`).
/// `cov` gets the row-major covariance matrix `[var a, cov ab, cov ab, var b]`. The weights
/// are `1 / sy^2`.
///
/// # Usage
/// Plain call: `scale_by_reduced_chi2 = false` keeps the given uncertainties. Set it to
/// `true` only when you trust the shape of the model but not the size of `sy`: it multiplies
/// the covariance by chi2 / dof (needs at least 3 points).
///
/// # Errors
/// Fewer than 2 points gives `TooFewPoints`; slices of unequal length give
/// `DimensionMismatch`; a NaN or infinite value gives `NonFinite`; a zero, negative or
/// non-finite `sy` gives `InvalidUncertainty`; all `x` equal gives `Singular`; scaling with
/// 2 points gives `NoDegreesOfFreedom`.
///
/// # Examples
/// ```
/// use ricemath_uncertain::fit::fit_line_weighted;
/// let (mut p, mut c) = ([0.0; 2], [0.0; 4]);
/// let s = fit_line_weighted(&[0.0, 1.0, 2.0], &[1.0, 3.0, 5.0], &[0.5; 3], false, &mut p, &mut c)?;
/// assert!((p[0] - 1.0).abs() < 1e-12 && (p[1] - 2.0).abs() < 1e-12);
/// assert!(s.chi2 < 1e-20 && s.dof == 1);
/// # Ok::<(), ricemath_uncertain::fit::FitError>(())
/// ```
///
/// # See also
/// - [`fit_line_york`]: uncertainty in `x` as well.
/// - [`fit_polynomial`]: higher degree.
/// - [`line_predict`]: value and uncertainty at a given `x`.
///
/// # References
/// Method: `docs/methods/fit.md#fit_line_weighted` (kind: derived).
/// - No outside source: the section gives the definition or the derivation.
pub fn fit_line_weighted(
    x: &[f64],
    y: &[f64],
    sy: &[f64],
    scale_by_reduced_chi2: bool,
    params: &mut [f64; 2],
    cov: &mut [f64; 4],
) -> Result<FitStats, FitError> {
    let n = x.len();
    if y.len() != n || sy.len() != n {
        return Err(FitError::DimensionMismatch);
    }
    if n < 2 {
        return Err(FitError::TooFewPoints);
    }
    all_finite(x)?;
    all_finite(y)?;
    sy.iter().try_for_each(|&s| positive(s))?;
    let (a, b, stt, xbar, sw) = wline_core(x, y, sy, 0.0)?;
    let mut chi2 = 0.0;
    for i in 0..n {
        let r = (at(y, i) - a - b * at(x, i)) / at(sy, i);
        chi2 += r * r;
    }
    *params = [a, b];
    *cov = [
        1.0 / sw + xbar * xbar / stt,
        -xbar / stt,
        -xbar / stt,
        1.0 / stt,
    ];
    finish(chi2, n, 2, scale_by_reduced_chi2, cov)
}

/// Weighted line with weights `1 / sy^2`: returns `a, b, Stt, xbar, sum of weights`.
fn wline_core(
    x: &[f64],
    y: &[f64],
    sy: &[f64],
    s: f64,
) -> Result<(f64, f64, f64, f64, f64), FitError> {
    let (mut sw, mut sx, mut sy_) = (0.0, 0.0, 0.0);
    for i in 0..x.len() {
        let w = 1.0 / (at(sy, i) * at(sy, i) + s);
        sw += w;
        sx += w * at(x, i);
        sy_ += w * at(y, i);
    }
    let (xbar, ybar) = (sx / sw, sy_ / sw);
    let (mut stt, mut sty) = (0.0, 0.0);
    for i in 0..x.len() {
        let w = 1.0 / (at(sy, i) * at(sy, i) + s);
        let t = at(x, i) - xbar;
        stt += w * t * t;
        sty += w * t * (at(y, i) - ybar);
    }
    if !(stt > 0.0 && stt.is_finite() && sw.is_finite()) {
        return Err(FitError::Singular);
    }
    let b = sty / stt;
    Ok((ybar - b * xbar, b, stt, xbar, sw))
}

pub(crate) fn york_check(
    x: &[f64],
    y: &[f64],
    sx: &[f64],
    sy: &[f64],
    rho: Option<&[f64]>,
) -> Result<(), FitError> {
    let n = x.len();
    if y.len() != n || sx.len() != n || sy.len() != n || rho.is_some_and(|r| r.len() != n) {
        return Err(FitError::DimensionMismatch);
    }
    if n < 2 {
        return Err(FitError::TooFewPoints);
    }
    for v in [x, y, sx, sy] {
        all_finite(v)?;
    }
    sy.iter().try_for_each(|&s| positive(s))?;
    if sx.iter().any(|&s| s.is_nan() || s < 0.0) {
        return Err(FitError::InvalidUncertainty);
    }
    let r_of = |i: usize| rho.map_or(0.0, |r| at(r, i));
    for i in 0..n {
        let r = r_of(i);
        if !(r.is_finite() && r > -1.0 && r < 1.0) {
            return Err(FitError::InvalidUncertainty);
        }
    }
    Ok(())
}

/// Fits the straight line `y = a + b x` with uncertainties in both `x` and `y`.
///
/// The sum minimised is the sum over points of `(y - a - b x)^2 / v` with
/// `v = sy^2 + b^2 sx^2 - 2 b rho sx sy`: the chi squared with the true `x` of each point
/// eliminated. The slope comes from an iteration of the stationarity condition; the
/// covariance matrix is twice the inverse of the second derivatives of the sum at the minimum.
///
/// # Usage
/// Plain call: `rho = None` means x and y errors of a point are independent. Give
/// `Some(&rho)` with one correlation coefficient per point (inside -1 and 1) when they are
/// not. `sx` may be 0 for a point with exact `x`; `sy` must be above 0. Units as in
/// [`fit_line_weighted`]. `scale_by_reduced_chi2` is off by default in the sense of the
/// plain call: pass `false`.
///
/// # Errors
/// As [`fit_line_weighted`]; also a negative `sx` or `|rho| >= 1` gives
/// `InvalidUncertainty`, and an iteration that does not settle in 1000 steps gives
/// `NoConvergence`.
///
/// # Examples
/// ```
/// use ricemath_uncertain::fit::fit_line_york;
/// let (mut p, mut c) = ([0.0; 2], [0.0; 4]);
/// let x = [0.0, 1.0, 2.0, 3.0];
/// let y = [1.1, 2.9, 5.2, 6.9];
/// fit_line_york(&x, &y, &[0.1; 4], &[0.2; 4], None, false, &mut p, &mut c)?;
/// assert!((p[1] - 2.0).abs() < 0.2);
/// # Ok::<(), ricemath_uncertain::fit::FitError>(())
/// ```
///
/// # See also
/// - [`fit_line_weighted`]: the same line when `sx` is 0 for all points.
/// - [`line_predict`]: value and uncertainty at a given `x`.
/// - [`fit_parameters`]: the result as correlated uncertain values.
///
/// # References
/// Method: `docs/methods/fit.md#fit_line_york` (kind: algorithm).
pub fn fit_line_york(
    x: &[f64],
    y: &[f64],
    sx: &[f64],
    sy: &[f64],
    rho: Option<&[f64]>,
    scale_by_reduced_chi2: bool,
    params: &mut [f64; 2],
    cov: &mut [f64; 4],
) -> Result<FitStats, FitError> {
    york_check(x, y, sx, sy, rho)?;
    let chi2 = york_core(x, y, sx, sy, rho, 0.0, params, cov)?;
    finish(chi2, x.len(), 2, scale_by_reduced_chi2, cov)
}

/// The steps of the York fit with the variance `s` added to every `sy^2`; returns chi squared.
/// The inputs are checked by the caller.
pub(crate) fn york_core(
    x: &[f64],
    y: &[f64],
    sx: &[f64],
    sy: &[f64],
    rho: Option<&[f64]>,
    s: f64,
    params: &mut [f64; 2],
    cov: &mut [f64; 4],
) -> Result<f64, FitError> {
    let n = x.len();
    let r_of = |i: usize| rho.map_or(0.0, |r| at(r, i));
    // Start from the line that ignores the uncertainty in x.
    let (_, mut b, ..) = wline_core(x, y, sy, s)?;
    let v_of = |i: usize, b: f64| {
        at(sy, i) * at(sy, i) + s + b * b * at(sx, i) * at(sx, i)
            - 2.0 * b * r_of(i) * at(sx, i) * at(sy, i)
    };
    // Weighted means of x and y for the weights at slope `b`.
    let means = |b: f64| {
        let (mut sw, mut swx, mut swy) = (0.0, 0.0, 0.0);
        for i in 0..n {
            let w = 1.0 / v_of(i, b);
            sw += w;
            swx += w * at(x, i);
            swy += w * at(y, i);
        }
        (swx / sw, swy / sw)
    };
    let mut converged = false;
    for _ in 0..MAX_ITER {
        let (xbar, ybar) = means(b);
        let (mut num, mut den) = (0.0, 0.0);
        for i in 0..n {
            let w = 1.0 / v_of(i, b);
            let (u, v) = (at(x, i) - xbar, at(y, i) - ybar);
            let res = v - b * u;
            let c = b * at(sx, i) * at(sx, i) - r_of(i) * at(sx, i) * at(sy, i);
            let beta = u + w * res * c;
            num += w * beta * v;
            den += w * beta * u;
        }
        let next = num / den;
        if !next.is_finite() {
            return Err(FitError::Singular);
        }
        let done = (next - b).abs() <= TOL * (next.abs() + b.abs());
        b = next;
        if done {
            converged = true;
            break;
        }
    }
    if !converged {
        return Err(FitError::NoConvergence);
    }
    let (xbar, ybar) = means(b);
    let a = ybar - b * xbar;
    // Second derivatives of S(a, b) at the minimum; the covariance is 2 H^-1.
    let (mut haa, mut hab, mut hbb, mut chi2) = (0.0, 0.0, 0.0, 0.0);
    for i in 0..n {
        let v = v_of(i, b);
        let w = 1.0 / v;
        let r = at(y, i) - a - b * at(x, i);
        let dv = 2.0 * b * at(sx, i) * at(sx, i) - 2.0 * r_of(i) * at(sx, i) * at(sy, i);
        let ddv = 2.0 * at(sx, i) * at(sx, i);
        chi2 += r * r * w;
        haa += 2.0 * w;
        hab += 2.0 * (w * at(x, i) + dv * w * w * r);
        hbb += 2.0 * w * at(x, i) * at(x, i)
            + 4.0 * dv * w * w * at(x, i) * r
            + w * w * r * r * (2.0 * dv * dv * w - ddv);
    }
    let det = haa * hbb - hab * hab;
    if !(det > 0.0 && haa > 0.0 && det.is_finite()) {
        return Err(FitError::Singular);
    }
    *params = [a, b];
    *cov = [
        2.0 * hbb / det,
        -2.0 * hab / det,
        -2.0 * hab / det,
        2.0 * haa / det,
    ];
    Ok(chi2)
}

/// Fits a polynomial `y = c0 + c1 x + ... + cd x^d` with uncertainty in `y` only.
///
/// `params` has `degree + 1` entries `c0..cd` (`ck` in the unit of `y` per unit of `x` to the
/// power `k`). `cov` has `(degree + 1)^2` entries, row-major.
///
/// # Usage
/// `work` needs [`work_len_normal`]`(degree + 1)` entries. `scale_by_reduced_chi2` is `false`
/// in the plain call. The normal equations are solved by a Cholesky factorisation: the
/// accuracy falls as the degree rises or when `x` is far from 0 relative to its spread;
/// shift `x` to its mean for degree above 4.
///
/// # Errors
/// Fewer points than `degree + 1` gives `TooFewPoints`; wrong slice lengths give
/// `DimensionMismatch`; a short `work` gives `WorkTooSmall`; other errors as
/// [`fit_line_weighted`].
///
/// # Examples
/// ```
/// use ricemath_uncertain::fit::{fit_polynomial, work_len_normal};
/// let x = [0.0, 1.0, 2.0, 3.0, 4.0];
/// let y = [1.0, 2.0, 5.0, 10.0, 17.0]; // 1 + x^2
/// let (mut p, mut c, mut w) = ([0.0; 3], [0.0; 9], [0.0; 9]);
/// assert_eq!(w.len(), work_len_normal(3));
/// fit_polynomial(&x, &y, &[0.1; 5], 2, false, &mut p, &mut c, &mut w)?;
/// assert!((p[2] - 1.0).abs() < 1e-9);
/// # Ok::<(), ricemath_uncertain::fit::FitError>(())
/// ```
///
/// # See also
/// - [`fit_line_weighted`]: degree 1 without work memory.
/// - [`fit_linear_model`]: any basis functions.
/// - [`work_len_normal`]: the work length.
///
/// # References
/// Method: `docs/methods/fit.md#fit_polynomial` (kind: derived).
/// - No outside source: the section gives the definition or the derivation.
pub fn fit_polynomial(
    x: &[f64],
    y: &[f64],
    sy: &[f64],
    degree: usize,
    scale_by_reduced_chi2: bool,
    params: &mut [f64],
    cov: &mut [f64],
    work: &mut [f64],
) -> Result<FitStats, FitError> {
    let n = x.len();
    let p = degree + 1;
    if y.len() != n || sy.len() != n || params.len() != p || cov.len() != p * p {
        return Err(FitError::DimensionMismatch);
    }
    if n < p {
        return Err(FitError::TooFewPoints);
    }
    if work.len() < work_len_normal(p) {
        return Err(FitError::WorkTooSmall);
    }
    all_finite(x)?;
    all_finite(y)?;
    sy.iter().try_for_each(|&s| positive(s))?;
    let a = work.get_mut(..p * p).ok_or(FitError::WorkTooSmall)?;
    a.fill(0.0);
    params.fill(0.0);
    for i in 0..n {
        let w = 1.0 / (at(sy, i) * at(sy, i));
        for j in 0..p {
            add(params, j, w * ipow(at(x, i), j) * at(y, i));
            for k in 0..p {
                add(a, j * p + k, w * ipow(at(x, i), j + k));
            }
        }
    }
    solve_normal(a, p, params, cov)?;
    let mut chi2 = 0.0;
    for i in 0..n {
        let mut fit = 0.0;
        for j in (0..p).rev() {
            fit = fit * at(x, i) + at(params, j);
        }
        let r = (at(y, i) - fit) / at(sy, i);
        chi2 += r * r;
    }
    finish(chi2, n, p, scale_by_reduced_chi2, cov)
}

/// Fits a general model that is linear in its parameters: `y = sum_j params[j] * design[i][j]`.
///
/// `design` is the row-major `n` by `p` matrix of the basis functions at each `x`
/// (dimensionless or in the unit of `y` per unit of the parameter). `params` has `p`
/// entries and `cov` has `p * p`. The weights are `1 / sy^2`.
///
/// # Usage
/// `work` needs [`work_len_normal`]`(p)` entries. Build the design matrix yourself, for
/// example the columns `1`, `x` and `sin(x)`. Plain call: `scale_by_reduced_chi2 = false`.
///
/// # Errors
/// `design.len()` not equal to `n * p` gives `DimensionMismatch`; other errors as
/// [`fit_polynomial`]. A design with linearly dependent columns gives `Singular`.
///
/// # Examples
/// ```
/// use ricemath_uncertain::fit::fit_linear_model;
/// // y = 2 + 3 z with the basis [1, z].
/// let design = [1.0, 0.0, 1.0, 1.0, 1.0, 2.0];
/// let y = [2.0, 5.0, 8.0];
/// let (mut p, mut c, mut w) = ([0.0; 2], [0.0; 4], [0.0; 4]);
/// fit_linear_model(&design, 2, &y, &[0.1; 3], false, &mut p, &mut c, &mut w)?;
/// assert!((p[1] - 3.0).abs() < 1e-9);
/// # Ok::<(), ricemath_uncertain::fit::FitError>(())
/// ```
///
/// # See also
/// - [`fit_polynomial`]: the powers of `x` as basis.
/// - [`fit_gls`]: correlated errors in `y`.
/// - [`fit_parameters`]: the result as correlated uncertain values.
///
/// # References
/// Method: `docs/methods/fit.md#fit_linear_model` (kind: derived).
/// - No outside source: the section gives the definition or the derivation.
pub fn fit_linear_model(
    design: &[f64],
    p: usize,
    y: &[f64],
    sy: &[f64],
    scale_by_reduced_chi2: bool,
    params: &mut [f64],
    cov: &mut [f64],
    work: &mut [f64],
) -> Result<FitStats, FitError> {
    let n = y.len();
    if p == 0 || sy.len() != n || design.len() != n * p || params.len() != p || cov.len() != p * p {
        return Err(FitError::DimensionMismatch);
    }
    if n < p {
        return Err(FitError::TooFewPoints);
    }
    if work.len() < work_len_normal(p) {
        return Err(FitError::WorkTooSmall);
    }
    all_finite(design)?;
    all_finite(y)?;
    sy.iter().try_for_each(|&s| positive(s))?;
    let a = work.get_mut(..p * p).ok_or(FitError::WorkTooSmall)?;
    a.fill(0.0);
    params.fill(0.0);
    for (i, row) in design.chunks_exact(p.max(1)).enumerate().take(n) {
        let w = 1.0 / (at(sy, i) * at(sy, i));
        for j in 0..p {
            add(params, j, w * at(row, j) * at(y, i));
            for k in 0..p {
                add(a, j * p + k, w * at(row, j) * at(row, k));
            }
        }
    }
    solve_normal(a, p, params, cov)?;
    let mut chi2 = 0.0;
    for (i, row) in design.chunks_exact(p.max(1)).enumerate().take(n) {
        let fit: f64 = row.iter().zip(params.iter()).map(|(d, c)| d * c).sum();
        let r = (at(y, i) - fit) / at(sy, i);
        chi2 += r * r;
    }
    finish(chi2, n, p, scale_by_reduced_chi2, cov)
}

/// Generalised least squares: a linear model with a full covariance matrix of the data `y`.
///
/// `cov_y` is the row-major `n` by `n` covariance matrix of `y` (unit of `y` squared); only
/// its lower triangle is read. The chi squared is `r^T cov_y^-1 r` for the residual `r`.
///
/// # Usage
/// `work` needs [`work_len_gls`]`(n, p)` entries. Plain call: `scale_by_reduced_chi2 = false`.
/// The design matrix is as in [`fit_linear_model`]. The data are whitened by the Cholesky
/// factor of `cov_y`.
///
/// # Errors
/// A `cov_y` that is not positive definite gives `NotPositiveDefinite`; other errors as
/// [`fit_linear_model`].
///
/// # Examples
/// ```
/// use ricemath_uncertain::fit::{fit_gls, work_len_gls};
/// let design = [1.0, 0.0, 1.0, 1.0, 1.0, 2.0];
/// let y = [1.0, 3.1, 4.9];
/// let cov_y = [0.04, 0.01, 0.0, 0.01, 0.04, 0.0, 0.0, 0.0, 0.04];
/// let (mut p, mut c) = ([0.0; 2], [0.0; 4]);
/// let mut w = [0.0; 3 * 3 + 3 * 2 + 3 + 4];
/// assert_eq!(w.len(), work_len_gls(3, 2));
/// let s = fit_gls(&design, 2, &y, &cov_y, false, &mut p, &mut c, &mut w)?;
/// assert_eq!(s.dof, 1);
/// # Ok::<(), ricemath_uncertain::fit::FitError>(())
/// ```
///
/// # See also
/// - [`fit_linear_model`]: the same fit when `cov_y` is diagonal.
/// - [`work_len_gls`]: the work length.
/// - [`fit_parameters`]: the result as correlated uncertain values.
///
/// # References
/// Method: `docs/methods/fit.md#fit_gls` (kind: derived).
/// - No outside source: the section gives the definition or the derivation.
pub fn fit_gls(
    design: &[f64],
    p: usize,
    y: &[f64],
    cov_y: &[f64],
    scale_by_reduced_chi2: bool,
    params: &mut [f64],
    cov: &mut [f64],
    work: &mut [f64],
) -> Result<FitStats, FitError> {
    let n = y.len();
    if p == 0
        || cov_y.len() != n * n
        || design.len() != n * p
        || params.len() != p
        || cov.len() != p * p
    {
        return Err(FitError::DimensionMismatch);
    }
    if n < p {
        return Err(FitError::TooFewPoints);
    }
    if work.len() < work_len_gls(n, p) {
        return Err(FitError::WorkTooSmall);
    }
    all_finite(design)?;
    all_finite(y)?;
    all_finite(cov_y)?;
    let (l, rest) = work.split_at_mut(n * n);
    let (z, rest) = rest.split_at_mut(n * p);
    let (zy, rest) = rest.split_at_mut(n);
    let a = rest.get_mut(..p * p).ok_or(FitError::WorkTooSmall)?;
    l.copy_from_slice(cov_y);
    if !cholesky(l, n) {
        return Err(FitError::NotPositiveDefinite);
    }
    // Whiten: solve L zy = y and L Z = design (forward substitution only).
    for i in 0..n {
        let mut s = at(y, i);
        for k in 0..i {
            s -= at(l, i * n + k) * at(zy, k);
        }
        put(zy, i, s / at(l, i * n + i));
        for j in 0..p {
            let mut t = at(design, i * p + j);
            for k in 0..i {
                t -= at(l, i * n + k) * at(z, k * p + j);
            }
            put(z, i * p + j, t / at(l, i * n + i));
        }
    }
    a.fill(0.0);
    params.fill(0.0);
    for i in 0..n {
        for j in 0..p {
            add(params, j, at(z, i * p + j) * at(zy, i));
            for k in 0..p {
                add(a, j * p + k, at(z, i * p + j) * at(z, i * p + k));
            }
        }
    }
    solve_normal(a, p, params, cov)?;
    let mut chi2 = 0.0;
    for i in 0..n {
        let fit: f64 = (0..p).map(|j| at(z, i * p + j) * at(params, j)).sum();
        let r = at(zy, i) - fit;
        chi2 += r * r;
    }
    finish(chi2, n, p, scale_by_reduced_chi2, cov)
}

/// Value and standard uncertainty of the fitted line `a + b x` at `x`.
///
/// The variance is `var a + 2 x cov ab + x^2 var b`: it includes the correlation of slope and
/// intercept. `x` is in the unit of the fitted `x`; the results are in the unit of `y`.
///
/// # Usage
/// Pass the `params` and `cov` that a line fit gave. For many later calculations use
/// [`fit_parameters`] instead and calculate with the uncertain values.
///
/// # Examples
/// ```
/// use ricemath_uncertain::fit::line_predict;
/// let (v, s) = line_predict(&[1.0, 2.0], &[0.04, -0.01, -0.01, 0.01], 1.0);
/// assert_eq!(v, 3.0);
/// assert!((s * s - 0.03).abs() < 1e-12);
/// ```
///
/// # See also
/// - [`fit_line_weighted`]: gives the inputs.
/// - [`fit_line_york`]: gives the inputs.
/// - [`fit_parameters`]: the same with correlated uncertain values.
///
/// # References
/// Method: `docs/methods/fit.md#line_predict` (kind: derived).
/// - No outside source: the section gives the definition or the derivation.
#[must_use]
pub fn line_predict(params: &[f64; 2], cov: &[f64; 4], x: f64) -> (f64, f64) {
    let var = at(cov, 0) + x * (at(cov, 1) + at(cov, 2)) + x * x * at(cov, 3);
    let sd = if var.is_finite() {
        crate::math::sqrt(var.max(0.0))
    } else {
        // The plain sum overflowed: rescale it; "not available" (NaN) when that fails too.
        crate::combine::scaled_quadratic_sd(&[1.0, x], cov).unwrap_or(f64::NAN)
    };
    (at(params, 0) + at(params, 1) * x, sd)
}

/// Turns fitted parameters and their covariance matrix into correlated `Uncertain` values.
///
/// Later calculations with the values keep the correlation between the parameters.
///
/// # Usage
/// Pass `params` and the row-major `cov` of any fit of this module (`cov.len() == params.len()^2`).
/// A nonlinear fit from another library (for example optim-small) gives its covariance
/// matrix the same way: pass its best-fit values and covariance here.
///
/// # Errors
/// A wrong `cov` length gives `DimensionMismatch`; an asymmetric or not positive
/// semidefinite matrix gives the matching `UncertainError`.
///
/// # Examples
/// ```
/// use ricemath_uncertain::fit::fit_parameters;
/// let v = fit_parameters(&[1.0, 2.0], &[0.04, -0.01, -0.01, 0.01])?;
/// let at_one = &v[0] + &v[1];
/// assert!((at_one.variance() - 0.03).abs() < 1e-12);
/// # Ok::<(), ricemath_uncertain::UncertainError>(())
/// ```
///
/// # See also
/// - `correlated_values`: the function it calls.
/// - [`line_predict`]: the no-allocation form for a line.
///
/// # References
/// Method: `docs/methods/fit.md#fit_parameters` (kind: definition).
/// - No outside source: the section gives the definition or the derivation.
#[cfg(feature = "alloc")]
pub fn fit_parameters(
    params: &[f64],
    cov: &[f64],
) -> Result<Vec<crate::Uncertain>, crate::UncertainError> {
    let p = params.len();
    if cov.len() != p * p {
        return Err(crate::UncertainError::DimensionMismatch);
    }
    let rows: Vec<Vec<f64>> = cov.chunks(p.max(1)).map(<[f64]>::to_vec).collect();
    crate::correlated_values(params, &rows)
}
