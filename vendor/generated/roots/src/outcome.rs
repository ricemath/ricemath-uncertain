//! The result and the error types of every solver, and the shared start of a bracketing run.

#![cfg_attr(
    test,
    expect(
        clippy::float_cmp,
        reason = "lint standard v1 baseline: refactory clears it"
    )
)]
use core::fmt;

use crate::float::Float;
use crate::options::Options;

/// Why a successful run ended. Design point R4 of `PLAN.md`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Stop {
    /// The function value at the root is exactly 0.
    ExactZero,
    /// The bracket meets the tolerance rule of [`Options`].
    Tolerance,
    /// The bracket ends are neighbouring floats: it cannot shrink.
    NoProgress,
}

/// A root found by a solver. Design point R4 of `PLAN.md`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Root<T> {
    /// The root estimate. It is inside `bracket` (ends included).
    pub root: T,
    /// The function value at `root`, as the solver computed it.
    pub value: T,
    /// The final bracket `(lo, hi)`, `lo <= hi`. The function has a sign change (or a zero)
    /// between its ends, except that for [`Stop::ExactZero`] the bracket may be wider.
    pub bracket: (T, T),
    /// The number of iterations.
    pub iterations: u32,
    /// The number of function evaluations (a call of the closure counts as one, also when it
    /// returns derivatives).
    pub evaluations: u32,
    /// Why the run ended.
    pub stop: Stop,
}

/// An interval with a sign change, found by an expansion. Design point R5 of `PLAN.md`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bracket<T> {
    /// The lower end.
    pub lo: T,
    /// The upper end.
    pub hi: T,
    /// The function value at `lo`.
    pub f_lo: T,
    /// The function value at `hi`.
    pub f_hi: T,
    /// The number of function evaluations.
    pub evaluations: u32,
}

/// Why a solver gave no root. Design point R6 of `PLAN.md`.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub enum Error<T> {
    /// The function has the same sign at both ends of the bracket, and neither value is 0.
    NoSignChange {
        /// The lower end.
        lo: T,
        /// The upper end.
        hi: T,
        /// The function value at `lo`.
        f_lo: T,
        /// The function value at `hi`.
        f_hi: T,
    },
    /// The function returned NaN or an infinite value.
    NonFiniteValue {
        /// The argument of the call.
        x: T,
        /// The value returned.
        value: T,
    },
    /// An argument or an option is not valid (for example a NaN bracket end).
    InvalidInput {
        /// What is wrong.
        reason: &'static str,
    },
    /// The iteration limit was reached before the tolerance was met.
    IterationLimit {
        /// The best estimate (the bracket end with the smaller absolute function value).
        best: T,
        /// The last bracket `(lo, hi)`, which has a sign change.
        bracket: (T, T),
        /// The number of iterations.
        iterations: u32,
        /// The number of function evaluations.
        evaluations: u32,
    },
}

impl<T: Float> fmt::Display for Error<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoSignChange { lo, hi, f_lo, f_hi } => write!(
                f,
                "no sign change in the bracket [{lo}, {hi}]: f(lo) = {f_lo}, f(hi) = {f_hi}"
            ),
            Self::NonFiniteValue { x, value } => {
                write!(f, "the function returned {value} at x = {x}")
            }
            Self::InvalidInput { reason } => write!(f, "invalid input: {reason}"),
            Self::IterationLimit {
                best,
                bracket,
                iterations,
                ..
            } => write!(
                f,
                "iteration limit reached after {iterations} iterations: best estimate {best} in [{}, {}]",
                bracket.0, bracket.1
            ),
        }
    }
}

impl<T: Float> core::error::Error for Error<T> {}

/// The state at the start of a bracketing solver, after [`start`]. Crate-internal.
pub(crate) enum Start<T> {
    /// An end of the bracket is a root: return this.
    Done(Root<T>),
    /// A bracket `lo < hi` with values of opposite sign.
    Bracket { lo: T, hi: T, f_lo: T, f_hi: T },
}

/// Calls `f` and turns NaN or an infinite value into an error. Crate-internal.
pub(crate) fn eval<T: Float, F: FnMut(T) -> T>(
    f: &mut F,
    x: T,
    evaluations: &mut u32,
) -> Result<T, Error<T>> {
    *evaluations += 1;
    let value = f(x);
    if value.is_finite() {
        Ok(value)
    } else {
        Err(Error::NonFiniteValue { x, value })
    }
}

/// The shared start of a bracketing solver: checks the options and the bracket ends, orders
/// the ends, evaluates `f` at both (2 evaluations) and checks the sign change. Crate-internal.
pub(crate) fn start<T: Float, F: FnMut(T) -> T>(
    f: &mut F,
    a: T,
    b: T,
    options: &Options<T>,
    evaluations: &mut u32,
) -> Result<Start<T>, Error<T>> {
    options.validate()?;
    if !a.is_finite() || !b.is_finite() {
        return Err(Error::InvalidInput {
            reason: "the bracket ends must be finite",
        });
    }
    let (lo, hi) = if a <= b { (a, b) } else { (b, a) };
    let f_lo = eval(f, lo, evaluations)?;
    let done = |root: T, value: T, evaluations: u32| {
        Ok(Start::Done(Root {
            root,
            value,
            bracket: (root, root),
            iterations: 0,
            evaluations,
            stop: Stop::ExactZero,
        }))
    };
    if f_lo == T::ZERO {
        return done(lo, f_lo, *evaluations);
    }
    let f_hi = eval(f, hi, evaluations)?;
    if f_hi == T::ZERO {
        return done(hi, f_hi, *evaluations);
    }
    if !crate::float::opposite_signs(f_lo, f_hi) {
        return Err(Error::NoSignChange { lo, hi, f_lo, f_hi });
    }
    Ok(Start::Bracket { lo, hi, f_lo, f_hi })
}

#[cfg(test)]
mod tests {
    use super::{Error, Start, Stop, start};
    use crate::options::Options;

    #[test]
    fn start_orders_and_checks() {
        let o = Options::<f64>::default();
        let mut n = 0;
        match start(&mut |x: f64| x - 1.0, 3.0, 0.0, &o, &mut n) {
            Ok(Start::Bracket { lo, hi, f_lo, f_hi }) => {
                assert_eq!((lo, hi, f_lo, f_hi), (0.0, 3.0, -1.0, 2.0));
            }
            _ => panic!("expected a bracket"),
        }
        assert_eq!(n, 2);
    }

    #[test]
    fn start_finds_a_root_at_an_end() {
        let o = Options::<f64>::default();
        let mut n = 0;
        match start(&mut |x: f64| x - 1.0, 1.0, 3.0, &o, &mut n) {
            Ok(Start::Done(r)) => {
                assert_eq!((r.root, r.stop, r.evaluations), (1.0, Stop::ExactZero, 1));
            }
            _ => panic!("expected a root"),
        }
    }

    #[test]
    fn start_errors() {
        let o = Options::<f64>::default();
        let mut n = 0;
        let same = start(&mut |x: f64| x * x + 1.0, -1.0, 1.0, &o, &mut n);
        assert!(matches!(same, Err(Error::NoSignChange { .. })));
        let nan = start(&mut |_x: f64| f64::NAN, -1.0, 1.0, &o, &mut n);
        assert!(matches!(nan, Err(Error::NonFiniteValue { x, .. }) if x == -1.0));
        let inf_end = start(&mut |x: f64| x, f64::NEG_INFINITY, 1.0, &o, &mut n);
        assert!(matches!(inf_end, Err(Error::InvalidInput { .. })));
    }

    #[cfg(feature = "std")]
    #[test]
    fn errors_display() {
        use std;
        use std::string::ToString;
        let e: Error<f64> = Error::InvalidInput { reason: "x" };
        assert_eq!(e.to_string(), "invalid input: x");
        let e: &dyn core::error::Error = &e;
        assert!(e.source().is_none());
    }
}
