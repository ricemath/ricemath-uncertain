//! The properties of the two phases: the densities and the dynamic viscosities of the liquid
//! and of the gas, checked once.
//!
//! Design point C2 (`PLAN.md`): the crate takes the properties as inputs (no property
//! tables, no equation of state). [`Phases::new`] checks them, so a function that takes a
//! [`Phases`] value does not check them again.

use crate::error::{Error, check_positive};
use num_core::Real;

/// The densities and dynamic viscosities of a liquid and of its gas (or vapour) phase.
///
/// Rules (checked by [`Phases::new`], in this order): each value is finite and greater than
/// 0; `rho_gas < rho_liquid` (a gas-liquid pair below the critical point); and
/// `mu_gas <= mu_liquid`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Phases<T> {
    rho_liquid: T,
    rho_gas: T,
    mu_liquid: T,
    mu_gas: T,
}

impl<T: Real> Phases<T> {
    /// Makes the property set of the two phases from the liquid density `rho_liquid`, the
    /// gas density `rho_gas`, the liquid viscosity `mu_liquid` and the gas viscosity
    /// `mu_gas`, in one consistent set of units (for example kg/m^3 and Pa s).
    ///
    /// Checks only the underlying values and preserves all dual derivative parts.
    ///
    /// # Usage
    ///
    /// Use once to validate properties before calling flow correlations; use the
    /// accessor methods to retrieve them. All four inputs must be finite and positive,
    /// with `rho_gas < rho_liquid` and `mu_gas <= mu_liquid`.
    /// In SI, densities are kg/m³ and dynamic viscosities are Pa s.
    /// Do not pass kinematic viscosity or mix unit systems. Equal densities are
    /// rejected; equal viscosities are accepted.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] names the first nonfinite or nonpositive input, checked
    /// as `rho_liquid`, `rho_gas`, `mu_liquid`, then `mu_gas`.
    /// After those checks, it names `rho_gas` if `rho_gas >= rho_liquid`,
    /// or `mu_gas` if `mu_gas > mu_liquid`.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_fluid_twophase::{Phases, Error};
    ///
    /// fn main() -> Result<(), Error> {
    ///     let phases = Phases::new(958.35_f64, 0.5975, 2.82e-4, 1.227e-5)?;
    ///     assert_eq!(phases.rho_gas(), 0.5975);
    ///     Ok(())
    /// }
    /// ```
    ///
    /// # See also
    ///
    /// - [`Self::rho_liquid`]: retrieves the checked liquid density.
    /// - [`Self::rho_gas`]: retrieves the checked gas density.
    /// - [`Self::mu_liquid`]: retrieves the checked liquid dynamic viscosity.
    /// - [`Self::mu_gas`]: retrieves the checked gas dynamic viscosity.
    pub fn new(rho_liquid: T, rho_gas: T, mu_liquid: T, mu_gas: T) -> Result<Self, Error> {
        check_positive("rho_liquid", rho_liquid.value())?;
        check_positive("rho_gas", rho_gas.value())?;
        check_positive("mu_liquid", mu_liquid.value())?;
        check_positive("mu_gas", mu_gas.value())?;
        if rho_gas.value() >= rho_liquid.value() {
            return Err(Error::InvalidInput {
                name: "rho_gas",
                reason: "must be less than rho_liquid",
            });
        }
        if mu_gas.value() > mu_liquid.value() {
            return Err(Error::InvalidInput {
                name: "mu_gas",
                reason: "must be at most mu_liquid",
            });
        }
        Ok(Self {
            rho_liquid,
            rho_gas,
            mu_liquid,
            mu_gas,
        })
    }

    /// The liquid density.
    ///
    /// # Usage
    ///
    /// Retrieve the checked liquid density for your own calculations.
    /// The value keeps the units supplied to [`Self::new`] (kg/m³ in SI) and is
    /// finite and positive. Gas density is strictly below liquid density.
    /// Do not confuse density with specific volume.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_fluid_twophase::{Phases, Error};
    ///
    /// fn main() -> Result<(), Error> {
    ///     let phases = Phases::new(958.35_f64, 0.5975, 2.82e-4, 1.227e-5)?;
    ///     assert_eq!(phases.rho_liquid(), 958.35);
    ///     Ok(())
    /// }
    /// ```
    ///
    /// # See also
    ///
    /// - [`Self::new`]: validates all four properties.
    /// - [`Self::rho_gas`]: retrieves the gas density.
    #[must_use]
    pub fn rho_liquid(self) -> T {
        self.rho_liquid
    }

    /// The gas density.
    ///
    /// # Usage
    ///
    /// Retrieve the checked gas density for your own calculations.
    /// The value keeps the units supplied to [`Self::new`] (kg/m³ in SI) and is
    /// finite and positive. Gas density is strictly below liquid density.
    /// Do not confuse density with specific volume.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_fluid_twophase::{Phases, Error};
    ///
    /// fn main() -> Result<(), Error> {
    ///     let phases = Phases::new(958.35_f64, 0.5975, 2.82e-4, 1.227e-5)?;
    ///     assert_eq!(phases.rho_gas(), 0.5975);
    ///     Ok(())
    /// }
    /// ```
    ///
    /// # See also
    ///
    /// - [`Self::new`]: validates all four properties.
    /// - [`Self::rho_liquid`]: retrieves the liquid density.
    #[must_use]
    pub fn rho_gas(self) -> T {
        self.rho_gas
    }

    /// The liquid dynamic viscosity.
    ///
    /// # Usage
    ///
    /// Retrieve the checked liquid dynamic viscosity for your own calculations.
    /// The value keeps the units supplied to [`Self::new`] (Pa s in SI) and is
    /// finite and positive. Gas viscosity is at most liquid viscosity.
    /// This is dynamic viscosity, not kinematic viscosity.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_fluid_twophase::{Phases, Error};
    ///
    /// fn main() -> Result<(), Error> {
    ///     let phases = Phases::new(958.35_f64, 0.5975, 2.82e-4, 1.227e-5)?;
    ///     assert_eq!(phases.mu_liquid(), 2.82e-4);
    ///     Ok(())
    /// }
    /// ```
    ///
    /// # See also
    ///
    /// - [`Self::new`]: validates all four properties.
    /// - [`Self::mu_gas`]: retrieves the gas dynamic viscosity.
    #[must_use]
    pub fn mu_liquid(self) -> T {
        self.mu_liquid
    }

    /// The gas dynamic viscosity.
    ///
    /// # Usage
    ///
    /// Retrieve the checked gas dynamic viscosity for your own calculations.
    /// The value keeps the units supplied to [`Self::new`] (Pa s in SI) and is
    /// finite and positive. Gas viscosity is at most liquid viscosity.
    /// This is dynamic viscosity, not kinematic viscosity.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_fluid_twophase::{Phases, Error};
    ///
    /// fn main() -> Result<(), Error> {
    ///     let phases = Phases::new(958.35_f64, 0.5975, 2.82e-4, 1.227e-5)?;
    ///     assert_eq!(phases.mu_gas(), 1.227e-5);
    ///     Ok(())
    /// }
    /// ```
    ///
    /// # See also
    ///
    /// - [`Self::new`]: validates all four properties.
    /// - [`Self::mu_liquid`]: retrieves the liquid dynamic viscosity.
    #[must_use]
    pub fn mu_gas(self) -> T {
        self.mu_gas
    }
}

#[cfg(test)]
mod tests {
    use super::Phases;
    use crate::error::Error;

    #[test]
    fn rules_in_order() {
        let p = Phases::new(1000.0_f32, 1.0, 1e-3, 1e-3).unwrap();
        assert_eq!(p.mu_gas().to_bits(), p.mu_liquid().to_bits());
        assert_eq!(p.rho_liquid().to_bits(), 1000.0_f32.to_bits());
        assert!(matches!(
            Phases::new(f64::NAN, 1.0, -1.0, 1e-5),
            Err(Error::InvalidInput {
                name: "rho_liquid",
                ..
            })
        ));
        assert!(matches!(
            Phases::new(1000.0_f64, 1.0, 0.0, 1e-5),
            Err(Error::InvalidInput {
                name: "mu_liquid",
                ..
            })
        ));
        assert!(matches!(
            Phases::new(1000.0_f64, 1000.0, 1e-3, 1e-5),
            Err(Error::InvalidInput {
                name: "rho_gas",
                ..
            })
        ));
        assert!(matches!(
            Phases::new(1000.0_f64, 1.0, 1e-3, 2e-3),
            Err(Error::InvalidInput { name: "mu_gas", .. })
        ));
    }
}
