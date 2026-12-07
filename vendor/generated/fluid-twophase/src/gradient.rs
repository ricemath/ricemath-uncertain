//! The frictional pressure gradient of a single-phase flow, and the two-phase gradient of
//! Muller-Steinhagen and Heck.
//!
//! Row: `FRICTION-GRADIENT-MSH`. Spec: `spec/gradient.yaml`. Fixture rows:
//! `tests/fixtures/values.tsv` (and the `_f32` twin), the functions of the same names.
//!
//! With the Darcy friction factor `f`, the mass flux `G`, the diameter `D` and the density
//! `rho`:
//!
//! ```text
//! friction:  dp/dz = f * G * (G / rho) / (2 * D)
//! MSH:       a = dp_liquid_only;  b = dp_gas_only;
//!            (a + 2 * (b - a) * x) * (1 - x).cbrt() + b * (x * x * x)
//! ```
//!
//! `cbrt` is `cbrt` (libm). The product `G * G` is not formed first, so a large mass
//! flux does not overflow in `f32`. With the whole mass flux and the liquid (gas) density,
//! the friction gradient is the liquid-only (gas-only) gradient.

use crate::error::{Error, check_fraction, check_non_negative, check_positive, value};
use crate::float::Float;

/// The single-phase frictional pressure gradient `f G^2 / (2 D rho)`.
///
/// # Usage
///
/// Use for one phase, or to supply the liquid-only and gas-only gradients to
/// [`muller_steinhagen_heck_gradient`]. All inputs must be finite: Darcy factor
/// `darcy_f > 0`, `mass_flux >= 0` (kg/(m² s)), `diameter > 0` (m), and
/// `density > 0` (kg/m³) give a gradient in Pa/m. Use one consistent unit set.
/// Use the Darcy factor, not the Fanning factor; mass flux is not mass flow rate.
/// Zero mass flux gives zero gradient.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first input outside the Usage domain, checked
/// as `darcy_f`, `mass_flux`, `diameter`, then `density` (including NaN or infinity).
/// [`Error::NoValue`] means the computed result is not finite in the chosen type.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::{friction_gradient, Error};
///
/// fn main() -> Result<(), Error> {
///     let gradient = friction_gradient(0.02_f64, 1000.0, 0.02, 1000.0)?;
///     assert_eq!(gradient, 500.0);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// - [`muller_steinhagen_heck_gradient`]: combines whole-flow single-phase gradients.
/// - [`crate::lockhart_martinelli_gradient`]: combines actual phase gradients.
pub fn friction_gradient<T: Float>(
    darcy_f: T,
    mass_flux: T,
    diameter: T,
    density: T,
) -> Result<T, Error> {
    check_positive("darcy_f", darcy_f)?;
    check_non_negative("mass_flux", mass_flux)?;
    check_positive("diameter", diameter)?;
    check_positive("density", density)?;
    value(darcy_f * mass_flux * (mass_flux / density) / (T::TWO * diameter))
}

/// The two-phase frictional pressure gradient of Muller-Steinhagen and Heck.
///
/// # Usage
///
/// Use to estimate two-phase friction from liquid-only and gas-only gradients;
/// use [`friction_gradient`] to calculate these at the whole mass flux.
/// All inputs must be finite: mass quality `x` in `[0, 1]`, and
/// `dp_liquid_only`, `dp_gas_only >= 0` (Pa/m in SI). Use matching gradient units.
/// Do not supply gradients at the individual phase mass fluxes.
/// At `x = 0` the result is liquid-only; at `x = 1` it is gas-only.
/// No published correlation validity range is checked.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first input outside the Usage domain, checked
/// as `x`, `dp_liquid_only`, then `dp_gas_only` (including NaN or infinity).
/// [`Error::NoValue`] means the computed result is not finite in the chosen type.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::{muller_steinhagen_heck_gradient, Error};
///
/// fn main() -> Result<(), Error> {
///     let gradient = muller_steinhagen_heck_gradient(0.0_f64, 100.0, 2000.0)?;
///     assert_eq!(gradient, 100.0);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// - [`friction_gradient`]: computes each whole-flow single-phase gradient.
/// - [`crate::lockhart_martinelli_gradient`]: uses Chisholm's coefficient and phase gradients.
pub fn muller_steinhagen_heck_gradient<T: Float>(
    x: T,
    dp_liquid_only: T,
    dp_gas_only: T,
) -> Result<T, Error> {
    check_fraction("x", x, false)?;
    check_non_negative("dp_liquid_only", dp_liquid_only)?;
    check_non_negative("dp_gas_only", dp_gas_only)?;
    let a = dp_liquid_only;
    let b = dp_gas_only;
    value((a + T::TWO * (b - a) * x) * (T::ONE - x).cbrt() + b * (x * x * x))
}

/// Gronnerud's two-phase friction multiplier, `phi_gd`.
/// # Usage
/// Quality `x` is in `[0, 1]`; `mass_flux`, `diameter` and `g` are finite and
/// positive. Supply checked phase properties and one consistent unit set (SI:
/// kg/(m² s), m, m/s²). No published correlation validity range is checked.
/// No source text was read; see `spec/gronnerud.yaml`.
/// # Errors
/// [`Error::InvalidInput`] names the first invalid argument, checked as `x`,
/// `mass_flux`, `diameter`, then `g`. [`Error::NoValue`] means a nonfinite result.
/// # Examples
/// ```
/// use ricemath_fluid_twophase::{Phases, gradient::gronnerud_multiplier};
/// let p = Phases::new(1000.0, 1.0, 0.001, 0.00001)?;
/// assert_eq!(gronnerud_multiplier(0.0, p, 300.0, 0.05, 9.81)?, 1.0);
/// # Ok::<(), ricemath_fluid_twophase::Error>(())
/// ```
/// # See also
/// [`gronnerud_gradient`] multiplies a supplied liquid-only gradient.
pub fn gronnerud_multiplier<T: Float>(
    x: T,
    phases: crate::Phases<T>,
    mass_flux: T,
    diameter: T,
    g: T,
) -> Result<T, Error> {
    check_fraction("x", x, false)?;
    check_positive("mass_flux", mass_flux)?;
    check_positive("diameter", diameter)?;
    check_positive("g", g)?;
    let velocity = mass_flux / phases.rho_liquid();
    let froude = velocity * velocity / (g * diameter);
    let factor = if froude >= T::ONE {
        T::ONE
    } else {
        let logarithm = T::from_f64(libm::log((T::ONE / froude).to_f64()));
        froude.powf(T::from_f64(0.3)) + T::from_f64(0.0055) * logarithm * logarithm
    };
    let dp_fr = factor
        * (x + T::from_f64(4.0)
            * (x.powf(T::from_f64(1.8)) - x.powf(T::from_f64(10.0)) * factor.sqrt()));
    let ratio = (phases.rho_liquid() / phases.rho_gas())
        / (phases.mu_liquid() / phases.mu_gas()).powf(T::from_f64(0.25));
    value(T::ONE + dp_fr * (ratio - T::ONE))
}

/// Gronnerud's frictional gradient from the whole-flow liquid-only gradient.
/// # Usage
/// Supply finite `dp_liquid_only >= 0` and the inputs of [`gronnerud_multiplier`]
/// in a consistent unit set. The result has the units of `dp_liquid_only`.
/// No published correlation validity range is checked.
/// # Errors
/// [`Error::InvalidInput`] checks `x`, `dp_liquid_only`, `mass_flux`, `diameter`,
/// then `g`. [`Error::NoValue`] means the multiplier or product is not finite.
/// # Examples
/// ```
/// use ricemath_fluid_twophase::{Phases, gradient::gronnerud_gradient};
/// let p = Phases::new(1000.0, 1.0, 0.001, 0.00001)?;
/// assert_eq!(gronnerud_gradient(0.0, p, 100.0, 300.0, 0.05, 9.81)?, 100.0);
/// # Ok::<(), ricemath_fluid_twophase::Error>(())
/// ```
/// # See also
/// [`friction_gradient`] can supply the liquid-only gradient.
pub fn gronnerud_gradient<T: Float>(
    x: T,
    phases: crate::Phases<T>,
    dp_liquid_only: T,
    mass_flux: T,
    diameter: T,
    g: T,
) -> Result<T, Error> {
    check_fraction("x", x, false)?;
    check_non_negative("dp_liquid_only", dp_liquid_only)?;
    value(gronnerud_multiplier(x, phases, mass_flux, diameter, g)? * dp_liquid_only)
}
