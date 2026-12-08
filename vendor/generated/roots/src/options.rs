//! The options of every solver: tolerances and the iteration limit.

use crate::float::Float;
use crate::outcome::Error;

/// Tolerances and the iteration limit of a solver.
///
/// A bracketing solver stops with [`Stop::Tolerance`](crate::Stop::Tolerance) when its bracket
/// `[a, b]` and its current estimate `x` satisfy
///
/// ```text
/// |b - a| <= xtol + rtol * |x|
/// ```
///
/// This is the rule of `scipy.optimize.brentq` (its test compares half the bracket with half
/// the tolerance). Design point R3 of `PLAN.md`.
///
/// Defaults (the scipy defaults of `brentq`): `xtol = 2e-12`, `rtol = 4 * EPSILON` of the type,
/// `max_iter = 100`. Change a field after [`Options::default`]:
///
/// ```
/// let mut options = ricemath_roots::Options::<f64>::default();
/// options.xtol = 1e-14;
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct Options<T> {
    /// Absolute tolerance on the width of the bracket. Finite and at least 0.
    pub xtol: T,
    /// Relative tolerance on the width of the bracket. Finite and at least 0.
    pub rtol: T,
    /// The largest number of iterations (an iteration evaluates the function once or a few
    /// times; each solver documents its count). At least 1.
    pub max_iter: u32,
}

impl<T: Float> Default for Options<T> {
    fn default() -> Self {
        Self {
            xtol: T::from_f64(2e-12),
            rtol: T::from_u32(4) * T::EPSILON,
            max_iter: 100,
        }
    }
}

impl<T: Float> Options<T> {
    /// The tolerance on the bracket width at the estimate `x`: `xtol + rtol * |x|`.
    ///
    /// # Usage
    ///
    /// Use this to compute the allowed bracket width; use [`Self::converged`] to test it.
    /// `x` is a finite estimate in the same units as `xtol`; `rtol` is dimensionless.
    /// Call [`Self::validate`] after changing options: this method does not check them.
    /// The result is a width tolerance, not a function residual tolerance; arithmetic may overflow.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_roots::Options;
    /// let options = Options::<f64>::default();
    /// assert_eq!(options.tolerance(0.0), options.xtol);
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::converged`] compares a bracket width; [`Self::validate`] checks option fields.
    #[inline]
    pub fn tolerance(&self, x: T) -> T {
        self.xtol + self.rtol * x.abs()
    }

    /// True when the bracket `[a, b]` (either order) meets the tolerance at `x`.
    ///
    /// # Usage
    ///
    /// Use this to test bracket width; use [`Self::tolerance`] to obtain the threshold alone.
    /// Finite `a`, `b` (either order), and estimate `x` share units with `xtol`;
    /// `rtol` is dimensionless. Call [`Self::validate`] to check option fields first.
    /// This checks width only: it does not evaluate the function or establish a sign change.
    /// Very wide finite brackets can overflow the width subtraction.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_roots::Options;
    /// let options = Options::<f64>::default();
    /// assert!(options.converged(1.0, 1.0 + options.xtol, 1.0));
    /// assert!(!options.converged(0.0, 2.0, 1.0));
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::tolerance`] computes the width threshold; [`Self::validate`] checks option fields.
    #[inline]
    pub fn converged(&self, a: T, b: T, x: T) -> bool {
        (b - a).abs() <= self.tolerance(x)
    }

    /// Checks the fields: tolerances finite and at least 0, `max_iter` at least 1.
    ///
    /// # Usage
    ///
    /// Use this after changing options to detect invalid fields before solving.
    /// `xtol` uses the units of `x`, `rtol` is dimensionless, and both must be finite
    /// and nonnegative. `max_iter` counts iterations and must be at least 1.
    /// Zero tolerances are valid but can lead a solver to stop at adjacent floats.
    /// This does not check a bracket or function; solvers validate those separately.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] for negative, NaN, or infinite `xtol` or `rtol`,
    /// or `max_iter == 0`; reports the first invalid field in that order.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_roots::{Error, Options};
    /// let mut options = Options::<f64>::default();
    /// assert!(options.validate().is_ok());
    /// options.max_iter = 0;
    /// assert!(matches!(options.validate(), Err(Error::InvalidInput { .. })));
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::tolerance`] computes the width threshold; [`Self::converged`] tests bracket width.
    pub fn validate(&self) -> Result<(), Error<T>> {
        let ok = |v: T| v.is_finite() && v >= T::ZERO;
        if !ok(self.xtol) {
            return Err(Error::InvalidInput {
                reason: "xtol must be finite and at least 0",
            });
        }
        if !ok(self.rtol) {
            return Err(Error::InvalidInput {
                reason: "rtol must be finite and at least 0",
            });
        }
        if self.max_iter == 0 {
            return Err(Error::InvalidInput {
                reason: "max_iter must be at least 1",
            });
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::Options;
    use crate::outcome::Error;

    #[test]
    fn defaults_are_the_scipy_defaults() {
        let o = Options::<f64>::default();
        assert_eq!(o.xtol, 2e-12);
        assert_eq!(o.rtol, 4.0 * f64::EPSILON);
        assert_eq!(o.max_iter, 100);
        let o = Options::<f32>::default();
        assert_eq!(o.rtol, 4.0 * f32::EPSILON);
    }

    #[test]
    fn tolerance_rule() {
        let o = Options::<f64>::default();
        assert_eq!(o.tolerance(-2.0), 2e-12 + 8.0 * f64::EPSILON);
        assert!(o.converged(1.0, 1.0 + 1e-12, 1.0));
        assert!(!o.converged(1.0 + 3e-12, 1.0, 1.0));
    }

    #[test]
    fn validate_rejects_bad_fields() {
        let mut o = Options::<f64>::default();
        assert_eq!(o.validate(), Ok(()));
        o.xtol = f64::NAN;
        assert!(matches!(o.validate(), Err(Error::InvalidInput { .. })));
        o = Options::default();
        o.rtol = -1.0;
        assert!(matches!(o.validate(), Err(Error::InvalidInput { .. })));
        o = Options::default();
        o.max_iter = 0;
        assert!(matches!(o.validate(), Err(Error::InvalidInput { .. })));
    }
}
