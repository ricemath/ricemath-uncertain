//! Quantities of the separated-flow model at a known void fraction: the void-weighted density,
//! the momentum density, the hydrostatic gradient and the true velocities of the two phases.
//!
//! Row `SEPARATED-FLOW`; spec: `spec/separated.yaml`. The momentum density `rho'` gives
//! the accelerational pressure change `G^2 (1 / rho'_out - 1 / rho'_in)`.

use crate::error::{
    Error, check_between, check_fraction, check_non_negative, check_positive, value,
};
use crate::float::Float;
use crate::phases::Phases;

/// The void-weighted density: `alpha * rho_g + (1 - alpha) * rho_l`.
///
/// # Usage
///
/// Use for mixture mass per total volume at a known void fraction; use
/// [`crate::homogeneous_density`] when only mass quality and no slip are assumed.
/// Dimensionless `alpha` must be finite in `[0, 1]`; `phases` comes from [`Phases::new`].
/// Phase densities in kg/m³ give a density in kg/m³; keep property units consistent.
/// Do not substitute mass quality for void fraction. Endpoints give pure-phase densities.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first input outside the Usage domain, checked
/// as `alpha` (including NaN or infinity).
/// [`Error::NoValue`] means the computed result is not finite in the chosen type.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::{void_weighted_density, Phases, Error};
///
/// fn main() -> Result<(), Error> {
///     let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1e-5)?;
///     let density = void_weighted_density(0.5, phases)?;
///     assert_eq!(density, 500.5);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// - [`momentum_density`]: effective density for momentum transport.
/// - [`crate::homogeneous_density`]: density from mass quality with no slip.
pub fn void_weighted_density<T: Float>(alpha: T, phases: Phases<T>) -> Result<T, Error> {
    check_fraction("alpha", alpha, false)?;
    value(alpha * phases.rho_gas() + (T::ONE - alpha) * phases.rho_liquid())
}

/// The momentum density:
/// `1 / (x * x / (alpha * rho_g) + (1 - x) * (1 - x) / ((1 - alpha) * rho_l))`.
///
/// # Usage
///
/// Use for momentum transport or the accelerational pressure change described in
/// this module; use [`void_weighted_density`] for mixture mass per volume.
/// Dimensionless mass quality `x` must be finite in `[0, 1]`; dimensionless void
/// fraction `alpha` must be finite in `(0, 1)`. Use [`Phases::new`] for properties.
/// Densities in kg/m³ give a momentum density in kg/m³.
/// Do not confuse `x` with `alpha`; pure-phase void fractions are rejected.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first input outside the Usage domain, checked
/// as `x`, then `alpha` (including NaN or infinity).
/// [`Error::NoValue`] means the computed result is not finite in the chosen type.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::{momentum_density, Phases, Error};
///
/// fn main() -> Result<(), Error> {
///     let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1e-5)?;
///     let density = momentum_density(1.0, 0.5, phases)?;
///     assert_eq!(density, 0.5);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// - [`void_weighted_density`]: mixture mass per volume.
/// - [`crate::homogeneous_void_fraction`]: no-slip void fraction for a known quality.
pub fn momentum_density<T: Float>(x: T, alpha: T, phases: Phases<T>) -> Result<T, Error> {
    check_fraction("x", x, false)?;
    check_fraction("alpha", alpha, true)?;
    let w = T::ONE - x;
    value(
        T::ONE
            / (x * x / (alpha * phases.rho_gas())
                + w * w / ((T::ONE - alpha) * phases.rho_liquid())),
    )
}

/// Accelerational pressure change between two separated-flow states.
/// Checks mass flux, then inlet quality and void fraction, then outlet values.
///
/// # Usage
///
/// Use for the acceleration contribution between two known separated-flow states.
/// Inputs use consistent units: mass flux in kg/(m² s), densities from `phases` in kg/m³.
/// A positive result means momentum density falls from inlet to outlet. Void fractions
/// must be in `(0, 1)` and qualities in `[0, 1]`.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for the first invalid input in the stated order and
/// [`Error::NoValue`] when the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::Phases;
/// use ricemath_fluid_twophase::separated::acceleration_pressure_change;
/// let p = Phases::new(1000.0_f64, 1.0, 1e-3, 1e-5).unwrap();
/// let dp = acceleration_pressure_change(100.0, 0.2, 0.4, p, 0.7, 0.8, p).unwrap();
/// assert!(dp > 0.0);
/// ```
///
/// # See also
///
/// - [`homogeneous_acceleration_pressure_change`]: no-slip model form.
/// - [`momentum_density`]: separated-flow state density.
pub fn acceleration_pressure_change<T: Float>(
    mass_flux: T,
    x_in: T,
    alpha_in: T,
    phases_in: Phases<T>,
    x_out: T,
    alpha_out: T,
    phases_out: Phases<T>,
) -> Result<T, Error> {
    check_positive("mass_flux", mass_flux)?;
    check_fraction("x_in", x_in, false)?;
    check_fraction("alpha_in", alpha_in, true)?;
    check_fraction("x_out", x_out, false)?;
    check_fraction("alpha_out", alpha_out, true)?;
    let rho_in = momentum_density(x_in, alpha_in, phases_in)?;
    let rho_out = momentum_density(x_out, alpha_out, phases_out)?;
    value(mass_flux * (mass_flux / rho_out) - mass_flux * (mass_flux / rho_in))
}

/// Accelerational pressure change for homogeneous states.
///
/// # Usage
///
/// Use for acceleration between homogeneous states with equal phase velocities.
/// Inputs use consistent units: mass flux in kg/(m² s), densities from `phases` in kg/m³.
/// Qualities must be finite in `[0, 1]`.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for the first invalid input in argument order and
/// [`Error::NoValue`] when the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::Phases;
/// use ricemath_fluid_twophase::separated::homogeneous_acceleration_pressure_change;
/// let p = Phases::new(1000.0_f64, 1.0, 1e-3, 1e-5).unwrap();
/// let dp = homogeneous_acceleration_pressure_change(100.0, 0.2, p, 0.7, p).unwrap();
/// assert!(dp > 0.0);
/// ```
///
/// # See also
///
/// - [`acceleration_pressure_change`]: separated-flow form.
/// - [`crate::basic::homogeneous_density`]: density used for each state.
pub fn homogeneous_acceleration_pressure_change<T: Float>(
    mass_flux: T,
    x_in: T,
    phases_in: Phases<T>,
    x_out: T,
    phases_out: Phases<T>,
) -> Result<T, Error> {
    check_positive("mass_flux", mass_flux)?;
    check_fraction("x_in", x_in, false)?;
    check_fraction("x_out", x_out, false)?;
    let rho_in = crate::basic::homogeneous_density(x_in, phases_in)?;
    let rho_out = crate::basic::homogeneous_density(x_out, phases_out)?;
    value(mass_flux * (mass_flux / rho_out) - mass_flux * (mass_flux / rho_in))
}

/// The hydrostatic pressure gradient: `(alpha * rho_g + (1 - alpha) * rho_l) * g * sin_angle`.
///
/// # Usage
///
/// Use for the gravity contribution; use [`crate::friction_gradient`] for friction.
/// Dimensionless `alpha` must be finite in `[0, 1]`, `g` finite and positive (m/s²),
/// and dimensionless `sin_angle` finite in `[-1, 1]`. With [`Phases::new`] densities
/// in kg/m³, the result is Pa/m. Positive angles describe upward flow.
/// Pass the sine, not an angle in degrees or radians. Horizontal flow gives zero;
/// `alpha = 0` and `alpha = 1` are valid pure-phase limits.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first input outside the Usage domain, checked
/// as `alpha`, `g`, then `sin_angle` (including NaN or infinity).
/// [`Error::NoValue`] means the computed result is not finite in the chosen type.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::{hydrostatic_gradient, Phases, Error};
///
/// fn main() -> Result<(), Error> {
///     let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1e-5)?;
///     let gradient = hydrostatic_gradient(0.5, phases, 10.0, -1.0)?;
///     assert_eq!(gradient, -5005.0);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// - [`void_weighted_density`]: density used in the gravity term.
/// - [`crate::friction_gradient`]: single-phase friction contribution.
pub fn hydrostatic_gradient<T: Float>(
    alpha: T,
    phases: Phases<T>,
    g: T,
    sin_angle: T,
) -> Result<T, Error> {
    check_fraction("alpha", alpha, false)?;
    check_positive("g", g)?;
    check_between("sin_angle", sin_angle, -1.0, 1.0)?;
    let density = alpha * phases.rho_gas() + (T::ONE - alpha) * phases.rho_liquid();
    value(density * g * sin_angle)
}

/// The true gas velocity: `mass_flux * x / (rho_g * alpha)`.
///
/// # Usage
///
/// Use for gas speed within its occupied area; use
/// [`crate::superficial_gas_velocity`] for speed based on the full pipe area.
/// Dimensionless mass quality `x` must be finite in `[0, 1]`, dimensionless void
/// fraction `alpha` finite in `(0, 1)`, and total `mass_flux` finite and nonnegative.
/// With flux in kg/(m² s) and [`Phases::new`] densities in kg/m³, the result is m/s.
/// Do not pass mass flow rate as flux; `alpha = 0` or `alpha = 1` is rejected,
/// even when quality or flux is zero.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first input outside the Usage domain, checked
/// as `x`, `alpha`, then `mass_flux` (including NaN or infinity).
/// [`Error::NoValue`] means the computed result is not finite in the chosen type.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::{gas_velocity, Phases, Error};
///
/// fn main() -> Result<(), Error> {
///     let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1e-5)?;
///     let velocity = gas_velocity(0.5, 0.5, phases, 1000.0)?;
///     assert_eq!(velocity, 1000.0);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// - [`crate::superficial_gas_velocity`]: uses the full pipe area.
/// - [`liquid_velocity`]: true liquid speed.
/// - [`crate::slip_ratio`]: gas-to-liquid speed ratio from quality and void fraction.
pub fn gas_velocity<T: Float>(x: T, alpha: T, phases: Phases<T>, mass_flux: T) -> Result<T, Error> {
    check_fraction("x", x, false)?;
    check_fraction("alpha", alpha, true)?;
    check_non_negative("mass_flux", mass_flux)?;
    value(mass_flux * x / (phases.rho_gas() * alpha))
}

/// The true liquid velocity: `mass_flux * (1 - x) / (rho_l * (1 - alpha))`.
///
/// # Usage
///
/// Use for liquid speed within its occupied area; use
/// [`crate::superficial_liquid_velocity`] for speed based on the full pipe area.
/// Dimensionless mass quality `x` must be finite in `[0, 1]`, dimensionless void
/// fraction `alpha` finite in `(0, 1)`, and total `mass_flux` finite and nonnegative.
/// With flux in kg/(m² s) and [`Phases::new`] densities in kg/m³, the result is m/s.
/// Do not pass mass flow rate as flux; `alpha = 0` or `alpha = 1` is rejected,
/// even when quality or flux is zero.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first input outside the Usage domain, checked
/// as `x`, `alpha`, then `mass_flux` (including NaN or infinity).
/// [`Error::NoValue`] means the computed result is not finite in the chosen type.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::{liquid_velocity, Phases, Error};
///
/// fn main() -> Result<(), Error> {
///     let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1e-5)?;
///     let velocity = liquid_velocity(0.5, 0.5, phases, 1000.0)?;
///     assert_eq!(velocity, 1.0);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// - [`crate::superficial_liquid_velocity`]: uses the full pipe area.
/// - [`gas_velocity`]: true gas speed.
/// - [`crate::slip_ratio`]: gas-to-liquid speed ratio from quality and void fraction.
pub fn liquid_velocity<T: Float>(
    x: T,
    alpha: T,
    phases: Phases<T>,
    mass_flux: T,
) -> Result<T, Error> {
    check_fraction("x", x, false)?;
    check_fraction("alpha", alpha, true)?;
    check_non_negative("mass_flux", mass_flux)?;
    value(mass_flux * (T::ONE - x) / (phases.rho_liquid() * (T::ONE - alpha)))
}
