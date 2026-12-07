//! Algorithm 748 of Alefeld, Potra and Shi: enclosing zeros with cubic inverse interpolation
//! and double-length secant steps.
//!
//! Status: implemented. Row `ROOTS-TOMS-748-SOLVER`; tests in `tests/toms748.rs`
//! and specification in `spec/toms748.yaml`.
//!
//! Signature to write:
//!
//! ```text
//! pub fn toms748<T: Float, F: FnMut(T) -> T>(f: F, a: T, b: T, options: &Options<T>) -> Result<Root<T>, Error<T>>
//! ```
//!
//! Citations:
//!
//! - Alefeld, G. E., Potra, F. A. and Shi, Y. (1995), Algorithm 748: Enclosing Zeros of
//!   Continuous Functions, ACM Trans. Math. Softw. 21(3), doi 10.1145/210089.210111 (read: via
//!   scipy, the source list of scipy/optimize/_tstutils.py, scipy 1.16.3; the paper was not
//!   read).
//! - The ACM TOMS Fortran code of algorithm 748 is under the ACM licence: do not read or copy it.
//!   Write the method from the description of the paper.
//!
//! Evaluation bound in the test: at most 3 times the bisection bound per problem; fewer
//! evaluations than bisection in total over the fixture rows.

use crate::float::{Float, max as mx, min as mn};
use crate::options::Options;
use crate::outcome::{Error, Root, Start, Stop, eval, start};

type Point<T> = (T, T);

// Scale the ordinates before forming ratios, avoiding overflow in f(b) - f(a).
fn secant<T: Float>(a: Point<T>, b: Point<T>) -> T {
    let scale = mx(a.1.abs(), b.1.abs());
    let fa = a.1 / scale;
    let fb = b.1 / scale;
    let t = -fa / (fb - fa);
    (T::ONE - t) * a.0 + t * b.0
}

// Neville interpolation of x(f) at f = 0. Repeated ordinates disable the cubic.
fn inverse_cubic<T: Float>(points: [Point<T>; 4]) -> T {
    let scale = points.iter().fold(T::ZERO, |s, p| mx(s, p.1.abs()));
    let y = points.map(|p| p.1 / scale);
    let mut x = points.map(|p| p.0);
    for order in 1..4 {
        for (i, (&yi, &yj)) in y.iter().zip(y.iter().skip(order)).enumerate() {
            let delta = yj - yi;
            if delta.abs() <= T::from_u32(32) * T::EPSILON * mx(yi.abs(), yj.abs()) {
                return T::NAN;
            }
            let Some(&next) = x.get(i + 1) else {
                return T::NAN;
            };
            let Some(current) = x.get_mut(i) else {
                return T::NAN;
            };
            *current = *current + (*current - next) * (yi / delta);
        }
    }
    x[0]
}

// Newton steps on the quadratic through a, b and the most recently discarded end.
// Work in t = (x-a)/(b-a), with scaled ordinates, to keep coefficients moderate.
fn quadratic<T: Float>(a: Point<T>, b: Point<T>, d: Point<T>, steps: u32) -> T {
    let scale = mx(mx(a.1.abs(), b.1.abs()), d.1.abs());
    let (fa, fb, fd) = (a.1 / scale, b.1 / scale, d.1 / scale);
    let td = (d.0 - a.0) / (b.0 - a.0);
    let slope = fb - fa;
    let curvature = ((fd - fb) / (td - T::ONE) - slope) / td;
    let mut t = if crate::float::opposite_signs(curvature, fa) {
        T::ONE
    } else {
        T::ZERO
    };
    for _ in 0..steps {
        let value = fa + t * (slope + curvature * (t - T::ONE));
        let derivative = slope + curvature * (T::TWO * t - T::ONE);
        t -= value / derivative;
    }
    (T::ONE - t) * a.0 + t * b.0
}

/// Finds a zero in a sign-changing bracket by TOMS 748, with two interpolation
/// steps per cycle (`k = 2`), then a double-length secant step. A bisection step
/// follows when the cycle has not halved the bracket. Either endpoint order is accepted.
///
/// The first iteration is a secant step; later iterations use at most four evaluations.
/// The returned estimate is the endpoint with the smaller absolute function value.
/// Iteration and evaluation counts include only work actually performed.
///
/// # Usage
///
/// Use this for higher-order interpolation; choose [`crate::brent()`] for one evaluation per iteration.
/// Use a continuous `f` with finite values and finite ends `a`, `b` in either order.
/// The end values must have opposite signs or include a zero; a pole is not a root.
/// Ends and `options.xtol` use the units of `x`; `rtol` is dimensionless.
/// Tolerances must be finite and nonnegative, and `max_iter` at least 1.
/// Equal ends succeed only at a zero; zero tolerances may stop at adjacent floats.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for invalid options or nonfinite endpoints,
/// [`Error::NoSignChange`] when the endpoints do not bracket a zero,
/// [`Error::NonFiniteValue`] when a function evaluation is nonfinite, and
/// [`Error::IterationLimit`] when `max_iter` cycles do not converge.
///
/// # Examples
///
/// ```
/// use ricemath_roots::{Options, toms748};
/// let options = Options::<f64>::default();
/// let r = toms748(|x| x * x - 2.0, 0.0, 2.0, &options).unwrap();
/// assert!((r.root - core::f64::consts::SQRT_2).abs() <= options.tolerance(r.root));
/// ```
///
/// # See also
///
/// [`crate::brent()`] combines secant and quadratic steps; [`crate::bisect()`] always halves.
pub fn toms748<T: Float, F: FnMut(T) -> T>(
    mut f: F,
    a: T,
    b: T,
    options: &Options<T>,
) -> Result<Root<T>, Error<T>> {
    let mut evaluations = 0;
    let (mut a, mut b) = match start(&mut f, a, b, options, &mut evaluations)? {
        Start::Done(root) => return Ok(root),
        Start::Bracket { lo, hi, f_lo, f_hi } => ((lo, f_lo), (hi, f_hi)),
    };
    let mut d: Option<Point<T>> = None;
    let mut e: Option<Point<T>> = None;
    let mut iterations = 0;
    let mut phase = 0;
    let mut old_halfwidth = T::ZERO;
    loop {
        let best = if a.1.abs() <= b.1.abs() { a } else { b };
        let result = |stop| Root {
            root: best.0,
            value: best.1,
            bracket: (a.0, b.0),
            iterations,
            evaluations,
            stop,
        };
        if options.converged(a.0, b.0, best.0) {
            return Ok(result(Stop::Tolerance));
        }
        if a.0.next_up() >= b.0 {
            return Ok(result(Stop::NoProgress));
        }
        // A completed cycle must reduce the width by at least one half.
        if phase == 4 && b.0 - a.0 <= old_halfwidth {
            phase = 1;
            continue;
        }
        if phase <= 1 {
            if iterations == options.max_iter {
                return Err(Error::IterationLimit {
                    best: best.0,
                    bracket: (a.0, b.0),
                    iterations,
                    evaluations,
                });
            }
            iterations += 1;
            old_halfwidth = b.0 * T::HALF - a.0 * T::HALF;
        }
        let x = next_point((a, b), (d, e), best, phase, options);
        let fx = eval(&mut f, x, &mut evaluations)?;
        if fx == T::ZERO {
            return Ok(Root {
                root: x,
                value: fx,
                bracket: (a.0, b.0),
                iterations,
                evaluations,
                stop: Stop::ExactZero,
            });
        }
        e = d;
        d = Some(if crate::float::opposite_signs(a.1, fx) {
            let discarded = b;
            b = (x, fx);
            discarded
        } else {
            let discarded = a;
            a = (x, fx);
            discarded
        });
        phase = if phase == 0 || phase == 4 {
            1
        } else {
            phase + 1
        };
    }
}

fn next_point<T: Float>(
    (a, b): (Point<T>, Point<T>),
    (d, e): (Option<Point<T>>, Option<Point<T>>),
    best: Point<T>,
    phase: u32,
    options: &Options<T>,
) -> T {
    let midpoint = crate::float::midpoint(a.0, b.0);
    let mut x = match phase {
        0 => secant(a, b),
        1 | 2 => {
            let mut candidate = match (d, e) {
                (Some(d), Some(e)) => inverse_cubic([a, b, d, e]),
                _ => T::NAN,
            };
            if !(a.0 < candidate && candidate < b.0) {
                candidate = match d {
                    Some(d) => quadratic(a, b, d, phase + 1),
                    None => secant(a, b),
                };
            }
            candidate
        }
        3 => {
            let step = T::TWO * (secant(a, b) - best.0);
            let halfwidth = b.0 * T::HALF - a.0 * T::HALF;
            // Refuse both overshoots and steps that leave most of the bracket.
            if step.abs() > halfwidth || step.abs() < halfwidth * T::HALF {
                midpoint
            } else {
                best.0 + step
            }
        }
        _ => midpoint,
    };
    if !x.is_finite() || x < a.0 || x > b.0 {
        x = midpoint;
    }
    // Keep a tolerance-sized distance from either end. Without this safeguard,
    // a flat function can spend whole cycles moving by just one ulp.
    let margin = mn(
        options.tolerance(best.0) * T::HALF,
        (b.0 * T::HALF - a.0 * T::HALF) * T::HALF,
    );
    x = mn(
        mx(x, mx(a.0 + margin, a.0.next_up())),
        mn(b.0 - margin, b.0.next_down()),
    );
    x
}

#[cfg(test)]
mod tests {
    use super::{Options, Stop, inverse_cubic, quadratic, secant, toms748};

    // Run identical exact algebraic cases in each supported floating-point type.
    fn bit_eq<T: crate::Float>(actual: T, expected: T) {
        assert_eq!(
            actual.to_f64().to_bits(),
            expected.to_f64().to_bits(),
            "{actual} != {expected}"
        );
    }

    macro_rules! helper_cases {
        ($name:ident, $float:ty, $inverse:ident, $quadratic:ident) => {
            #[test]
            fn $name() {
                // A first secant step lands on the exact root of this line.
                let result = toms748(|x: $float| x - 4.0, 2.0, 10.0, &Options::default()).unwrap();
                bit_eq(result.root, 4.0);
                bit_eq(result.value, 0.0);
                assert_eq!(result.stop, Stop::ExactZero);
                assert_eq!((result.iterations, result.evaluations), (1, 3));

                // Equality at the width tolerance stops before interpolation or evaluation.
                let mut options = Options::<$float>::default();
                options.xtol = 1.0;
                options.rtol = 0.0;
                options.max_iter = 1;
                let result = toms748(|x| x - 0.25, 0.0, 1.0, &options).unwrap();
                bit_eq(result.root, 0.0);
                bit_eq(result.value, -0.25);
                assert_eq!(result.stop, Stop::Tolerance);
                assert_eq!((result.iterations, result.evaluations), (0, 2));

                // Lines through these points cross zero at the stated abscissae.
                for (a, b, root) in [
                    ((2.0, -2.0), (10.0, 2.0), 6.0),
                    ((2.0, -1.0), (10.0, 3.0), 4.0),
                    ((4.0, -3.0), (12.0, 1.0), 10.0),
                    ((2.0, 1.0), (6.0, 2.0), -2.0),
                    ((2.0, -2.0), (6.0, -1.0), 10.0),
                    ((2.0, 0.0), (6.0, 2.0), 2.0),
                    ((2.0, -2.0), (6.0, 0.0), 6.0),
                ] {
                    bit_eq(secant::<$float>(a, b), root);
                    bit_eq(secant::<$float>(b, a), root);
                }
                assert!(!secant::<$float>((2.0, 1.0), (6.0, 1.0)).is_finite());
            }

            #[test]
            fn $inverse() {
                // Inverse polynomials x(y) = 5 + y + y^2 + y^3 and x(y) = 2 + y.
                let cubic: [($float, $float); 4] =
                    [(4.0, -1.0), (4.625, -0.5), (5.875, 0.5), (8.0, 1.0)];
                bit_eq(inverse_cubic(cubic), 5.0);
                // Uniform rescaling preserves this interpolant, even at extreme magnitudes.
                for scale in [<$float>::MIN_POSITIVE, <$float>::MAX / 2.0] {
                    bit_eq(inverse_cubic(cubic.map(|(x, y)| (x, y * scale))), 5.0);
                }
                bit_eq(inverse_cubic([cubic[3], cubic[2], cubic[1], cubic[0]]), 5.0);
                bit_eq(
                    inverse_cubic::<$float>([(-1.0, -3.0), (1.0, -1.0), (3.0, 1.0), (5.0, 3.0)]),
                    2.0,
                );
                for (i, point) in cubic.iter().enumerate() {
                    for j in i + 1..4 {
                        let mut repeated = cubic;
                        if let Some(target) = repeated.get_mut(j) {
                            target.1 = point.1;
                        }
                        assert!(inverse_cubic(repeated).is_nan());
                    }
                }

                // The repeated-ordinate guard includes equality at 32 eps of the scale.
                let eps = <$float>::EPSILON;
                for magnitude in [1.0, 0.5] {
                    for gap in [31.0, 32.0, 33.0] {
                        let value = inverse_cubic::<$float>([
                            (3.0, magnitude * (1.0 - gap * eps)),
                            (3.0, magnitude),
                            (3.0, -1.0),
                            (3.0, -0.25),
                        ]);
                        if gap <= 32.0 {
                            assert!(value.is_nan());
                        } else {
                            bit_eq(value, 3.0);
                        }
                    }
                }
            }

            #[test]
            fn $quadratic() {
                // A line has zero curvature: one Newton step is already exact.
                for steps in [1, 2, 3] {
                    bit_eq(
                        quadratic::<$float>((2.0, -2.0), (10.0, 2.0), (14.0, 4.0), steps),
                        6.0,
                    );
                }
                // y = (x - 2)^2 - 4 starts Newton at the right endpoint.
                bit_eq(
                    quadratic::<$float>((2.0, -4.0), (6.0, 12.0), (8.0, 32.0), 0),
                    6.0,
                );
                bit_eq(
                    quadratic::<$float>((2.0, -4.0), (6.0, 12.0), (8.0, 32.0), 1),
                    4.5,
                );
                // y = (x - 2)^2 on [0, 4]: Newton from zero halves the error.
                for (steps, expected) in [(0, 0.0), (1, 1.0), (2, 1.5), (3, 1.75)] {
                    bit_eq(
                        quadratic::<$float>((0.0, 4.0), (4.0, 4.0), (6.0, 16.0), steps),
                        expected,
                    );
                }
            }
        };
    }

    helper_cases!(helpers_f64, f64, inverse_f64, quadratic_f64);
    helper_cases!(helpers_f32, f32, inverse_f32, quadratic_f32);
}
