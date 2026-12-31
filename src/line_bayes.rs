//! Bayesian straight-line fit with measurement errors and upper limits (Gibbs sampler).
//!
//! The line is `eta = alpha + beta xi` with intrinsic scatter of variance `sigma^2` in `y`.
//! The data are `x`, `y`, `sx`, `sy` (each 0 or more), `rho` (`None` or one correlation per
//! point) and `upper_limit` (`None` or one flag per point). For a point with `true`, `y` is the
//! upper limit `u`: the measured value would lie below `u`, and `sy` is the noise of that
//! measurement (above 0, with `rho = 0`). The true `x` follows a mixture of `K` normal
//! distributions. Model and sampler: Kelly 2007, arXiv:0705.2774 (Eq. 1-3, 12-15, 43-49 and
//! Steps 3(a), 4, 8-13, Eq. 53-58, 66-68, 81-97, 101-103). The draw of the upper limits, the
//! draws of the label, of `alpha`, `beta` and `sigma^2` are derived from the model
//! (see `docs/expansion/line-fit-with-upper-limits-rs.md`).
//!
//! Priors (record `kelly2007_priors`, no limits): `alpha`, `beta` flat; `sigma^2` flat on
//! (0, inf); `pi` Dirichlet(1,..,1); `mu_k ~ N(mu0, u^2)`; `tau_k^2` and `u^2` scaled
//! Inv-chi^2(1, `w^2`); `mu0` flat; `w^2` flat on (0, inf).
//!
//! Compare the results of more than one seed. Subtract a pivot from `x` first, so that
//! `alpha` and `beta` do not correlate strongly. Upper limits are in `y` only. The model is for
//! a sample that was not selected by `y`. The defaults of [`LineBayesOptions`] are plain
//! choices of this library, not values of the paper.
#![expect(
    clippy::indexing_slicing,
    reason = "every slice length is checked once at the top of each function"
)]

use crate::fit::FitError;
use crate::math::{exp_f64 as exp, log, sqrt};
use crate::rng::Rng;

/// The data of a Bayesian line fit; all slices have the same length.
#[derive(Clone, Copy, Debug)]
pub struct LineBayesData<'a> {
    /// Measured `x`.
    pub x: &'a [f64],
    /// Measured `y`; for an upper limit, the limit `u` (same unit as `y`).
    pub y: &'a [f64],
    /// Standard deviation of `x` (0 or more; 0 means exact).
    pub sx: &'a [f64],
    /// Standard deviation of `y` (0 or more; above 0 for an upper limit).
    pub sy: &'a [f64],
    /// `None`, or the correlation of the errors of each point, inside (-1, 1).
    pub rho: Option<&'a [f64]>,
    /// `None`, or `true` for a point whose `y` is an upper limit.
    pub upper_limit: Option<&'a [bool]>,
}

/// Options of the sampler. The defaults are plain choices of this library.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LineBayesOptions {
    /// Number `K` of normal components of the mixture for `x` (1 or more).
    pub components: usize,
    /// Number of sweeps that are dropped first.
    pub burn_in: usize,
    /// Number of kept sweeps (2 or more).
    pub samples: usize,
    /// Each `thin`-th sweep is kept (1 or more).
    pub thin: usize,
    /// Seed of the generator (`xoshiro256**` with `SplitMix64` seeding).
    pub seed: u64,
}

impl Default for LineBayesOptions {
    fn default() -> Self {
        Self {
            components: 3,
            burn_in: 5000,
            samples: 20000,
            thin: 1,
            seed: 0,
        }
    }
}

/// Result of [`fit_line_bayes`] besides the parameters.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LineBayesFit {
    /// Posterior mean of the standard deviation `sigma` of the intrinsic scatter.
    pub scatter_mean: f64,
    /// Posterior standard deviation of `sigma` (divisor `samples - 1`).
    pub scatter_sd: f64,
    /// Number of kept sweeps.
    pub samples: usize,
}

/// Length of the work slice of [`fit_line_bayes`]: `4 n + 7 K`.
///
/// # Usage
/// `n` points and `components` = `K`. Unitless counts.
///
/// # Errors
/// None; the sum wraps never for a slice length.
///
/// # Examples
/// ```
/// use ricemath_uncertain::line_bayes::line_bayes_work_len;
/// assert_eq!(line_bayes_work_len(10, 3), 61);
/// ```
///
/// # See also
/// - [`fit_line_bayes`]: the sampler that needs this memory.
///
/// # References
/// Method: `docs/methods/line_bayes.md#line_bayes_work_len` (kind: definition).
/// - No outside source: the section gives the definition or the derivation.
#[must_use]
pub const fn line_bayes_work_len(n: usize, components: usize) -> usize {
    4 * n + 7 * components
}

fn count(n: usize) -> f64 {
    crate::math::len_to_f64(n)
}

fn ln_u(rng: &mut Rng) -> f64 {
    log(rng.uniform())
}

fn chi2(rng: &mut Rng, m: usize) -> f64 {
    let mut s = 0.0;
    for _ in 0..m / 2 {
        s += ln_u(rng);
    }
    let mut out = -2.0 * s;
    if m % 2 == 1 {
        let z = rng.normal();
        out += z * z;
    }
    out
}

fn gamma_int(rng: &mut Rng, j: usize) -> f64 {
    let mut s = 0.0;
    for _ in 0..j {
        s += ln_u(rng);
    }
    -s
}

/// Standard normal truncated to `z < t`.
fn truncated_below(rng: &mut Rng, t: f64) -> f64 {
    if t >= 0.0 {
        loop {
            let z = rng.normal();
            if z < t {
                return z;
            }
        }
    }
    let h = -t;
    let g = f64::midpoint(h, sqrt(h * h + 4.0));
    loop {
        let v = h - ln_u(rng) / g;
        let u2 = rng.uniform();
        if u2 <= exp(-(v - g) * (v - g) / 2.0) {
            return -v;
        }
    }
}

/// Running mean and covariance of two series and of one more series.
#[derive(Default)]
struct Moments {
    k: f64,
    ma: f64,
    mb: f64,
    ms: f64,
    saa: f64,
    sab: f64,
    sbb: f64,
    sss: f64,
}

impl Moments {
    fn push(&mut self, a: f64, b: f64, s: f64) {
        self.k += 1.0;
        let da = a - self.ma;
        let db = b - self.mb;
        let ds = s - self.ms;
        self.ma += da / self.k;
        self.mb += db / self.k;
        self.ms += ds / self.k;
        self.saa += da * (a - self.ma);
        self.sab += da * (b - self.mb);
        self.sbb += db * (b - self.mb);
        self.sss += ds * (s - self.ms);
    }
}

fn validate(
    d: &LineBayesData<'_>,
    o: &LineBayesOptions,
    work: &[f64],
    chain: Option<&[f64]>,
) -> Result<(), FitError> {
    let n = d.x.len();
    let ul = d.upper_limit;
    if d.y.len() != n
        || d.sx.len() != n
        || d.sy.len() != n
        || d.rho.is_some_and(|r| r.len() != n)
        || ul.is_some_and(|u| u.len() != n)
    {
        return Err(FitError::DimensionMismatch);
    }
    let limit = |i: usize| ul.is_some_and(|u| u[i]);
    if (0..n).filter(|&i| !limit(i)).count() < 5 {
        return Err(FitError::TooFewPoints);
    }
    let finite = |v: &[f64]| v.iter().all(|a| a.is_finite());
    if !(finite(d.x) && finite(d.y) && finite(d.sx) && finite(d.sy)) {
        return Err(FitError::NonFinite);
    }
    if d.sx.iter().chain(d.sy).any(|&s| s < 0.0) {
        return Err(FitError::InvalidUncertainty);
    }
    if d.rho
        .is_some_and(|r| r.iter().any(|&v| !(v > -1.0 && v < 1.0)))
    {
        return Err(FitError::InvalidUncertainty);
    }
    for i in 0..n {
        if limit(i) && (d.sy[i] <= 0.0 || d.rho.is_some_and(|r| r[i] != 0.0)) {
            return Err(FitError::InvalidUncertainty);
        }
    }
    if o.components == 0 || o.thin == 0 || o.samples < 2 {
        return Err(FitError::NoDegreesOfFreedom);
    }
    if work.len() < line_bayes_work_len(n, o.components) {
        return Err(FitError::WorkTooSmall);
    }
    if chain.is_some_and(|c| c.len() < 3 * o.samples) {
        return Err(FitError::WorkTooSmall);
    }
    Ok(())
}

// The work slices are split after validation, and each step preserves the draw order.
struct Sampler<'a> {
    yv: &'a mut [f64],
    xi: &'a mut [f64],
    eta: &'a mut [f64],
    lab: &'a mut [f64],
    pi: &'a mut [f64],
    mu: &'a mut [f64],
    tau2: &'a mut [f64],
    nk: &'a mut [f64],
    sum_xi: &'a mut [f64],
    lw: &'a mut [f64],
    ss: &'a mut [f64],
    alpha: f64,
    beta: f64,
    sigma2: f64,
    mu0: f64,
    u2: f64,
    w2: f64,
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "labels and component counts are stored as nonnegative integer-valued f64 entries in the caller-provided work slice"
)]
fn work_index(value: f64) -> usize {
    value as usize
}

impl Sampler<'_> {
    fn draw_limits(&mut self, data: &LineBayesData<'_>, rng: &mut Rng) {
        let Self { yv, eta, .. } = self;
        let n = data.x.len();
        let sy = data.sy;
        let limit = |i: usize| data.upper_limit.is_some_and(|u| u[i]);
        for i in 0..n {
            if limit(i) {
                let t = (data.y[i] - eta[i]) / sy[i];
                let z = truncated_below(rng, t);
                yv[i] = eta[i] + sy[i] * z;
            }
        }
    }

    fn draw_xi(&mut self, data: &LineBayesData<'_>, rng: &mut Rng) {
        let Self {
            yv,
            xi,
            eta,
            lab,
            mu,
            tau2,
            ..
        } = self;
        let n = data.x.len();
        let x = data.x;
        let sx = data.sx;
        let sy = data.sy;
        let rho = |i: usize| data.rho.map_or(0.0, |r| r[i]);
        for i in 0..n {
            if sx[i] == 0.0 {
                xi[i] = x[i];
                continue;
            }
            let k = work_index(lab[i]);
            let sxy = rho(i) * sx[i] * sy[i];
            let om = 1.0 - rho(i) * rho(i);
            let px = 1.0 / (sx[i] * sx[i] * om);
            let xhat_xy = if sy[i] > 0.0 {
                x[i] + sxy / (sy[i] * sy[i]) * (eta[i] - yv[i])
            } else {
                x[i]
            };
            let s = 1.0 / (px + self.beta * self.beta / self.sigma2 + 1.0 / tau2[k]);
            let m = s
                * (xhat_xy * px
                    + self.beta * (eta[i] - self.alpha) / self.sigma2
                    + mu[k] / tau2[k]);
            xi[i] = m + sqrt(s) * rng.normal();
        }
    }

    fn draw_eta(&mut self, data: &LineBayesData<'_>, rng: &mut Rng) {
        let Self { yv, xi, eta, .. } = self;
        let n = data.x.len();
        let x = data.x;
        let sx = data.sx;
        let sy = data.sy;
        let rho = |i: usize| data.rho.map_or(0.0, |r| r[i]);
        for i in 0..n {
            if sy[i] == 0.0 {
                eta[i] = yv[i];
                continue;
            }
            let sxy = rho(i) * sx[i] * sy[i];
            let om = 1.0 - rho(i) * rho(i);
            let py = 1.0 / (sy[i] * sy[i] * om);
            let shift = if sx[i] > 0.0 {
                sxy * (xi[i] - x[i]) / (sx[i] * sx[i])
            } else {
                0.0
            };
            let e = 1.0 / (py + 1.0 / self.sigma2);
            let m = e * ((yv[i] + shift) * py + (self.alpha + self.beta * xi[i]) / self.sigma2);
            eta[i] = m + sqrt(e) * rng.normal();
        }
    }

    fn draw_labels(&mut self, data: &LineBayesData<'_>, rng: &mut Rng) {
        let kk = self.pi.len();
        let Self {
            xi,
            lab,
            pi,
            mu,
            tau2,
            lw,
            ..
        } = self;
        let n = data.x.len();
        for i in 0..n {
            let mut best = f64::NEG_INFINITY;
            for k in 0..kk {
                let d = xi[i] - mu[k];
                lw[k] = log(pi[k]) - 0.5 * log(tau2[k]) - 0.5 * d * d / tau2[k];
                best = best.max(lw[k]);
            }
            let mut tot = 0.0;
            for l in lw.iter_mut() {
                *l = exp(*l - best);
                tot += *l;
            }
            let u = rng.uniform();
            let mut cum = 0.0;
            let mut pick = kk - 1;
            for (k, weight) in lw.iter().enumerate() {
                cum += weight / tot;
                if cum >= u {
                    pick = k;
                    break;
                }
            }
            lab[i] = count(pick);
        }
    }

    fn draw_line(&mut self, data: &LineBayesData<'_>, rng: &mut Rng) -> Result<(), FitError> {
        let Self { xi, eta, .. } = self;
        let nf = count(data.x.len());
        let mxi = xi.iter().sum::<f64>() / nf;
        let meta = eta.iter().sum::<f64>() / nf;
        let sxx: f64 = xi.iter().map(|v| (v - mxi) * (v - mxi)).sum();
        if sxx <= 0.0 || sxx.is_nan() {
            return Err(FitError::Singular);
        }
        let sxe: f64 = xi
            .iter()
            .zip(eta.iter())
            .map(|(a, b)| (a - mxi) * (b - meta))
            .sum();
        self.beta = sxe / sxx + sqrt(self.sigma2 / sxx) * rng.normal();
        let e = meta + sqrt(self.sigma2 / nf) * rng.normal();
        self.alpha = e - self.beta * mxi;
        Ok(())
    }

    fn draw_scatter(&mut self, data: &LineBayesData<'_>, rng: &mut Rng) {
        let Self { xi, eta, .. } = self;
        let n = data.x.len();
        let r: f64 = xi
            .iter()
            .zip(eta.iter())
            .map(|(a, b)| (b - self.alpha - self.beta * a) * (b - self.alpha - self.beta * a))
            .sum();
        self.sigma2 = r / chi2(rng, n - 2);
    }

    fn draw_components(&mut self, data: &LineBayesData<'_>, rng: &mut Rng) {
        let kk = self.pi.len();
        let Self {
            xi,
            lab,
            pi,
            mu,
            tau2,
            nk,
            sum_xi,
            ss,
            ..
        } = self;
        let n = data.x.len();
        nk.fill(0.0);
        sum_xi.fill(0.0);
        for i in 0..n {
            let k = work_index(lab[i]);
            nk[k] += 1.0;
            sum_xi[k] += xi[i];
        }
        let mut gsum = 0.0;
        for k in 0..kk {
            pi[k] = gamma_int(rng, work_index(nk[k]) + 1);
            gsum += pi[k];
        }
        for p in pi.iter_mut() {
            *p /= gsum;
        }
        for k in 0..kk {
            let sm = 1.0 / (1.0 / self.u2 + nk[k] / tau2[k]);
            let mh = sm * (self.mu0 / self.u2 + sum_xi[k] / tau2[k]);
            mu[k] = mh + sqrt(sm) * rng.normal();
        }
        ss.fill(0.0);
        for i in 0..n {
            let k = work_index(lab[i]);
            ss[k] += (xi[i] - mu[k]) * (xi[i] - mu[k]);
        }
        for k in 0..kk {
            tau2[k] = (self.w2 + ss[k]) / chi2(rng, work_index(nk[k]) + 1);
        }
    }

    fn draw_hyperparameters(&mut self, rng: &mut Rng) {
        let kk = self.pi.len();
        let Self { mu, tau2, .. } = self;
        self.mu0 = mu.iter().sum::<f64>() / count(kk) + sqrt(self.u2 / count(kk)) * rng.normal();
        let dev: f64 = mu.iter().map(|m| (m - self.mu0) * (m - self.mu0)).sum();
        self.u2 = (self.w2 + dev) / chi2(rng, kk + 1);
        let rate: f64 = 1.0 / self.u2 + tau2.iter().map(|t| 1.0 / t).sum::<f64>();
        self.w2 = chi2(rng, kk + 3) / rate;
    }

    fn validate_state(&self) -> Result<(), FitError> {
        if !(self.alpha.is_finite()
            && self.beta.is_finite()
            && self.sigma2.is_finite()
            && self.sigma2 > 0.0
            && self.mu0.is_finite()
            && self.u2.is_finite()
            && self.w2.is_finite()
            && self.pi.iter().all(|p| p.is_finite())
            && self.tau2.iter().all(|t| t.is_finite() && *t > 0.0))
        {
            return Err(FitError::Singular);
        }
        Ok(())
    }
}

fn initialize<'a>(
    data: &LineBayesData<'_>,
    options: &LineBayesOptions,
    work: &'a mut [f64],
) -> Result<Sampler<'a>, FitError> {
    let n = data.x.len();
    let kk = options.components;
    let nf = count(n);
    let (x, sy) = (data.x, data.sy);
    let (yv, rest) = work.split_at_mut(n);
    let (xi, rest) = rest.split_at_mut(n);
    let (eta, rest) = rest.split_at_mut(n);
    let (lab, rest) = rest.split_at_mut(n);
    let (pi, rest) = rest.split_at_mut(kk);
    let (mu, rest) = rest.split_at_mut(kk);
    let (tau2, rest) = rest.split_at_mut(kk);
    let (nk, rest) = rest.split_at_mut(kk);
    let (sum_xi, rest) = rest.split_at_mut(kk);
    let (lw, rest) = rest.split_at_mut(kk);
    let ss = &mut rest[..kk];
    // Start.
    yv.copy_from_slice(data.y);
    xi.copy_from_slice(x);
    eta.copy_from_slice(data.y);
    let mx = x.iter().sum::<f64>() / nf;
    let my = yv.iter().sum::<f64>() / nf;
    let sxx0: f64 = x.iter().map(|v| (v - mx) * (v - mx)).sum();
    let cxy0: f64 = x
        .iter()
        .zip(yv.iter())
        .map(|(a, b)| (a - mx) * (b - my))
        .sum();
    if sxx0 <= 0.0 || sxx0.is_nan() {
        return Err(FitError::Singular);
    }
    let beta = cxy0 / sxx0;
    let alpha = my - beta * mx;
    let rss: f64 = x
        .iter()
        .zip(yv.iter())
        .map(|(a, b)| (b - alpha - beta * a) * (b - alpha - beta * a))
        .sum();
    let mut sigma2 = rss / (nf - 2.0);
    if sigma2 <= 0.0 {
        sigma2 = sy.iter().map(|s| s * s).sum::<f64>() / nf;
    }
    if sigma2 <= 0.0 || sigma2.is_nan() {
        return Err(FitError::Singular);
    }
    let v0 = sxx0 / nf;
    let (mu0, u2, w2) = (mx, v0, v0);
    for (i, l) in lab.iter_mut().enumerate() {
        *l = count(i % kk);
    }
    pi.fill(1.0 / count(kk));
    mu.fill(mx);
    tau2.fill(v0);
    Ok(Sampler {
        yv,
        xi,
        eta,
        lab,
        pi,
        mu,
        tau2,
        nk,
        sum_xi,
        lw,
        ss,
        alpha,
        beta,
        sigma2,
        mu0,
        u2,
        w2,
    })
}

/// Bayesian line fit with errors in both variables and upper limits in `y` (Gibbs sampler).
///
/// `params` gets the posterior means `[intercept, slope]` (`alpha` in the unit of `y`, `beta`
/// in the unit of `y` per unit of `x`); `cov` gets their 2 by 2 posterior covariance
/// `[var a, cov ab, cov ab, var b]` (for [`line_predict`](crate::fit::line_predict)). The result
/// has the mean and standard deviation of `sigma`, the intrinsic scatter in the unit of `y`.
/// `chain` gets 3 numbers for each kept sweep: `alpha`, `beta`, `sigma^2`.
///
/// # Usage
/// Plain call: `LineBayesOptions::default()` with `rho = None` and `upper_limit = None`;
/// then change fields of the options. `work` needs [`line_bayes_work_len`] numbers. Run more than
/// one seed and compare. The same seed gives the same bits on every platform. The cost is
/// about `(burn_in + samples * thin) * n * K` operations. At least 5 points must be no upper limit
/// (with fewer the flat priors give no finite posterior).
///
/// # Errors
/// Slice lengths differ: `DimensionMismatch`; fewer than 5 points that are no upper limit:
/// `TooFewPoints`; NaN or infinite input: `NonFinite`; negative `sx` or `sy`, `|rho| >= 1`, or an
/// upper limit with `sy = 0` or `rho != 0`: `InvalidUncertainty`; `components`, `thin` = 0 or
/// `samples < 2`: `NoDegreesOfFreedom`; `work` shorter than `line_bayes_work_len(n, K)` or
/// `chain` shorter than `3 samples`: `WorkTooSmall`; all `x` equal, a residual scatter of 0
/// with `sy` all 0, or a state that is not finite: `Singular`.
///
/// # Examples
/// ```
/// use ricemath_uncertain::line_bayes::{LineBayesData, LineBayesOptions, fit_line_bayes, line_bayes_work_len};
/// let x = [0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0];
/// let y = [0.1, 1.9, 4.2, 5.8, 8.1, 9.9, 12.2, 13.8];
/// let data = LineBayesData { x: &x, y: &y, sx: &[0.0; 8], sy: &[0.2; 8], rho: None, upper_limit: None };
/// let options = LineBayesOptions { burn_in: 200, samples: 500, ..LineBayesOptions::default() };
/// let mut work = [0.0; 4 * 8 + 7 * 3];
/// let (mut p, mut c) = ([0.0; 2], [0.0; 4]);
/// let fit = fit_line_bayes(&data, &options, &mut work, None, &mut p, &mut c)?;
/// assert!((p[1] - 2.0).abs() < 0.2 && fit.samples == 500);
/// # Ok::<(), ricemath_uncertain::fit::FitError>(())
/// ```
///
/// # See also
/// - [`fit_line_scatter_ml`](crate::line_scatter::fit_line_scatter_ml): maximum likelihood without limits.
/// - [`line_bayes_work_len`]: the work length.
///
/// # References
/// Method: `docs/methods/line_bayes.md#fit_line_bayes` (kind: algorithm).
/// - algorithm: Kelly, Brandon C., Some Aspects of Measurement Error in Linear Regression of Astronomical Data (2007), locator missing, not read.
pub fn fit_line_bayes(
    data: &LineBayesData<'_>,
    options: &LineBayesOptions,
    work: &mut [f64],
    mut chain: Option<&mut [f64]>,
    params: &mut [f64; 2],
    cov: &mut [f64; 4],
) -> Result<LineBayesFit, FitError> {
    validate(data, options, work, chain.as_deref())?;
    let mut sampler = initialize(data, options, work)?;
    let mut rng = Rng::new(options.seed);
    let mut mom = Moments::default();
    let total = options.burn_in + options.samples * options.thin;
    let mut kept = 0_usize;
    for sweep in 0..total {
        sampler.draw_limits(data, &mut rng);
        sampler.draw_xi(data, &mut rng);
        sampler.draw_eta(data, &mut rng);
        sampler.draw_labels(data, &mut rng);
        sampler.draw_line(data, &mut rng)?;
        sampler.draw_scatter(data, &mut rng);
        sampler.draw_components(data, &mut rng);
        sampler.draw_hyperparameters(&mut rng);
        sampler.validate_state()?;
        if sweep >= options.burn_in && (sweep - options.burn_in + 1) % options.thin == 0 {
            if let Some(c) = chain.as_deref_mut() {
                c[3 * kept] = sampler.alpha;
                c[3 * kept + 1] = sampler.beta;
                c[3 * kept + 2] = sampler.sigma2;
            }
            mom.push(sampler.alpha, sampler.beta, sqrt(sampler.sigma2));
            kept += 1;
        }
    }
    let d = mom.k - 1.0;
    *params = [mom.ma, mom.mb];
    *cov = [mom.saa / d, mom.sab / d, mom.sab / d, mom.sbb / d];
    Ok(LineBayesFit {
        scatter_mean: mom.ms,
        scatter_sd: sqrt(mom.sss / d),
        samples: kept,
    })
}
