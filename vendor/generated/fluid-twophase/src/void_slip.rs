//! Void fraction by the slip ratios of Zivi, Chisholm and Smith, by Armand's factor and by
//! the Lockhart-Martinelli parameter.
//!
//! Row: `VOID-SLIP-CORRELATIONS`. Spec: `spec/void_slip.yaml`. Fixture rows:
//! `tests/fixtures/values.tsv` (and the `_f32` twin), the functions of the same names.
//!
//! `x` is the flow quality, finite and in `[0, 1]`. `r = rho_liquid / rho_gas` comes from a
//! [`Phases`] value. The first three return [`slip_void_fraction`] of the slip ratio `S`:
//!
//! ```text
//! Zivi:     S = r.cbrt()
//! Chisholm: S = (1 + x (r - 1)).sqrt()
//! Smith:    K = SMITH_K; q = K (1 - x); S = K + (1 - K) ((x r + q) / (x + q)).sqrt()
//! Armand:   alpha = 0.833 * homogeneous void fraction
//! Lockhart-Martinelli: alpha = 1 / (1 + 0.28 t^0.71)
//!     t = ((1 - x) / x)^0.9 (rho_gas / rho_liquid)^0.5 (mu_liquid / mu_gas)^0.1
//! ```
//!
//! Smith's form is the published ratio with the numerator and the denominator multiplied by
//! `x`, so `S = 1` and the void fraction is 0 at `x = 0` (the published form is `NaN` there).
//! In the Lockhart-Martinelli form `t` is infinite at `x = 0` and the void fraction is 0.
//! `t` is computed in the same operation order as
//! [`lockhart_martinelli_xtt`](crate::lockhart_martinelli_xtt); that function is not called
//! (it has no finite value at `x = 0`). Every coefficient is `T::from_f64` of the decimal.
//! No correlation range is checked.

use crate::basic::{homogeneous_void_fraction, slip_void_fraction};
use crate::error::{Error, check_fraction, value};
use crate::float::Float;
use crate::phases::Phases;

/// Smith's entrainment ratio `K` (the fraction of the liquid traveling with the gas).
pub const SMITH_K: f64 = 0.4;

/// The void fraction by Zivi's slip ratio `S = (rho_liquid / rho_gas).cbrt()`.
///
/// # Usage
///
/// Use Zivi for a slip ratio determined by the density ratio alone; use
/// [`chisholm_void_fraction`] for a slip ratio that also depends on quality.
/// `x` is the dimensionless gas mass fraction, finite and in `[0, 1]`, not a percentage.
/// `phases` holds finite positive densities (e.g. kg/m^3) and dynamic viscosities
/// (e.g. Pa s), with `rho_gas < rho_liquid` and `mu_gas <= mu_liquid`.
/// Use one consistent set of units; the returned gas area fraction is dimensionless.
/// No published correlation validity range is checked.
///
/// # Errors
///
/// [`Error::InvalidInput`] with name `"x"` if `x` is nonfinite or outside `[0, 1]`.
/// The delegated [`slip_void_fraction`] returns the same error with name `"slip"`
/// if the computed slip is nonfinite (e.g. the density ratio overflows).
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::{Phases, zivi_void_fraction};
/// let phases = Phases::new(8.0_f64, 1.0, 1e-3, 1e-5).unwrap();
/// // Density ratio 8 gives slip 2 at this quality.
/// assert_eq!(zivi_void_fraction(0.5, phases), Ok(0.8));
/// ```
///
/// # See also
///
/// - [`chisholm_void_fraction`]: quality-dependent slip.
/// - [`slip_void_fraction`]: supply a known slip ratio.
/// - [`homogeneous_void_fraction`]: assume equal phase velocities.
pub fn zivi_void_fraction<T: Float>(x: T, phases: Phases<T>) -> Result<T, Error> {
    check_fraction("x", x, false)?;
    let rho_liquid = phases.rho_liquid();
    let rho_gas = phases.rho_gas();
    let slip = (rho_liquid / rho_gas).cbrt();
    slip_void_fraction(x, phases, slip)
}

/// The void fraction by Chisholm's slip ratio `S = (1 + x (rho_liquid / rho_gas - 1)).sqrt()`.
///
/// # Usage
///
/// Use Chisholm for slip that depends on quality and the density ratio; use
/// [`zivi_void_fraction`] for slip determined by the density ratio alone.
/// `x` is the dimensionless gas mass fraction, finite and in `[0, 1]`, not a percentage.
/// `phases` holds finite positive densities (e.g. kg/m^3) and dynamic viscosities
/// (e.g. Pa s), with `rho_gas < rho_liquid` and `mu_gas <= mu_liquid`.
/// Use one consistent set of units; the returned gas area fraction is dimensionless.
/// No published correlation validity range is checked.
///
/// # Errors
///
/// [`Error::InvalidInput`] with name `"x"` if `x` is nonfinite or outside `[0, 1]`.
/// The delegated [`slip_void_fraction`] returns the same error with name `"slip"`
/// if the computed slip is nonfinite (e.g. the density ratio overflows).
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::{Phases, chisholm_void_fraction};
/// let phases = Phases::new(7.0_f64, 1.0, 1e-3, 1e-5).unwrap();
/// // At x = 0.5 the slip is sqrt(1 + 0.5 * 6) = 2.
/// assert_eq!(chisholm_void_fraction(0.5, phases), Ok(3.5 / 4.5));
/// ```
///
/// # See also
///
/// - [`zivi_void_fraction`]: density-only slip.
/// - [`smith_void_fraction`]: slip with liquid entrainment.
/// - [`slip_void_fraction`]: supply a known slip ratio.
pub fn chisholm_void_fraction<T: Float>(x: T, phases: Phases<T>) -> Result<T, Error> {
    check_fraction("x", x, false)?;
    let rho_liquid = phases.rho_liquid();
    let rho_gas = phases.rho_gas();
    let slip = (T::ONE + x * (rho_liquid / rho_gas - T::ONE)).sqrt();
    slip_void_fraction(x, phases, slip)
}

/// The void fraction by Smith's slip ratio with [`SMITH_K`]:
/// `q = K (1 - x)`, `S = K + (1 - K) ((x r + q) / (x + q)).sqrt()`, `r = rho_liquid / rho_gas`.
///
/// # Usage
///
/// Use Smith for slip with liquid entrainment fixed by [`SMITH_K`]; use
/// [`slip_void_fraction`] for a known slip ratio. The stable form accepts `x = 0`.
/// `x` is the dimensionless gas mass fraction, finite and in `[0, 1]`, not a percentage.
/// `phases` holds finite positive densities (e.g. kg/m^3) and dynamic viscosities
/// (e.g. Pa s), with `rho_gas < rho_liquid` and `mu_gas <= mu_liquid`.
/// Use one consistent set of units; the returned gas area fraction is dimensionless.
/// No published correlation validity range is checked.
///
/// # Errors
///
/// [`Error::InvalidInput`] with name `"x"` if `x` is nonfinite or outside `[0, 1]`.
/// The delegated [`slip_void_fraction`] returns the same error with name `"slip"`
/// if the computed slip is nonfinite (e.g. the density ratio overflows).
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::{Phases, smith_void_fraction};
/// let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1e-5).unwrap();
/// assert_eq!(smith_void_fraction(0.0, phases), Ok(0.0));
/// assert_eq!(smith_void_fraction(1.0, phases), Ok(1.0));
/// ```
///
/// # See also
///
/// - [`chisholm_void_fraction`]: quality-dependent slip without Smith's entrainment term.
/// - [`zivi_void_fraction`]: density-only slip.
/// - [`slip_void_fraction`]: supply a known slip ratio.
pub fn smith_void_fraction<T: Float>(x: T, phases: Phases<T>) -> Result<T, Error> {
    check_fraction("x", x, false)?;
    let rho_liquid = phases.rho_liquid();
    let rho_gas = phases.rho_gas();
    let r = rho_liquid / rho_gas;
    let k = T::from_f64(SMITH_K);
    let q = k * (T::ONE - x);
    let slip = k + (T::ONE - k) * ((x * r + q) / (x + q)).sqrt();
    slip_void_fraction(x, phases, slip)
}

/// The void fraction by Armand's factor: `0.833` times the homogeneous void fraction.
///
/// # Usage
///
/// Use Armand for a fixed correction to [`homogeneous_void_fraction`]; use that
/// function for equal phase velocities. At `x = 1` Armand returns `0.833`, not 1.
/// `x` is the dimensionless gas mass fraction, finite and in `[0, 1]`, not a percentage.
/// `phases` holds finite positive densities (e.g. kg/m^3) and dynamic viscosities
/// (e.g. Pa s), with `rho_gas < rho_liquid` and `mu_gas <= mu_liquid`.
/// Use one consistent set of units; the returned gas area fraction is dimensionless.
/// No published correlation validity range is checked.
///
/// # Errors
///
/// [`Error::InvalidInput`] with name `"x"` if `x` is nonfinite or outside `[0, 1]`.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::{Phases, armand_void_fraction};
/// let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1e-5).unwrap();
/// assert_eq!(armand_void_fraction(0.0, phases), Ok(0.0));
/// assert_eq!(armand_void_fraction(1.0, phases), Ok(0.833));
/// ```
///
/// # See also
///
/// - [`homogeneous_void_fraction`]: the unscaled equal-velocity model.
/// - [`zivi_void_fraction`]: density-dependent slip instead of a fixed factor.
/// - [`smith_void_fraction`]: quality-dependent slip with liquid entrainment.
pub fn armand_void_fraction<T: Float>(x: T, phases: Phases<T>) -> Result<T, Error> {
    check_fraction("x", x, false)?;
    let alpha = homogeneous_void_fraction(x, phases)?;
    Ok(T::from_f64(0.833) * alpha)
}

/// The void fraction from the Lockhart-Martinelli parameter:
/// `alpha = 1 / (1 + 0.28 t.powf(0.71))`, with
/// `t = ((1 - x) / x).powf(0.9) (rho_gas / rho_liquid).sqrt() (mu_liquid / mu_gas).powf(0.1)`.
///
/// # Usage
///
/// Use this for void fraction from turbulent-turbulent `Xtt`; use
/// [`crate::lockhart_martinelli_xtt`] for the parameter itself, which fails at `x = 0`.
/// `x` is the dimensionless gas mass fraction, finite and in `[0, 1]`, not a percentage.
/// `phases` holds finite positive densities (e.g. kg/m^3) and dynamic viscosities
/// (e.g. Pa s), with `rho_gas < rho_liquid` and `mu_gas <= mu_liquid`.
/// Use one consistent set of units; the returned gas area fraction is dimensionless.
/// No published correlation validity range is checked.
///
/// # Errors
///
/// [`Error::InvalidInput`] with name `"x"` if `x` is nonfinite or outside `[0, 1]`.
/// Unlike [`crate::lockhart_martinelli_xtt`], this function does not return
/// [`Error::NoValue`] at `x = 0`: an infinite `t` gives a void fraction of 0.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::{Phases, lockhart_martinelli_void_fraction};
/// let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1e-5).unwrap();
/// assert_eq!(lockhart_martinelli_void_fraction(0.0, phases), Ok(0.0));
/// assert_eq!(lockhart_martinelli_void_fraction(1.0, phases), Ok(1.0));
/// ```
///
/// # See also
///
/// - [`lockhart_martinelli_xtt`](crate::lockhart_martinelli_xtt): the parameter itself.
/// - [`zivi_void_fraction`]: density-only slip, without a viscosity dependence.
/// - [`homogeneous_void_fraction`]: assume equal phase velocities.
pub fn lockhart_martinelli_void_fraction<T: Float>(x: T, phases: Phases<T>) -> Result<T, Error> {
    check_fraction("x", x, false)?;
    let rho_liquid = phases.rho_liquid();
    let rho_gas = phases.rho_gas();
    let mu_liquid = phases.mu_liquid();
    let mu_gas = phases.mu_gas();
    let t = ((T::ONE - x) / x).powf(T::from_f64(0.9))
        * (rho_gas / rho_liquid).sqrt()
        * (mu_liquid / mu_gas).powf(T::from_f64(0.1));
    Ok(T::ONE / (T::ONE + T::from_f64(0.28) * (t).powf(T::from_f64(0.71))))
}

/// The void fraction by Fauske's slip ratio `S = (rho_liquid / rho_gas).sqrt()`.
///
/// # Usage
///
/// Use Fauske for a slip ratio set by the square root of the density ratio; use
/// [`zivi_void_fraction`] for the cube root.
/// `x` is the dimensionless gas mass fraction, finite and in `[0, 1]`, not a percentage.
/// `phases` holds finite positive densities (e.g. kg/m^3) and dynamic viscosities
/// (e.g. Pa s), with `rho_gas < rho_liquid` and `mu_gas <= mu_liquid`.
/// The returned gas area fraction is dimensionless. No correlation range is checked.
///
/// # Errors
///
/// [`Error::InvalidInput`] with name `"x"` if `x` is nonfinite or outside `[0, 1]`.
/// The delegated [`slip_void_fraction`] returns the same error with name `"slip"`
/// if the computed slip is nonfinite (e.g. the density ratio overflows).
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::{Phases, void_slip::fauske_void_fraction};
/// let phases = Phases::new(4.0_f64, 1.0, 1e-3, 1e-5).unwrap();
/// // Density ratio 4 gives slip 2: alpha = 0.5 / (0.5 + 2 * 0.5 / 4) = 2 / 3.
/// assert_eq!(fauske_void_fraction(0.5, phases), Ok(0.5 * 4.0 / (0.5 * 4.0 + 2.0 * 0.5)));
/// ```
///
/// # See also
///
/// - [`zivi_void_fraction`]: cube-root slip.
/// - [`slip_void_fraction`]: supply a known slip ratio.
pub fn fauske_void_fraction<T: Float>(x: T, phases: Phases<T>) -> Result<T, Error> {
    check_fraction("x", x, false)?;
    let slip = (phases.rho_liquid() / phases.rho_gas()).sqrt();
    slip_void_fraction(x, phases, slip)
}

/// The void fraction of Huq and Loth:
/// `alpha = 1 - 2 (1 - x)^2 / (1 - 2 x + (1 + 4 x (1 - x) (r - 1)).sqrt())`, `r = rho_liquid / rho_gas`.
///
/// # Usage
///
/// Use this for a void fraction from quality and the density ratio only.
/// The quoted form is `0 / 0` at `x = 1` and loses all digits for a small `x`, so the code
/// evaluates the equal form with `s = (1 + 4 x (1 - x) (r - 1)).sqrt()`:
/// `alpha = (2 r - 1 + s) x (4 (1 - x) (r - 1) / (s + 1) + 2) / (2 r (s + 1))`. It is 0 at `x = 0` and 1 at `x = 1`.
/// `x` is the dimensionless gas mass fraction, finite and in `[0, 1]`, not a percentage.
/// `phases` holds finite positive densities and viscosities (the viscosities are not used),
/// with `rho_gas < rho_liquid` and `mu_gas <= mu_liquid`. No correlation range is checked.
///
/// # Errors
///
/// [`Error::InvalidInput`] with name `"x"` if `x` is nonfinite or outside `[0, 1]`.
/// [`Error::NoValue`] (from `value`) if the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::{Phases, void_slip::huq_loth_void_fraction};
/// let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1e-5).unwrap();
/// assert_eq!(huq_loth_void_fraction(0.0, phases), Ok(0.0));
/// assert_eq!(huq_loth_void_fraction(1.0, phases), Ok(1.0));
/// ```
///
/// # See also
///
/// - [`fauske_void_fraction`]: slip form from the density ratio.
/// - [`baroczy_void_fraction`]: a form that uses the viscosities.
pub fn huq_loth_void_fraction<T: Float>(x: T, phases: Phases<T>) -> Result<T, Error> {
    check_fraction("x", x, false)?;
    let r = phases.rho_liquid() / phases.rho_gas();
    let two = T::from_f64(2.0);
    let s = (T::ONE + T::from_f64(4.0) * x * (T::ONE - x) * (r - T::ONE)).sqrt();
    let lift = T::from_f64(4.0) * (T::ONE - x) * (r - T::ONE) / (s + T::ONE) + two;
    let alpha = (two * r - T::ONE + s) * x * lift / (two * r * (s + T::ONE));
    value(alpha)
}

/// The void fraction of Baroczy:
/// `alpha = 1 / (1 + ((1 - x) / x)^0.74 (rho_gas / rho_liquid)^0.65 (mu_liquid / mu_gas)^0.13)`.
///
/// # Usage
///
/// Use this for a void fraction from quality, densities and viscosities.
/// At `x = 0` the base is infinite and the void fraction is 0; at `x = 1` it is 1.
/// `x` is the dimensionless gas mass fraction, finite and in `[0, 1]`, not a percentage.
/// `phases` holds finite positive densities and dynamic viscosities, with
/// `rho_gas < rho_liquid` and `mu_gas <= mu_liquid`. No correlation range is checked.
///
/// # Errors
///
/// [`Error::InvalidInput`] with name `"x"` if `x` is nonfinite or outside `[0, 1]`.
/// [`Error::NoValue`] (from `value`) if the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::{Phases, void_slip::baroczy_void_fraction};
/// let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1e-5).unwrap();
/// assert_eq!(baroczy_void_fraction(0.0, phases), Ok(0.0));
/// assert_eq!(baroczy_void_fraction(1.0, phases), Ok(1.0));
/// ```
///
/// # See also
///
/// - [`lockhart_martinelli_void_fraction`]: the same layout with other exponents.
/// - [`huq_loth_void_fraction`]: density ratio only.
pub fn baroczy_void_fraction<T: Float>(x: T, phases: Phases<T>) -> Result<T, Error> {
    check_fraction("x", x, false)?;
    let t = ((T::ONE - x) / x).powf(T::from_f64(0.74))
        * (phases.rho_gas() / phases.rho_liquid()).powf(T::from_f64(0.65))
        * (phases.mu_liquid() / phases.mu_gas()).powf(T::from_f64(0.13));
    value(T::ONE / (T::ONE + t))
}
