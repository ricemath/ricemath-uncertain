//! Friedel's two-phase multiplier of the liquid-only frictional gradient, and the Froude and
//! Weber numbers of the homogeneous mixture that it uses.
//!
//! Row `FRIEDEL-MULTIPLIER`. Spec: `spec/friedel.yaml`; tests: `tests/friedel.rs`.
//!
//! Public signatures (the spec file holds the formula, the input
//! rules, the citations and the routes; `Phases` is `crate::phases::Phases`):
//!
//! ```text
//! pub fn friedel_multiplier<T: Float>(x: T, phases: Phases<T>, sigma: T, mass_flux: T, diameter: T, f_liquid_only: T, f_gas_only: T, g: T) -> Result<T, Error>
//! pub fn two_phase_froude_number<T: Float>(mass_flux: T, density: T, diameter: T, g: T) -> Result<T, Error>
//! pub fn two_phase_weber_number<T: Float>(mass_flux: T, density: T, diameter: T, sigma: T) -> Result<T, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names.
//!
//! `f_liquid_only` and `f_gas_only` are the friction factors of the whole flow as liquid and as gas (both
//! Darcy or both Fanning: only their ratio is used; the caller computes them, for example
//! with a friction factor crate). The two-phase gradient is `phi_lo^2 * dp_liquid_only`.
//!
//! Inputs, in the order of the arguments (`crate::error`): `friedel_multiplier`:
//! `check_fraction("x", x, false)`, then `check_positive` of `"sigma"`, `"mass_flux"`,
//! `"diameter"`, `"f_liquid_only"`, `"f_gas_only"`, `"g"`; the Froude and Weber numbers:
//! `check_non_negative("mass_flux", ..)`, then `check_positive` of the other three. Each
//! result goes through `crate::error::value`.
//!
//! Method (design point C7 of `PLAN.md`), with `w = 1 - x`, `r = rho_l / rho_g` and
//! `rho_h = crate::basic::homogeneous_density(x, phases)?`:
//!
//! ```text
//! E   = w * w + x * x * (r * (f_gas_only / f_liquid_only))
//! F   = x.powf(0.78) * w.powf(0.224)
//! H   = r.powf(0.91) * (mu_g / mu_l).powf(0.19) * ((mu_l - mu_g) / mu_l).powf(0.7)
//! Fr  = v * v / (g * diameter)        with v = mass_flux / density   (density = rho_h)
//! We  = mass_flux * (mass_flux / density) * diameter / sigma         (density = rho_h)
//! phi_lo^2 = E + 3.24 * F * H / (Fr.powf(0.045) * We.powf(0.035))
//! ```
//!
//! The factor `1 - mu_g / mu_l` of the published form is computed as `(mu_l - mu_g) / mu_l`
//! (exact subtraction when the viscosities are near; `tests/replay_guard.rs` proves that the
//! fixture rows reject the published form). `Phases` has `mu_g <= mu_l`, so `H >= 0`. The
//! coefficients are the commonly quoted ones; `fluids` 1.3.1 gives values about 0.3 % away
//! for its `Friedel` function (its source was not read; `PLAN.md` design point C8): route X of
//! this module is numpy of the form above.

use crate::error::{Error, check_fraction, check_non_negative, check_positive, value};
use crate::float::Float;
use crate::phases::Phases;

/// Friedel's liquid-only multiplier: `E + 3.24 F H / (Fr^0.045 We^0.035)`,
/// with `E`, `F`, `H` and the homogeneous mixture numbers defined in the module doc.
/// Friction factors must use the same convention (Darcy or Fanning).
///
/// `x` must be finite in `[0, 1]`; all scalar arguments after `phases` must be
/// finite and positive. Phase properties are checked by [`Phases::new`].
///
/// # Usage
///
/// Use it to scale the liquid-only gradient (whole flow as liquid):
/// `dp = phi_lo^2 * dp_liquid_only`. For phase-alone gradients use `lockhart_martinelli_gradient`.
/// Inputs: `x` in `[0, 1]`; all others finite and `> 0`, in one unit set: `sigma` (N/m),
/// `mass_flux` (kg/(m^2 s)), `diameter` (m), `g` (m/s^2); friction factors have no unit.
/// No correlation range is checked. A result too large for `f32` gives `NoValue`.
/// Common mistakes: one Darcy and one Fanning factor, or `sigma` in mN/m.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"x"` when it is not finite or is outside `[0, 1]`;
/// [`Error::InvalidInput`] `"sigma"`, `"mass_flux"`, `"diameter"`, `"f_liquid_only"`,
/// `"f_gas_only"` or `"g"` when it is not finite or is not greater than 0 (the first
/// invalid input in argument order is named);
/// [`Error::NoValue`] when the computed result is not finite in `T`.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::Phases;
/// use ricemath_fluid_twophase::friedel_multiplier;
/// let phases = Phases::new(958.35_f64, 0.5975, 2.82e-4, 1.227e-5).unwrap();
/// let result = friedel_multiplier(
///     0.0, phases, 0.0589, 500.0, 0.05, 0.02, 0.025, 9.80665,
/// ).unwrap();
/// assert_eq!(result, 1.0);
/// ```
///
/// # See also
///
/// - [`muller_steinhagen_heck_gradient`](crate::muller_steinhagen_heck_gradient): another method with whole-flow gradients.
/// - [`lockhart_martinelli_gradient`](crate::lockhart_martinelli_gradient): uses phase-alone gradients.
/// - [`two_phase_froude_number`]: the Froude number it uses.
/// - [`two_phase_weber_number`]: the Weber number it uses.
/// - [`friction_gradient`](crate::friction_gradient): a single-phase gradient from a Darcy factor.
pub fn friedel_multiplier<T: Float>(
    x: T,
    phases: Phases<T>,
    sigma: T,
    mass_flux: T,
    diameter: T,
    f_liquid_only: T,
    f_gas_only: T,
    g: T,
) -> Result<T, Error> {
    check_fraction("x", x, false)?;
    check_positive("sigma", sigma)?;
    check_positive("mass_flux", mass_flux)?;
    check_positive("diameter", diameter)?;
    check_positive("f_liquid_only", f_liquid_only)?;
    check_positive("f_gas_only", f_gas_only)?;
    check_positive("g", g)?;

    let rho_h = crate::basic::homogeneous_density(x, phases)?;
    let w = T::ONE - x;
    let r = phases.rho_liquid() / phases.rho_gas();
    let mu_liquid = phases.mu_liquid();
    let mu_gas = phases.mu_gas();
    let e = w * w + x * x * (r * (f_gas_only / f_liquid_only));
    let f = x.powf(T::from_f64(0.78)) * w.powf(T::from_f64(0.224));
    let h = r.powf(T::from_f64(0.91))
        * (mu_gas / mu_liquid).powf(T::from_f64(0.19))
        * ((mu_liquid - mu_gas) / mu_liquid).powf(T::from_f64(0.7));
    let froude = froude_unchecked(mass_flux, rho_h, diameter, g);
    let weber = weber_unchecked(mass_flux, rho_h, diameter, sigma);
    value(
        e + T::from_f64(3.24) * f * h
            / (froude.powf(T::from_f64(0.045)) * weber.powf(T::from_f64(0.035))),
    )
}

/// The homogeneous mixture Froude number, `G^2 / (g D rho^2)`.
///
/// `mass_flux` must be finite and nonnegative; `density`, `diameter`, and `g`
/// must be finite and positive. Computed as `v * v / (g * diameter)`,
/// where `v = mass_flux / density`.
///
/// # Usage
///
/// Use it for the Froude number of a homogeneous mixture.
/// For the Weber number use `two_phase_weber_number`.
/// Inputs: `mass_flux >= 0` (kg/(m^2 s)); `density` (kg/m^3, usually from
/// `homogeneous_density`), `diameter` (m) and `g` (m/s^2) `> 0`; all finite.
/// In `f32`, a very large `mass_flux` (for example `1e20`) gives `NoValue`; use `f64`.
/// Common mistakes: a velocity instead of the mass flux, or the liquid density.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"mass_flux"` when it is not finite or is negative;
/// [`Error::InvalidInput`] `"density"`, `"diameter"` or `"g"` when it is not finite or is
/// not greater than 0;
/// [`Error::NoValue`] when the computed result is not finite in `T`.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::two_phase_froude_number;
/// assert_eq!(two_phase_froude_number(4.0_f64, 2.0, 1.0, 2.0), Ok(2.0));
/// ```
///
/// # See also
///
/// - [`two_phase_weber_number`]: the Weber number of the mixture.
/// - [`friedel_multiplier`]: uses this number.
/// - [`homogeneous_density`](crate::homogeneous_density): gives the `density` input.
pub fn two_phase_froude_number<T: Float>(
    mass_flux: T,
    density: T,
    diameter: T,
    g: T,
) -> Result<T, Error> {
    check_non_negative("mass_flux", mass_flux)?;
    check_positive("density", density)?;
    check_positive("diameter", diameter)?;
    check_positive("g", g)?;
    value(froude_unchecked(mass_flux, density, diameter, g))
}

/// The homogeneous mixture Weber number, `G^2 D / (sigma rho)`.
///
/// `mass_flux` must be finite and nonnegative; `density`, `diameter`, and `sigma`
/// must be finite and positive. Computed as
/// `mass_flux * (mass_flux / density) * diameter / sigma`.
///
/// # Usage
///
/// Use it for the Weber number of a homogeneous mixture.
/// For the Froude number use `two_phase_froude_number`.
/// Inputs: `mass_flux >= 0` (kg/(m^2 s)); `density` (kg/m^3, usually from
/// `homogeneous_density`), `diameter` (m) and `sigma` (N/m) `> 0`; all finite.
/// In `f32`, a very large `mass_flux` (for example `1e20`) gives `NoValue`; use `f64`.
/// Common mistakes: a velocity instead of the mass flux, or the liquid density.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"mass_flux"` when it is not finite or is negative;
/// [`Error::InvalidInput`] `"density"`, `"diameter"` or `"sigma"` when it is not finite or is
/// not greater than 0;
/// [`Error::NoValue`] when the computed result is not finite in `T`.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::two_phase_weber_number;
/// assert_eq!(two_phase_weber_number(4.0_f64, 2.0, 1.0, 2.0), Ok(4.0));
/// ```
///
/// # See also
///
/// - [`two_phase_froude_number`]: the Froude number of the mixture.
/// - [`friedel_multiplier`]: uses this number.
/// - [`homogeneous_density`](crate::homogeneous_density): gives the `density` input.
pub fn two_phase_weber_number<T: Float>(
    mass_flux: T,
    density: T,
    diameter: T,
    sigma: T,
) -> Result<T, Error> {
    check_non_negative("mass_flux", mass_flux)?;
    check_positive("density", density)?;
    check_positive("diameter", diameter)?;
    check_positive("sigma", sigma)?;
    value(weber_unchecked(mass_flux, density, diameter, sigma))
}

fn froude_unchecked<T: Float>(mass_flux: T, density: T, diameter: T, g: T) -> T {
    let v = mass_flux / density;
    v * v / (g * diameter)
}

fn weber_unchecked<T: Float>(mass_flux: T, density: T, diameter: T, sigma: T) -> T {
    mass_flux * (mass_flux / density) * diameter / sigma
}
