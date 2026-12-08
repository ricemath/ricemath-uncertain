//! Bisection: halve a bracket with a sign change until it meets the tolerance.
//!
//! Method: the classical bisection method. No source text was read for it; it needs none.
//! Termination: the rule of [`Options`] (`|b - a| <= xtol + rtol * |x|`), as in scipy.
//! Written in the seed of the crate.

#![cfg_attr(
    test,
    expect(
        clippy::float_cmp,
        reason = "lint standard v1 baseline: refactory clears it"
    )
)]
use crate::float::Float;
use crate::options::Options;
use crate::outcome::{Error, Root, Start, Stop, eval, start};

/// Finds a root of `f` in the bracket `[a, b]` (either order) by bisection.
///
/// `f(a)` and `f(b)` must have opposite signs, or one of them must be 0. Each iteration
/// evaluates `f` once at the midpoint and keeps the half with the sign change. The estimate
/// is the end of the bracket with the smaller absolute function value.
///
/// Evaluations: 2 for the ends plus 1 per iteration. With `xtol > 0` the number of iterations
/// is at most `ceil(log2(|b - a| / xtol))`.
///
/// # Usage
///
/// Use this for predictable interval halving; choose [`crate::brent()`] for interpolation.
/// Use a continuous `f` with finite values and finite ends `a`, `b` in either order.
/// The end values must have opposite signs or include a zero; a pole is not a root.
/// Ends and `options.xtol` use the units of `x`; `rtol` is dimensionless.
/// Tolerances must be finite and nonnegative, and `max_iter` at least 1.
/// Equal ends succeed only at a zero; zero tolerances may stop at adjacent floats.
///
/// # Errors
///
/// - [`Error::InvalidInput`]: a bracket end is not finite, or the options are not valid.
/// - [`Error::NoSignChange`]: `f(a)` and `f(b)` have the same sign and neither is 0.
/// - [`Error::NonFiniteValue`]: `f` returned NaN or an infinite value.
/// - [`Error::IterationLimit`]: `options.max_iter` iterations did not meet the tolerance.
///
/// With otherwise default options, `f(x) = x - 1` on `[-MAX, MAX]`, or
/// `f(x) = x - 0.3` on `[0, 1]` with `max_iter = 1`, returns [`Error::IterationLimit`].
///
/// # Examples
///
/// ```
/// use ricemath_roots::{Options, bisect};
/// let options = Options::<f64>::default();
/// let r = bisect(|x| x * x - 2.0, 0.0, 2.0, &options).unwrap();
/// assert!((r.root - core::f64::consts::SQRT_2).abs() <= options.tolerance(r.root));
/// ```
///
/// # See also
///
/// [`crate::brent()`] uses safeguarded interpolation; [`crate::batch::bisect_batch()`]
/// solves multiple brackets with a slice callback.
pub fn bisect<T: Float, F: FnMut(T) -> T>(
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
        let m = crate::float::midpoint(lo, hi);
        if !(lo < m && m < hi) {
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
        iterations += 1;
        let fm = eval(&mut f, m, &mut evaluations)?;
        if fm == T::ZERO {
            return Ok(Root {
                root: m,
                value: fm,
                bracket: (lo, hi),
                iterations,
                evaluations,
                stop: Stop::ExactZero,
            });
        }
        if crate::float::opposite_signs(f_lo, fm) {
            hi = m;
            f_hi = fm;
        } else {
            lo = m;
            f_lo = fm;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::bisect;
    use crate::options::Options;
    use crate::outcome::{Error, Stop};

    #[test]
    fn finds_sqrt_2() {
        let o = Options::<f64>::default();
        let r = bisect(|x: f64| x * x - 2.0, 0.0, 2.0, &o).unwrap();
        assert_eq!(r.stop, Stop::Tolerance);
        assert!((r.root - core::f64::consts::SQRT_2).abs() <= o.tolerance(r.root));
        assert!(r.bracket.0 <= r.root && r.root <= r.bracket.1);
        assert!(r.bracket.1 - r.bracket.0 <= o.tolerance(r.root));
        assert_eq!(r.evaluations, r.iterations + 2);
        assert_eq!(r.value, r.root * r.root - 2.0);
    }

    #[test]
    fn reversed_bracket_and_f32() {
        let o = Options::<f32>::default();
        let r = bisect(|x: f32| x * x - 2.0, 2.0, 0.0, &o).unwrap();
        assert!((r.root - core::f32::consts::SQRT_2).abs() <= 4.0 * f32::EPSILON);
    }

    #[test]
    fn exact_zero_at_an_end_and_inside() {
        let o = Options::<f64>::default();
        let r = bisect(|x: f64| x - 1.0, 1.0, 5.0, &o).unwrap();
        assert_eq!((r.root, r.stop, r.evaluations), (1.0, Stop::ExactZero, 1));
        let r = bisect(|x: f64| x - 2.0, 0.0, 4.0, &o).unwrap();
        assert_eq!((r.root, r.stop, r.evaluations), (2.0, Stop::ExactZero, 3));
    }

    #[test]
    fn no_progress_with_zero_tolerances() {
        let o = Options::<f64> {
            xtol: 0.0,
            rtol: 0.0,
            max_iter: 2000,
        };
        let r = bisect(|x: f64| x * x - 2.0, 1.0, 2.0, &o).unwrap();
        assert_eq!(r.stop, Stop::NoProgress);
        assert_eq!(r.bracket.1, crate::Float::next_up(r.bracket.0));
    }

    #[test]
    fn errors() {
        let o = Options::<f64>::default();
        assert!(matches!(
            bisect(|x: f64| x * x + 1.0, -1.0, 1.0, &o),
            Err(Error::NoSignChange { .. })
        ));
        assert!(matches!(
            bisect(|x: f64| 1.0 / (x - 0.5), -1.0, 2.0, &o),
            Err(Error::NonFiniteValue { x, .. }) if x == 0.5
        ));
        assert!(matches!(
            bisect(|x: f64| x, f64::NAN, 1.0, &o),
            Err(Error::InvalidInput { .. })
        ));
        let mut short = o;
        short.max_iter = 3;
        match bisect(|x: f64| x - 0.3, 0.0, 1.0, &short) {
            Err(Error::IterationLimit {
                iterations,
                evaluations,
                bracket,
                ..
            }) => {
                assert_eq!((iterations, evaluations), (3, 5));
                assert_eq!(bracket, (0.25, 0.375));
            }
            other => panic!("expected the iteration limit, got {other:?}"),
        }
    }
}
