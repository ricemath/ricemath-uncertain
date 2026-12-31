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
  
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 9148 bytes)
