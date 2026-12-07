//! Chandrupatla's method: a hybrid of inverse quadratic interpolation and bisection without
//! derivatives.
//!
//! Status: implemented. Row `ROOTS-CHANDRUPATLA-SOLVER`; tests in
//! `tests/chandrupatla.rs` and specification in `spec/chandrupatla.yaml`.
//!
//! Signature to write:
//!
//! ```text
//! pub fn chandrupatla<T: Float, F: FnMut(T) -> T>(f: F, a: T, b: T, options: &Options<T>) -> Result<Root<T>, Error<T>>
//! ```
//!
//! Citations:
//!
//! - Chandrupatla, T. R. (1997), A new hybrid quadratic/bisection algorithm for finding the zero
//!   of a nonlinear function without using derivatives, Advances in Engineering Software 28(3),
//!   145-149, doi 10.1016/s0965-9978(96)00051-8 (read: via scipy, the references of
//!   scipy/optimize/_chandrupatla.py, scipy 1.16.3; the paper was not read).
//!
//! Evaluation bound in the test: at most 3 times the bisection bound per problem; fewer
//! evaluations than bisection in total over the fixture rows.

use crate::float::{Float, max as mx, min as mn};
use crate::options::Options;
use crate::outcome::{Error, Root, Start, Stop, eval, start};

/// Finds a root in a bracket of either order by Chandrupatla's method.
///
/// Each iteration evaluates the function once. Inverse quadratic interpolation is used
/// when the normalized coordinates satisfy the method's admissibility condition;
/// otherwise the next point is the midpoint. The estimate is the bracket end with the
/// smaller absolute function value, and termination uses the full bracket width.
///
/// # Usage
///
/// Use this for quadratic interpolation with bisection; choose [`crate::bisect()`] for halving.
/// Use a continuous `f` with finite values and finite ends `a`, `b` in either order.
/// The end values must have opposite signs or include a zero; a pole is not a root.
/// Ends and `options.xtol` use the units of `x`; `rtol` is dimensionless.
/// Tolerances must be finite and nonnegative, and `max_iter` at least 1.
/// Equal ends succeed only at a zero; zero tolerances may stop at adjacent floats.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for invalid options or nonfinite ends,
/// [`Error::NoSignChange`] when the ends do not bracket a root,
/// [`Error::NonFiniteValue`] for a nonfinite function value, or
/// [`Error::IterationLimit`] when the iteration budget is exhausted.
/// With otherwise default options, `f(x) = x - 1` on `[-MAX, MAX]`, or
/// `f(x) = x - 0.3` on `[0, 1]` with `max_iter = 1`, returns [`Error::IterationLimit`].
///
/// # Examples
///
/// ```
/// use ricemath_roots::{Options, chandrupatla};
/// let options = Options::<f64>::default();
/// let r = chandrupatla(|x| x * x - 2.0, 0.0, 2.0, &options).unwrap();
/// assert!((r.root - core::f64::consts::SQRT_2).abs() <= options.tolerance(r.root));
/// ```
///
/// # See also
///
/// [`crate::brent()`] uses a different interpolation safeguard;
/// [`crate::batch::chandrupatla_batch()`] solves multiple brackets with a slice callback.
pub fn chandrupatla<T: Float, F: FnMut(T) -> T>(
    mut f: F,
    a: T,
    b: T,
    options: &Options<T>,
) -> Result<Root<T>, Error<T>> {
    let mut evaluations = 0;
    let (mut a, mut b, mut fa, mut fb) = match start(&mut f, a, b, options, &mut evaluations)? {
        Start::Done(root) => return Ok(root),
        Start::Bracket { lo, hi, f_lo, f_hi } => (hi, lo, f_hi, f_lo),
    };
    // a is the newest point, b the opposite-sign end, c the discarded end.
    let (mut c, mut fc) = (b, fb);
    let mut iterations = 0;
    loop {
        let (lo, hi) = if a < b { (a, b) } else { (b, a) };
        let (x, fx) = if fa.abs() <= fb.abs() {
            (a, fa)
        } else {
            (b, fb)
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
        if lo.next_up() == hi {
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

        let next = next_point((a, b, c), (fa, fb, fc), (lo, hi), x, options);
        iterations += 1;
        let value = eval(&mut f, next, &mut evaluations)?;
        if value == T::ZERO {
            return Ok(Root {
                root: next,
                value,
                bracket: (lo, hi),
                iterations,
                evaluations,
                stop: Stop::ExactZero,
            });
        }
        if crate::float::opposite_signs(fa, value) {
            c = b;
            fc = fb;
            b = a;
            fb = fa;
        } else {
            c = a;
            fc = fa;
        }
        a = next;
        fa = value;
    }
}

fn next_point<T: Float>(
    (a, b, c): (T, T, T),
    (fa, fb, fc): (T, T, T),
    (lo, hi): (T, T),
    x: T,
    options: &Options<T>,
) -> T {
    let mut t = T::HALF;
    // Scaling the ordinates avoids overflow in their differences and products.
    let scale = mx(mx(fa.abs(), fb.abs()), fc.abs());
    let (ya, yb, yc) = (fa / scale, fb / scale, fc / scale);
    let xi = (a - b) / (c - b);
    let phi = (ya - yb) / (yc - yb);
    if xi > T::ZERO && xi < T::ONE && phi > T::ONE - (T::ONE - xi).sqrt() && phi < xi.sqrt() {
        let candidate = ya / (ya - yb) * (yc / (yc - yb))
            + (c - a) / (b - a) * (ya / (ya - yc)) * (yb / (yb - yc));
        if candidate.is_finite() && candidate > T::ZERO && candidate < T::ONE {
            t = candidate;
        }
    }
    // Keep a tolerance-sized distance from either end so interpolation cannot stall.
    let margin = (options.tolerance(x) / (hi - lo)) * T::HALF;
    t = mn(mx(t, margin), T::ONE - margin);
    let mut next = if t == T::HALF {
        crate::float::midpoint(a, b)
    } else {
        a * (T::ONE - t) + b * t
    };
    // Rounding can put the interpolant on an end even with zero tolerances.
    if next <= lo {
        next = lo.next_up();
    } else if next >= hi {
        next = hi.next_down();
    }
    next
}
