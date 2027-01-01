//! Combination of several measurements of one quantity.
//!
//! The weighted mean, the chi-squared check that the inputs agree, the Birge ratio, the scaled
//! uncertainty and the form for correlated inputs. The core uses `f64` only, no allocation and
//! no standard library: the caller gives the output slices and the work memory. Square roots go
//! through the `libm` boundary of the crate.
//!
//! The equations are the least-squares estimate of a constant, derived in
//! `docs/expansion/weighted-mean-and-consistency-rs.md` (derived for that note, not read from a
//! source). The Birge ratio and the scaled uncertainty follow the practice of data groups such as
//! CODATA and the Particle Data Group; their documents were not read.
//!
//! The plain forms take the inputs as independent. For values of the crate that share sources of
//! uncertainty use `weighted_mean_of` (with the `alloc` feature).

#[cfg(feature = "alloc")]
use alloc::vec::Vec;
use core::fmt;

/// Error of a combination.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum CombineError {
    /// There is no input.
    Empty,
    /// Slice lengths do not match each other.
    DimensionMismatch,
    /// A value is NaN or infinite.
    NonFinite,
    /// A standard deviation is zero, negative or not finite, a correlation is outside [-1, 1]
    /// or a factor `k` is negative.
    InvalidUncertainty,
    /// The covariance matrix is not positive definite.
    NotPositiveDefinite,
    /// The work slice is shorter than the documented length.
    WorkTooSmall,
}

impl fmt::Display for CombineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Empty => "no input",
            Self::DimensionMismatch => "slice lengths do not match",
            Self::NonFinite => "a value is not finite",
            Self::InvalidUncertainty => "invalid standard deviation, correlation or factor",
            Self::NotPositiveDefinite => "the covariance matrix is not positive definite",
            Self::WorkTooSmall => "the work slice is too short",
        })
    }
}

#[cfg(feature = "std")]
impl core::error::Error for CombineError {}

/// Result of a combination.
///
/// Values have the unit of the inputs; `chi2` and `birge_ratio` have no unit. The p-value of
/// `chi2` is not given: the crate has no chi-square distribution function.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CombineResult {
    /// The combined value.
    pub mean: f64,
    /// Uncertainty from the input uncertainties alone: `1 / sqrt(sum w_i)`.
    pub u_internal: f64,
    /// Chi squared of the inputs about the mean.
    pub chi2: f64,
    /// Degrees of freedom: inputs minus one.
    pub dof: usize,
    /// `sqrt(chi2 / dof)` for `dof >= 1`; 1 for one input (no evidence of scatter).
    pub birge_ratio: f64,
    /// The uncertainty to quote. `weighted_mean` and `weighted_mean_correlated`:
    /// `u_internal * birge_ratio`. `weighted_mean_scaled`: `u_internal * max(1, birge_ratio)`.
    pub u_external: f64,
}

fn sqrt(x: f64) -> f64 {
    crate::math::sqrt(x)
}

fn check_u(values: &[f64], u: &[f64]) -> Result<(), CombineError> {
    if values.is_empty() || u.is_empty() {
        return Err(CombineError::Empty);
    }
    if values.len() != u.len() {
        return Err(CombineError::DimensionMismatch);
    }
    if !values.iter().all(|v| v.is_finite()) {
        return Err(CombineError::NonFinite);
    }
    if !u.iter().all(|s| s.is_finite() && *s > 0.0) {
        return Err(CombineError::InvalidUncertainty);
    }
    Ok(())
}

fn ratio(chi2: f64, dof: usize) -> f64 {
    if dof == 0 {
        1.0
    } else {
        let d = crate::math::len_to_f64(dof);
        sqrt(chi2 / d)
    }
}

fn plain(values: &[f64], u: &[f64], scaled: bool) -> Result<CombineResult, CombineError> {
    check_u(values, u)?;
    let (mut sw, mut swx) = (0.0, 0.0);
    for (x, s) in values.iter().zip(u) {
        let w = 1.0 / (s * s);
        sw += w;
        swx += w * x;
    }
    let mean = swx / sw;
    let mut chi2 = 0.0;
    for (x, s) in values.iter().zip(u) {
        let r = (x - mean) / s;
        chi2 += r * r;
    }
    let dof = values.len() - 1;
    let u_internal = 1.0 / sqrt(sw);
    let birge_ratio = ratio(chi2, dof);
    let factor = if scaled {
        birge_ratio.max(1.0)
    } else {
        birge_ratio
    };
    Ok(CombineResult {
        mean,
        u_internal,
        chi2,
        dof,
        birge_ratio,
        u_external: u_internal * factor,
    })
}

/// Inverse-variance weighted mean of independent measurements.
///
/// `w_i = 1/u_i^2`; mean `sum w_i x_i / sum w_i`; `u_internal = 1/sqrt(sum w_i)`;
/// `chi2 = sum w_i (x_i - mean)^2`; `dof = n - 1`; `birge_ratio = sqrt(chi2/dof)`;
/// `u_external = u_internal * birge_ratio`. The inputs are taken as independent.
/// Units: `values` and `uncertainties` in one unit; the mean and uncertainties in that unit.
///
///
/// # Usage
/// Combine independent measurements of one quantity and check that they agree.
/// # Errors
/// `Empty` for n = 0, `DimensionMismatch` for different lengths, `NonFinite` for a value that
/// is not finite, `InvalidUncertainty` for an uncertainty that is not finite or not above 0.
///
/// # Examples
/// ```
/// use ricemath_uncertain::combine::weighted_mean;
/// let r = weighted_mean(&[10.0, 12.0], &[1.0, 2.0]).unwrap();
/// assert!((r.mean - 10.4).abs() < 1e-12);
/// assert!((r.u_external - 0.8).abs() < 1e-12);
/// ```
///
/// # See also
/// - [`weighted_mean_scaled`]: scaled uncertainty.
/// - [`weighted_mean_correlated`]: correlated inputs.
/// - [`weights_of_mean`]: which input dominates.
///
/// # References
/// Method: `docs/methods/combine.md#weighted_mean` (kind: derived).
/// - No outside source: the section gives the definition or the derivation.
pub fn weighted_mean(values: &[f64], uncertainties: &[f64]) -> Result<CombineResult, CombineError> {
    plain(values, uncertainties, false)
}

/// Like [`weighted_mean`], with `u_external = u_internal * max(1, birge_ratio)`: the scale
/// factor is never under 1. Same units and errors.
///
///
/// # Usage
/// Quote an uncertainty that is never smaller than the internal one.
/// # Errors
/// As [`weighted_mean`].
///
/// # Examples
/// ```
/// use ricemath_uncertain::combine::weighted_mean_scaled;
/// let r = weighted_mean_scaled(&[10.0, 12.0], &[1.0, 2.0]).unwrap();
/// // the Birge ratio 0.894 is under 1, so the uncertainty is not scaled down
/// assert!((r.u_external - 0.894_427_190_999_916).abs() < 1e-12);
/// ```
///
/// # See also
/// - [`weighted_mean`]: the unscaled external uncertainty.
///
/// # References
/// Method: `docs/methods/combine.md#weighted_mean_scaled` (kind: definition).
/// - No outside source: the section gives the definition or the derivation.
pub fn weighted_mean_scaled(
    values: &[f64],
    uncertainties: &[f64],
) -> Result<CombineResult, CombineError> {
    plain(values, uncertainties, true)
}

/// Length of the work slice of [`weighted_mean_correlated`] for `n` inputs: `n*n + 2*n`.
///
/// # Usage
/// Allocate a slice of this length and pass it as `work`.
///
/// # Examples
/// ```
/// assert_eq!(ricemath_uncertain::combine::work_len_correlated(3), 15);
/// ```
///
/// # See also
/// - [`weighted_mean_correlated`]: uses it.
///
/// # References
/// Method: `docs/methods/combine.md#work_len_correlated` (kind: definition).
/// - No outside source: the section gives the definition or the derivation.
#[must_use]
pub const fn work_len_correlated(n: usize) -> usize {
    n * n + 2 * n
}

/// Cholesky factor in place (lower triangle of the `n` by `n` row-major `a`).
fn cholesky(a: &mut [f64], n: usize) -> Result<bool, CombineError> {
    for i in 0..n {
        for j in 0..=i {
            let mut s = *a.get(i * n + j).ok_or(CombineError::WorkTooSmall)?;
            for k in 0..j {
                s -= (*a.get(i * n + k).ok_or(CombineError::WorkTooSmall)?)
                    * (*a.get(j * n + k).ok_or(CombineError::WorkTooSmall)?);
            }
            if i == j {
                if !(s > 0.0 && s.is_finite()) {
                    return Ok(false);
                }
                (*a.get_mut(i * n + i).ok_or(CombineError::WorkTooSmall)?) = sqrt(s);
            } else {
                (*a.get_mut(i * n + j).ok_or(CombineError::WorkTooSmall)?) =
                    s / (*a.get(j * n + j).ok_or(CombineError::WorkTooSmall)?);
            }
        }
    }
    Ok(true)
}

/// Solves `L L^T x = v` in place for the Cholesky factor `l`.
fn chol_solve(l: &[f64], n: usize, v: &mut [f64]) -> Result<(), CombineError> {
    for i in 0..n {
        let mut s = *v.get(i).ok_or(CombineError::WorkTooSmall)?;
        for k in 0..i {
            s -= (*l.get(i * n + k).ok_or(CombineError::WorkTooSmall)?)
                * (*v.get(k).ok_or(CombineError::WorkTooSmall)?);
        }
        (*v.get_mut(i).ok_or(CombineError::WorkTooSmall)?) =
            s / (*l.get(i * n + i).ok_or(CombineError::WorkTooSmall)?);
    }
    for i in (0..n).rev() {
        let mut s = *v.get(i).ok_or(CombineError::WorkTooSmall)?;
        for k in (i + 1)..n {
            s -= (*l.get(k * n + i).ok_or(CombineError::WorkTooSmall)?)
                * (*v.get(k).ok_or(CombineError::WorkTooSmall)?);
        }
        (*v.get_mut(i).ok_or(CombineError::WorkTooSmall)?) =
            s / (*l.get(i * n + i).ok_or(CombineError::WorkTooSmall)?);
    }
    Ok(())
}

/// Work layout: the factor `L` in `work[..n*n]`, scratch in the next `n`, `y = V^-1 1` after it.
fn correlated_core(
    values: &[f64],
    covariance: &[f64],
    work: &mut [f64],
) -> Result<CombineResult, CombineError> {
    let n = values.len();
    if n == 0 {
        return Err(CombineError::Empty);
    }
    if covariance.len() != n * n {
        return Err(CombineError::DimensionMismatch);
    }
    if work.len() < work_len_correlated(n) {
        return Err(CombineError::WorkTooSmall);
    }
    if !values.iter().all(|v| v.is_finite()) || !covariance.iter().all(|v| v.is_finite()) {
        return Err(CombineError::NonFinite);
    }
    let (l, rest) = work.split_at_mut(n * n);
    l.copy_from_slice(covariance);
    if !cholesky(l, n)? {
        return Err(CombineError::NotPositiveDefinite);
    }
    let (z, y) = rest.split_at_mut(n);
    let y = y.get_mut(..n).ok_or(CombineError::WorkTooSmall)?;
    y.fill(1.0);
    chol_solve(l, n, y)?;
    z.copy_from_slice(values);
    chol_solve(l, n, z)?;
    let sy: f64 = y.iter().sum();
    let sz: f64 = z.iter().sum();
    let mean = sz / sy;
    for (zi, xi) in z.iter_mut().zip(values) {
        *zi = xi - mean;
    }
    // chi2 = r' V^-1 r = |L^-1 r|^2 with r = x - mean; forward substitution in place.
    let mut chi2 = 0.0;
    for i in 0..n {
        let mut s = *z.get(i).ok_or(CombineError::WorkTooSmall)?;
        for k in 0..i {
            s -= (*l.get(i * n + k).ok_or(CombineError::WorkTooSmall)?)
                * (*z.get(k).ok_or(CombineError::WorkTooSmall)?);
        }
        (*z.get_mut(i).ok_or(CombineError::WorkTooSmall)?) =
            s / (*l.get(i * n + i).ok_or(CombineError::WorkTooSmall)?);
        chi2 += (*z.get(i).ok_or(CombineError::WorkTooSmall)?)
            * (*z.get(i).ok_or(CombineError::WorkTooSmall)?);
    }
    let dof = n - 1;
    let u = 1.0 / sqrt(sy);
    let birge_ratio = ratio(chi2, dof);
    Ok(CombineResult {
        mean,
        u_internal: u,
        chi2,
        dof,
        birge_ratio,
        u_external: u * birge_ratio,
    })
}

/// Weighted mean of correlated measurements: generalised least squares for a constant.
///
/// With `V` the `n` by `n` covariance matrix (row-major, unit of the values squared) and `1` the
/// vector of ones: `mean = (1' V^-1 x) / (1' V^-1 1)`, `u^2 = 1 / (1' V^-1 1)`,
/// `chi2 = (x - mean 1)' V^-1 (x - mean 1)`. `u_internal` is `u`; `u_external = u * birge_ratio`.
/// `work` needs [`work_len_correlated`]`(n)` entries (the caller gives the memory).
///
///
/// # Usage
/// Combine measurements that have a covariance matrix.
/// # Errors
/// `Empty`, `DimensionMismatch` (covariance length not `n*n`), `NonFinite`, `WorkTooSmall`,
/// `NotPositiveDefinite` (the matrix is not positive definite).
///
/// # Examples
/// ```
/// use ricemath_uncertain::combine::{weighted_mean_correlated, work_len_correlated};
/// let mut work = [0.0; 8];
/// assert_eq!(work.len(), work_len_correlated(2));
/// let r = weighted_mean_correlated(&[10.0, 12.0], &[1.0, 0.0, 0.0, 4.0], &mut work).unwrap();
/// assert!((r.mean - 10.4).abs() < 1e-12);
/// ```
///
/// # See also
/// - [`weighted_mean`]: independent inputs.
/// - [`weighted_mean_of`]: values of the crate.
///
/// # References
/// Method: `docs/methods/combine.md#weighted_mean_correlated` (kind: derived).
/// - No outside source: the section gives the definition or the derivation.
pub fn weighted_mean_correlated(
    values: &[f64],
    covariance: &[f64],
    work: &mut [f64],
) -> Result<CombineResult, CombineError> {
    correlated_core(values, covariance, work)
}

/// Writes the weights `w_i / sum w` of the plain weighted mean into `out`, so that the user sees
/// which input dominates. They add up to 1. `out` has the length of `uncertainties`.
///
///
/// # Usage
/// Show which input dominates the plain mean.
/// # Errors
/// `Empty`, `DimensionMismatch` (`out` of other length), `InvalidUncertainty`.
///
/// # Examples
/// ```
/// use ricemath_uncertain::combine::weights_of_mean;
/// let mut w = [0.0; 2];
/// weights_of_mean(&[1.0, 2.0], &mut w).unwrap();
/// assert!((w[0] - 0.8).abs() < 1e-15 && (w[1] - 0.2).abs() < 1e-15);
/// ```
///
/// # See also
/// - [`weighted_mean`]: uses these weights.
///
/// # References
/// Method: `docs/methods/combine.md#weights_of_mean` (kind: definition).
/// - No outside source: the section gives the definition or the derivation.
pub fn weights_of_mean(uncertainties: &[f64], out: &mut [f64]) -> Result<(), CombineError> {
    if uncertainties.is_empty() {
        return Err(CombineError::Empty);
    }
    if out.len() != uncertainties.len() {
        return Err(CombineError::DimensionMismatch);
    }
    if !uncertainties.iter().all(|s| s.is_finite() && *s > 0.0) {
        return Err(CombineError::InvalidUncertainty);
    }
    let mut sw = 0.0;
    for (o, s) in out.iter_mut().zip(uncertainties) {
        *o = 1.0 / (s * s);
        sw += *o;
    }
    for o in out.iter_mut() {
        *o /= sw;
    }
    Ok(())
}

/// True when `a` and `b` agree within `k` standard deviations of their difference:
/// `|a - b| <= k sqrt(u_a^2 + u_b^2 - 2 r u_a u_b)`, `r` the correlation of the two (in [-1, 1]).
/// Unlike `McResult::agrees_with` (relative tolerance of a Monte Carlo result) this tests two
/// measurements. Units: `a`, `b`, `u_a`, `u_b` in one unit; `r` and `k` have no unit.
///
///
/// # Usage
/// Test two measurements for agreement.
/// # Errors
/// `NonFinite` for a value that is not finite; `InvalidUncertainty` for `u <= 0`, `r` outside
/// [-1, 1] or `k < 0`.
///
/// # Examples
/// ```
/// use ricemath_uncertain::combine::agrees_within;
/// assert!(agrees_within(10.0, 1.0, 12.0, 1.0, 0.0, 2.0).unwrap());
/// assert!(!agrees_within(10.0, 1.0, 12.0, 1.0, 0.0, 1.0).unwrap());
/// ```
///
/// # See also
/// - [`weighted_mean`]: the chi-squared check of many.
///
/// # References
/// Method: `docs/methods/combine.md#agrees_within` (kind: derived).
/// - No outside source: the section gives the definition or the derivation.
pub fn agrees_within(
    a: f64,
    u_a: f64,
    b: f64,
    u_b: f64,
    correlation: f64,
    k: f64,
) -> Result<bool, CombineError> {
    if !(a.is_finite() && b.is_finite()) {
        return Err(CombineError::NonFinite);
    }
    // Zero deviations are rejected here, so the zero-deviation overflow case cannot reach this sum.
    let bad_u = |u: f64| !(u.is_finite() && u > 0.0);
    if bad_u(u_a)
        || bad_u(u_b)
        || !(correlation.is_finite() && (-1.0..=1.0).contains(&correlation))
        || !(k.is_finite() && k >= 0.0)
    {
        return Err(CombineError::InvalidUncertainty);
    }
    let var = u_a * u_a + u_b * u_b - 2.0 * correlation * u_a * u_b;
    let sd = if var.is_finite() {
        sqrt(var.max(0.0))
    } else {
        // The plain sum overflowed (inf or inf - inf); rescale it instead of clamping a NaN to 0.
        scaled_quadratic_sd(&[u_a, -u_b], &[1.0, correlation, correlation, 1.0])
            .ok_or(CombineError::NonFinite)?
    };
    Ok((a - b).abs() <= k * sd)
}

/// Standard deviation `sqrt(sum_ij g_i g_j w_ij)` for a sum that overflowed.
///
/// `g` holds the slope times deviation of each input and `w` the n by n row-major weights
/// (correlations or covariances). Terms with a zero `g` or a zero weight add nothing. The
/// sum is computed from `g_i / m` with `m` the largest `|g_i|`, then multiplied back by `m`.
/// Returns `None` when an entry is not finite or the rescaled sum is not finite. Callers use
/// it only after the plain sum is not finite, so finite results are never changed.
pub(crate) fn scaled_quadratic_sd(g: &[f64], w: &[f64]) -> Option<f64> {
    let n = g.len();
    let mut m = 0.0_f64;
    for &gi in g {
        let a = gi.abs();
        if !a.is_finite() {
            return None;
        }
        if a > m {
            m = a;
        }
    }
    if m == 0.0 {
        return Some(0.0);
    }
    let mut sum = 0.0_f64;
    for (i, &gi) in g.iter().enumerate() {
        for (j, &gj) in g.iter().enumerate() {
            let wij = *w.get(i * n + j)?;
            if gi == 0.0 || gj == 0.0 || wij == 0.0 {
                continue;
            }
            sum += (gi / m) * (gj / m) * wij;
        }
    }
    if !sum.is_finite() {
        return None;
    }
    Some(m * sqrt(sum.max(0.0)))
}

/// Weighted mean of values of the crate, keeping the shared sources of uncertainty.
///
/// Builds the covariance matrix with [`covariance_matrix`](crate::covariance_matrix), calls the
/// correlated form and returns the mean as an [`Uncertain`](crate::Uncertain) (a linear
/// combination of the inputs, so it goes on in a propagation) with the statistics.
///
///
/// # Usage
/// Combine values of the crate that share sources of uncertainty.
/// # Errors
/// As [`weighted_mean_correlated`]; inputs that are fully correlated or exact (standard
/// deviation 0) give `NotPositiveDefinite`.
///
/// # Examples
/// ```
/// use ricemath_uncertain::{Uncertain, combine::weighted_mean_of};
/// let a = Uncertain::new(10.0, 1.0).unwrap();
/// let b = Uncertain::new(12.0, 2.0).unwrap();
/// let (m, r) = weighted_mean_of(&[a, b]).unwrap();
/// assert!((m.nominal() - 10.4).abs() < 1e-12);
/// assert!((m.std_dev() - r.u_internal).abs() < 1e-12);
/// ```
///
/// # See also
/// - [`weighted_mean_correlated`]: the underlying form.
///
/// # References
/// Method: `docs/methods/combine.md#weighted_mean_of` (kind: definition).
/// - No outside source: the section gives the definition or the derivation.
#[cfg(feature = "alloc")]
pub fn weighted_mean_of(
    values: &[crate::Uncertain],
) -> Result<(crate::Uncertain, CombineResult), CombineError> {
    let n = values.len();
    if n == 0 {
        return Err(CombineError::Empty);
    }
    let cov = crate::covariance_matrix(values);
    let flat: Vec<f64> = cov.into_iter().flatten().collect();
    let x: Vec<f64> = values.iter().map(crate::Uncertain::nominal).collect();
    let mut work = alloc::vec![0.0; work_len_correlated(n)];
    let res = correlated_core(&x, &flat, &mut work)?;
    // Weights of the mean: c = V^-1 1 / (1' V^-1 1); `y` is still in the work slice.
    let y = work
        .get(n * n + n..n * n + 2 * n)
        .ok_or(CombineError::WorkTooSmall)?;
    let sy: f64 = y.iter().sum();
    let mut mean = (*values.first().ok_or(CombineError::DimensionMismatch)?).clone()
        * ((*y.first().ok_or(CombineError::WorkTooSmall)?) / sy);
    for (v, c) in values.iter().zip(y.iter()).skip(1) {
        mean += v.clone() * (*c / sy);
    }
    Ok((mean, res))
}
