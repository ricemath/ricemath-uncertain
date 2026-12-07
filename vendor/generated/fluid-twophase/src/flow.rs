//! Flow quantities of a two-phase flow: the superficial velocities, the equilibrium quality from
//! the enthalpy, the quality from a void fraction and a slip ratio (the inverse of
//! `basic::slip_void_fraction`), and the slip ratio from the quality and the void fraction.
//!
//! Row `FLOW-QUANTITIES` implements this module, with replay and property tests in
//! `tests/flow.rs` and its specification in `spec/flow.yaml`.
//!
//! Items to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes; `Phases` is `crate::phases::Phases`):
//!
//! ```text
//! pub fn superficial_gas_velocity<T: Float>(x: T, phases: Phases<T>, mass_flux: T) -> Result<T, Error>
//! pub fn superficial_liquid_velocity<T: Float>(x: T, phases: Phases<T>, mass_flux: T) -> Result<T, Error>
//! pub fn equilibrium_quality<T: Float>(enthalpy: T, h_liquid: T, h_gas: T) -> Result<T, Error>
//! pub fn slip_quality<T: Float>(alpha: T, phases: Phases<T>, slip: T) -> Result<T, Error>
//! pub fn slip_ratio<T: Float>(x: T, alpha: T, phases: Phases<T>) -> Result<T, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names.
//!
//! `enthalpy` is the specific enthalpy of the flow, `h_liquid` and `h_gas` those of the
//! saturated liquid and gas; the equilibrium quality is below 0 for a subcooled liquid and
//! above 1 for a superheated gas (no clamp).
//!
//! Inputs, in the order of the arguments (`crate::error`): the superficial velocities:
//! `check_fraction("x", x, false)`, `check_non_negative("mass_flux", ..)`;
//! `equilibrium_quality`: `check_finite` of the three, then `InvalidInput` `"h_gas"` (reason
//! `"must be greater than h_liquid"`) when `h_gas <= h_liquid`; `slip_quality`:
//! `check_fraction("alpha", alpha, false)`, `check_positive("slip", ..)`; `slip_ratio`:
//! `check_fraction("x", x, true)`, `check_fraction("alpha", alpha, true)`. Each result goes
//! through `crate::error::value`.
//!
//! Method (design point C7 of `PLAN.md`):
//!
//! ```text
//! j_g = mass_flux * x / rho_g
//! j_l = mass_flux * (1 - x) / rho_l
//! x_e = (enthalpy - h_liquid) / (h_gas - h_liquid)
//! x   = a / (a + (1 - alpha) * rho_l)        with a = alpha * slip * rho_g
//! S   = (x * (1 - alpha)) / ((1 - x) * alpha) * (rho_l / rho_g)
//! ```
//!
//! The scale of an `equilibrium_quality` fixture row holds the rounding of the two
//! differences (`(|h| + |h_l| + |x_e| (|h_g| + |h_l|)) / (h_g - h_l)` added to `|x_e|`).

use crate::error::{
    Error, check_between, check_finite, check_fraction, check_non_negative, check_positive, value,
};
use crate::float::Float;
use crate::phases::Phases;

/// Returns the quality from a drift-flux void fraction.
///
/// The fraction must lie in `[0, 1]`; `mass_flux` and `c0` must be positive,
/// with `c0 >= 1`, and `drift_velocity` must be non-negative. If the inverse
/// has no quality in `[0, 1]`, returns [`Error::NoValue`].
///
/// # Usage
///
/// Use this when a drift-flux void fraction is known and the mass quality is needed.
/// Densities and flux must use consistent units.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for invalid `alpha`, `mass_flux`, `c0` or
/// `drift_velocity`, checked in that order. Returns [`Error::NoValue`] if the
/// inverse denominator is non-positive or the result is outside `[0, 1]`.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::{flow::drift_flux_quality, Phases};
/// let phases = Phases::new(1000.0_f64, 2.0, 1e-3, 1e-5)?;
/// assert_eq!(drift_flux_quality(0.5, phases, 300.0, 1.0, 0.0)?, 0.5 * 0.002 / (1.0 - 0.5 * 0.998));
/// # Ok::<(), ricemath_fluid_twophase::Error>(())
/// ```
///
/// # See also
///
/// - [`crate::void_drift::drift_flux_void_fraction`]: the forward drift-flux relation.
/// - [`slip_quality`]: quality from void fraction and slip.
pub fn drift_flux_quality<T: Float>(
    alpha: T,
    phases: Phases<T>,
    mass_flux: T,
    c0: T,
    drift_velocity: T,
) -> Result<T, Error> {
    check_fraction("alpha", alpha, false)?;
    check_positive("mass_flux", mass_flux)?;
    check_between("c0", c0, 1.0, f64::MAX)?;
    check_non_negative("drift_velocity", drift_velocity)?;
    let rho_liquid = phases.rho_liquid();
    let rho_gas = phases.rho_gas();
    let q = rho_gas / rho_liquid;
    let p = (rho_liquid - rho_gas) / rho_liquid;
    let d = rho_gas * drift_velocity / mass_flux;
    let denominator = T::ONE - alpha * c0 * p;
    if denominator <= T::ZERO {
        return Err(Error::NoValue {
            reason: "no quality gives this drift-flux void fraction",
        });
    }
    let x = alpha * (c0 * q + d) / denominator;
    if !x.is_finite() {
        return Err(Error::NoValue {
            reason: "no quality gives this drift-flux void fraction",
        });
    }
    if x > T::ONE {
        return Err(Error::NoValue {
            reason: "no quality gives this drift-flux void fraction",
        });
    }
    value(x)
}

/// Returns total superficial velocity `G * x / rho_gas + G * (1 - x) / rho_liquid`.
///
/// # Usage
///
/// Use this for the sum of the phase superficial velocities. Quality must be in
/// `[0, 1]`, and mass flux must be finite and non-negative.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for invalid `x` or `mass_flux`, checked in that
/// order. Returns [`Error::NoValue`] if the computed velocity is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::{flow::total_superficial_velocity, Phases};
/// let phases = Phases::new(1000.0_f64, 2.0, 1e-3, 1e-5)?;
/// assert_eq!(total_superficial_velocity(0.5, phases, 100.0)?, 25.05);
/// # Ok::<(), ricemath_fluid_twophase::Error>(())
/// ```
///
/// # See also
///
/// - [`superficial_gas_velocity`]: gas phase contribution.
/// - [`superficial_liquid_velocity`]: liquid phase contribution.
pub fn total_superficial_velocity<T: Float>(
    x: T,
    phases: Phases<T>,
    mass_flux: T,
) -> Result<T, Error> {
    check_fraction("x", x, false)?;
    check_non_negative("mass_flux", mass_flux)?;
    let rho_liquid = phases.rho_liquid();
    let rho_gas = phases.rho_gas();
    value(mass_flux * x / rho_gas + mass_flux * (T::ONE - x) / rho_liquid)
}

/// Returns the superficial gas velocity `mass_flux * x / rho_gas`.
///
/// Quality `x` must be finite in `[0, 1]`, and `mass_flux` finite and non-negative.
/// Properties in `phases` are already checked.
///
/// # Usage
///
/// Use it for the gas velocity as if the gas filled the whole pipe section.
/// For the actual gas velocity (needs a void fraction) use `gas_velocity`.
/// Inputs: `x` (mass fraction) in `[0, 1]`; `mass_flux >= 0` (total, for example
/// kg/(m^2 s)); densities in `phases` in matching units (kg/m^3 gives m/s).
/// Common mistakes: mass flow rate (kg/s) instead of mass flux, or `x` in percent.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"x"` when `x` is not finite or is outside `[0, 1]`;
/// [`Error::InvalidInput`] `"mass_flux"` when it is not finite or is negative;
/// [`Error::NoValue`] when the result is not finite in the type.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::{superficial_gas_velocity, Phases};
/// let p = Phases::new(1000.0_f64, 2.0, 1e-3, 1e-5)?;
/// assert_eq!(superficial_gas_velocity(0.5, p, 100.0)?, 25.0);
/// # Ok::<(), ricemath_fluid_twophase::Error>(())
/// ```
///
/// # See also
///
/// - [`superficial_liquid_velocity`]: the same quantity of the other phase.
/// - [`gas_velocity`](crate::gas_velocity): the actual velocity in the phase area.
pub fn superficial_gas_velocity<T: Float>(
    x: T,
    phases: Phases<T>,
    mass_flux: T,
) -> Result<T, Error> {
    check_fraction("x", x, false)?;
    check_non_negative("mass_flux", mass_flux)?;
    value(mass_flux * x / phases.rho_gas())
}

/// Returns the superficial liquid velocity `mass_flux * (1 - x) / rho_liquid`.
///
/// Quality `x` must be finite in `[0, 1]`, and `mass_flux` finite and non-negative.
/// Properties in `phases` are already checked.
///
/// # Usage
///
/// Use it for the liquid velocity as if the liquid filled the whole pipe section.
/// For the actual liquid velocity (needs a void fraction) use `liquid_velocity`.
/// Inputs: `x` (mass fraction) in `[0, 1]`; `mass_flux >= 0` (total, for example
/// kg/(m^2 s)); densities in `phases` in matching units (kg/m^3 gives m/s).
/// Common mistakes: mass flow rate (kg/s) instead of mass flux, or `x` in percent.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"x"` when `x` is not finite or is outside `[0, 1]`;
/// [`Error::InvalidInput`] `"mass_flux"` when it is not finite or is negative;
/// [`Error::NoValue`] when the result is not finite in the type.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::{superficial_liquid_velocity, Phases};
/// let p = Phases::new(1000.0_f64, 2.0, 1e-3, 1e-5)?;
/// assert_eq!(superficial_liquid_velocity(0.5, p, 1000.0)?, 0.5);
/// # Ok::<(), ricemath_fluid_twophase::Error>(())
/// ```
///
/// # See also
///
/// - [`superficial_gas_velocity`]: the same quantity of the other phase.
/// - [`liquid_velocity`](crate::liquid_velocity): the actual velocity in the phase area.
pub fn superficial_liquid_velocity<T: Float>(
    x: T,
    phases: Phases<T>,
    mass_flux: T,
) -> Result<T, Error> {
    check_fraction("x", x, false)?;
    check_non_negative("mass_flux", mass_flux)?;
    value(mass_flux * (T::ONE - x) / phases.rho_liquid())
}

/// Returns the equilibrium quality `(enthalpy - h_liquid) / (h_gas - h_liquid)`.
///
/// All enthalpies must be finite, with `h_gas > h_liquid`. The result is not clamped:
/// subcooled liquid gives a negative quality and superheated gas a quality above one.
///
/// # Usage
///
/// Use it for the thermodynamic quality from enthalpies. For the quality from a
/// void fraction use `slip_quality`.
/// Inputs: finite specific enthalpies in one unit (for example J/kg), `h_gas > h_liquid`
/// (saturated values). Outside saturation the result is below 0 or above 1 (no clamp).
/// Common mistakes: to mix J/kg and kJ/kg, or to pass a result outside `[0, 1]` to a
/// function that needs `x` in that range.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"enthalpy"`, `"h_liquid"` or `"h_gas"` when it is not finite;
/// [`Error::InvalidInput`] `"h_gas"` when `h_gas <= h_liquid`;
/// [`Error::NoValue`] when the result is not finite in the type.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::equilibrium_quality;
/// assert_eq!(equilibrium_quality(3.0_f64, 2.0, 4.0)?, 0.5);
/// assert_eq!(equilibrium_quality(1.0_f64, 2.0, 4.0)?, -0.5);
/// # Ok::<(), ricemath_fluid_twophase::Error>(())
/// ```
///
/// # See also
///
/// - [`slip_quality`]: flow quality from a void fraction.
/// - [`homogeneous_void_fraction`](crate::homogeneous_void_fraction): void fraction from a quality in `[0, 1]`.
/// - [`superficial_gas_velocity`]: takes a quality in `[0, 1]`.
pub fn equilibrium_quality<T: Float>(enthalpy: T, h_liquid: T, h_gas: T) -> Result<T, Error> {
    check_finite("enthalpy", enthalpy)?;
    check_finite("h_liquid", h_liquid)?;
    check_finite("h_gas", h_gas)?;
    if h_gas <= h_liquid {
        return Err(Error::InvalidInput {
            name: "h_gas",
            reason: "must be greater than h_liquid",
        });
    }
    value((enthalpy - h_liquid) / (h_gas - h_liquid))
}

/// Returns quality `a / (a + (1 - alpha) * rho_liquid)`, where
/// `a = alpha * slip * rho_gas`, the inverse of [`crate::basic::slip_void_fraction`].
///
/// Void fraction `alpha` must be finite in `[0, 1]`, and `slip` finite and positive.
/// Properties in `phases` are already checked.
///
/// # Usage
///
/// Use it for the quality from a void fraction and a known slip ratio. For the slip
/// ratio from `x` and `alpha` use `slip_ratio`; from enthalpies, `equilibrium_quality`.
/// Inputs: `alpha` (area fraction) in `[0, 1]`; `slip` (gas over liquid velocity) `> 0`;
/// both without unit; densities in `phases` in one unit.
/// Common mistakes: to give the quality as `alpha`, or `slip` as liquid over gas.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"alpha"` when it is not finite or is outside `[0, 1]`;
/// [`Error::InvalidInput`] `"slip"` when it is not finite or is not greater than 0;
/// [`Error::NoValue`] when the result is not finite in the type.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::{slip_quality, Phases};
/// let p = Phases::new(4.0_f64, 2.0, 1e-3, 1e-5)?;
/// assert_eq!(slip_quality(0.5, p, 2.0)?, 0.5);
/// # Ok::<(), ricemath_fluid_twophase::Error>(())
/// ```
///
/// # See also
///
/// - [`slip_void_fraction`](crate::slip_void_fraction): the inverse: `alpha` from `x`.
/// - [`slip_ratio`]: `S` from `x` and `alpha`.
/// - [`equilibrium_quality`]: quality from enthalpies.
pub fn slip_quality<T: Float>(alpha: T, phases: Phases<T>, slip: T) -> Result<T, Error> {
    check_fraction("alpha", alpha, false)?;
    check_positive("slip", slip)?;
    let a = alpha * slip * phases.rho_gas();
    value(a / (a + (T::ONE - alpha) * phases.rho_liquid()))
}

/// Returns slip ratio `(x * (1 - alpha)) / ((1 - x) * alpha) * (rho_liquid / rho_gas)`.
///
/// Quality `x` and void fraction `alpha` must both be finite and strictly between zero
/// and one. Properties in `phases` are already checked.
///
/// # Usage
///
/// Use it for the slip ratio from a quality and a known void fraction. For `alpha`
/// from a known slip ratio use `slip_void_fraction`.
/// Inputs: `x` and `alpha` strictly between 0 and 1, no unit; densities in `phases` in
/// one unit.
/// Common mistakes: to swap `x` and `alpha`, or to pass the end values 0 or 1.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"x"` or `"alpha"` when it is not finite or is not strictly between
/// 0 and 1;
/// [`Error::NoValue`] when the result is not finite in the type.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::{slip_ratio, Phases};
/// let p = Phases::new(4.0_f64, 2.0, 1e-3, 1e-5)?;
/// assert_eq!(slip_ratio(0.5, 0.5, p)?, 2.0);
/// # Ok::<(), ricemath_fluid_twophase::Error>(())
/// ```
///
/// # See also
///
/// - [`slip_void_fraction`](crate::slip_void_fraction): `alpha` from `x` and `S`.
/// - [`slip_quality`]: `x` from `alpha` and `S`.
/// - [`gas_velocity`](crate::gas_velocity): the actual gas velocity.
/// - [`liquid_velocity`](crate::liquid_velocity): the actual liquid velocity.
pub fn slip_ratio<T: Float>(x: T, alpha: T, phases: Phases<T>) -> Result<T, Error> {
    check_fraction("x", x, true)?;
    check_fraction("alpha", alpha, true)?;
    value(
        (x * (T::ONE - alpha)) / ((T::ONE - x) * alpha) * (phases.rho_liquid() / phases.rho_gas()),
    )
}
