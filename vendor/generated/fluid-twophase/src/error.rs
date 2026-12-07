//! The error type of every function, and the shared input and result checks.
//!
//! Design point C3 (`PLAN.md`). The checks are crate-internal. A function checks its inputs
//! first, in the order of its arguments, and computes nothing before they pass. The first
//! input that fails is the name in the error. A [`crate::Phases`] value was checked when it
//! was made.

use core::fmt;

use crate::float::Float;
use num_core::BaseFloat;

/// Why a function gave no value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// An input is not valid: NaN, infinite, or outside its domain (for example a quality
    /// above 1, a negative mass flux, or a gas density that is not less than the liquid
    /// density).
    InvalidInput {
        /// The name of the argument, as in the signature (`"x"`, `"rho_gas"`, ...).
        name: &'static str,
        /// What is wrong.
        reason: &'static str,
    },
    /// The inputs are valid, but the quantity has no finite value there (for example the
    /// Lockhart-Martinelli parameter at the quality 0, or a result above the largest value of
    /// the type).
    NoValue {
        /// Why.
        reason: &'static str,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput { name, reason } => write!(f, "invalid input {name}: {reason}"),
            Self::NoValue { reason } => write!(f, "no value: {reason}"),
        }
    }
}

impl core::error::Error for Error {}

/// Checks that `v` is finite (name `name`, reason "must be finite").
pub(crate) fn check_finite<T: BaseFloat>(name: &'static str, v: T) -> Result<(), Error> {
    if v.is_finite() {
        Ok(())
    } else {
        Err(Error::InvalidInput {
            name,
            reason: "must be finite",
        })
    }
}

/// Checks that `v` is finite and at least 0.
pub(crate) fn check_non_negative<T: BaseFloat>(name: &'static str, v: T) -> Result<(), Error> {
    check_finite(name, v)?;
    if v >= T::ZERO {
        Ok(())
    } else {
        Err(Error::InvalidInput {
            name,
            reason: "must be at least 0",
        })
    }
}

/// Checks that `v` is finite and greater than 0.
pub(crate) fn check_positive<T: BaseFloat>(name: &'static str, v: T) -> Result<(), Error> {
    check_non_negative(name, v)?;
    if v > T::ZERO {
        Ok(())
    } else {
        Err(Error::InvalidInput {
            name,
            reason: "must be greater than 0",
        })
    }
}

/// Checks that `v` is finite and in the closed interval `[lo, hi]` (the ends are converted
/// with `T::from_f64`). Example: a sine in `[-1, 1]`; `C0` at least 1 is
/// `check_between("c0", c0, 1.0, f64::MAX)`.
pub(crate) fn check_between<T: BaseFloat>(
    name: &'static str,
    v: T,
    lo: f64,
    hi: f64,
) -> Result<(), Error> {
    check_finite(name, v)?;
    if v >= T::from_f64(lo) && v <= T::from_f64(hi) {
        Ok(())
    } else {
        Err(Error::InvalidInput {
            name,
            reason: "outside its interval",
        })
    }
}

/// Checks a fraction (a quality or a void fraction): finite and in `[0, 1]`; with
/// `open == true` also greater than 0 and less than 1.
pub(crate) fn check_fraction<T: BaseFloat>(
    name: &'static str,
    v: T,
    open: bool,
) -> Result<(), Error> {
    check_between(name, v, 0.0, 1.0)?;
    if open && (v <= T::ZERO || v >= T::ONE) {
        Err(Error::InvalidInput {
            name,
            reason: "must be greater than 0 and less than 1",
        })
    } else {
        Ok(())
    }
}

/// Returns `v` when it is finite, else [`Error::NoValue`] (design point C3: a result above
/// the largest value of the type, or an infinite limit).
pub(crate) fn value<T: Float>(v: T) -> Result<T, Error> {
    if v.is_finite() {
        Ok(v)
    } else {
        Err(Error::NoValue {
            reason: "the result is not a finite value of the type",
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{
        Error, check_between, check_finite, check_fraction, check_non_negative, check_positive,
        value,
    };

    #[test]
    fn checks() {
        assert_eq!(check_finite("v0", -1e300_f64), Ok(()));
        assert!(matches!(
            check_finite("v0", f32::NEG_INFINITY),
            Err(Error::InvalidInput { name: "v0", .. })
        ));
        assert_eq!(check_non_negative("dp", 0.0_f64), Ok(()));
        assert_eq!(check_non_negative("dp", -0.0_f32), Ok(()));
        for bad in [-1e-300, f64::NAN, f64::INFINITY] {
            assert!(matches!(
                check_non_negative("dp", bad),
                Err(Error::InvalidInput { name: "dp", .. })
            ));
        }
        assert_eq!(check_positive("mu", 1e-30_f32), Ok(()));
        assert!(matches!(
            check_positive("mu", 0.0_f64),
            Err(Error::InvalidInput { name: "mu", .. })
        ));
    }

    #[test]
    fn interval_checks() {
        assert_eq!(check_fraction("x", 0.0_f64, false), Ok(()));
        assert_eq!(check_fraction("x", 1.0_f32, false), Ok(()));
        assert_eq!(check_fraction("alpha", 0.5_f64, true), Ok(()));
        for bad in [0.0, 1.0, -0.5, 1.5, f64::NAN] {
            assert!(matches!(
                check_fraction("alpha", bad, true),
                Err(Error::InvalidInput { name: "alpha", .. })
            ));
        }
        for bad in [-0.1_f32, 1.1, f32::NAN] {
            assert!(check_fraction("x", bad, false).is_err());
        }
        assert_eq!(check_between("s", -1.0_f64, -1.0, 1.0), Ok(()));
        assert!(check_between("s", 1.5_f64, -1.0, 1.0).is_err());
        assert_eq!(check_between("c0", 1.0_f32, 1.0, f64::MAX), Ok(()));
        assert!(check_between("c0", f32::INFINITY, 1.0, f64::MAX).is_err());
        assert_eq!(value(0.5_f64), Ok(0.5));
        assert!(matches!(value(f64::INFINITY), Err(Error::NoValue { .. })));
        assert!(value(f32::NAN).is_err());
    }

    #[cfg(feature = "std")]
    #[test]
    fn errors_display() {
        let e = Error::InvalidInput {
            name: "x",
            reason: "r",
        };
        assert_eq!(e.to_string(), "invalid input x: r");
        assert_eq!(Error::NoValue { reason: "r" }.to_string(), "no value: r");
        let e: &dyn core::error::Error = &e;
        assert!(e.source().is_none());
    }
}
