//! The derivative of a solved root, from the solved equation.
//!
//! A solver run with plain numbers can have a zero derivative even though its solution
//! changes with a parameter (a bisection path is piecewise constant). This module does not
//! differentiate the solver. It uses the implicit function rule on the equation `f(x, p) = 0`:
//! `dx/dp = -(df/dp) / (df/dx)` at the root.
//!
//! This is a class 2 algorithm: it runs in the caller's `f32` or `f64` type, not in `f128`.
//! The caller solves with plain numbers, calculates the residual at that constant root with
//! dual parameters, and gives the slope `df/dx` at the root.
//!
//! ```
//! use ricemath_roots::{Options, brent, implicit::attach_derivative};
//! use num_core::Dual;
//! // Solve x^2 - p = 0 with a plain solver at p = 4.
//! let p = Dual::<f64, 1>::variable(4.0, 0).unwrap();
//! let root = brent(|x: f64| x * x - 4.0, 0.0, 10.0, &Options::default()).unwrap().root;
//! // The residual at the constant root, with p as a dual variable.
//! let x = Dual::<f64, 1>::constant(root);
//! let residual = x * x - p;
//! let solved = attach_derivative(root, residual, 2.0 * root).unwrap();
//! assert_eq!(solved.value().to_bits(), root.to_bits());
//! assert!((solved.parts()[0] - 0.25).abs() < 1e-12);
//! ```
//!
//! Citations: the implicit function rule (classical, `read: none`; no source text was read).
//!
//! A multiple root (slope zero) or a branch change has no ordinary derivative. The function
//! does not judge whether the residual is small enough: the caller must do that.

use num_core::{Dual, Float};

/// Attaches the derivatives `-residual_part / slope` to a solved `root`.
///
/// `residual` is `f(root, p)` calculated with the constant root and dual parameters; `slope`
/// is `df/dx` at the root. The value has exactly the bits of `root`. Returns `None` if `root`,
/// the residual value or `slope` is not finite, or if `slope` is zero. A NaN or infinite part
/// stays in the result; a zero part stays zero. The size of the residual is not checked.
///
/// # Usage
///
/// Solve with plain numbers first, then call this once per solved root.
///
/// # Examples
///
/// ```
/// use num_core::Dual;
/// use ricemath_roots::implicit::attach_derivative;
/// let p = Dual::<f64, 1>::variable(4.0, 0).unwrap();
/// let residual = Dual::constant(2.0) * Dual::constant(2.0) - p;
/// let d = attach_derivative(2.0, residual, 4.0).unwrap();
/// assert_eq!(d.parts(), &[0.25]);
/// ```
///
/// # See also
///
/// [`crate::brent()`] for a plain solver.
#[must_use]
pub fn attach_derivative<T: Float, const N: usize>(
    root: T,
    residual: Dual<T, N>,
    slope: T,
) -> Option<Dual<T, N>> {
    if !root.is_finite() || !residual.value().is_finite() || !slope.is_finite() || slope == T::ZERO
    {
        return None;
    }
    let parts = residual.parts().map(|part| -part / slope);
    Some(Dual::new(root, parts))
}
