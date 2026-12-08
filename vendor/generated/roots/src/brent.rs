//! Brent's method: bracketing with inverse quadratic interpolation, the secant step and bisection.
//!
//! Status: implemented. Row `ROOTS-BRENT-SOLVER`; validated by `tests/brent.rs`
//! and `spec/brent.yaml`.
//!
//! Signature to write:
//!
//! ```text
//! pub fn brent<T: Float, F: FnMut(T) -> T>(f: F, a: T, b: T, options: &Options<T>) -> Result<Root<T>, Error<T>>
//! ```
//!
//! Citations:
//!
//! - Brent, R. P. (1973), Algorithms for Minimization Without Derivatives, Prentice-Hall, ch. 3-4
//!   (read: via scipy, the references of `scipy.optimize.brentq` in `scipy/optimize/_zeros_py.py`,
//!   scipy 1.16.3; the book was not read).
//! - Behaviour reference: `scipy.optimize.brentq` (BSD-3-Clause): the same termination rule and
//!   defaults. Not a text to translate.
//!
//! Evaluation bound in the test: at most 3 times the bisection bound per problem; fewer
//! evaluations than bisection in total over the fixture rows.

use crate::float::{Float, max as mx, min as mn};
use crate::options::Options;
use crate::outcome::{Error, Root, Start, Stop, eval, start};

/// Finds a root in `[a, b]` (either order) using Brent's safeguarded interpolation.
///
/// Secant or inverse quadratic steps are accepted only when they stay safely within
/// the bracket and improve on the recent step size; otherwise the bracket is bisected.
/// Each iteration evaluates the function once, in addition to the endpoint evaluations.
/// Termination uses [`Options::converged`], an exact zero, or adjacent bracket ends.
///
/// # Usage
///
/// Use this for safeguarded interpolation; choose [`crate::bisect()`] for halving.
/// Use a continuous `f` with finite values and finite ends `a`, `b` in either order.
/// The end values must have opposite signs or include a zero; a pole is not a root.
/// Ends and `options.xtol` use the units of `x`; `rtol` is dimensionless.
/// Tolerances must be finite and nonnegative, and `max_iter` at least 1.
/// Equal ends succeed only at a zero; zero tolerances may stop at adjacent floats.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for invalid options or nonfinite ends,
/// [`Error::NoSignChange`] for ends without a sign change or zero,
/// [`Error::NonFiniteValue`] for a nonfinite function value, and
/// [`Error::IterationLimit`] when the iteration budget is exhausted.
/// With otherwise default options, `f(x) = x - 1` on `[-MAX, MAX]`, or
/// `f(x) = x - 0.3` on `[0, 1]` with `max_iter = 1`, returns [`Error::IterationLimit`].
///
/// # Examples
///
/// ```
/// use ricemath_roots::{Options, brent};
/// let options = Options::<f64>::default();
/// let r = brent(|x| x * x - 2.0, 0.0, 2.0, &options).unwrap();
/// assert!((r.root - core::f64::consts::SQRT_2).abs() <= options.tolerance(r.root));
/// ```
///
/// # See also
///
/// [`crate::bisect()`] always halves; [`crate::toms748()`] uses higher-order interpolation.
pub fn brent<T: Float, F: FnMut(T) -> T>(
    mut f: F,
    a: T,
    b: T,
    options: &Options<T>,
) -> Result<Root<T>, Error<T>> {
    let mut evaluations = 0;
    let (mut a, mut b, mut fa, mut fb) = match start(&mut f, a, b, options, &mut evaluations)? {
        Start::Done(root) => return Ok(root),
        Start::Bracket { lo, hi, f_lo, f_hi } => (lo, hi, f_lo, f_hi),
    };
    // b is the best estimate, c the opposite-sign end, a the previous estimate.
    let (mut c, mut fc) = (a, fa);
    let mut step = b - a;
    let mut previous_step = step;
    let mut iterations = 0;
    let mut interpolation_width = T::INFINITY;
    loop {
        if !crate::float::opposite_signs(fb, fc) {
            c = a;
            fc = fa;
            step = b - a;
            previous_step = step;
        }
        if fc.abs() < fb.abs() {
            (a, fa) = (b, fb);
            (b, fb, c, fc) = (c, fc, b, fb);
        }
        let (lo, hi) = if b < c { (b, c) } else { (c, b) };
        let result = |stop| Root {
            root: b,
            value: fb,
            bracket: (lo, hi),
            iterations,
            evaluations,
            stop,
        };
        if options.converged(lo, hi, b) {
            return Ok(result(Stop::Tolerance));
        }
        if lo.next_up() == hi {
            return Ok(result(Stop::NoProgress));
        }
        if iterations == options.max_iter {
            return Err(Error::IterationLimit {
                best: b,
                bracket: (lo, hi),
                iterations,
                evaluations,
            });
        }
        let (x, next_step, next_previous, next_width) = next_point(
            (a, b, c),
            (fa, fb, fc),
            (step, previous_step, interpolation_width),
            iterations,
            options,
        );
        step = next_step;
        previous_step = next_previous;
        interpolation_width = next_width;
        iterations += 1;
        let fx = eval(&mut f, x, &mut evaluations)?;
        if fx == T::ZERO {
            return Ok(Root {
                root: x,
                value: fx,
                bracket: (lo, hi),
                iterations,
                evaluations,
                stop: Stop::ExactZero,
            });
        }
        (a, fa, b, fb) = (b, fb, x, fx);
    }
}

fn next_point<T: Float>(
    (a, b, c): (T, T, T),
    (fa, fb, fc): (T, T, T),
    (mut step, mut previous_step, mut interpolation_width): (T, T, T),
    iterations: u32,
    options: &Options<T>,
) -> (T, T, T, T) {
    let (lo, hi) = if b < c { (b, c) } else { (c, b) };
    let midpoint = crate::float::midpoint(b, c);
    let half = midpoint - b;
    let min_step = options.tolerance(b) * T::HALF;
    // Reserve enough of the remaining budget to finish by bisection when
    // a positive absolute tolerance gives a finite halving bound.
    let width = hi - lo;
    let halvings = (width / options.xtol).log2().ceil();
    let reserve =
        options.xtol > T::ZERO && T::from_u32(options.max_iter - iterations) <= halvings + T::TWO;
    let mut proposal = T::NAN;
    if previous_step.abs() > min_step
        && !reserve
        && fa.abs() > fb.abs()
        && (hi - lo) <= interpolation_width * T::HALF
    {
        // Normalize ordinates before forming differences to avoid their overflow.
        let scale = mx(mx(fa.abs(), fb.abs()), fc.abs());
        let (ya, yb, yc) = (fa / scale, fb / scale, fc / scale);
        proposal = if a == c {
            (c - b) * (yb / (yb - yc))
        } else {
            // Lagrange interpolation of x as a function of f, evaluated at zero.
            (a - b) * (yb / (yb - ya)) * (yc / (yc - ya))
                + (c - b) * (yb / (yb - yc)) * (ya / (ya - yc))
        };
    }
    let limit = mn(
        T::from_f64(1.5) * half.abs() - min_step * T::HALF,
        previous_step.abs() * T::HALF,
    );
    if proposal.is_finite() && proposal.abs() < limit && proposal * half > T::ZERO {
        interpolation_width = hi - lo;
        previous_step = step;
        step = proposal;
    } else {
        interpolation_width = T::INFINITY;
        step = half;
        previous_step = half;
    }
    let movement = if step.abs() < min_step {
        min_step.copysign(half)
    } else {
        step
    };
    let mut x = b + movement;
    if x == b {
        x = if b < c { b.next_up() } else { b.next_down() };
    }
    // Also handles overflow in the arithmetic of an interpolation proposal.
    if !(lo < x && x < hi) {
        x = midpoint;
    }
    (x, step, previous_step, interpolation_width)
}

#[cfg(test)]
mod tests {
    use super::next_point;
    use crate::Options;

    #[test]
    fn tolerance_reduces_the_inverse_step_acceptance_limit() {
        // Given inverse data with zero at 92/35 inside [0,4], and xtol 15/4,
        // when the safety margin refuses interpolation, then the proposal bisects at 2.
        let options = Options::<f64> {
            xtol: 3.75,
            rtol: 0.0,
            ..Options::default()
        };
        let (point, step, previous, width) = next_point(
            (-8.0, 0.0, 4.0),
            (-0.75, -0.25, 1.0),
            (8.0, 10.0, 12.0),
            0,
            &options,
        );
        assert_eq!((point, step, previous), (2.0, 2.0, 2.0));
        assert!(width.is_infinite());
    }

    #[test]
    fn rounded_interpolation_at_either_endpoint_returns_the_midpoint() {
        // Given three floats straddling a power of two, inverse interpolation rounds
        // onto the opposite endpoint; then the strict interior guard must bisect.
        let options = Options::<f64> {
            xtol: 0.0,
            rtol: 0.0,
            ..Options::default()
        };
        for sign in [-1.0, 1.0] {
            let (point, _, _, _) = next_point(
                (
                    sign * (1.0 + 3.0 * f64::EPSILON),
                    sign * (1.0 + f64::EPSILON),
                    sign * (1.0 - f64::EPSILON * 0.5),
                ),
                (0.9375, 0.5, -1.0),
                (f64::EPSILON, 8.0 * f64::EPSILON, f64::INFINITY),
                0,
                &options,
            );
            assert_eq!(point.to_bits(), sign.to_bits());
        }
    }
}
