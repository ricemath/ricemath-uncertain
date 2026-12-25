//! Straight-line fits `y = a + b x` with errors in both variables and intrinsic scatter in `y`.
//!
//! The line is `y = a + b x`. The data are the slices `x`, `y`, `sx` (0 or more), `sy`
//! (above 0) and `rho` (`None`, or one correlation coefficient per point), as in
//! [`fit_line_york`](crate::fit::fit_line_york). With `c_i = rho_i sx_i sy_i` and the variance
//! `s = eps^2` of the intrinsic scatter in `y`, the variance of the residual
//! `r_i = y_i - a - b x_i` is `V_i = sy_i^2 + b^2 sx_i^2 - 2 b c_i + s`.
//!
//! Contents: [`fit_line_bces`] (BCES estimators, Akritas & Bershady 1996, Astrophysical Journal 470, Eq. 9-31),
//! [`line_chi2`], [`line_ln_likelihood`], [`line_scatter_at_chi2`] (the scatter for a given
//! chi squared) and [`fit_line_scatter_ml`] (maximum likelihood).
//!
//! The scatter is in `y`: an exchange of `x` and `y` gives a different line. Subtract a pivot
//! (for example the mean) from `x` first, so that `a` and `b` do not correlate strongly.
//! The slopes of the bisector and the orthogonal line are derived from the BCES slopes of
//! the two regressions (see `docs/expansion/line-fits-with-scatter-rs.md`).
//!
//! Sources: `docs/sources/arxiv-astro-ph-9605002.pdf` (read: direct, Eq. 9-14, 22-31). The
//! likelihood and the scatter search are derived from the definition of the model.
#![expect(
    clippy::indexing_slicing,
    reason = "every slice length is checked once at the top of each function"
)]

use crate::fit::{FitError, york_check, york_core};
use crate::math::{log, sqrt};

/// Which BCES line to compute.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum BcesLine {
    /// BCES(Y|X): the regression of `y` on `x` (Eq. 9, 10).
    YOnX,
    /// BCES(X|Y): the regression of `x` on `y`, written as a slope in the (x, y) plane (Eq. 22, 23).
    XOnY,
    /// The bisector of the two regressions.
    Bisector,
    /// The orthogonal regression. It changes with the scale of the axes.
    Orthogonal,
}

/// Extra results of [`fit_line_bces`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BcesStats {
    /// Mean of `x` (unit of `x`).
    pub mean_x: f64,
    /// Mean of `y` (unit of `y`).
    pub mean_y: f64,
    /// `(1/n) sum r_i^2 - (1/n) sum (sy_i^2 + b^2 sx_i^2 - 2 b c_i)` for the selected line,
    /// in the unit of `y` squared. It can be negative.
    pub intrinsic_variance: f64,
}

/// Result of a fit for the intrinsic scatter in `y`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LineScatterFit {
    /// Standard deviation `eps` of the intrinsic scatter (unit of `y`).
    pub intrinsic_sd: f64,
    /// Chi squared of the line at this scatter (dimensionless).
    pub chi2: f64,
    /// Degrees of freedom: points minus 2.
    pub dof: usize,
}

/// Result of [`fit_line_scatter_ml`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LineScatterMlFit {
    /// Standard deviation `eps` of the intrinsic scatter (unit of `y`).
    pub intrinsic_sd: f64,
    /// Variance `eps^2` of the intrinsic scatter (unit of `y` squared).
    pub intrinsic_variance: f64,
    /// Standard deviation of `intrinsic_variance` from the inverse information; `None` when it is 0.
    pub intrinsic_variance_sd: Option<f64>,
    /// Natural logarithm of the likelihood at the maximum.
    pub ln_likelihood: f64,
}

fn check(
    x: &[f64],
    y: &[f64],
    sx: &[f64],
    sy: &[f64],
    rho: Option<&[f64]>,
    min_points: usize,
    sy_may_be_zero: bool,
) -> Result<(), FitError> {
    if sy_may_be_zero {
        let n = x.len();
        if y.len() != n || sx.len() != n || sy.len() != n || rho.is_some_and(|r| r.len() != n) {
            return Err(FitError::DimensionMismatch);
        }
        if n < min_points {
            return Err(FitError::TooFewPoints);
        }
        let finite = |v: &[f64]| v.iter().all(|a| a.is_finite());
        if !(finite(x) && finite(y) && finite(sx) && finite(sy)) {
            return Err(FitError::NonFinite);
        }
        if sx.iter().chain(sy).any(|&s| s.is_nan() || s < 0.0) {
            return Err(FitError::InvalidUncertainty);
        }
        if rho.is_some_and(|r| r.iter().any(|&v| !(v > -1.0 && v < 1.0))) {
            return Err(FitError::InvalidUncertainty);
        }
        Ok(())
    } else {
        york_check(x, y, sx, sy, rho)?;
        if x.len() < min_points {
            return Err(FitError::TooFewPoints);
        }
        Ok(())
    }
}

fn count(n: usize) -> f64 {
    crate::math::len_to_f64(n)
}

fn slope_bisector(b1: f64, b2: f64) -> f64 {
    let root = sqrt((1.0 + b1 * b1) * (1.0 + b2 * b2));
    if b1 * b2 < 1.0 {
        (b1 + b2) / (1.0 - b1 * b2 + root)
    } else {
        (b1 * b2 - 1.0 + root) / (b1 + b2)
    }
}

fn slope_orthogonal(b1: f64, b2: f64) -> f64 {
    let d = b2 - 1.0 / b1;
    let g = if b1 > 0.0 { 1.0 } else { -1.0 };
    let root = sqrt(4.0 + d * d);
    if d * g < 0.0 {
        2.0 * g / (root - g * d)
    } else {
        f64::midpoint(d, g * root)
    }
}

/// BCES line fit: slope and intercept with errors in both variables (and intrinsic scatter).
///
/// `params` gets `[a, b]` (`a` in the unit of `y`, `b` in the unit of `y` per unit of `x`);
/// `cov` gets `[var a, cov ab, cov ab, var b]`. `line` selects the regression.
///
/// # Usage
/// Plain call: `rho = None`, `line = BcesLine::YOnX`. `sy` may be 0 here. The variances are for
/// large `n` (asymptotic, Akritas & Bershady 1996); the orthogonal line changes with the scale of
/// the axes. `intrinsic_variance` of the result is the method-of-moments estimate of the scatter
/// variance for the selected line.
///
/// # Errors
/// Fewer than 3 points: `TooFewPoints`; slice lengths differ: `DimensionMismatch`; NaN or
/// infinite value: `NonFinite`; negative `sx` or `sy`, or `|rho| >= 1`: `InvalidUncertainty`;
/// `sum (x - mean)^2 - sum sx^2` (or the same for `y`) needed by the line and not above 0, or a
/// corrected covariance of 0 for a line other than `YOnX`: `Singular`.
///
/// # Examples
/// ```
/// use ricemath_uncertain::line_scatter::{BcesLine, fit_line_bces};
/// let (mut p, mut c) = ([0.0; 2], [0.0; 4]);
/// let x = [0.0, 1.0, 2.0, 3.0, 4.0];
/// let y = [1.0, 3.1, 4.9, 7.2, 8.8];
/// fit_line_bces(&x, &y, &[0.1; 5], &[0.2; 5], None, BcesLine::YOnX, &mut p, &mut c)?;
/// assert!((p[1] - 2.0).abs() < 0.1);
/// # Ok::<(), ricemath_uncertain::fit::FitError>(())
/// ```
///
/// # See also
/// - [`fit_line_scatter_ml`]: a likelihood fit with intrinsic scatter.
/// - [`line_chi2`]: chi squared of a line.
///
/// # References
/// Method: `docs/methods/line_scatter.md#fit_line_bces` (kind: algorithm).
/// - algorithm: Akritas, Michael G., Linear Regression for Astronomical Data with Measurement Errors and Intrinsic Scatter (1996), locator Eq. 9-14, 22-31, read directly.
pub fn fit_line_bces(
    x: &[f64],
    y: &[f64],
    sx: &[f64],
    sy: &[f64],
    rho: Option<&[f64]>,
    line: BcesLine,
    params: &mut [f64; 2],
    cov: &mut [f64; 4],
) -> Result<BcesStats, FitError> {
    check(x, y, sx, sy, rho, 3, true)?;
    let n = x.len();
    let nf = count(n);
    let c_of = |i: usize| rho.map_or(0.0, |r| r[i] * sx[i] * sy[i]);
    let (m1, m2) = (x.iter().sum::<f64>() / nf, y.iter().sum::<f64>() / nf);
    let (mut s11, mut s22, mut s12) = (0.0, 0.0, 0.0);
    for i in 0..n {
        let (u, v) = (x[i] - m1, y[i] - m2);
        s11 += u * u - sx[i] * sx[i];
        s22 += v * v - sy[i] * sy[i];
        s12 += u * v - c_of(i);
    }
    let need1 = !matches!(line, BcesLine::XOnY);
    let need2 = !matches!(line, BcesLine::YOnX);
    if (need1 && (s11.is_nan() || s11 <= 0.0))
        || (need2 && (s22.is_nan() || s22 <= 0.0))
        || (need2 && s12 == 0.0)
    {
        return Err(FitError::Singular);
    }
    let (b1, b2) = (
        if need1 { s12 / s11 } else { 0.0 },
        if need2 { s22 / s12 } else { 0.0 },
    );
    if !(b1.is_finite() && b2.is_finite()) || (matches!(line, BcesLine::Orthogonal) && b1 == 0.0) {
        return Err(FitError::Singular);
    }
    let (a1, a2) = (m2 - b1 * m1, m2 - b2 * m1);
    let (b, w1, w2) = bces_slope(line, b1, b2);
    let a = m2 - b * m1;
    let (d1, d2) = (s11 / nf, s12 / nf);
    let xi = |i: usize| {
        let (u, v) = (x[i] - m1, y[i] - m2);
        let c = c_of(i);
        let t1 = if w1 == 0.0 {
            0.0
        } else {
            (u * (y[i] - b1 * x[i] - a1) + b1 * sx[i] * sx[i] - c) / d1
        };
        let t2 = if w2 == 0.0 {
            0.0
        } else {
            (v * (y[i] - b2 * x[i] - a2) + b2 * c - sy[i] * sy[i]) / d2
        };
        w1 * t1 + w2 * t2
    };
    let zeta = |i: usize, xi_i: f64| y[i] - b * x[i] - m1 * xi_i;
    let (mut mx, mut mz) = (0.0, 0.0);
    for i in 0..n {
        let k = xi(i);
        mx += k;
        mz += zeta(i, k);
    }
    let (mx, mz) = (mx / nf, mz / nf);
    let (mut vxx, mut vzz, mut vxz) = (0.0, 0.0, 0.0);
    for i in 0..n {
        let k = xi(i);
        let (p, q) = (k - mx, zeta(i, k) - mz);
        vxx += p * p;
        vzz += q * q;
        vxz += p * q;
    }
    let f = 1.0 / (nf * nf);
    *params = [a, b];
    *cov = [vzz * f, vxz * f, vxz * f, vxx * f];
    let (rss, known) = bces_residuals(x, y, (sx, sy, rho), (a, b));
    Ok(BcesStats {
        mean_x: m1,
        mean_y: m2,
        intrinsic_variance: rss / nf - known / nf,
    })
}

fn bces_slope(line: BcesLine, b1: f64, b2: f64) -> (f64, f64, f64) {
    match line {
        BcesLine::YOnX => (b1, 1.0, 0.0),
        BcesLine::XOnY => (b2, 0.0, 1.0),
        BcesLine::Bisector => {
            let b3 = slope_bisector(b1, b2);
            let q = (b1 + b2) * sqrt((1.0 + b1 * b1) * (1.0 + b2 * b2));
            (b3, (1.0 + b2 * b2) * b3 / q, (1.0 + b1 * b1) * b3 / q)
        }
        BcesLine::Orthogonal => {
            let b4 = slope_orthogonal(b1, b2);
            let d = b2 - 1.0 / b1;
            let r = sqrt(4.0 + d * d);
            (b4, b4.abs() / (b1 * b1 * r), b4.abs() / r)
        }
    }
}

fn bces_residuals(
    x: &[f64],
    y: &[f64],
    (sx, sy, rho): (&[f64], &[f64], Option<&[f64]>),
    (a, b): (f64, f64),
) -> (f64, f64) {
    let c_of = |i: usize| rho.map_or(0.0, |r| r[i] * sx[i] * sy[i]);
    let (mut rss, mut known) = (0.0, 0.0);
    for i in 0..x.len() {
        let r = y[i] - a - b * x[i];
        rss += r * r;
        known += sy[i] * sy[i] + b * b * sx[i] * sx[i] - 2.0 * b * c_of(i);
    }
    (rss, known)
}

fn check_line(params: &[f64; 2], intrinsic_sd: f64) -> Result<(), FitError> {
    if !(params[0].is_finite() && params[1].is_finite()) {
        return Err(FitError::NonFinite);
    }
    if !(intrinsic_sd.is_finite() && intrinsic_sd >= 0.0) {
        return Err(FitError::InvalidUncertainty);
    }
    Ok(())
}

/// Chi squared `sum r_i^2 / V_i` of the line `params = [a, b]` with intrinsic scatter `intrinsic_sd`.
///
/// `V_i = sy_i^2 + b^2 sx_i^2 - 2 b c_i + intrinsic_sd^2` (Tremaine et al. 2002 add the scatter to
/// `sy^2`: cited by name only, locator missing, read: none; the term with
/// `c_i = rho_i sx_i sy_i` is derived). Dimensionless.
///
/// # Usage
/// Plain call: `rho = None`. Valid for 2 or more points, `sy` above 0, `intrinsic_sd >= 0`.
///
/// # Errors
/// As [`fit_line_york`](crate::fit::fit_line_york); a negative or non-finite `intrinsic_sd`
/// gives `InvalidUncertainty`; a non-finite parameter gives `NonFinite`.
///
/// # Examples
/// ```
/// use ricemath_uncertain::line_scatter::line_chi2;
/// let x = [0.0, 1.0, 2.0];
/// let y = [0.0, 1.0, 3.0];
/// let chi2 = line_chi2(&x, &y, &[0.0; 3], &[1.0; 3], None, &[0.0, 1.0], 0.0)?;
/// assert!((chi2 - 1.0).abs() < 1e-12);
/// # Ok::<(), ricemath_uncertain::fit::FitError>(())
/// ```
///
/// # See also
/// - [`line_ln_likelihood`]: the likelihood of the same model.
/// - [`line_scatter_at_chi2`]: the scatter for a given chi squared.
///
/// # References
/// Method: `docs/methods/line_scatter.md#line_chi2` (kind: derived).
/// - see-also: Tremaine, Scott, The slope of the black-hole mass versus velocity dispersion correlation (2002), locator missing, not read.
pub fn line_chi2(
    x: &[f64],
    y: &[f64],
    sx: &[f64],
    sy: &[f64],
    rho: Option<&[f64]>,
    params: &[f64; 2],
    intrinsic_sd: f64,
) -> Result<f64, FitError> {
    check(x, y, sx, sy, rho, 2, false)?;
    check_line(params, intrinsic_sd)?;
    let (a, b, s) = (params[0], params[1], intrinsic_sd * intrinsic_sd);
    let mut chi2 = 0.0;
    for i in 0..x.len() {
        let c = rho.map_or(0.0, |r| r[i] * sx[i] * sy[i]);
        let v = sy[i] * sy[i] + b * b * sx[i] * sx[i] - 2.0 * b * c + s;
        let r = y[i] - a - b * x[i];
        chi2 += r * r / v;
    }
    Ok(chi2)
}

fn ln_like(x: &[f64], y: &[f64], sx: &[f64], sy: &[f64], rho: Option<&[f64]>, p: [f64; 3]) -> f64 {
    let mut sum = 0.0;
    for i in 0..x.len() {
        let c = rho.map_or(0.0, |r| r[i] * sx[i] * sy[i]);
        let v = sy[i] * sy[i] + p[1] * p[1] * sx[i] * sx[i] - 2.0 * p[1] * c + p[2];
        let r = y[i] - p[0] - p[1] * x[i];
        sum += log(2.0 * core::f64::consts::PI * v) + r * r / v;
    }
    -0.5 * sum
}

/// Natural logarithm of the likelihood `-(1/2) sum (ln(2 pi V_i) + r_i^2 / V_i)`.
///
/// Derived: `r_i` is normal with the variance `V_i` for a flat distribution of the true `x`.
///
/// # Usage
/// Same arguments as [`line_chi2`]. Dimensionless; it depends on the unit of `y`
/// through `ln V_i`.
///
/// # Errors
/// As [`line_chi2`].
///
/// # Examples
/// ```
/// use ricemath_uncertain::line_scatter::line_ln_likelihood;
/// let ll = line_ln_likelihood(&[0.0, 1.0], &[0.0, 1.0], &[0.0; 2], &[1.0; 2], None, &[0.0, 1.0], 0.0)?;
/// assert!(ll < 0.0 && ll.is_finite());
/// # Ok::<(), ricemath_uncertain::fit::FitError>(())
/// ```
///
/// # See also
/// - [`line_chi2`]: chi squared of the same model.
/// - [`fit_line_scatter_ml`]: the maximum of this function.
///
/// # References
/// Method: `docs/methods/line_scatter.md#line_ln_likelihood` (kind: derived).
/// - No outside source: the section gives the definition or the derivation.
pub fn line_ln_likelihood(
    x: &[f64],
    y: &[f64],
    sx: &[f64],
    sy: &[f64],
    rho: Option<&[f64]>,
    params: &[f64; 2],
    intrinsic_sd: f64,
) -> Result<f64, FitError> {
    check(x, y, sx, sy, rho, 2, false)?;
    check_line(params, intrinsic_sd)?;
    Ok(ln_like(
        x,
        y,
        sx,
        sy,
        rho,
        [params[0], params[1], intrinsic_sd * intrinsic_sd],
    ))
}

/// Intrinsic scatter in `y` for a reduced chi squared of 1 (Tremaine et al. 2002, Section 2,
/// approach (ii); read: direct).
///
/// This is [`line_scatter_at_chi2`] with the target `n - 2`.
///
/// # Usage
/// Plain call: `rho = None`. The scatter is in `y`: an exchange of `x` and `y` gives a
/// different line; subtract a pivot from `x` first. For the error of the scatter use the
/// targets `nu + sqrt(2 nu)` (lower limit) and `nu - sqrt(2 nu)` (upper limit), `nu = n - 2`,
/// with [`line_scatter_at_chi2`] (a chi-square value has the variance `2 nu`). Units: `eps`
/// in the unit of `y`.
///
/// # Errors
/// Fewer than 3 points and the errors of [`line_scatter_at_chi2`].
///
/// # Examples
/// ```
/// use ricemath_uncertain::line_scatter::fit_line_scatter;
/// let (mut p, mut c) = ([0.0; 2], [0.0; 4]);
/// let x = [0.0, 1.0, 2.0, 3.0, 4.0];
/// let y = [0.0, 1.5, 1.5, 3.5, 3.0];
/// let fit = fit_line_scatter(&x, &y, &[0.0; 5], &[0.1; 5], None, &mut p, &mut c)?;
/// assert!((fit.chi2 - 3.0).abs() < 1e-6 && fit.dof == 3);
/// # Ok::<(), ricemath_uncertain::fit::FitError>(())
/// ```
///
/// # See also
/// - [`line_scatter_at_chi2`]: any target chi squared.
/// - [`fit_line_scatter_ml`]: the maximum-likelihood scatter.
///
/// # References
/// Method: `docs/methods/line_scatter.md#fit_line_scatter` (kind: algorithm).
/// - algorithm: Tremaine, Scott, The slope of the black-hole mass versus velocity dispersion correlation (2002), locator Section 2, approach (ii), read directly.
pub fn fit_line_scatter(
    x: &[f64],
    y: &[f64],
    sx: &[f64],
    sy: &[f64],
    rho: Option<&[f64]>,
    params: &mut [f64; 2],
    cov: &mut [f64; 4],
) -> Result<LineScatterFit, FitError> {
    check(x, y, sx, sy, rho, 3, false)?;
    line_scatter_at_chi2(x, y, sx, sy, rho, count(x.len() - 2), params, cov)
}

/// The smallest scatter `eps >= 0` for which the York fit has chi squared not above `target_chi2`.
///
/// `params` gets `[a, b]` and `cov` the covariance of the York fit at the final scatter, taken as
/// known. The minimum chi squared `M(s)` falls when `s = eps^2` grows, so `s` is found by
/// bisection between 0 and `RSS / target_chi2` (RSS: sum of squared residuals of ordinary least
/// squares). If `M(0)` is not above the target, `eps = 0`.
///
/// # Usage
/// Plain call: `rho = None`. Targets `nu + sqrt(2 nu)` and `nu - sqrt(2 nu)`, with `nu = n - 2`,
/// give the lower and upper limit of the scatter (a chi-square value has the variance `2 nu`).
/// The scatter is in `y`: an exchange of `x` and `y` gives a different line; subtract a pivot
/// from `x` first. Units: `eps` in the unit of `y`.
///
/// # Errors
/// Fewer than 3 points, a `target_chi2` that is not above 0 or not finite
/// (`InvalidUncertainty`), and the errors of [`fit_line_york`](crate::fit::fit_line_york).
///
/// # Examples
/// ```
/// use ricemath_uncertain::line_scatter::line_scatter_at_chi2;
/// let (mut p, mut c) = ([0.0; 2], [0.0; 4]);
/// let x = [0.0, 1.0, 2.0, 3.0, 4.0];
/// let y = [0.0, 1.5, 1.5, 3.5, 3.0];
/// let fit = line_scatter_at_chi2(&x, &y, &[0.0; 5], &[0.1; 5], None, 3.0, &mut p, &mut c)?;
/// assert!(fit.intrinsic_sd > 0.0 && (fit.chi2 - 3.0).abs() < 1e-6);
/// # Ok::<(), ricemath_uncertain::fit::FitError>(())
/// ```
///
/// # See also
/// - [`fit_line_scatter_ml`]: the maximum-likelihood scatter.
/// - [`line_chi2`]: chi squared at a given scatter.
///
/// # References
/// Method: `docs/methods/line_scatter.md#line_scatter_at_chi2` (kind: derived).
/// - No outside source: the section gives the definition or the derivation.
pub fn line_scatter_at_chi2(
    x: &[f64],
    y: &[f64],
    sx: &[f64],
    sy: &[f64],
    rho: Option<&[f64]>,
    target_chi2: f64,
    params: &mut [f64; 2],
    cov: &mut [f64; 4],
) -> Result<LineScatterFit, FitError> {
    check(x, y, sx, sy, rho, 3, false)?;
    if !(target_chi2.is_finite() && target_chi2 > 0.0) {
        return Err(FitError::InvalidUncertainty);
    }
    let n = x.len();
    let dof = n - 2;
    let chi0 = york_core(x, y, sx, sy, rho, 0.0, params, cov)?;
    if chi0 <= target_chi2 {
        return Ok(LineScatterFit {
            intrinsic_sd: 0.0,
            chi2: chi0,
            dof,
        });
    }
    // Ordinary least squares: residual sum of squares.
    let nf = count(n);
    let (xm, ym) = (x.iter().sum::<f64>() / nf, y.iter().sum::<f64>() / nf);
    let (mut sxx, mut sxy) = (0.0, 0.0);
    for i in 0..n {
        sxx += (x[i] - xm) * (x[i] - xm);
        sxy += (x[i] - xm) * (y[i] - ym);
    }
    if sxx.is_nan() || sxx <= 0.0 {
        return Err(FitError::Singular);
    }
    let bo = sxy / sxx;
    let mut rss = 0.0;
    for i in 0..n {
        let r = y[i] - ym - bo * (x[i] - xm);
        rss += r * r;
    }
    let (mut lo, mut hi) = (0.0_f64, rss / target_chi2);
    let rel_tol = 1e-15; // exact-ok: relative stop tolerance of the bisection
    for _ in 0..200 {
        if hi - lo <= rel_tol * hi {
            break;
        }
        let mid = f64::midpoint(lo, hi);
        let m = york_core(x, y, sx, sy, rho, mid, params, cov)?;
        if m <= target_chi2 {
            hi = mid;
        } else {
            lo = mid;
        }
    }
    let chi2 = york_core(x, y, sx, sy, rho, hi, params, cov)?;
    Ok(LineScatterFit {
        intrinsic_sd: sqrt(hi),
        chi2,
        dof,
    })
}

type Mat = [[f64; 3]; 3];

/// Inverse of the leading `k x k` block by Gauss-Jordan elimination with pivoting.
fn invert(m: &Mat, k: usize) -> Option<Mat> {
    let mut a = *m;
    let mut inv = [[0.0; 3]; 3];
    for (i, row) in inv.iter_mut().enumerate().take(k) {
        row[i] = 1.0;
    }
    for c in 0..k {
        let mut p = c;
        for r in c + 1..k {
            if a[r][c].abs() > a[p][c].abs() {
                p = r;
            }
        }
        if !(a[p][c].abs() > 0.0 && a[p][c].is_finite()) {
            return None;
        }
        a.swap(c, p);
        inv.swap(c, p);
        let d = a[c][c];
        for j in 0..k {
            a[c][j] /= d;
            inv[c][j] /= d;
        }
        for r in 0..k {
            if r != c {
                let f = a[r][c];
                for j in 0..k {
                    a[r][j] -= f * a[c][j];
                    inv[r][j] -= f * inv[c][j];
                }
            }
        }
    }
    Some(inv)
}

type Data<'a> = (
    &'a [f64],
    &'a [f64],
    &'a [f64],
    &'a [f64],
    Option<&'a [f64]>,
);

/// Score vector and information matrix of the likelihood at `p`, with x minus its mean `xm`.
fn score_info(data: Data<'_>, xm: f64, p: [f64; 3]) -> ([f64; 3], [[f64; 3]; 3]) {
    let (x, y, sx, sy, rho) = data;
    let c_of = |i: usize| rho.map_or(0.0, |r| r[i] * sx[i] * sy[i]);
    let (mut g, mut m) = ([0.0; 3], [[0.0; 3]; 3]);
    for i in 0..x.len() {
        let v = sy[i] * sy[i] + p[1] * p[1] * sx[i] * sx[i] - 2.0 * p[1] * c_of(i) + p[2];
        let u = x[i] - xm;
        let r = y[i] - p[0] - p[1] * u;
        let dd = 2.0 * (p[1] * sx[i] * sx[i] - c_of(i));
        g[0] += r / v;
        g[1] += u * r / v - dd / (2.0 * v) + r * r * dd / (2.0 * v * v);
        g[2] += 0.5 * (r * r / (v * v) - 1.0 / v);
        m[0][0] += 1.0 / v;
        m[0][1] += u / v;
        m[1][1] += u * u / v + dd * dd / (2.0 * v * v);
        m[1][2] += dd / (2.0 * v * v);
        m[2][2] += 0.5 / (v * v);
    }
    m[1][0] = m[0][1];
    m[2][1] = m[1][2];
    (g, m)
}

/// Halve the step up to 60 times until the log likelihood does not fall.
fn backtrack(
    ll: &impl Fn([f64; 3]) -> f64,
    p: [f64; 3],
    step: [f64; 3],
    cur: f64,
) -> Option<([f64; 3], f64)> {
    let mut t = 1.0;
    for _ in 0..60 {
        let mut q = [p[0] + t * step[0], p[1] + t * step[1], p[2] + t * step[2]];
        if q[2] < 0.0 {
            q[2] = 0.0;
        }
        let l = ll(q);
        if l.is_finite() && l >= cur - 8.0 * f64::EPSILON * cur.abs().max(1.0) {
            return Some((q, l));
        }
        t *= 0.5;
    }
    None
}

/// Maximum-likelihood line with intrinsic scatter: the maximum of [`line_ln_likelihood`] over
/// `a`, `b` and `s = eps^2 >= 0`.
///
/// `params` gets `[a, b]`; `cov` gets the `a, b` block of the inverse information matrix
/// (`[var a, cov ab, cov ab, var b]`).
///
/// # Usage
/// Plain call: `rho = None`. Method: Fisher scoring, started from [`line_scatter_at_chi2`] with
/// the target `n - 2` (reduced chi squared of 1); the step is halved until the likelihood does not
/// fall by more than rounding, and a negative `s` becomes 0. `intrinsic_variance_sd` is the
/// root of the `ss` element of the inverse information (large-`n` value). The scatter is in
/// `y`: an exchange of `x` and `y` gives a different line; subtract a pivot from `x` first
/// (the function works with `x` minus its mean inside).
///
/// # Errors
/// Fewer than 4 points gives `TooFewPoints`; other input errors as
/// [`fit_line_york`](crate::fit::fit_line_york); `NoConvergence` after 200 steps; `Singular`
/// when the information matrix cannot be inverted.
///
/// # Examples
/// ```
/// use ricemath_uncertain::line_scatter::fit_line_scatter_ml;
/// let (mut p, mut c) = ([0.0; 2], [0.0; 4]);
/// let x = [0.0, 1.0, 2.0, 3.0, 4.0, 5.0];
/// let y = [0.3, 1.4, 1.6, 3.5, 3.4, 5.4];
/// let fit = fit_line_scatter_ml(&x, &y, &[0.0; 6], &[0.1; 6], None, &mut p, &mut c)?;
/// assert!(fit.intrinsic_sd > 0.1 && (p[1] - 1.0).abs() < 0.2);
/// # Ok::<(), ricemath_uncertain::fit::FitError>(())
/// ```
///
/// # See also
/// - [`line_scatter_at_chi2`]: the scatter at a given chi squared.
/// - [`line_ln_likelihood`]: the function that is maximised.
///
/// # References
/// Method: `docs/methods/line_scatter.md#fit_line_scatter_ml` (kind: algorithm).
pub fn fit_line_scatter_ml(
    x: &[f64],
    y: &[f64],
    sx: &[f64],
    sy: &[f64],
    rho: Option<&[f64]>,
    params: &mut [f64; 2],
    cov: &mut [f64; 4],
) -> Result<LineScatterMlFit, FitError> {
    check(x, y, sx, sy, rho, 4, false)?;
    let n = x.len();
    let nf = count(n);
    let xm = x.iter().sum::<f64>() / nf;
    let c_of = |i: usize| rho.map_or(0.0, |r| r[i] * sx[i] * sy[i]);
    // Start: the York fit at reduced chi squared 1, with x minus its mean.
    let mut p0 = [0.0; 2];
    let mut c0 = [0.0; 4];
    let start = line_scatter_at_chi2(x, y, sx, sy, rho, nf - 2.0, &mut p0, &mut c0)?;
    let mut p = [
        p0[0] + p0[1] * xm,
        p0[1],
        start.intrinsic_sd * start.intrinsic_sd,
    ];
    let xc = |i: usize| x[i] - xm;
    let ll = |q: [f64; 3]| {
        let mut sum = 0.0;
        for i in 0..n {
            let v = sy[i] * sy[i] + q[1] * q[1] * sx[i] * sx[i] - 2.0 * q[1] * c_of(i) + q[2];
            let r = y[i] - q[0] - q[1] * xc(i);
            sum += log(2.0 * core::f64::consts::PI * v) + r * r / v;
        }
        -0.5 * sum
    };
    let mut cur = ll(p);
    let mut converged = false;
    let newton_tol = 1e-9; // exact-ok: convergence tolerance of the Newton steps
    for _ in 0..200 {
        let (g, m) = score_info((x, y, sx, sy, rho), xm, p);
        let full = invert(&m, 3).ok_or(FitError::Singular)?;
        let (inv, k) = if p[2] == 0.0 && g[2] <= 0.0 {
            (invert(&m, 2).ok_or(FitError::Singular)?, 2)
        } else {
            (full, 3)
        };
        let mut step = [0.0; 3];
        for i in 0..k {
            for j in 0..k {
                step[i] += inv[i][j] * g[j];
            }
        }
        let small = (0..k).all(|i| step[i].abs() <= newton_tol * sqrt(inv[i][i].abs()));
        let moved = match backtrack(&ll, p, step, cur) {
            Some((q, l)) => {
                p = q;
                cur = l;
                true
            }
            None => false,
        };
        if small || !moved {
            converged = true;
            break;
        }
    }
    if !converged {
        return Err(FitError::NoConvergence);
    }
    // Information and its inverse at the final point.
    let (_, m) = score_info((x, y, sx, sy, rho), xm, p);
    let inv = invert(&m, 3).ok_or(FitError::Singular)?;
    let (va, cab, vb) = (inv[0][0], inv[0][1], inv[1][1]);
    *params = [p[0] - p[1] * xm, p[1]];
    let var_a = va - 2.0 * xm * cab + xm * xm * vb;
    let cov_ab = cab - xm * vb;
    *cov = [var_a, cov_ab, cov_ab, vb];
    let s = p[2];
    Ok(LineScatterMlFit {
        intrinsic_sd: sqrt(s),
        intrinsic_variance: s,
        intrinsic_variance_sd: if s > 0.0 { Some(sqrt(inv[2][2])) } else { None },
        ln_likelihood: ln_like(x, y, sx, sy, rho, [params[0], params[1], s]),
    })
}
