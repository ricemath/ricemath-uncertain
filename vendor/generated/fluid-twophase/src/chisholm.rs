//! The Lockhart-Martinelli method with Chisholm's constant `C`: the Martinelli parameter from
//! the two single-phase gradients, the two-phase multipliers of the liquid and of the gas, and
//! the two-phase frictional gradient.
//!
//! Row `LOCKHART-MARTINELLI-CHISHOLM`. Spec: `spec/chisholm.yaml`.
//! Tests: `tests/chisholm.rs`.
//!
//! Public items (the spec file holds the formula, the input
//! rules, the citations and the routes; `Phases` is `crate::phases::Phases`):
//!
//! ```text
//! pub const CHISHOLM_C_TT: f64 = 20.0;
//! pub const CHISHOLM_C_VT: f64 = 12.0;
//! pub const CHISHOLM_C_TV: f64 = 10.0;
//! pub const CHISHOLM_C_VV: f64 = 5.0;
//! pub fn martinelli_parameter<T: Float>(dp_liquid: T, dp_gas: T) -> Result<T, Error>
//! pub fn chisholm_liquid_multiplier<T: Float>(martinelli: T, c: T) -> Result<T, Error>
//! pub fn chisholm_gas_multiplier<T: Float>(martinelli: T, c: T) -> Result<T, Error>
//! pub fn lockhart_martinelli_gradient<T: Float>(dp_liquid: T, dp_gas: T, c: T) -> Result<T, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names.
//!
//! `dp_liquid` and `dp_gas` are the frictional pressure gradients of the liquid and of the gas
//! flowing alone in the pipe (each at its own mass flux, `G (1 - x)` and `G x`). The suffixes
//! of the constants are liquid then gas: `t` turbulent, `v` viscous (laminar); `C_TT = 20`
//! (both turbulent), `C_VT = 12`, `C_TV = 10`, `C_VV = 5`.
//!
//! Inputs, in the order of the arguments (`crate::error`): `martinelli_parameter`:
//! `check_non_negative("dp_liquid", ..)`, `check_positive("dp_gas", ..)`;
//! `chisholm_liquid_multiplier`: `check_positive("martinelli", ..)`,
//! `check_non_negative("c", ..)`; `chisholm_gas_multiplier`: `check_non_negative` of
//! `"martinelli"` and `"c"`; `lockhart_martinelli_gradient`: `check_non_negative` of
//! `"dp_liquid"`, `"dp_gas"`, `"c"`. Each result except the Martinelli parameter goes through
//! `crate::error::value` (`NoValue` above the largest value of the type).
//!
//! Method (design point C7 of `PLAN.md`):
//!
//! ```text
//! X        = dp_liquid.sqrt() / dp_gas.sqrt()
//! phi_l^2  = 1 + C / X + 1 / X^2:  r = 1 / X;  1 + r * (c + r)
//! phi_g^2  = 1 + C X + X^2:        1 + X * (c + X)
//! gradient = dp_liquid phi_l^2 = dp_liquid + c * dp_liquid.sqrt() * dp_gas.sqrt() + dp_gas
//! ```
//!
//! The gradient form needs no `X` (it is also valid at `dp_liquid = 0` or `dp_gas = 0`) and
//! has no overflow or underflow of the product `dp_liquid * dp_gas` in `f32`;
//! `tests/replay_guard.rs` proves that the fixture rows reject `c * (dp_liquid *
//! dp_gas).sqrt()`.

use crate::error::{Error, check_fraction, check_non_negative, check_positive, value};
use crate::float::Float;

/// Chisholm's `C = 20` for turbulent liquid and turbulent gas flow.
pub const CHISHOLM_C_TT: f64 = 20.0;

/// Chisholm's `C = 12` for viscous liquid and turbulent gas flow.
pub const CHISHOLM_C_VT: f64 = 12.0;

/// Chisholm's `C = 10` for turbulent liquid and viscous gas flow.
pub const CHISHOLM_C_TV: f64 = 10.0;

/// Chisholm's `C = 5` for viscous liquid and viscous gas flow.
pub const CHISHOLM_C_VV: f64 = 5.0;

/// The Martinelli parameter `X = sqrt(dp_liquid) / sqrt(dp_gas)`.
///
/// Both gradients must be finite; `dp_liquid >= 0` and `dp_gas > 0`.
/// Taking the square roots separately avoids overflow of their ratio.
///
/// # Usage
///
/// Use it when you have the frictional gradients of each phase flowing alone (at mass
/// fluxes `G (1 - x)` and `G x`). From `x` and properties, use `lockhart_martinelli_xtt`.
/// Inputs: `dp_liquid >= 0` and `dp_gas > 0`, finite, in one unit (for example Pa/m).
/// The result is not checked for overflow: an extreme ratio in `f32` can give infinity.
/// Common mistakes: liquid-only or gas-only gradients (whole flow as one phase), or
/// swapped arguments.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"dp_liquid"` when `dp_liquid` is not finite or is negative;
/// [`Error::InvalidInput`] `"dp_gas"` when `dp_gas` is not finite or is not greater than 0.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::martinelli_parameter;
/// assert_eq!(martinelli_parameter(100.0_f64, 400.0), Ok(0.5));
/// ```
///
/// # See also
///
/// - [`lockhart_martinelli_xtt`](crate::lockhart_martinelli_xtt): from the quality, turbulent-turbulent.
/// - [`chisholm_liquid_multiplier`]: liquid multiplier from this parameter.
/// - [`chisholm_gas_multiplier`]: gas multiplier from this parameter.
pub fn martinelli_parameter<T: Float>(dp_liquid: T, dp_gas: T) -> Result<T, Error> {
    check_non_negative("dp_liquid", dp_liquid)?;
    check_positive("dp_gas", dp_gas)?;
    Ok(dp_liquid.sqrt() / dp_gas.sqrt())
}

/// The liquid two-phase multiplier `phi_l^2 = 1 + C / X + 1 / X^2`.
///
/// `martinelli` (`X`) must be finite and positive; `c` must be finite and
/// nonnegative. Computed as `r = 1 / X; 1 + r * (c + r)`.
///
/// # Usage
///
/// Use it to scale the liquid-alone gradient: `dp = phi_l^2 * dp_liquid`. For the
/// gas-alone gradient use `chisholm_gas_multiplier`.
/// Inputs: `martinelli > 0` and `c >= 0`, finite, no unit; `c` is usually `CHISHOLM_C_TT`,
/// `_VT`, `_TV` or `_VV` (liquid regime first, then gas).
/// In `f32`, a very small `martinelli` (for example `1e-30`) gives `NoValue`; use `f64`.
/// Common mistakes: `martinelli = 0`, or to multiply the liquid-only gradient.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"martinelli"` when it is not finite or is not greater than 0;
/// [`Error::InvalidInput`] `"c"` when it is not finite or is negative;
/// [`Error::NoValue`] when the result is not finite in the type.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::chisholm_liquid_multiplier;
/// assert_eq!(chisholm_liquid_multiplier(1.0_f64, 20.0), Ok(22.0));
/// ```
///
/// # See also
///
/// - [`chisholm_gas_multiplier`]: multiplies the gas-alone gradient.
/// - [`lockhart_martinelli_gradient`]: the gradient in one call.
/// - [`martinelli_parameter`]: gives the `martinelli` input.
/// - [`friedel_multiplier`](crate::friedel_multiplier): multiplies the liquid-only gradient.
pub fn chisholm_liquid_multiplier<T: Float>(martinelli: T, c: T) -> Result<T, Error> {
    check_positive("martinelli", martinelli)?;
    check_non_negative("c", c)?;
    let r = T::ONE / martinelli;
    value(T::ONE + r * (c + r))
}

/// The gas two-phase multiplier `phi_g^2 = 1 + C X + X^2`.
///
/// `martinelli` (`X`) and `c` must be finite and nonnegative.
/// Computed as `1 + X * (c + X)`.
///
/// # Usage
///
/// Use it to scale the gas-alone gradient: `dp = phi_g^2 * dp_gas`. For the
/// liquid-alone gradient use `chisholm_liquid_multiplier`.
/// Inputs: `martinelli >= 0` and `c >= 0`, finite, no unit; `c` is usually `CHISHOLM_C_TT`,
/// `_VT`, `_TV` or `_VV` (liquid regime first, then gas).
/// In `f32`, a very large `martinelli` can give `NoValue`; use `f64`.
/// Common mistake: to multiply the liquid-alone or the gas-only gradient.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"martinelli"` or `"c"` when it is not finite or is negative;
/// [`Error::NoValue`] when the result is not finite in the type.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::chisholm_gas_multiplier;
/// assert_eq!(chisholm_gas_multiplier(0.0_f64, 20.0), Ok(1.0));
/// ```
///
/// # See also
///
/// - [`chisholm_liquid_multiplier`]: multiplies the liquid-alone gradient.
/// - [`lockhart_martinelli_gradient`]: the gradient in one call.
/// - [`martinelli_parameter`]: gives the `martinelli` input.
pub fn chisholm_gas_multiplier<T: Float>(martinelli: T, c: T) -> Result<T, Error> {
    check_non_negative("martinelli", martinelli)?;
    check_non_negative("c", c)?;
    value(T::ONE + martinelli * (c + martinelli))
}

/// The Lockhart-Martinelli frictional gradient:
/// `dp_liquid + c * sqrt(dp_liquid) * sqrt(dp_gas) + dp_gas`.
///
/// All arguments must be finite and nonnegative, in consistent units.
/// Separate square roots avoid forming the product of the gradients;
/// zero gradients are valid single-phase limits.
///
/// # Usage
///
/// Use it for the two-phase frictional gradient from the two phase-alone gradients.
/// With liquid-only and gas-only gradients, use `muller_steinhagen_heck_gradient`.
/// Inputs: `dp_liquid`, `dp_gas` (each phase alone, for example Pa/m) `>= 0`, one unit;
/// `c >= 0` (no unit), usually `CHISHOLM_C_TT`, `_VT`, `_TV` or `_VV`. All finite.
/// In `f32`, a result above the largest `f32` gives `NoValue`.
/// Common mistakes: negative gradients (give magnitudes), or `c` for the wrong regime.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"dp_liquid"`, `"dp_gas"` or `"c"` (the first in this order) when it is
/// not finite or is negative;
/// [`Error::NoValue`] when the result is not finite in the type.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::lockhart_martinelli_gradient;
/// assert_eq!(lockhart_martinelli_gradient(1.0_f64, 4.0, 20.0), Ok(45.0));
/// ```
///
/// # See also
///
/// - [`martinelli_parameter`]: the parameter from the same gradients.
/// - [`chisholm_liquid_multiplier`]: the multiplier only.
/// - [`muller_steinhagen_heck_gradient`](crate::muller_steinhagen_heck_gradient): from liquid-only and gas-only gradients.
/// - [`friedel_multiplier`](crate::friedel_multiplier): a multiplier of the liquid-only gradient.
pub fn lockhart_martinelli_gradient<T: Float>(dp_liquid: T, dp_gas: T, c: T) -> Result<T, Error> {
    check_non_negative("dp_liquid", dp_liquid)?;
    check_non_negative("dp_gas", dp_gas)?;
    check_non_negative("c", c)?;
    value(dp_liquid + c * dp_liquid.sqrt() * dp_gas.sqrt() + dp_gas)
}

/// Chisholm's piecewise B coefficient for `gamma = sqrt(dp_go) / sqrt(dp_lo)`.
///
/// # Usage
/// `mass_flux` must be in kg/(m^2 s): the dimensional breakpoints are 500, 600
/// and 1900 (an exception to unit neutrality). Gamma = 9.5 belongs to the first
/// band; Gamma = 28 belongs to the middle band, matching fluids 1.3.1. The
/// commonly quoted Chisholm (1973) form leaves Gamma = 28 open; B jumps there
/// with either boundary choice. No paper text was read.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for nonfinite or nonpositive arguments, in
/// argument order, or [`Error::NoValue`] for a nonfinite result.
///
/// # Examples
/// ```
/// use ricemath_fluid_twophase::chisholm::chisholm_b_coefficient;
/// assert_eq!(chisholm_b_coefficient(2.0_f64, 100.0), Ok(4.8));
/// ```
///
/// # See also
/// [`chisholm_b_multiplier`], [`chisholm_b_gradient`].
pub fn chisholm_b_coefficient<T: Float>(gamma: T, mass_flux: T) -> Result<T, Error> {
    check_positive("gamma", gamma)?;
    check_positive("mass_flux", mass_flux)?;
    let coefficient = if gamma <= T::from_f64(9.5) {
        if mass_flux <= T::from_f64(500.0) {
            T::from_f64(4.8)
        } else if mass_flux < T::from_f64(1900.0) {
            T::from_f64(2400.0) / mass_flux
        } else {
            T::from_f64(55.0) / mass_flux.sqrt()
        }
    } else if gamma <= T::from_f64(28.0) {
        if mass_flux <= T::from_f64(600.0) {
            T::from_f64(520.0) / gamma / mass_flux.sqrt()
        } else {
            T::from_f64(21.0) / gamma
        }
    } else {
        T::from_f64(15000.0) / gamma / gamma / mass_flux.sqrt()
    };
    value(coefficient)
}

/// Chisholm's liquid-only multiplier with the B coefficient and n = 0.25.
///
/// # Usage
/// Computes `1 + (gamma^2 - 1) (B (x (1-x))^0.875 + x^1.75)`.
/// Supply positive liquid-only and gas-only gradients in consistent units;
/// `mass_flux` is in kg/(m^2 s). See [`chisholm_b_coefficient`] for boundaries.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for x outside [0, 1], nonfinite inputs or
/// nonpositive gradients or mass flux, in argument order. Returns
/// [`Error::NoValue`] for a nonfinite result.
///
/// # Examples
/// ```
/// use ricemath_fluid_twophase::chisholm::chisholm_b_multiplier;
/// assert_eq!(chisholm_b_multiplier(0.0_f64, 100.0, 400.0, 500.0), Ok(1.0));
/// ```
///
/// # See also
/// [`chisholm_b_coefficient`], [`chisholm_b_gradient`].
pub fn chisholm_b_multiplier<T: Float>(
    x: T,
    dp_liquid_only: T,
    dp_gas_only: T,
    mass_flux: T,
) -> Result<T, Error> {
    check_fraction("x", x, false)?;
    check_positive("dp_liquid_only", dp_liquid_only)?;
    check_positive("dp_gas_only", dp_gas_only)?;
    check_positive("mass_flux", mass_flux)?;
    if x == T::ZERO || dp_liquid_only == dp_gas_only {
        return Ok(T::ONE);
    }
    let gamma = dp_gas_only.sqrt() / dp_liquid_only.sqrt();
    let b = chisholm_b_coefficient(value(gamma)?, mass_flux)?;
    value(
        T::ONE
            + (gamma * gamma - T::ONE)
                * (b * (x * (T::ONE - x)).powf(T::from_f64(0.875)) + x.powf(T::from_f64(1.75))),
    )
}

/// Chisholm's B-method frictional gradient, `phi_lo^2 dp_liquid_only`.
///
/// # Usage
/// Supply quality x in [0, 1], positive single-phase gradients in consistent
/// units, and `mass_flux` in kg/(m^2 s).
///
/// # Errors
/// The checks and errors are those of [`chisholm_b_multiplier`], in argument
/// order, with [`Error::NoValue`] also returned for a nonfinite product.
///
/// # Examples
/// ```
/// use ricemath_fluid_twophase::chisholm::chisholm_b_gradient;
/// assert_eq!(chisholm_b_gradient(0.0_f64, 100.0, 400.0, 500.0), Ok(100.0));
/// ```
///
/// # See also
/// [`chisholm_b_multiplier`], [`chisholm_b_coefficient`].
pub fn chisholm_b_gradient<T: Float>(
    x: T,
    dp_liquid_only: T,
    dp_gas_only: T,
    mass_flux: T,
) -> Result<T, Error> {
    value(chisholm_b_multiplier(x, dp_liquid_only, dp_gas_only, mass_flux)? * dp_liquid_only)
}
