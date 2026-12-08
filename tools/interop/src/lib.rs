//! Correlated uncertainty through the real `ricemath-fluid-twophase` and `ricemath-roots`
//! crates, with the one shared number core. Example only: not part of any package.
//!
//! The functions here call the real crates. They do not write the formulas again.

use num_core::{Dual, Real};
use ricemath_fluid_twophase::{
    Phases, homogeneous_density, homogeneous_void_fraction, lockhart_martinelli_xtt,
    mcadams_viscosity, slip_void_fraction,
};
use ricemath_roots::{Options, brent, implicit::attach_derivative};

/// An error of a real call.
#[derive(Debug, Clone, PartialEq)]
pub enum InteropError {
    /// An error of the fluid-twophase crate, unchanged.
    Fluid(ricemath_fluid_twophase::Error),
    /// An error of the roots solver, unchanged.
    Roots(ricemath_roots::Error<f64>),
    /// The solved root has no ordinary derivative (zero or non-finite slope).
    NoDerivative,
}

impl From<ricemath_fluid_twophase::Error> for InteropError {
    fn from(e: ricemath_fluid_twophase::Error) -> Self {
        Self::Fluid(e)
    }
}

impl From<ricemath_roots::Error<f64>> for InteropError {
    fn from(e: ricemath_roots::Error<f64>) -> Self {
        Self::Roots(e)
    }
}

/// The five steam-water results of the real crate, in fixture order.
///
/// `v` is `[x, rho_liquid, rho_gas, mu_liquid, mu_gas, slip]`. The results are the
/// homogeneous void fraction, homogeneous density, McAdams viscosity, Lockhart-Martinelli
/// parameter and slip void fraction.
///
/// # Errors
/// Returns the first error of the real functions.
pub fn steam_water<T: Real>(v: [T; 6]) -> Result<[T; 5], InteropError> {
    let [x, rho_l, rho_g, mu_l, mu_g, slip] = v;
    let phases = Phases::new(rho_l, rho_g, mu_l, mu_g)?;
    Ok([
        homogeneous_void_fraction(x, phases)?,
        homogeneous_density(x, phases)?,
        mcadams_viscosity(x, phases)?,
        lockhart_martinelli_xtt(x, phases)?,
        slip_void_fraction(x, phases, slip)?,
    ])
}

/// Solves `x^2 - p = 0` with the real plain `f64` Brent solver on `[0, max(p, 1)]`.
///
/// # Errors
/// Returns the solver error unchanged (for example no sign change when `p < 0`).
pub fn solve_root(p: f64) -> Result<f64, InteropError> {
    Ok(brent(|x: f64| x * x - p, 0.0, p.max(1.0), &Options::default())?.root)
}

/// The root of `x^2 - p = 0` with the derivatives of the dual `p` attached.
///
/// The solver runs in plain `f64`; the residual is calculated at that constant root with
/// `p` dual, and `attach_derivative` gives the root its derivatives.
///
/// # Errors
/// Returns the solver error, or [`InteropError::NoDerivative`] at a zero slope.
pub fn solved_root<const K: usize>(p: Dual<f64, K>) -> Result<Dual<f64, K>, InteropError> {
    let root = solve_root(p.value())?;
    let x = Dual::<f64, K>::constant(root);
    attach_derivative(root, x * x - p, 2.0 * root).ok_or(InteropError::NoDerivative)
}

/// The shared-p case: the solved root and the slip void fraction with slip `p`.
///
/// `v` is `[p, x, rho_liquid, rho_gas]`; the exact viscosities `mu` are
/// `[mu_liquid, mu_gas]` (the slip void fraction does not use them).
///
/// # Errors
/// Returns the first error of the real calls.
pub fn shared_p<const K: usize>(
    v: [Dual<f64, K>; 4],
    mu: [f64; 2],
) -> Result<[Dual<f64, K>; 2], InteropError> {
    let [p, x, rho_l, rho_g] = v;
    let [mu_l, mu_g] = mu.map(Dual::constant);
    let phases = Phases::new(rho_l, rho_g, mu_l, mu_g)?;
    Ok([solved_root(p)?, slip_void_fraction(x, phases, p)?])
}
