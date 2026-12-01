#![expect(
    clippy::indexing_slicing,
    reason = "lint standard v1 baseline: refactory clears it"
)]
use alloc::{vec, vec::Vec};
use core::fmt;
use core::ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Sub, SubAssign};
use core::sync::atomic::{AtomicU64, Ordering};

static NEXT_ID: AtomicU64 = AtomicU64::new(0);

/// Identity of an independent input. Cloning a value preserves its identities.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct VarId(u64);

/// An invalid uncertainty or covariance specification.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum UncertainError {
    /// A standard deviation was negative or NaN.
    InvalidStdDev,
    /// The covariance matrix dimensions do not match the nominal values.
    DimensionMismatch,
    /// A covariance matrix entry is not finite.
    NonFiniteCovariance,
    /// The covariance matrix is not symmetric within the documented tolerance.
    NotSymmetric,
    /// The covariance matrix is not positive semidefinite within tolerance.
    NotPositiveSemidefinite,
    /// All independent input identities have been used.
    VarIdExhausted,
}

impl fmt::Display for UncertainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::InvalidStdDev => "standard deviation must be nonnegative and not NaN",
            Self::DimensionMismatch => "covariance dimensions do not match nominal values",
            Self::NonFiniteCovariance => "covariance entries must be finite",
            Self::NotSymmetric => "covariance matrix is not symmetric",
            Self::NotPositiveSemidefinite => "covariance matrix is not positive semidefinite",
            Self::VarIdExhausted => "independent input identities exhausted",
        })
    }
}

#[cfg(feature = "std")]
impl core::error::Error for UncertainError {}

/// A nominal value and first derivatives with respect to independent inputs.
///
/// Derivatives are sorted by input identity. Each input's standard deviation is
/// carried with the value; no global registry is used. Arithmetic propagates
/// uncertainty to first order and cloning preserves correlations.
#[derive(Clone, Debug)]
pub struct Uncertain {
    nominal: f64,
    derivatives: Vec<(VarId, f64)>,
    std_devs: Vec<f64>,
}

impl Uncertain {
    /// Creates an independent input.
    ///
    /// # Usage
    /// Use for a measured `f64` value with an independent uncertainty source.
    /// `nominal` and `std_dev` use the same physical units; `std_dev` is a
    /// nonnegative standard deviation, not a variance or percentage. NaN deviations
    /// are invalid; positive infinity and signed zero are accepted. The nominal is
    /// unrestricted, including nonfinite values. Clone an existing value to preserve
    /// its correlations; use [`Self::exact`] for a constant or
    /// [`correlated_values`] for correlated inputs. For `f32`, use [`crate::UncertainN`].
    ///
    /// # Errors
    /// A NaN or negative deviation returns `Err(UncertainError::InvalidStdDev)`; `-0.0` returns `Ok`.
    /// Exhausted input identities return `Err(UncertainError::VarIdExhausted)`.
    ///
    /// # Examples
    /// ```
    /// use ricemath_uncertain::{Uncertain, UncertainError};
    ///
    /// fn main() -> Result<(), UncertainError> {
    ///     let length = Uncertain::new(2.0, 0.125)?; // metres
    ///     assert_eq!(length.nominal(), 2.0);
    ///     assert_eq!(length.std_dev(), 0.125);
    ///     assert_eq!((&length - &length).std_dev(), 0.0);
    ///     Ok(())
    /// }
    /// ```
    ///
    /// # See also
    /// [`Self::exact`] creates a constant; [`correlated_values`] accepts a covariance
    /// matrix; [`crate::UncertainN::input`] uses fixed storage and supports `f32`.
    pub fn new(nominal: f64, std_dev: f64) -> Result<Self, UncertainError> {
        if std_dev.is_nan() || std_dev < 0.0 {
            return Err(UncertainError::InvalidStdDev);
        }
        let mut id = NEXT_ID.load(Ordering::Relaxed);
        loop {
            let next = id.checked_add(1).ok_or(UncertainError::VarIdExhausted)?;
            match NEXT_ID.compare_exchange_weak(id, next, Ordering::Relaxed, Ordering::Relaxed) {
                Ok(_) => break,
                Err(current) => id = current,
            }
        }
        Ok(Self {
            nominal,
            derivatives: vec![(VarId(id), 1.0)],
            std_devs: vec![std_dev],
        })
    }

    /// Creates a value with no uncertain inputs.
    ///
    /// # Usage
    /// Use for a constant with no uncertain inputs, in any consistent physical units.
    /// `value` accepts any `f64`, including infinities and NaN. Its uncertainty is zero,
    /// even after a math operation with an undefined derivative; this does not make
    /// its nominal value finite. Use [`Self::new`] for a measured value, even when
    /// its supplied standard deviation is zero, if an input identity is needed.
    ///
    /// # Examples
    /// ```
    /// use ricemath_uncertain::Uncertain;
    ///
    /// let metres_per_centimetre = Uncertain::exact(0.01);
    /// assert_eq!(metres_per_centimetre.nominal(), 0.01);
    /// assert_eq!(metres_per_centimetre.std_dev(), 0.0);
    /// assert_eq!(metres_per_centimetre.derivatives().len(), 0);
    /// ```
    ///
    /// # See also
    /// [`Self::new`] creates an independent input; [`Self::derivatives`] exposes input
    /// identities; [`crate::UncertainN::exact`] uses fixed storage.
    #[must_use]
    pub fn exact(value: f64) -> Self {
        Self {
            nominal: value,
            derivatives: Vec::new(),
            std_devs: Vec::new(),
        }
    }

    /// Returns the nominal value.
    ///
    /// # Usage
    /// Use to read the central `f64` value in the units of this quantity.
    /// There is no domain restriction: arithmetic may have produced infinity or NaN.
    /// This accessor does not report uncertainty; read [`Self::std_dev`] as well
    /// when presenting a measurement. A finite nominal alone does not guarantee a
    /// finite uncertainty at a singular derivative.
    ///
    /// # Examples
    /// ```
    /// use ricemath_uncertain::Uncertain;
    ///
    /// let length = Uncertain::new(2.0, 0.125).unwrap(); // metres
    /// let doubled = &length * 2.0;
    /// assert_eq!(doubled.nominal(), 4.0);
    /// assert_eq!(doubled.std_dev(), 0.25);
    /// ```
    ///
    /// # See also
    /// [`Self::std_dev`] reports uncertainty in the same units; [`Self::variance`]
    /// reports squared units; [`crate::UncertainN::nominal`] reads the fixed-size type.
    #[must_use]
    pub fn nominal(&self) -> f64 {
        self.nominal
    }

    /// Returns the standard deviation, using a scaled norm to avoid overflow.
    ///
    /// # Usage
    /// Use to report first-order uncertainty in the same units as [`Self::nominal`].
    /// There is no input domain restriction. Exact values return zero; undefined
    /// input derivatives produce NaN, even for a zero input deviation. Infinite
    /// contributions can produce infinity. Do not interpret this as a variance or
    /// as a check that a nonlinear approximation is accurate. Prefer it to taking
    /// the square root of [`Self::variance`] when squared contributions overflow.
    ///
    /// # Examples
    /// ```
    /// use ricemath_uncertain::Uncertain;
    ///
    /// let length = Uncertain::new(2.0, 0.125).unwrap(); // metres
    /// assert_eq!((&length * 2.0).std_dev(), 0.25);
    /// assert_eq!((&length - &length).std_dev(), 0.0);
    /// ```
    ///
    /// # See also
    /// [`Self::variance`] returns squared uncertainty; [`covariance`] compares two
    /// values; [`Self::nominal`] returns the central value.
    #[must_use]
    pub fn std_dev(&self) -> f64 {
        self.derivatives
            .iter()
            .zip(&self.std_devs)
            .fold(0.0, |norm, ((_, d), s)| {
                let term = d * s;
                // Preserve undefined derivatives even if another term is infinite.
                if norm.is_nan() || term.is_nan() {
                    f64::NAN
                } else {
                    crate::math::hypot(norm, term)
                }
            })
    }

    /// Returns the variance of the linear approximation.
    ///
    /// # Usage
    /// Use for the variance of any propagated `f64` quantity, in squared units of
    /// [`Self::nominal`]. It equals the covariance of the value with itself.
    /// Exact values return zero; undefined derivatives can produce NaN, and squared
    /// contributions can overflow to infinity. Use [`Self::std_dev`] for uncertainty
    /// in the original units and its scaled norm when squares would overflow.
    ///
    /// # Examples
    /// ```
    /// use ricemath_uncertain::Uncertain;
    ///
    /// let length = Uncertain::new(2.0, 0.5).unwrap(); // metres
    /// assert_eq!(length.variance(), 0.25); // square metres
    /// assert_eq!((&length - &length).variance(), 0.0);
    /// ```
    ///
    /// # See also
    /// [`Self::std_dev`] returns a scaled norm in original units; [`covariance`]
    /// compares two quantities; [`covariance_matrix`] handles several quantities.
    #[must_use]
    pub fn variance(&self) -> f64 {
        covariance(self, self)
    }

    /// Iterates over `(input identity, derivative)` in increasing identity order.
    ///
    /// # Usage
    /// Use to inspect sensitivity to the original independent inputs of any value.
    /// Each derivative has units of this quantity divided by that input's units;
    /// it is not an uncertainty contribution until multiplied by the input deviation.
    /// Identities are sorted, exact values have no entries, and zero derivatives
    /// are discarded by propagation. Clones share identities; separate calls to
    /// [`Self::new`] do not. Undefined derivatives may be NaN.
    ///
    /// # Examples
    /// ```
    /// use ricemath_uncertain::Uncertain;
    ///
    /// let length = Uncertain::new(2.0, 0.125).unwrap();
    /// let doubled = &length * 2.0;
    /// let (id, slope) = doubled.derivatives().next().unwrap();
    /// assert_eq!(Some(id), length.derivatives().next().map(|(id, _)| id));
    /// assert_eq!(slope, 2.0);
    /// ```
    ///
    /// # See also
    /// [`Self::std_dev`] combines sensitivities into uncertainty; [`covariance`]
    /// uses shared identities; [`Self::exact`] creates a value without derivatives.
    pub fn derivatives(&self) -> impl ExactSizeIterator<Item = (VarId, f64)> + '_ {
        self.derivatives.iter().copied()
    }

    /// Returns `exp(self)` with first-order uncertainty propagation.
    /// Undefined real derivatives propagate NaN; see `docs/derivatives.md`.
    ///
    /// # Usage
    /// Use for natural exponential growth from a dimensionless `f64` input and
    /// standard deviation. Every finite real input has a defined derivative;
    /// overflow, underflow, infinity, and NaN follow libm and binary64 arithmetic.
    /// The result is dimensionless. Use [`Self::exp_m1`] for the change from unity
    /// near zero to avoid cancellation; use [`Self::exp2`] for base-two growth.
    /// Do not exponentiate a dimensional measurement without first forming a ratio.
    ///
    /// # Examples
    /// ```
    /// use ricemath_uncertain::Uncertain;
    ///
    /// let log_ratio = Uncertain::new(0.0, 0.125).unwrap();
    /// let ratio = Uncertain::exp(&log_ratio);
    /// assert_eq!(ratio.nominal(), 1.0);
    /// assert_eq!(ratio.std_dev(), 0.125);
    /// ```
    ///
    /// # See also
    /// [`Self::ln`] is the inverse; [`Self::exp_m1`] computes the change from unity;
    /// [`Self::exp2`] uses base two.
    #[must_use]
    pub fn exp(&self) -> Self {
        let (value, derivative) = crate::math::d_exp(self.nominal);
        self.unary(value, derivative)
    }

    /// Returns `exp2(self)` with first-order uncertainty propagation.
    /// Undefined real derivatives propagate NaN; see `docs/derivatives.md`.
    ///
    /// # Usage
    /// Use for base-two growth from a dimensionless `f64` exponent and deviation.
    /// Every finite real input has a defined derivative; overflow, underflow,
    /// infinity, and NaN follow libm and binary64 arithmetic. The result is
    /// dimensionless. Use [`Self::exp`] for natural exponential growth.
    /// Do not confuse a base-two exponent with a natural logarithm.
    ///
    /// # Examples
    /// ```
    /// use ricemath_uncertain::Uncertain;
    ///
    /// let doublings = Uncertain::new(3.0, 0.125).unwrap();
    /// let ratio = Uncertain::exp2(&doublings);
    /// assert_eq!(ratio.nominal(), 8.0);
    /// assert!(ratio.std_dev() > 0.0);
    /// ```
    ///
    /// # See also
    /// [`Self::log2`] is the inverse; [`Self::exp`] uses the natural base;
    /// [`Self::powf`] raises a value to a constant exponent.
    #[must_use]
    pub fn exp2(&self) -> Self {
        let (value, derivative) = crate::math::d_exp2(self.nominal);
        self.unary(value, derivative)
    }

    /// Returns `exp_m1(self)` with first-order uncertainty propagation.
    /// Undefined real derivatives propagate NaN; see `docs/derivatives.md`.
    ///
    /// # Usage
    /// Use for `exp(x) - 1` from a dimensionless `f64` input and deviation,
    /// especially near zero where subtracting one from [`Self::exp`] loses precision.
    /// Every finite real input has a defined derivative; nonfinite results,
    /// overflow, and underflow follow libm and binary64 arithmetic.
    /// The result is a dimensionless change; use [`Self::exp`] for the full ratio.
    /// Do not supply a percentage without converting it to a dimensionless fraction.
    ///
    /// # Examples
    /// ```
    /// use ricemath_uncertain::Uncertain;
    ///
    /// let log_growth = Uncertain::new(0.001, 0.0001).unwrap();
    /// let fractional_growth = Uncertain::exp_m1(&log_growth);
    /// assert!(fractional_growth.nominal() > 0.001);
    /// assert!(fractional_growth.nominal() < 0.002);
    /// assert!(fractional_growth.std_dev() > 0.0);
    /// ```
    ///
    /// # See also
    /// [`Self::ln_1p`] is the inverse; [`Self::exp`] returns the full exponential;
    /// [`Self::exp2`] uses base two.
    #[must_use]
    pub fn exp_m1(&self) -> Self {
        let (value, derivative) = crate::math::d_exp_m1(self.nominal);
        self.unary(value, derivative)
    }

    /// Returns `ln(self)` with first-order uncertainty propagation.
    /// Undefined real derivatives propagate NaN; see `docs/derivatives.md`.
    ///
    /// # Usage
    /// Use for the natural logarithm of a dimensionless positive `f64` ratio.
    /// Its deviation must be in the same dimensionless units. At a nominal value
    /// at or below zero the derivative is undefined, giving NaN uncertainty when
    /// inputs are tracked; the nominal follows libm. Exact values keep zero uncertainty.
    /// Use [`Self::ln_1p`] for a small fractional change without first adding one.
    /// Do not take the logarithm of a dimensional measurement without a reference.
    ///
    /// # Examples
    /// ```
    /// use ricemath_uncertain::Uncertain;
    ///
    /// let ratio = Uncertain::new(2.0, 0.125).unwrap();
    /// let log_ratio = Uncertain::ln(&ratio);
    /// assert_eq!(log_ratio.std_dev(), 0.0625);
    /// assert!((Uncertain::exp(&log_ratio).nominal() - ratio.nominal()).abs() < 1e-12);
    /// ```
    ///
    /// # See also
    /// [`Self::exp`] is the inverse; [`Self::ln_1p`] preserves precision near unity;
    /// [`Self::log10`] uses base ten; [`Self::log2`] uses base two.
    #[must_use]
    pub fn ln(&self) -> Self {
        let (value, derivative) = crate::math::d_ln(self.nominal);
        self.unary(value, derivative)
    }

    /// Returns `ln_1p(self)` with first-order uncertainty propagation.
    /// Undefined real derivatives propagate NaN; see `docs/derivatives.md`.
    ///
    /// # Usage
    /// Use for `ln(1 + x)` of a dimensionless fractional change `x > -1`, with
    /// its deviation in the same units. It avoids losing small changes when adding
    /// one before [`Self::ln`]. At `x <= -1` the derivative is undefined, giving
    /// NaN uncertainty when inputs are tracked; the nominal follows libm.
    /// Exact values keep zero uncertainty. Supply the change, not the full ratio;
    /// use [`Self::ln`] for a ratio already formed.
    ///
    /// # Examples
    /// ```
    /// use ricemath_uncertain::Uncertain;
    ///
    /// let fractional_growth = Uncertain::new(0.25, 0.125).unwrap();
    /// let log_growth = Uncertain::ln_1p(&fractional_growth);
    /// assert!((log_growth.std_dev() - 0.1).abs() < 1e-12);
    /// assert!((Uncertain::exp_m1(&log_growth).nominal() - 0.25).abs() < 1e-12);
    /// ```
    ///
    /// # See also
    /// [`Self::exp_m1`] is the inverse; [`Self::ln`] accepts the full ratio;
    /// [`Self::log10`] uses base ten.
    #[must_use]
    pub fn ln_1p(&self) -> Self {
        let (value, derivative) = crate::math::d_ln_1p(self.nominal);
        self.unary(value, derivative)
    }

    /// Returns `log10(self)` with first-order uncertainty propagation.
    /// Undefined real derivatives propagate NaN; see `docs/derivatives.md`.
    ///
    /// # Usage
    /// Use for a base-ten logarithm of a dimensionless positive `f64` ratio,
    /// with its deviation in the same units. At a nominal value at or below zero
    /// the derivative is undefined, giving NaN uncertainty when inputs are tracked;
    /// the nominal follows libm. Exact values keep zero uncertainty.
    /// Use [`Self::ln`] for natural logarithms. Normalize dimensional measurements
    /// by a reference first; a logarithm alone does not include a decibel scale factor.
    ///
    /// # Examples
    /// ```
    /// use ricemath_uncertain::Uncertain;
    ///
    /// let intensity_ratio = Uncertain::new(100.0, 1.0).unwrap();
    /// let decades = Uncertain::log10(&intensity_ratio);
    /// assert!((decades.nominal() - 2.0).abs() < 1e-12);
    /// assert!(decades.std_dev() > 0.0);
    /// ```
    ///
    /// # See also
    /// [`Self::ln`] uses the natural base; [`Self::log2`] uses base two;
    /// [`Self::log`] accepts a constant base.
    #[must_use]
    pub fn log10(&self) -> Self {
        let (value, derivative) = crate::math::d_log10(self.nominal);
        self.unary(value, derivative)
    }

    /// Returns `log2(self)` with first-order uncertainty propagation.
    /// Undefined real derivatives propagate NaN; see `docs/derivatives.md`.
    ///
    /// # Usage
    /// Use for a base-two logarithm of a dimensionless positive `f64` ratio,
    /// with its deviation in the same units. At a nominal value at or below zero
    /// the derivative is undefined, giving NaN uncertainty when inputs are tracked;
    /// the nominal follows libm. Exact values keep zero uncertainty.
    /// Use [`Self::ln`] for natural logarithms. Do not confuse the result in
    /// base-two units with a natural logarithm or pass a dimensional measurement.
    ///
    /// # Examples
    /// ```
    /// use ricemath_uncertain::Uncertain;
    ///
    /// let ratio = Uncertain::new(8.0, 0.125).unwrap();
    /// let doublings = Uncertain::log2(&ratio);
    /// assert_eq!(doublings.nominal(), 3.0);
    /// assert!(doublings.std_dev() > 0.0);
    /// ```
    ///
    /// # See also
    /// [`Self::exp2`] is the inverse; [`Self::ln`] uses the natural base;
    /// [`Self::log10`] uses base ten; [`Self::log`] accepts a constant base.
    #[must_use]
    pub fn log2(&self) -> Self {
        let (value, derivative) = crate::math::d_log2(self.nominal);
        self.unary(value, derivative)
    }

    /// Returns `sqrt(self)` with first-order uncertainty propagation.
    /// Undefined real derivatives propagate NaN; see `docs/derivatives.md`.
    ///
    /// # Usage
    /// Use for the square root of a positive `f64` quantity, with input deviation
    /// in the same units as the input. Output units are the square root of input
    /// units, for example metres from square metres. At zero or a negative nominal
    /// the derivative is undefined, giving NaN uncertainty when inputs are tracked;
    /// the nominal follows libm. Exact values keep zero uncertainty.
    /// Do not assume a zero nominal has zero uncertainty; near zero the linear
    /// approximation can be poor. Use [`Self::hypot`] for a norm of two quantities.
    ///
    /// # Examples
    /// ```
    /// use ricemath_uncertain::Uncertain;
    ///
    /// let area = Uncertain::new(4.0, 0.5).unwrap(); // square metres
    /// let side = Uncertain::sqrt(&area);
    /// assert_eq!(side.nominal(), 2.0); // metres
    /// assert_eq!(side.std_dev(), 0.125);
    /// ```
    ///
    /// # See also
    /// [`Self::powf`] accepts other constant powers; [`Self::cbrt`] handles cube
    /// roots including negative values; [`Self::hypot`] computes a two-value norm.
    #[must_use]
    pub fn sqrt(&self) -> Self {
        let (value, derivative) = crate::math::d_sqrt(self.nominal);
        self.unary(value, derivative)
    }

    /// Returns `cbrt(self)` with first-order uncertainty propagation.
    /// Undefined real derivatives propagate NaN; see `docs/derivatives.md`.
    #[must_use]
    pub fn cbrt(&self) -> Self {
        let (value, derivative) = crate::math::d_cbrt(self.nominal);
        self.unary(value, derivative)
    }

    /// Returns `sin(self)` with first-order uncertainty propagation.
    /// Undefined real derivatives propagate NaN; see `docs/derivatives.md`.
    #[must_use]
    pub fn sin(&self) -> Self {
        let (value, derivative) = crate::math::d_sin(self.nominal);
        self.unary(value, derivative)
    }

    /// Returns `cos(self)` with first-order uncertainty propagation.
    /// Undefined real derivatives propagate NaN; see `docs/derivatives.md`.
    #[must_use]
    pub fn cos(&self) -> Self {
        let (value, derivative) = crate::math::d_cos(self.nominal);
        self.unary(value, derivative)
    }

    /// Returns `tan(self)` with first-order uncertainty propagation.
    /// Undefined real derivatives propagate NaN; see `docs/derivatives.md`.
    #[must_use]
    pub fn tan(&self) -> Self {
        let (value, derivative) = crate::math::d_tan(self.nominal);
        self.unary(value, derivative)
    }

    /// Returns `asin(self)` with first-order uncertainty propagation.
    /// Undefined real derivatives propagate NaN; see `docs/derivatives.md`.
    #[must_use]
    pub fn asin(&self) -> Self {
        let (value, derivative) = crate::math::d_asin(self.nominal);
        self.unary(value, derivative)
    }

    /// Returns `acos(self)` with first-order uncertainty propagation.
    /// Undefined real derivatives propagate NaN; see `docs/derivatives.md`.
    #[must_use]
    pub fn acos(&self) -> Self {
        let (value, derivative) = crate::math::d_acos(self.nominal);
        self.unary(value, derivative)
    }

    /// Returns `atan(self)` with first-order uncertainty propagation.
    /// Undefined real derivatives propagate NaN; see `docs/derivatives.md`.
    #[must_use]
    pub fn atan(&self) -> Self {
        let (value, derivative) = crate::math::d_atan(self.nominal);
        self.unary(value, derivative)
    }

    /// Returns `sinh(self)` with first-order uncertainty propagation.
    /// Undefined real derivatives propagate NaN; see `docs/derivatives.md`.
    #[must_use]
    pub fn sinh(&self) -> Self {
        let (value, derivative) = crate::math::d_sinh(self.nominal);
        self.unary(value, derivative)
    }

    /// Returns `cosh(self)` with first-order uncertainty propagation.
    /// Undefined real derivatives propagate NaN; see `docs/derivatives.md`.
    #[must_use]
    pub fn cosh(&self) -> Self {
        let (value, derivative) = crate::math::d_cosh(self.nominal);
        self.unary(value, derivative)
    }

    /// Returns `tanh(self)` with first-order uncertainty propagation.
    /// Undefined real derivatives propagate NaN; see `docs/derivatives.md`.
    #[must_use]
    pub fn tanh(&self) -> Self {
        let (value, derivative) = crate::math::d_tanh(self.nominal);
        self.unary(value, derivative)
    }

    /// Returns `asinh(self)` with first-order uncertainty propagation.
    /// Undefined real derivatives propagate NaN; see `docs/derivatives.md`.
    #[must_use]
    pub fn asinh(&self) -> Self {
        let (value, derivative) = crate::math::d_asinh(self.nominal);
        self.unary(value, derivative)
    }

    /// Returns `acosh(self)` with first-order uncertainty propagation.
    /// Undefined real derivatives propagate NaN; see `docs/derivatives.md`.
    #[must_use]
    pub fn acosh(&self) -> Self {
        let (value, derivative) = crate::math::d_acosh(self.nominal);
        self.unary(value, derivative)
    }

    /// Returns `atanh(self)` with first-order uncertainty propagation.
    /// Undefined real derivatives propagate NaN; see `docs/derivatives.md`.
    #[must_use]
    pub fn atanh(&self) -> Self {
        let (value, derivative) = crate::math::d_atanh(self.nominal);
        self.unary(value, derivative)
    }

    /// Returns `abs(self)` with first-order uncertainty propagation.
    /// Undefined real derivatives propagate NaN; see `docs/derivatives.md`.
    #[must_use]
    pub fn abs(&self) -> Self {
        let (value, derivative) = crate::math::d_abs(self.nominal);
        self.unary(value, derivative)
    }

    /// Returns `log(self, argument)` with first-order uncertainty propagation.
    #[must_use]
    pub fn log(&self, argument: f64) -> Self {
        let (value, derivative) = crate::math::d_log(self.nominal, argument);
        self.unary(value, derivative)
    }

    /// Returns `powi(self, argument)` with first-order uncertainty propagation.
    #[must_use]
    pub fn powi(&self, argument: i32) -> Self {
        let (value, derivative) = crate::math::d_powi(self.nominal, argument);
        self.unary(value, derivative)
    }

    /// Returns `powf(self, argument)` with first-order uncertainty propagation.
    #[must_use]
    pub fn powf(&self, argument: f64) -> Self {
        let (value, derivative) = crate::math::d_powf(self.nominal, argument);
        self.unary(value, derivative)
    }

    /// Returns `pow(self, rhs)`, retaining correlations between both operands.
    #[must_use]
    pub fn pow(&self, rhs: &Self) -> Self {
        let (value, left, right) = crate::math::d_pow(self.nominal, rhs.nominal);
        self.combine(rhs, value, left, right)
    }

    /// Returns `atan2(self, rhs)`, retaining correlations between both operands.
    #[must_use]
    pub fn atan2(&self, rhs: &Self) -> Self {
        let (value, left, right) = crate::math::d_atan2(self.nominal, rhs.nominal);
        self.combine(rhs, value, left, right)
    }

    /// Returns `hypot(self, rhs)`, retaining correlations between both operands.
    #[must_use]
    pub fn hypot(&self, rhs: &Self) -> Self {
        let (value, left, right) = crate::math::d_hypot(self.nominal, rhs.nominal);
        self.combine(rhs, value, left, right)
    }

    fn unary(&self, nominal: f64, derivative: f64) -> Self {
        let mut out = self.clone();
        out.nominal = nominal;
        for (_, d) in &mut out.derivatives {
            *d *= derivative;
        }
        out
    }

    fn combine(&self, rhs: &Self, nominal: f64, left: f64, right: f64) -> Self {
        let mut out = Self::exact(nominal);
        out.derivatives
            .reserve(self.derivatives.len() + rhs.derivatives.len());
        out.std_devs
            .reserve(self.derivatives.len() + rhs.derivatives.len());
        let (mut i, mut j) = (0, 0);
        while i < self.derivatives.len() || j < rhs.derivatives.len() {
            let (id, d, s);
            if j == rhs.derivatives.len()
                || (i < self.derivatives.len() && self.derivatives[i].0 < rhs.derivatives[j].0)
            {
                (id, d, s) = (
                    self.derivatives[i].0,
                    left * self.derivatives[i].1,
                    self.std_devs[i],
                );
                i += 1;
            } else if i == self.derivatives.len() || rhs.derivatives[j].0 < self.derivatives[i].0 {
                (id, d, s) = (
                    rhs.derivatives[j].0,
                    right * rhs.derivatives[j].1,
                    rhs.std_devs[j],
                );
                j += 1;
            } else {
                (id, d, s) = (
                    self.derivatives[i].0,
                    left * self.derivatives[i].1 + right * rhs.derivatives[j].1,
                    self.std_devs[i],
                );
                i += 1;
                j += 1;
            }
            if d != 0.0 {
                out.derivatives.push((id, d));
                out.std_devs.push(s);
            }
        }
        out
    }
}

/// Returns the covariance contributed by shared independent inputs.
#[must_use]
pub fn covariance(a: &Uncertain, b: &Uncertain) -> f64 {
    scaled_covariance(a, b, 1.0, 1.0)
}

fn scaled_covariance(a: &Uncertain, b: &Uncertain, sa: f64, sb: f64) -> f64 {
    let (mut i, mut j, mut sum) = (0, 0, 0.0);
    while i < a.derivatives.len() && j < b.derivatives.len() {
        match a.derivatives[i].0.cmp(&b.derivatives[j].0) {
            core::cmp::Ordering::Less => i += 1,
            core::cmp::Ordering::Greater => j += 1,
            core::cmp::Ordering::Equal => {
                sum += (a.derivatives[i].1 * a.std_devs[i] / sa)
                    * (b.derivatives[j].1 * b.std_devs[j] / sb);
                i += 1;
                j += 1;
            }
        }
    }
    sum
}

/// Returns the correlation coefficient, or NaN if either deviation is zero.
#[must_use]
pub fn correlation(a: &Uncertain, b: &Uncertain) -> f64 {
    let (sa, sb) = (a.std_dev(), b.std_dev());
    if sa == 0.0 || sb == 0.0 {
        f64::NAN
    } else {
        scaled_covariance(a, b, sa, sb)
    }
}

/// Returns the symmetric covariance matrix of the given values.
#[must_use]
pub fn covariance_matrix(values: &[Uncertain]) -> Vec<Vec<f64>> {
    let mut result = vec![vec![0.0; values.len()]; values.len()];
    for i in 0..values.len() {
        for j in 0..=i {
            let value = covariance(&values[i], &values[j]);
            result[i][j] = value;
            result[j][i] = value;
        }
    }
    result
}

/// Creates correlated inputs by a Cholesky factorization, including singular matrices.
///
/// Entries must be finite. Symmetry and positive semidefiniteness are checked
/// with absolute tolerance `1e-12 * max(abs(cov[i][j]))` (zero for a zero matrix).
/// Accepted asymmetry is averaged before factorization. Negative residual pivots
/// within tolerance are clamped to zero. See `docs/core-spec.md` for validation.
///
/// # Errors
/// Empty slices return `Ok` with an empty vector; a mismatched or ragged matrix
/// returns `Err(UncertainError::DimensionMismatch)`; a non-finite entry returns
/// `Err(UncertainError::NonFiniteCovariance)`; an asymmetric matrix returns
/// `Err(UncertainError::NotSymmetric)`; a matrix that is not positive semidefinite
/// returns `Err(UncertainError::NotPositiveSemidefinite)`; a zero matrix returns
/// `Ok` with standard deviation 0.
pub fn correlated_values(
    nominals: &[f64],
    cov: &[Vec<f64>],
) -> Result<Vec<Uncertain>, UncertainError> {
    let n = nominals.len();
    if cov.len() != n || cov.iter().any(|row| row.len() != n) {
        return Err(UncertainError::DimensionMismatch);
    }
    let lower = cholesky(cov)?;
    let bases = (0..n)
        .map(|_| Uncertain::new(0.0, 1.0))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(nominals
        .iter()
        .enumerate()
        .map(|(i, &nominal)| {
            let mut value = Uncertain::exact(nominal);
            for (j, base) in bases.iter().enumerate().take(i + 1) {
                if lower[i][j] != 0.0 {
                    value.derivatives.push((base.derivatives[0].0, lower[i][j]));
                    value.std_devs.push(1.0);
                }
            }
            value
        })
        .collect())
}

/// Lower Cholesky factor of a square covariance matrix, with the checks and
/// tolerances documented on [`correlated_values`].
pub(crate) fn cholesky(cov: &[Vec<f64>]) -> Result<Vec<Vec<f64>>, UncertainError> {
    let n = cov.len();
    if cov.iter().any(|row| row.len() != n) {
        return Err(UncertainError::DimensionMismatch);
    }
    let mut scale: f64 = 0.0;
    for &value in cov.iter().flatten() {
        if !value.is_finite() {
            return Err(UncertainError::NonFiniteCovariance);
        }
        scale = scale.max(value.abs());
    }
    let tolerance = 1e-12 * scale;
    for (i, row) in cov.iter().enumerate() {
        for (j, other_row) in cov.iter().enumerate().take(i) {
            if (row[j] - other_row[i]).abs() > tolerance {
                return Err(UncertainError::NotSymmetric);
            }
        }
    }
    let mut lower = vec![vec![0.0; n]; n];
    for i in 0..n {
        for j in 0..=i {
            let mut residual = if i == j {
                cov[i][i]
            } else {
                0.5 * cov[i][j] + 0.5 * cov[j][i]
            };
            for (&left, &right) in lower[i].iter().zip(&lower[j]).take(j) {
                residual -= left * right;
            }
            if !residual.is_finite() {
                return Err(UncertainError::NotPositiveSemidefinite);
            }
            if i == j {
                if residual < -tolerance {
                    return Err(UncertainError::NotPositiveSemidefinite);
                }
                lower[i][j] = crate::math::sqrt(residual.max(0.0));
            } else if lower[j][j] == 0.0 {
                if residual.abs() > tolerance {
                    return Err(UncertainError::NotPositiveSemidefinite);
                }
            } else {
                lower[i][j] = residual / lower[j][j];
                if !lower[i][j].is_finite() {
                    return Err(UncertainError::NotPositiveSemidefinite);
                }
            }
        }
    }
    Ok(lower)
}

macro_rules! binary_op {
    ($trait:ident, $method:ident, $assign:ident, $assign_method:ident, $a:ident, $b:ident, $body:expr) => {
        impl $trait<&Uncertain> for &Uncertain {
            type Output = Uncertain;
            fn $method(self, rhs: &Uncertain) -> Uncertain {
                let ($a, $b) = (self, rhs);
                $body
            }
        }
        impl $trait<Uncertain> for Uncertain {
            type Output = Uncertain;
            fn $method(self, rhs: Uncertain) -> Uncertain {
                (&self).$method(&rhs)
            }
        }
        impl $trait<&Uncertain> for Uncertain {
            type Output = Uncertain;
            fn $method(self, rhs: &Uncertain) -> Uncertain {
                (&self).$method(rhs)
            }
        }
        impl $trait<Uncertain> for &Uncertain {
            type Output = Uncertain;
            fn $method(self, rhs: Uncertain) -> Uncertain {
                self.$method(&rhs)
            }
        }
        impl $trait<f64> for &Uncertain {
            type Output = Uncertain;
            fn $method(self, rhs: f64) -> Uncertain {
                self.$method(&Uncertain::exact(rhs))
            }
        }
        impl $trait<f64> for Uncertain {
            type Output = Uncertain;
            fn $method(self, rhs: f64) -> Uncertain {
                (&self).$method(rhs)
            }
        }
        impl $trait<Uncertain> for f64 {
            type Output = Uncertain;
            fn $method(self, rhs: Uncertain) -> Uncertain {
                Uncertain::exact(self).$method(&rhs)
            }
        }
        impl $trait<&Uncertain> for f64 {
            type Output = Uncertain;
            fn $method(self, rhs: &Uncertain) -> Uncertain {
                Uncertain::exact(self).$method(rhs)
            }
        }
        impl $trait<&f64> for &Uncertain {
            type Output = Uncertain;
            fn $method(self, rhs: &f64) -> Uncertain {
                self.$method(*rhs)
            }
        }
        impl $trait<&f64> for Uncertain {
            type Output = Uncertain;
            fn $method(self, rhs: &f64) -> Uncertain {
                (&self).$method(*rhs)
            }
        }
        impl $trait<&Uncertain> for &f64 {
            type Output = Uncertain;
            fn $method(self, rhs: &Uncertain) -> Uncertain {
                (*self).$method(rhs)
            }
        }
        impl $trait<Uncertain> for &f64 {
            type Output = Uncertain;
            fn $method(self, rhs: Uncertain) -> Uncertain {
                (*self).$method(&rhs)
            }
        }
        impl $assign<Uncertain> for Uncertain {
            fn $assign_method(&mut self, rhs: Uncertain) {
                *self = (&*self).$method(&rhs);
            }
        }
        impl $assign<&Uncertain> for Uncertain {
            fn $assign_method(&mut self, rhs: &Uncertain) {
                *self = (&*self).$method(rhs);
            }
        }
        impl $assign<f64> for Uncertain {
            fn $assign_method(&mut self, rhs: f64) {
                *self = (&*self).$method(rhs);
            }
        }
        impl $assign<&f64> for Uncertain {
            fn $assign_method(&mut self, rhs: &f64) {
                *self = (&*self).$method(*rhs);
            }
        }
    };
}
binary_op!(
    Add,
    add,
    AddAssign,
    add_assign,
    a,
    b,
    a.combine(b, a.nominal + b.nominal, 1.0, 1.0)
);
binary_op!(
    Sub,
    sub,
    SubAssign,
    sub_assign,
    a,
    b,
    a.combine(b, a.nominal - b.nominal, 1.0, -1.0)
);
binary_op!(
    Mul,
    mul,
    MulAssign,
    mul_assign,
    a,
    b,
    a.combine(b, a.nominal * b.nominal, b.nominal, a.nominal)
);
binary_op!(
    Div,
    div,
    DivAssign,
    div_assign,
    a,
    b,
    a.combine(
        b,
        a.nominal / b.nominal,
        1.0 / b.nominal,
        -(a.nominal / b.nominal) / b.nominal
    )
);

impl Neg for &Uncertain {
    type Output = Uncertain;
    fn neg(self) -> Uncertain {
        self.combine(&Uncertain::exact(0.0), -self.nominal, -1.0, 0.0)
    }
}
impl Neg for Uncertain {
    type Output = Uncertain;
    fn neg(self) -> Uncertain {
        -&self
    }
}

/// Returns the erf function with first-order uncertainty propagation.
#[must_use]
pub fn erf(value: &Uncertain) -> Uncertain {
    let (nominal, derivative) = crate::math::d_erf(value.nominal);
    value.unary(nominal, derivative)
}

/// Returns the erfc function with first-order uncertainty propagation.
#[must_use]
pub fn erfc(value: &Uncertain) -> Uncertain {
    let (nominal, derivative) = crate::math::d_erfc(value.nominal);
    value.unary(nominal, derivative)
}

/// Returns the gamma function with first-order uncertainty propagation.
#[must_use]
pub fn gamma(value: &Uncertain) -> Uncertain {
    let (nominal, derivative) = crate::math::d_gamma(value.nominal);
    value.unary(nominal, derivative)
}

#[cfg(test)]
mod mutants_core_tests {
    #[cfg(not(feature = "std"))]
    extern crate std;

    use super::{UncertainError, cholesky};
    use alloc::vec;

    #[test]
    fn sparse_covariance_traversal_finishes_and_counts_shared_inputs() {
        use super::{Uncertain, covariance};
        // A bounded wait catches stalled merge indices without hanging the test process.
        let (send, receive) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let a = Uncertain::new(0.0, 2.0).unwrap();
            let b = Uncertain::new(0.0, 3.0).unwrap();
            let c = Uncertain::new(0.0, 4.0).unwrap();
            let ab = &a + &b;
            let bc = &b + &c;
            let results = [
                covariance(&ab, &bc),
                covariance(&bc, &ab),
                covariance(&ab, &ab),
            ];
            send.send(results).unwrap();
        });
        // This deadline is a liveness bound, not a numerical comparison tolerance.
        let results = receive
            .recv_timeout(core::time::Duration::from_secs(1))
            .unwrap();
        assert_eq!(
            results.map(f64::to_bits),
            [9.0_f64, 9.0, 13.0].map(f64::to_bits)
        );
    }

    #[test]
    fn cholesky_rejects_next_value_outside_tolerance() {
        // Unit-scale tolerance is documented on correlated_values.
        let outside = f64::from_bits(1e-12_f64.to_bits() + 1);
        assert!(cholesky(&[vec![1.0, 0.0], vec![0.0, -1e-12]]).is_ok());
        assert_eq!(
            cholesky(&[vec![1.0, 0.0], vec![0.0, -outside]]),
            Err(UncertainError::NotPositiveSemidefinite)
        );
        assert_eq!(
            cholesky(&[vec![0.0, outside], vec![outside, 1.0]]),
            Err(UncertainError::NotPositiveSemidefinite)
        );
        assert_eq!(
            cholesky(&[vec![0.0, 0.0], vec![outside, 1.0]]),
            Err(UncertainError::NotSymmetric)
        );
    }

    #[test]
    fn cholesky_zero_and_tolerance_boundaries() {
        // Gram matrix of rows (2, 0, 0), (1, 3, 0), (0, 0, 0).
        assert_eq!(
            cholesky(&[vec![4.0, 2.0, 0.0], vec![2.0, 10.0, 0.0], vec![0.0; 3]]).unwrap(),
            vec![vec![2.0, 0.0, 0.0], vec![1.0, 3.0, 0.0], vec![0.0; 3]]
        );
        assert_eq!(
            cholesky(&[vec![4.0, 0.0], vec![0.0, -2e-12]]).unwrap(),
            vec![vec![2.0, 0.0], vec![0.0, 0.0]]
        );
        assert_eq!(
            cholesky(&[vec![0.0, 0.0], vec![0.0, 0.0]]).unwrap(),
            vec![vec![0.0, 0.0], vec![0.0, 0.0]]
        );
        // Scale is one: the asymmetry and zero-pivot residual equal tolerance.
        assert!(cholesky(&[vec![0.0, 0.0], vec![1e-12, 1.0]]).is_ok());
        assert!(cholesky(&[vec![0.0, 1e-12], vec![1e-12, 1.0]]).is_ok());
    }
}
