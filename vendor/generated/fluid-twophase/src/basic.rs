//! The homogeneous model and the shared two-phase quantities: the homogeneous void fraction,
//! density and viscosity (`McAdams`), the Lockhart-Martinelli parameter `Xtt`, and the void
//! fraction from a slip ratio.
//!
//! Row: seed. Spec: `spec/basic.yaml`. Fixture rows: `tests/fixtures/values.tsv` (and the
//! `_f32` twin), the functions of the same names.
//!
//! `x` is the flow quality (the mass fraction of the gas in the flow), in `[0, 1]`. With
//! `rho_l`, `rho_g`, `mu_l`, `mu_g` the properties of a [`Phases`] value and `S` the slip
//! ratio (the gas velocity over the liquid velocity):
//!
//! ```text
//! void fraction from S:   alpha = x rho_l / (x rho_l + S (1 - x) rho_g)
//! homogeneous (S = 1):    alpha = x rho_l / (x rho_l + (1 - x) rho_g)
//! homogeneous density:    rho_h = 1 / (x / rho_g + (1 - x) / rho_l)
//!                               = rho_g / (x + (1 - x) (rho_g / rho_l))
//! McAdams viscosity:      mu_h  = 1 / (x / mu_g + (1 - x) / mu_l)
//!                               = mu_g / (x + (1 - x) (mu_g / mu_l))
//! Lockhart-Martinelli:    Xtt   = ((1 - x) / x)^0.9 (rho_g / rho_l)^0.5 (mu_l / mu_g)^0.1
//! ```
//!
//! The second forms are the methods: they have no overflow for any valid input (the ratios
//! are at most 1). `Xtt` is infinite at `x = 0`: [`Error::NoValue`].

use crate::error::{Error, check_fraction, check_positive};
use crate::phases::Phases;
use num_core::{BaseFloat, Real};

/// The void fraction (the area fraction of the gas) from the quality `x` and a slip ratio
/// `slip` (the gas velocity over the liquid velocity):
/// `alpha = x rho_l / (x rho_l + S (1 - x) rho_g)`.
///
/// `x` is finite and in `[0, 1]`; `slip` is finite and greater than 0. Computed as
/// `a = x * rho_l; a / (a + slip * (1 - x) * rho_g)`.
///
/// Calculates in the caller's type. Dual numbers give first derivatives.
///
/// # Usage
///
/// Use it when you know the slip ratio. For `S = 1` use `homogeneous_void_fraction`;
/// with no known slip ratio, use a correlation such as `smith_void_fraction`.
/// Inputs: `x` (mass fraction, no unit) in `[0, 1]`; `slip` (gas over liquid velocity,
/// no unit) `> 0`; densities in `phases` in one unit (for example kg/m^3).
/// Common mistakes: `x` in percent, or `slip` given as liquid over gas velocity.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"x"` when `x` is not finite or is outside `[0, 1]`;
/// [`Error::InvalidInput`] `"slip"` when `slip` is not finite or is not greater than 0.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::{Phases, slip_void_fraction};
/// let p = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5).unwrap();
/// // x = 0.5, S = 1000: alpha = 500 / (500 + 500) = 0.5.
/// assert_eq!(slip_void_fraction(0.5, p, 1000.0), Ok(0.5));
/// ```
///
/// # See also
///
/// - [`homogeneous_void_fraction`]: the case `S = 1`.
/// - [`slip_quality`](crate::slip_quality): the inverse: `x` from `alpha`.
/// - [`slip_ratio`](crate::slip_ratio): `S` from `x` and `alpha`.
/// - [`smith_void_fraction`](crate::smith_void_fraction): a correlation that needs no slip ratio.
pub fn slip_void_fraction<T: Real>(x: T, phases: Phases<T>, slip: T) -> Result<T, Error> {
    check_fraction("x", x.value(), false)?;
    check_positive("slip", slip.value())?;
    let a = x * phases.rho_liquid();
    Ok(a / (a + slip * (T::ONE - x) * phases.rho_gas()))
}

/// The homogeneous void fraction (equal phase velocities, `S = 1`):
/// `alpha = x rho_l / (x rho_l + (1 - x) rho_g)`. It is also the volumetric quality.
///
/// `x` is finite and in `[0, 1]`. Computed as `a = x * rho_l; a / (a + (1 - x) * rho_g)`.
///
/// Calculates in the caller's type. Dual numbers give first derivatives.
///
/// # Usage
///
/// Use it when both phases move at one velocity (`S = 1`), or for the volumetric
/// quality. If you know a slip ratio, use `slip_void_fraction` instead.
/// Inputs: `x` (mass fraction, no unit) in `[0, 1]`; densities in `phases` in one unit
/// (for example kg/m^3).
/// Common mistakes: to read `x` as the void fraction, or to give `x` in percent.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"x"` when `x` is not finite or is outside `[0, 1]`.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::{Phases, homogeneous_void_fraction};
/// let p = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5).unwrap();
/// let alpha = homogeneous_void_fraction(0.5, p).unwrap();
/// assert!((alpha - 1000.0 / 1001.0).abs() < 1e-15);
/// ```
///
/// # See also
///
/// - [`slip_void_fraction`]: the same with a slip ratio.
/// - [`armand_void_fraction`](crate::armand_void_fraction): a correlation below this value.
/// - [`drift_flux_void_fraction`](crate::drift_flux_void_fraction): the drift-flux model.
/// - [`homogeneous_density`]: the density of the same model.
pub fn homogeneous_void_fraction<T: Real>(x: T, phases: Phases<T>) -> Result<T, Error> {
    check_fraction("x", x.value(), false)?;
    let a = x * phases.rho_liquid();
    Ok(a / (a + (T::ONE - x) * phases.rho_gas()))
}

/// The density of the homogeneous mixture: `rho_h = 1 / (x / rho_g + (1 - x) / rho_l)`.
///
/// `x` is finite and in `[0, 1]`. Computed as `rho_g / (x + (1 - x) * (rho_g / rho_l))`.
///
/// Calculates in the caller's type. Dual numbers give first derivatives.
///
/// # Usage
///
/// Use it for the mixture density of the homogeneous model (`S = 1`). For a measured
/// or correlated void fraction, use `void_weighted_density`.
/// Inputs: `x` (mass fraction, no unit) in `[0, 1]`; densities in `phases` in one unit;
/// the result has that unit.
/// Common mistake: to pass a void fraction as `x`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"x"` when `x` is not finite or is outside `[0, 1]`.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::{Phases, homogeneous_density};
/// let p = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5).unwrap();
/// assert_eq!(homogeneous_density(0.0, p), Ok(1000.0));
/// assert_eq!(homogeneous_density(1.0, p), Ok(1.0));
/// ```
///
/// # See also
///
/// - [`void_weighted_density`](crate::void_weighted_density): density from a void fraction.
/// - [`momentum_density`](crate::momentum_density): density for the momentum balance.
/// - [`homogeneous_void_fraction`]: the void fraction of the same model.
/// - [`mcadams_viscosity`]: the viscosity of the mixture.
pub fn homogeneous_density<T: Real>(x: T, phases: Phases<T>) -> Result<T, Error> {
    check_fraction("x", x.value(), false)?;
    let rho_gas = phases.rho_gas();
    Ok(rho_gas / (x + (T::ONE - x) * (rho_gas / phases.rho_liquid())))
}

/// The viscosity of the homogeneous mixture by `McAdams`:
/// `mu_h = 1 / (x / mu_g + (1 - x) / mu_l)`.
///
/// `x` is finite and in `[0, 1]`. Computed as `mu_g / (x + (1 - x) * (mu_g / mu_l))`.
///
/// Calculates in the caller's type. Dual numbers give first derivatives.
///
/// # Usage
///
/// Use it for the mixture viscosity of the homogeneous model, for example for a
/// Reynolds number. For the mixture density use `homogeneous_density`.
/// Inputs: `x` (mass fraction, no unit) in `[0, 1]`; dynamic viscosities in `phases` in
/// one unit (for example Pa s), with `mu_gas <= mu_liquid`.
/// Common mistakes: kinematic viscosity (m^2/s), or a void fraction as `x`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"x"` when `x` is not finite or is outside `[0, 1]`.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::{Phases, mcadams_viscosity};
/// let p = Phases::new(1000.0_f64, 1.0, 1e-3, 1e-5).unwrap();
/// // x = 0.5: 1 / (50000 + 500) = 1.980...e-5.
/// let mu = mcadams_viscosity(0.5, p).unwrap();
/// assert!((mu - 1.0 / 50_500.0).abs() < 1e-19);
/// ```
///
/// # See also
///
/// - [`homogeneous_density`]: the density of the same model.
/// - [`homogeneous_void_fraction`]: the void fraction of the same model.
pub fn mcadams_viscosity<T: Real>(x: T, phases: Phases<T>) -> Result<T, Error> {
    check_fraction("x", x.value(), false)?;
    let mu_gas = phases.mu_gas();
    Ok(mu_gas / (x + (T::ONE - x) * (mu_gas / phases.mu_liquid())))
}

/// The Lockhart-Martinelli parameter of turbulent liquid and turbulent gas flow:
/// `Xtt = ((1 - x) / x)^0.9 (rho_g / rho_l)^0.5 (mu_l / mu_g)^0.1`.
///
/// `x` is finite and in `[0, 1]`; `Xtt` is 0 at `x = 1`. Computed as
/// `((1 - x) / x).powf(0.9) * (rho_g / rho_l).sqrt() * (mu_l / mu_g).powf(0.1)`, each
/// coefficient by `T::from_f64`.
///
/// Calculates in the caller's type with the existing f64 constants rounded to that
/// type; it does not widen f32 calculations. Dual numbers give first derivatives;
/// at `x = 1` the derivative with respect to `x` can be undefined (NaN).
///
/// # Usage
///
/// Use it for the parameter from the quality, with turbulent liquid and turbulent gas.
/// If you have the two single-phase gradients, use `martinelli_parameter`.
/// Inputs: `x` (mass fraction, no unit) in `(0, 1]` for a value; densities and
/// viscosities in `phases`, each pair in one unit.
/// In `f32`, a value above the largest `f32` gives `NoValue`; the powers also amplify
/// rounding, so prefer `f64` when accuracy matters.
/// Common mistakes: `x = 0` (no finite value), or use for laminar flow.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"x"` when `x` is not finite or is outside `[0, 1]`;
/// [`Error::NoValue`] at `x = 0` (the parameter is infinite) and when the value is above the
/// largest value of the type.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::{Phases, lockhart_martinelli_xtt};
/// let p = Phases::new(1000.0_f64, 10.0, 1e-3, 1e-3).unwrap();
/// // x = 0.5: 1 * 0.1 * 1.
/// let xtt = lockhart_martinelli_xtt(0.5, p).unwrap();
/// assert!((xtt - 0.1).abs() < 1e-16);
/// assert!(lockhart_martinelli_xtt(0.0, p).is_err());
/// ```
///
/// # See also
///
/// - [`martinelli_parameter`](crate::martinelli_parameter): from the two single-phase gradients.
/// - [`lockhart_martinelli_void_fraction`](crate::lockhart_martinelli_void_fraction): the void fraction of this method.
/// - [`lockhart_martinelli_gradient`](crate::lockhart_martinelli_gradient): the two-phase frictional gradient.
pub fn lockhart_martinelli_xtt<T: Real>(x: T, phases: Phases<T>) -> Result<T, Error> {
    check_fraction("x", x.value(), false)?;
    let q = ((T::ONE - x) / x).powf(T::from_f64(0.9));
    let d = (phases.rho_gas() / phases.rho_liquid()).sqrt();
    let v = (phases.mu_liquid() / phases.mu_gas()).powf(T::from_f64(0.1));
    real_value(q * d * v)
}

// Validate only the value: an undefined derivative does not invalidate a finite result.
fn real_value<T: Real>(result: T) -> Result<T, Error> {
    if result.value().is_finite() {
        Ok(result)
    } else {
        Err(Error::NoValue {
            reason: "the result is not a finite value of the type",
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{
        homogeneous_density, homogeneous_void_fraction, lockhart_martinelli_xtt, mcadams_viscosity,
        slip_void_fraction,
    };
    use crate::error::Error;
    use crate::phases::Phases;

    #[test]
    fn ends_of_the_quality() {
        let p = Phases::new(958.35_f64, 0.5975, 2.82e-4, 1.227e-5).unwrap();
        assert_eq!(homogeneous_void_fraction(0.0, p).unwrap().to_bits(), 0);
        assert_eq!(
            homogeneous_void_fraction(1.0, p).unwrap().to_bits(),
            1.0_f64.to_bits()
        );
        assert_eq!(
            homogeneous_density(0.0, p).unwrap().to_bits(),
            958.35_f64.to_bits()
        );
        assert_eq!(
            mcadams_viscosity(1.0, p).unwrap().to_bits(),
            1.227e-5_f64.to_bits()
        );
        assert_eq!(lockhart_martinelli_xtt(1.0, p).unwrap().to_bits(), 0);
        assert!(matches!(
            lockhart_martinelli_xtt(0.0, p),
            Err(Error::NoValue { .. })
        ));
        assert!(matches!(
            slip_void_fraction(0.5, p, 0.0),
            Err(Error::InvalidInput { name: "slip", .. })
        ));
    }

    #[test]
    fn slip_one_is_homogeneous() {
        let p = Phases::new(1260.0_f32, 20.2, 2.4e-4, 1.1e-5).unwrap();
        for x in [0.0_f32, 1e-6, 0.1, 0.5, 0.9, 1.0] {
            assert_eq!(
                slip_void_fraction(x, p, 1.0).unwrap().to_bits(),
                homogeneous_void_fraction(x, p).unwrap().to_bits()
            );
        }
    }
}
