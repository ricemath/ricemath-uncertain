//! The ITP method (interpolate, truncate, project): regula falsi with a truncation and a
//! projection that keeps the worst case of bisection.
//!
//! Status: implemented. Row `ROOTS-ITP-SOLVER`; tests in `tests/itp.rs`, spec in `spec/itp.yaml`.
//!
//! Signature to write:
//!
//! ```text
//! pub fn itp<T: Float, F: FnMut(T) -> T>(f: F, a: T, b: T, options: &Options<T>) -> Result<Root<T>, Error<T>>
//! ```
//!
//! Citations:
//!
//! - Oliveira, I. F. D. and Takahashi, R. H. C. (2020), ACM Trans. Math. Softw. (title, volume
//!   and doi: missing; read: via the ricemath plan, the paper was not read).
//! - Parameters fixed in this crate: kappa1 = 0.2 / (b - a) of the start bracket, kappa2 = 2,
//!   n0 = 1; epsilon = xtol / 2 (so `n_half` = ceil(log2((b - a) / xtol))), or EPSILON * max(|a|,
//!   |b|) / 2 when xtol is 0. The run stops with the rule of `Options`.
//!
//! Evaluation bound in the test: at most the bisection bound plus 1 per problem (the minmax
//! property with n0 = 1).

use crate::float::{Float, max as mx, min as mn};
use crate::options::Options;
use crate::outcome::{Error, Root, Start, Stop, eval, start};

/// Finds a root in `[a, b]` (either order) by interpolation, truncation and projection.
///
/// Uses the fixed parameters in the module documentation. Each iteration evaluates `f`
/// once; the initial bracket takes up to two evaluations. The returned estimate is the
/// bracket end with the smaller absolute function value.
///
/// # Usage
///
/// Use this for interpolation with a halving budget; choose [`crate::brent()`] for Brent steps.
/// Use a continuous `f` with finite values and finite ends `a`, `b` in either order.
/// The end values must have opposite signs or include a zero; a pole is not a root.
/// Ends and `options.xtol` use the units of `x`; `rtol` is dimensionless.
/// Tolerances must be finite and nonnegative, and `max_iter` at least 1.
/// Equal ends succeed only at a zero; zero tolerances may stop at adjacent floats.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for invalid options or nonfinite ends,
/// [`Error::NoSignChange`] for nonzero end values with the same sign,
/// [`Error::NonFiniteValue`] for a nonfinite function value, and
/// [`Error::IterationLimit`] when `max_iter` is exhausted.
/// With otherwise default options, `f(x) = x - 1` on `[-MAX, MAX]`, or
/// `f(x) = x - 0.3` on `[0, 1]` with `max_iter = 1`, returns [`Error::IterationLimit`].
///
/// # Examples
///
/// ```
/// use ricemath_roots::{Options, itp};
/// let options = Options::<f64>::default();
/// let r = itp(|x| x * x - 2.0, 0.0, 2.0, &options).unwrap();
/// assert!((r.root - core::f64::consts::SQRT_2).abs() <= options.tolerance(r.root));
/// ```
///
/// # See also
///
/// [`crate::bisect()`] always halves; [`crate::brent()`] uses safeguarded interpolation.
pub fn itp<T: Float, F: FnMut(T) -> T>(
    mut f: F,
    a: T,
    b: T,
    options: &Options<T>,
) -> Result<Root<T>, Error<T>> {
    let mut evaluations = 0;
    let (mut lo, mut hi, mut f_lo, mut f_hi) = match start(&mut f, a, b, options, &mut evaluations)?
    {
        Start::Done(root) => return Ok(root),
        Start::Bracket { lo, hi, f_lo, f_hi } => (lo, hi, f_lo, f_hi),
    };
    let initial_half = half_width(lo, hi);
    let epsilon = mx(
        if options.xtol > T::ZERO {
            options.xtol * T::HALF
        } else {
            T::EPSILON * mx(lo.abs(), hi.abs()) * T::HALF
        },
        T::ZERO.next_up(),
    );
    // Build epsilon * 2^(n_half + n0) without an overflowing width/xtol ratio.
    let mut budget = epsilon;
    while budget < initial_half {
        budget = mn(budget * T::TWO, T::MAX);
    }
    budget = mn(budget * T::TWO, T::MAX);
    let mut iterations = 0;
    loop {
        let (x, fx) = if f_lo.abs() <= f_hi.abs() {
            (lo, f_lo)
        } else {
            (hi, f_hi)
        };
        let root = |stop| Root {
            root: x,
            value: fx,
            bracket: (lo, hi),
            iterations,
            evaluations,
            stop,
        };
        if options.converged(lo, hi, x) {
            return Ok(root(Stop::Tolerance));
        }
        let midpoint = crate::float::midpoint(lo, hi);
        if !(lo < midpoint && midpoint < hi) {
            return Ok(root(Stop::NoProgress));
        }
        if iterations == options.max_iter {
            return Err(Error::IterationLimit {
                best: x,
                bracket: (lo, hi),
                iterations,
                evaluations,
            });
        }
        let candidate = next_point((lo, hi), (f_lo, f_hi), midpoint, initial_half, budget);
        iterations += 1;
        let value = eval(&mut f, candidate, &mut evaluations)?;
        if value == T::ZERO {
            return Ok(Root {
                root: candidate,
                value,
                bracket: (lo, hi),
                iterations,
                evaluations,
                stop: Stop::ExactZero,
            });
        }
        if crate::float::opposite_signs(f_lo, value) {
            hi = candidate;
            f_hi = value;
        } else {
            lo = candidate;
            f_lo = value;
        }
        budget *= T::HALF;
    }
}

fn next_point<T: Float>(
    (lo, hi): (T, T),
    (f_lo, f_hi): (T, T),
    midpoint: T,
    initial_half: T,
    budget: T,
) -> T {
    let half = half_width(lo, hi);
    // Scale the opposite-sign ordinates before forming the secant fraction.
    let scale = mx(f_lo.abs(), f_hi.abs());
    let left = f_lo.abs() / scale;
    let right = f_hi.abs() / scale;
    let fraction = left / (left + right);
    let interpolated = lo * (T::ONE - fraction) + hi * fraction;
    // kappa1 * width^2 = 0.4 * half * (half / initial_half).
    let delta = T::from_f64(0.4) * (half / initial_half) * half;
    let offset = midpoint - interpolated;
    let truncated = interpolated + mn(delta, offset.abs()).copysign(offset);
    let radius = mx(budget - half, T::ZERO);
    let offset = truncated - midpoint;
    let candidate = midpoint + mn(offset.abs(), radius).copysign(offset);
    // Rounding near an end must still produce a strictly interior point.
    mn(mx(candidate, lo.next_up()), hi.next_down())
}

fn half_width<T: Float>(lo: T, hi: T) -> T {
    let width = hi - lo;
    if width.is_finite() {
        width * T::HALF
    } else {
        hi * T::HALF - lo * T::HALF
    }
}
