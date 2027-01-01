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
    /// A whole number that an `f64` cannot hold exactly (for example 2^53 + 1).
    InexactInteger(i64),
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
            Self::InexactInteger(v) => {
                return write!(f, "whole number {v} is not exact in an f64");
            }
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
    /// A NaN or negative deviation (including negative infinity) returns
    /// `Err(UncertainError::InvalidStdDev)`; `-0.0` and positive infinity return `Ok`.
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
    ///
    /// Read more: [Standard deviation](https://en.wikipedia.org/wiki/Standard_deviation).
    ///
    /// # References
    /// Method: `docs/methods/uncertain.md#Uncertain::new` (kind: definition).
    /// - No outside source: the section gives the definition or the derivation.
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
    ///
    /// Read more: [Constant](https://en.wikipedia.org/wiki/Constant_(mathematics)).
    ///
    /// # References
    /// Method: `docs/methods/uncertain.md#Uncertain::exact` (kind: definition).
    /// - No outside source: the section gives the definition or the derivation.
    #[must_use]
    pub fn exact(value: f64) -> Self {
        Self {
            nominal: value,
            derivatives: Vec::new(),
            std_devs: Vec::new(),
        }
    }

    /// Creates a value with no uncertain input from an exact fraction.
    ///
    /// # Usage
    /// Use for an exact ratio such as 1/3 that multiplies a measured value. The
    /// value is rounded one time, so it can differ from the fraction by one
    /// rounding. Its uncertainty is zero and it occupies no input index.
    ///
    /// # Errors
    /// Returns `None` when `Fraction::to_float` returns `None`, for example when
    /// the fraction is out of the range of the type.
    ///
    /// # Examples
    /// ```
    /// use ricemath_uncertain::{Fraction, Uncertain};
    ///
    /// let length = Uncertain::new(9.0, 0.3).unwrap(); // metres
    /// let third = Uncertain::from_fraction(Fraction::new(1, 3).unwrap()).unwrap();
    /// let part = length * third;
    /// assert!((part.nominal() - 3.0).abs() < 1e-6);
    /// assert!((part.std_dev() - 0.1).abs() < 1e-6);
    /// ```
    ///
    /// # See also
    /// [`Self::exact`] takes a float that you rounded yourself.
    ///
    /// # References
    /// Method: `docs/methods/uncertain.md#Uncertain::from_fraction` (kind: definition).
    /// - No outside source: the section gives the definition or the derivation.
    #[must_use]
    pub fn from_fraction(fraction: num_core::Fraction) -> Option<Self> {
        fraction.to_float::<f64>().map(Self::exact)
    }

    /// Creates a value with no uncertain input from a 64-bit whole number.
    ///
    /// # Usage
    /// The rule is "exact or refused": the value goes in with no rounding, or the
    /// call returns an error. An `f64` holds every whole number up to 2^53 exactly,
    /// and some larger ones. `i64::MIN` (-2^63) is a power of two, so it is exact;
    /// `i64::MAX` (2^63 - 1) is not, so it is refused. Uncertainty is zero.
    ///
    /// # Errors
    /// Returns `Err(UncertainError::InexactInteger(value))` when `value` is not
    /// exact in an `f64`, for example 2^53 + 1.
    ///
    /// # Examples
    /// ```
    /// use ricemath_uncertain::{Uncertain, UncertainError};
    ///
    /// let big = Uncertain::exact_i64(9_007_199_254_740_992).unwrap();
    /// assert_eq!(big.nominal(), 9_007_199_254_740_992.0);
    /// assert_eq!(big.std_dev(), 0.0);
    /// assert_eq!(
    ///     Uncertain::exact_i64(9_007_199_254_740_993).unwrap_err(),
    ///     UncertainError::InexactInteger(9_007_199_254_740_993)
    /// );
    /// ```
    ///
    /// # See also
    /// [`Self::exact`] takes a float; `Uncertain::from(i32)` never fails.
    ///
    /// # References
    /// Method: `docs/methods/uncertain.md#Uncertain::exact_i64` (kind: definition).
    /// - No outside source: the section gives the definition or the derivation.
    pub fn exact_i64(value: i64) -> Result<Self, UncertainError> {
        whole_to_f64(value)
            .map(Self::exact)
            .ok_or(UncertainError::InexactInteger(value))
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
    ///
    /// Read more: [Measurement uncertainty](https://en.wikipedia.org/wiki/Measurement_uncertainty).
    ///
    /// # References
    /// Method: `docs/methods/uncertain.md#Uncertain::nominal` (kind: definition).
    /// - No outside source: the section gives the definition or the derivation.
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
    ///
    /// Read more: [Standard deviation](https://en.wikipedia.org/wiki/Standard_deviation).
    ///
    /// # References
    /// Method: `docs/methods/uncertain.md#Uncertain::std_dev` (kind: derived).
    /// - No outside source: the section gives the definition or the derivation.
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
    ///
    /// Read more: [Variance](https://en.wikipedia.org/wiki/Variance).
    ///
    /// # References
    /// Method: `docs/methods/uncertain.md#Uncertain::variance` (kind: definition).
    /// - No outside source: the section gives the definition or the derivation.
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
    /// Identities are sorted, exact values have no entries, and arithmetic can
    /// discard zero derivatives. Clones share identities; separate calls to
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
    ///
    /// Read more: [Partial derivative](https://en.wikipedia.org/wiki/Partial_derivative).
    ///
    /// # References
    /// Method: `docs/methods/uncertain.md#Uncertain::derivatives` (kind: definition).
    /// - No outside source: the section gives the definition or the derivation.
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
    ///
    /// Read more: [Exponential function](https://en.wikipedia.org/wiki/Exponential_function).
    ///
    /// # References
    /// Method: `docs/methods/uncertain.md#Uncertain::exp` (kind: derived).
    /// - No outside source: the section gives the definition or the derivation.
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
    ///
    /// Read more: [Exponential function](https://en.wikipedia.org/wiki/Exponential_function).
    ///
    /// # References
    /// Method: `docs/methods/uncertain.md#Uncertain::exp2` (kind: derived).
    /// - No outside source: the section gives the definition or the derivation.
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
    ///
    /// Read more: [Exponential function](https://en.wikipedia.org/wiki/Exponential_function).
    ///
    /// # References
    /// Method: `docs/methods/uncertain.md#Uncertain::exp_m1` (kind: derived).
    /// - No outside source: the section gives the definition or the derivation.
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
    ///
    /// Read more: [Natural logarithm](https://en.wikipedia.org/wiki/Natural_logarithm).
    ///
    /// # References
    /// Method: `docs/methods/uncertain.md#Uncertain::ln` (kind: derived).
    /// - No outside source: the section gives the definition or the derivation.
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
    ///
    /// Read more: [Natural logarithm](https://en.wikipedia.org/wiki/Natural_logarithm).
    ///
    /// # References
    /// Method: `docs/methods/uncertain.md#Uncertain::ln_1p` (kind: derived).
    /// - No outside source: the section gives the definition or the derivation.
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
    ///
    /// Read more: [Logarithm](https://en.wikipedia.org/wiki/Logarithm).
    ///
    /// # References
    /// Method: `docs/methods/uncertain.md#Uncertain::log10` (kind: derived).
    /// - No outside source: the section gives the definition or the derivation.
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
    ///
    /// Read more: [Logarithm](https://en.wikipedia.org/wiki/Logarithm).
    ///
    /// # References
    /// Method: `docs/methods/uncertain.md#Uncertain::log2` (kind: derived).
    /// - No outside source: the section gives the definition or the derivation.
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
    ///
    /// Read more: [Square root](https://en.wikipedia.org/wiki/Square_root).
    ///
    /// # References
    /// Method: `docs/methods/uncertain.md#Uncertain::sqrt` (kind: derived).
    /// - No outside source: the section gives the definition or the derivation.
    #[must_use]
    pub fn sqrt(&self) -> Self {
        let (value, derivative) = crate::math::d_sqrt(self.nominal);
        self.unary(value, derivative)
    }

    /// Returns `cbrt(self)` with first-order uncertainty propagation.
    /// Undefined real derivatives propagate NaN; see `docs/derivatives.md`.
    ///
    /// # Usage
    /// Use for a real cube root, including negative nominal values; use [`Self::sqrt`]
    /// for a square root. Input units are cubed output units; the deviation uses input units.
    /// Every finite real nominal has a real cube root, but the derivative at zero is
    /// undefined, giving NaN uncertainty for values with tracked inputs.
    /// Use this instead of [`Self::powf`] with a fractional exponent for negative inputs.
    ///
    /// # Examples
    /// ```
    /// use ricemath_uncertain::Uncertain;
    ///
    /// let volume = Uncertain::new(-1.0, 0.125).unwrap();
    /// let length = Uncertain::cbrt(&volume);
    /// assert_eq!(length.nominal(), -1.0);
    /// assert!(length.std_dev() > 0.0);
    /// ```
    ///
    /// # See also
    /// [`Self::sqrt`] takes a square root; [`Self::powf`] uses a constant real exponent.
    ///
    /// Read more: [Cube root](https://en.wikipedia.org/wiki/Cube_root).
    ///
    /// # References
    /// Method: `docs/methods/uncertain.md#Uncertain::cbrt` (kind: derived).
    /// - No outside source: the section gives the definition or the derivation.
    #[must_use]
    pub fn cbrt(&self) -> Self {
        let (value, derivative) = crate::math::d_cbrt(self.nominal);
        self.unary(value, derivative)
    }

    /// Returns `sin(self)` with first-order uncertainty propagation.
    /// Undefined real derivatives propagate NaN; see `docs/derivatives.md`.
    ///
    /// # Usage
    /// Use for the sine of an angle; use [`Self::asin`] to recover an angle from a ratio.
    /// The nominal and standard deviation are in radians, and the result is dimensionless.
    /// Every finite real angle is valid. Convert degrees to radians before calling;
    /// uncertainty propagation is a local linear approximation, including near extrema.
    ///
    /// # Examples
    /// ```
    /// use ricemath_uncertain::Uncertain;
    ///
    /// let angle = Uncertain::new(0.0, 0.125).unwrap();
    /// let ratio = Uncertain::sin(&angle);
    /// assert_eq!(ratio.nominal(), 0.0);
    /// assert_eq!(ratio.std_dev(), 0.125);
    /// ```
    ///
    /// # See also
    /// [`Self::asin`] is the principal inverse; [`Self::cos`] gives cosine;
    /// [`Self::tan`] gives tangent.
    ///
    /// Read more: [Sine and cosine](https://en.wikipedia.org/wiki/Sine_and_cosine).
    ///
    /// # References
    /// Method: `docs/methods/uncertain.md#Uncertain::sin` (kind: derived).
    /// - No outside source: the section gives the definition or the derivation.
    #[must_use]
    pub fn sin(&self) -> Self {
        let (value, derivative) = crate::math::d_sin(self.nominal);
        self.unary(value, derivative)
    }

    /// Returns `cos(self)` with first-order uncertainty propagation.
    /// Undefined real derivatives propagate NaN; see `docs/derivatives.md`.
    ///
    /// # Usage
    /// Use for the cosine of an angle; use [`Self::acos`] to recover an angle from a ratio.
    /// The nominal and standard deviation are in radians, and the result is dimensionless.
    /// Every finite real angle is valid. Convert degrees to radians before calling.
    /// At a stationary point such as zero, the first-order uncertainty is zero even
    /// when the input deviation is nonzero; this does not capture higher-order effects.
    ///
    /// # Examples
    /// ```
    /// use ricemath_uncertain::Uncertain;
    ///
    /// let angle = Uncertain::new(0.0, 0.125).unwrap();
    /// let ratio = Uncertain::cos(&angle);
    /// assert_eq!(ratio.nominal(), 1.0);
    /// assert_eq!(ratio.std_dev(), 0.0);
    /// ```
    ///
    /// # See also
    /// [`Self::acos`] is the principal inverse; [`Self::sin`] gives sine;
    /// [`Self::tan`] gives tangent.
    ///
    /// Read more: [Sine and cosine](https://en.wikipedia.org/wiki/Sine_and_cosine).
    ///
    /// # References
    /// Method: `docs/methods/uncertain.md#Uncertain::cos` (kind: derived).
    /// - No outside source: the section gives the definition or the derivation.
    #[must_use]
    pub fn cos(&self) -> Self {
        let (value, derivative) = crate::math::d_cos(self.nominal);
        self.unary(value, derivative)
    }

    /// Returns `tan(self)` with first-order uncertainty propagation.
    /// Undefined real derivatives propagate NaN; see `docs/derivatives.md`.
    ///
    /// # Usage
    /// Use for the tangent of an angle; use [`Self::atan`] for its principal inverse.
    /// The nominal and standard deviation are in radians, and the result is dimensionless.
    /// The real function has poles at odd multiples of pi/2; these have no exact finite
    /// binary64 representation. Convert degrees to radians and avoid applying the
    /// linear approximation to an uncertainty interval near or across a pole.
    ///
    /// # Examples
    /// ```
    /// use ricemath_uncertain::Uncertain;
    ///
    /// let angle = Uncertain::new(0.0, 0.125).unwrap();
    /// let slope = Uncertain::tan(&angle);
    /// assert_eq!(slope.nominal(), 0.0);
    /// assert_eq!(slope.std_dev(), 0.125);
    /// ```
    ///
    /// # See also
    /// [`Self::atan`] is the principal inverse; [`Self::atan2`] uses two coordinates;
    /// [`Self::sin`] gives sine.
    ///
    /// Read more: [Trigonometric functions](https://en.wikipedia.org/wiki/Trigonometric_functions).
    ///
    /// # References
    /// Method: `docs/methods/uncertain.md#Uncertain::tan` (kind: derived).
    /// - No outside source: the section gives the definition or the derivation.
    #[must_use]
    pub fn tan(&self) -> Self {
        let (value, derivative) = crate::math::d_tan(self.nominal);
        self.unary(value, derivative)
    }

    /// Returns `asin(self)` with first-order uncertainty propagation.
    /// Undefined real derivatives propagate NaN; see `docs/derivatives.md`.
    ///
    /// # Usage
    /// Use for the principal inverse sine of a dimensionless ratio in `[-1, 1]`;
    /// use [`Self::atan2`] when two coordinates determine the quadrant.
    /// The result and its deviation are in radians, not degrees.
    /// The derivative is defined only for `-1 < x < 1`: endpoints give NaN uncertainty
    /// for tracked inputs, and inputs outside the real domain give NaN nominals.
    /// Near the endpoints, check whether a linear approximation is appropriate.
    ///
    /// # Examples
    /// ```
    /// use ricemath_uncertain::Uncertain;
    ///
    /// let ratio = Uncertain::new(0.0, 0.125).unwrap();
    /// let angle = Uncertain::asin(&ratio);
    /// assert_eq!(angle.nominal(), 0.0);
    /// assert_eq!(angle.std_dev(), 0.125);
    /// ```
    ///
    /// # See also
    /// [`Self::sin`] applies sine to radians; [`Self::acos`] gives inverse cosine;
    /// [`Self::atan2`] retains quadrant information.
    ///
    /// Read more: [Inverse trigonometric functions](https://en.wikipedia.org/wiki/Inverse_trigonometric_functions).
    ///
    /// # References
    /// Method: `docs/methods/uncertain.md#Uncertain::asin` (kind: derived).
    /// - No outside source: the section gives the definition or the derivation.
    #[must_use]
    pub fn asin(&self) -> Self {
        let (value, derivative) = crate::math::d_asin(self.nominal);
        self.unary(value, derivative)
    }

    /// Returns `acos(self)` with first-order uncertainty propagation.
    /// Undefined real derivatives propagate NaN; see `docs/derivatives.md`.
    ///
    /// # Usage
    /// Use for the principal inverse cosine of a dimensionless ratio in `[-1, 1]`;
    /// use [`Self::atan2`] when two coordinates determine the quadrant.
    /// The result and its deviation are in radians, not degrees.
    /// The derivative is defined only for `-1 < x < 1`: endpoints give NaN uncertainty
    /// for tracked inputs, and inputs outside the real domain give NaN nominals.
    /// Near the endpoints, check whether a linear approximation is appropriate.
    ///
    /// # Examples
    /// ```
    /// use ricemath_uncertain::Uncertain;
    ///
    /// let ratio = Uncertain::new(0.0, 0.125).unwrap();
    /// let angle = Uncertain::acos(&ratio);
    /// assert_eq!(angle.nominal(), core::f64::consts::FRAC_PI_2);
    /// assert_eq!(angle.std_dev(), 0.125);
    /// ```
    ///
    /// # See also
    /// [`Self::cos`] applies cosine to radians; [`Self::asin`] gives inverse sine;
    /// [`Self::atan2`] retains quadrant information.
    ///
    /// Read more: [Inverse trigonometric functions](https://en.wikipedia.org/wiki/Inverse_trigonometric_functions).
    ///
    /// # References
    /// Method: `docs/methods/uncertain.md#Uncertain::acos` (kind: derived).
    /// - No outside source: the section gives the definition or the derivation.
    #[must_use]
    pub fn acos(&self) -> Self {
        let (value, derivative) = crate::math::d_acos(self.nominal);
        self.unary(value, derivative)
    }

    /// Returns `atan(self)` with first-order uncertainty propagation.
    /// Undefined real derivatives propagate NaN; see `docs/derivatives.md`.
    ///
    /// # Usage
    /// Use for the principal inverse tangent of a dimensionless slope.
    /// Every finite real slope is valid; the result and its deviation are in radians.
    /// Use [`Self::atan2`] with two coordinates to retain quadrant information instead
    /// of dividing them first. Do not interpret the returned angle as degrees.
    ///
    /// # Examples
    /// ```
    /// use ricemath_uncertain::Uncertain;
    ///
    /// let slope = Uncertain::new(0.0, 0.125).unwrap();
    /// let angle = Uncertain::atan(&slope);
    /// assert_eq!(angle.nominal(), 0.0);
    /// assert_eq!(angle.std_dev(), 0.125);
    /// ```
    ///
    /// # See also
    /// [`Self::tan`] applies tangent to radians; [`Self::atan2`] uses two coordinates;
    /// [`Self::asin`] inverts sine.
    ///
    /// Read more: [Inverse trigonometric functions](https://en.wikipedia.org/wiki/Inverse_trigonometric_functions).
    ///
    /// # References
    /// Method: `docs/methods/uncertain.md#Uncertain::atan` (kind: derived).
    /// - No outside source: the section gives the definition or the derivation.
    #[must_use]
    pub fn atan(&self) -> Self {
        let (value, derivative) = crate::math::d_atan(self.nominal);
        self.unary(value, derivative)
    }

    /// Returns `sinh(self)` with first-order uncertainty propagation.
    /// Undefined real derivatives propagate NaN; see `docs/derivatives.md`.
    ///
    /// # Usage
    /// Use for the hyperbolic sine of a dimensionless value; use [`Self::sin`] for
    /// circular trigonometry. Every finite real input is in the real domain.
    /// The input deviation and output are dimensionless. Large magnitudes can overflow
    /// the nominal or derivative in binary64 arithmetic; do not assume a finite input
    /// always gives a finite result.
    ///
    /// # Examples
    /// ```
    /// use ricemath_uncertain::Uncertain;
    ///
    /// let coordinate = Uncertain::new(0.0, 0.125).unwrap();
    /// let value = Uncertain::sinh(&coordinate);
    /// assert_eq!(value.nominal(), 0.0);
    /// assert_eq!(value.std_dev(), 0.125);
    /// ```
    ///
    /// # See also
    /// [`Self::asinh`] is the inverse; [`Self::cosh`] gives hyperbolic cosine;
    /// [`Self::sin`] gives circular sine.
    ///
    /// Read more: [Hyperbolic functions](https://en.wikipedia.org/wiki/Hyperbolic_functions).
    ///
    /// # References
    /// Method: `docs/methods/uncertain.md#Uncertain::sinh` (kind: derived).
    /// - No outside source: the section gives the definition or the derivation.
    #[must_use]
    pub fn sinh(&self) -> Self {
        let (value, derivative) = crate::math::d_sinh(self.nominal);
        self.unary(value, derivative)
    }

    /// Returns `cosh(self)` with first-order uncertainty propagation.
    /// Undefined real derivatives propagate NaN; see `docs/derivatives.md`.
    ///
    /// # Usage
    /// Use for the hyperbolic cosine of a dimensionless value; use [`Self::cos`] for
    /// circular trigonometry. Every finite real input is in the real domain.
    /// The input deviation and output are dimensionless. Large magnitudes can overflow
    /// binary64 arithmetic. At zero the derivative and first-order uncertainty are zero,
    /// even with a nonzero input deviation; higher-order effects are not captured.
    ///
    /// # Examples
    /// ```
    /// use ricemath_uncertain::Uncertain;
    ///
    /// let coordinate = Uncertain::new(0.0, 0.125).unwrap();
    /// let value = Uncertain::cosh(&coordinate);
    /// assert_eq!(value.nominal(), 1.0);
    /// assert_eq!(value.std_dev(), 0.0);
    /// ```
    ///
    /// # See also
    /// [`Self::acosh`] is the nonnegative inverse; [`Self::sinh`] gives hyperbolic sine;
    /// [`Self::cos`] gives circular cosine.
    ///
    /// Read more: [Hyperbolic functions](https://en.wikipedia.org/wiki/Hyperbolic_functions).
    ///
    /// # References
    /// Method: `docs/methods/uncertain.md#Uncertain::cosh` (kind: derived).
    /// - No outside source: the section gives the definition or the derivation.
    #[must_use]
    pub fn cosh(&self) -> Self {
        let (value, derivative) = crate::math::d_cosh(self.nominal);
        self.unary(value, derivative)
    }

    /// Returns `tanh(self)` with first-order uncertainty propagation.
    /// Undefined real derivatives propagate NaN; see `docs/derivatives.md`.
    ///
    /// # Usage
    /// Use for a bounded hyperbolic response to a dimensionless value; use
    /// [`Self::atanh`] for its inverse. Every finite real input is in the real domain;
    /// the input deviation and output are dimensionless.
    /// At large magnitudes the nominal can round to a saturated value and the derivative
    /// can underflow; a zero reported deviation there need not mean an exact input.
    /// Do not substitute [`Self::tan`], which uses circular angles.
    ///
    /// # Examples
    /// ```
    /// use ricemath_uncertain::Uncertain;
    ///
    /// let drive = Uncertain::new(0.0, 0.125).unwrap();
    /// let response = Uncertain::tanh(&drive);
    /// assert_eq!(response.nominal(), 0.0);
    /// assert_eq!(response.std_dev(), 0.125);
    /// ```
    ///
    /// # See also
    /// [`Self::atanh`] is the inverse; [`Self::sinh`] gives hyperbolic sine;
    /// [`Self::tan`] gives circular tangent.
    ///
    /// Read more: [Hyperbolic functions](https://en.wikipedia.org/wiki/Hyperbolic_functions).
    ///
    /// # References
    /// Method: `docs/methods/uncertain.md#Uncertain::tanh` (kind: derived).
    /// - No outside source: the section gives the definition or the derivation.
    #[must_use]
    pub fn tanh(&self) -> Self {
        let (value, derivative) = crate::math::d_tanh(self.nominal);
        self.unary(value, derivative)
    }

    /// Returns `asinh(self)` with first-order uncertainty propagation.
    /// Undefined real derivatives propagate NaN; see `docs/derivatives.md`.
    ///
    /// # Usage
    /// Use for the inverse hyperbolic sine of a dimensionless value, including
    /// negative values; use [`Self::asin`] for inverse circular sine.
    /// Every finite real input is valid, and the input deviation and output are
    /// dimensionless. The output is a hyperbolic parameter, not an angle in degrees;
    /// keep the input dimensionless rather than passing an unscaled physical quantity.
    ///
    /// # Examples
    /// ```
    /// use ricemath_uncertain::Uncertain;
    ///
    /// let ratio = Uncertain::new(0.0, 0.125).unwrap();
    /// let coordinate = Uncertain::asinh(&ratio);
    /// assert_eq!(coordinate.nominal(), 0.0);
    /// assert_eq!(coordinate.std_dev(), 0.125);
    /// ```
    ///
    /// # See also
    /// [`Self::sinh`] is the inverse; [`Self::acosh`] inverts hyperbolic cosine;
    /// [`Self::asin`] inverts circular sine.
    ///
    /// Read more: [Inverse hyperbolic functions](https://en.wikipedia.org/wiki/Inverse_hyperbolic_functions).
    ///
    /// # References
    /// Method: `docs/methods/uncertain.md#Uncertain::asinh` (kind: derived).
    /// - No outside source: the section gives the definition or the derivation.
    #[must_use]
    pub fn asinh(&self) -> Self {
        let (value, derivative) = crate::math::d_asinh(self.nominal);
        self.unary(value, derivative)
    }

    /// Returns `acosh(self)` with first-order uncertainty propagation.
    /// Undefined real derivatives propagate NaN; see `docs/derivatives.md`.
    ///
    /// # Usage
    /// Use for the nonnegative inverse hyperbolic cosine of a dimensionless value
    /// with nominal `x >= 1`; use [`Self::asinh`] for inverse hyperbolic sine.
    /// The input deviation and output are dimensionless. At `x == 1` the nominal is
    /// zero but tracked inputs have NaN uncertainty because the derivative is undefined.
    /// Values below one give NaN nominals. Keep the nominal above one for a defined
    /// derivative, and check the linear approximation when uncertainty approaches the boundary.
    ///
    /// # Examples
    /// ```
    /// use ricemath_uncertain::Uncertain;
    ///
    /// let ratio = Uncertain::new(1.0, 0.125).unwrap();
    /// let coordinate = Uncertain::acosh(&ratio);
    /// assert_eq!(coordinate.nominal(), 0.0);
    /// assert!(coordinate.std_dev().is_nan());
    /// ```
    ///
    /// # See also
    /// [`Self::cosh`] maps the result back; [`Self::asinh`] inverts hyperbolic sine;
    /// [`Self::acos`] inverts circular cosine.
    ///
    /// Read more: [Inverse hyperbolic functions](https://en.wikipedia.org/wiki/Inverse_hyperbolic_functions).
    ///
    /// # References
    /// Method: `docs/methods/uncertain.md#Uncertain::acosh` (kind: derived).
    /// - No outside source: the section gives the definition or the derivation.
    #[must_use]
    pub fn acosh(&self) -> Self {
        let (value, derivative) = crate::math::d_acosh(self.nominal);
        self.unary(value, derivative)
    }

    /// Returns `atanh(self)` with first-order uncertainty propagation.
    /// Undefined real derivatives propagate NaN; see `docs/derivatives.md`.
    ///
    /// # Usage
    /// Use for inverse hyperbolic tangent of a dimensionless value with `-1 < x < 1`;
    /// use [`Self::atan`] for inverse circular tangent. Input deviation and output are
    /// dimensionless. At `x == -1` or `x == 1` the nominal is infinite and tracked
    /// inputs have NaN uncertainty; outside this interval the nominal is NaN.
    /// Do not include the endpoints as regular inputs, and check the linear approximation
    /// when the input uncertainty approaches either boundary.
    ///
    /// # Examples
    /// ```
    /// use ricemath_uncertain::Uncertain;
    ///
    /// let response = Uncertain::new(0.0, 0.125).unwrap();
    /// let drive = Uncertain::atanh(&response);
    /// assert_eq!(drive.nominal(), 0.0);
    /// assert_eq!(drive.std_dev(), 0.125);
    /// ```
    ///
    /// # See also
    /// [`Self::tanh`] is the inverse; [`Self::asinh`] inverts hyperbolic sine;
    /// [`Self::atan`] inverts circular tangent.
    ///
    /// Read more: [Inverse hyperbolic functions](https://en.wikipedia.org/wiki/Inverse_hyperbolic_functions).
    ///
    /// # References
    /// Method: `docs/methods/uncertain.md#Uncertain::atanh` (kind: derived).
    /// - No outside source: the section gives the definition or the derivation.
    #[must_use]
    pub fn atanh(&self) -> Self {
        let (value, derivative) = crate::math::d_atanh(self.nominal);
        self.unary(value, derivative)
    }

    /// Returns `abs(self)` with first-order uncertainty propagation.
    /// Undefined real derivatives propagate NaN; see `docs/derivatives.md`.
    ///
    /// # Usage
    /// Use for a magnitude without changing the physical units; use [`Self::hypot`]
    /// for the magnitude of two components. Every finite real nominal is valid, and
    /// the deviation has the same units as the input and output.
    /// At either signed zero the derivative is undefined, so tracked inputs give NaN
    /// uncertainty. Near zero the local linear approximation does not capture the fold
    /// in the distribution; away from zero the standard deviation is preserved.
    ///
    /// # Examples
    /// ```
    /// use ricemath_uncertain::Uncertain;
    ///
    /// let offset = Uncertain::new(-1.0, 0.125).unwrap();
    /// let magnitude = Uncertain::abs(&offset);
    /// assert_eq!(magnitude.nominal(), 1.0);
    /// assert_eq!(magnitude.std_dev(), 0.125);
    /// ```
    ///
    /// # See also
    /// [`Self::hypot`] combines two components; [`Self::sqrt`] takes a square root.
    ///
    /// Read more: [Absolute value](https://en.wikipedia.org/wiki/Absolute_value).
    ///
    /// # References
    /// Method: `docs/methods/uncertain.md#Uncertain::abs` (kind: derived).
    /// - No outside source: the section gives the definition or the derivation.
    #[must_use]
    pub fn abs(&self) -> Self {
        let (value, derivative) = crate::math::d_abs(self.nominal);
        self.unary(value, derivative)
    }

    /// Returns `log(self, argument)` with first-order uncertainty propagation.
    ///
    /// # Usage
    /// Use for a logarithm to an exact base `argument`; for base e, 2 or 10 use
    /// [`Uncertain::ln`], [`Uncertain::log2`] or [`Uncertain::log10`].
    /// `self` is dimensionless (a ratio to a reference unit), `self > 0`; `argument > 0`, not 1.
    /// Outside these ranges the derivative is NaN, so an uncertain result has a NaN deviation.
    /// For `f32` use [`UncertainN`](crate::UncertainN); rounding to `f32` can move an input over a domain edge.
    /// Mistake: the argument is the base, not the number whose logarithm you want.
    ///
    /// # Examples
    /// ```
    /// use ricemath_uncertain::Uncertain;
    /// let x = Uncertain::new(100.0, 1.0).unwrap();
    /// let y = Uncertain::log(&x, 10.0);
    /// assert!((y.nominal() - 2.0).abs() < 1e-12);
    /// assert!((y.std_dev() - 1.0 / (100.0 * core::f64::consts::LN_10)).abs() < 1e-12);
    /// ```
    ///
    /// # See also
    /// - [`Uncertain::ln`]: natural logarithm.
    /// - [`Uncertain::log10`]: fixed base 10.
    /// - [`Uncertain::powf`]: the inverse direction, raising to a power.
    /// - [`UncertainN::log`](crate::UncertainN::log): fixed-size form, also `f32`.
    ///
    /// Read more: [Logarithm](https://en.wikipedia.org/wiki/Logarithm).
    ///
    /// # References
    /// Method: `docs/methods/uncertain.md#Uncertain::log` (kind: derived).
    /// - No outside source: the section gives the definition or the derivation.
    #[must_use]
    pub fn log(&self, argument: f64) -> Self {
        let (value, derivative) = crate::math::d_log(self.nominal, argument);
        self.unary(value, derivative)
    }

    /// Returns `powi(self, argument)` with first-order uncertainty propagation.
    ///
    /// # Usage
    /// Use for an exact integer exponent; use [`Uncertain::powf`] for a real exponent
    /// and [`Uncertain::pow`] for an uncertain one. `self` may have any unit (the result
    /// has that unit to the power `argument`) and any sign.
    /// A zero base with a negative exponent gives a NaN derivative; exponent 0 gives slope 0.
    /// For `f32` use [`UncertainN`](crate::UncertainN).
    /// Mistake: squaring as a product of two separate inputs loses the correlation.
    ///
    /// # Examples
    /// ```
    /// use ricemath_uncertain::Uncertain;
    /// let side = Uncertain::new(3.0, 0.1).unwrap();
    /// let area = Uncertain::powi(&side, 2);
    /// assert!((area.nominal() - 9.0).abs() < 1e-12);
    /// assert!((area.std_dev() - 0.6).abs() < 1e-12);
    /// ```
    ///
    /// # See also
    /// - [`Uncertain::powf`]: real exponent.
    /// - [`Uncertain::pow`]: uncertain exponent.
    /// - [`Uncertain::sqrt`]: square root.
    /// - [`UncertainN::powi`](crate::UncertainN::powi): fixed-size form, also `f32`.
    ///
    /// Read more: [Exponentiation](https://en.wikipedia.org/wiki/Exponentiation).
    ///
    /// # References
    /// Method: `docs/methods/uncertain.md#Uncertain::powi` (kind: derived).
    /// - No outside source: the section gives the definition or the derivation.
    #[must_use]
    pub fn powi(&self, argument: i32) -> Self {
        let (value, derivative) = crate::math::d_powi(self.nominal, argument);
        self.unary(value, derivative)
    }

    /// Returns `powf(self, argument)` with first-order uncertainty propagation.
    ///
    /// # Usage
    /// Use for an exact real exponent; prefer [`Uncertain::powi`] for integers,
    /// [`Uncertain::sqrt`] or [`Uncertain::cbrt`] for roots, [`Uncertain::pow`] if the exponent is uncertain.
    /// `argument` is dimensionless. The derivative is NaN for a zero base with `argument < 1`
    /// (except 0) and for a negative base with a noninteger `argument`.
    /// For `f32` use [`UncertainN`](crate::UncertainN); rounding to `f32` can move an input over a domain edge.
    /// Mistake: `powf(1.0 / 3.0)` of a negative value is NaN; use [`Uncertain::cbrt`].
    ///
    /// # Examples
    /// ```
    /// use ricemath_uncertain::Uncertain;
    /// let area = Uncertain::new(4.0, 0.1).unwrap();
    /// let side = Uncertain::powf(&area, 0.5);
    /// assert!((side.nominal() - 2.0).abs() < 1e-12);
    /// assert!((side.std_dev() - 0.025).abs() < 1e-12);
    /// ```
    ///
    /// # See also
    /// - [`Uncertain::powi`]: integer exponent.
    /// - [`Uncertain::pow`]: uncertain exponent.
    /// - [`Uncertain::exp`]: base e with an uncertain exponent.
    /// - [`UncertainN::powf`](crate::UncertainN::powf): fixed-size form, also `f32`.
    ///
    /// Read more: [Exponentiation](https://en.wikipedia.org/wiki/Exponentiation).
    ///
    /// # References
    /// Method: `docs/methods/uncertain.md#Uncertain::powf` (kind: derived).
    /// - No outside source: the section gives the definition or the derivation.
    #[must_use]
    pub fn powf(&self, argument: f64) -> Self {
        let (value, derivative) = crate::math::d_powf(self.nominal, argument);
        self.unary(value, derivative)
    }

    /// Returns `pow(self, rhs)`, retaining correlations between both operands.
    ///
    /// # Usage
    /// Use when the exponent `rhs` is uncertain; for an exact exponent use
    /// [`Uncertain::powf`] or [`Uncertain::powi`]. `rhs` is dimensionless.
    /// The base slope follows the `powf` rules; the exponent slope is NaN for `self <= 0`,
    /// which matters only if `rhs` has uncertain inputs.
    /// For `f32` use [`UncertainN`](crate::UncertainN).
    /// Mistake: building the same quantity twice with [`Uncertain::new`] loses its correlation.
    ///
    /// # Examples
    /// ```
    /// use ricemath_uncertain::Uncertain;
    /// let base = Uncertain::new(2.0, 0.1).unwrap();
    /// let exponent = Uncertain::new(3.0, 0.2).unwrap();
    /// let y = base.pow(&exponent);
    /// assert!((y.nominal() - 8.0).abs() < 1e-12);
    /// // Partial derivatives: 12 for the base, 8 ln 2 for the exponent.
    /// let (from_base, from_exponent) = (12.0 * 0.1, 8.0 * core::f64::consts::LN_2 * 0.2);
    /// let expected = from_base * from_base + from_exponent * from_exponent;
    /// assert!((y.variance() - expected).abs() < 1e-12);
    /// ```
    ///
    /// # See also
    /// - [`Uncertain::powf`]: exact real exponent.
    /// - [`Uncertain::powi`]: exact integer exponent.
    /// - [`Uncertain::exp`]: base e.
    /// - [`UncertainN::pow`](crate::UncertainN::pow): fixed-size form, also `f32`.
    ///
    /// Read more: [Exponentiation](https://en.wikipedia.org/wiki/Exponentiation).
    ///
    /// # References
    /// Method: `docs/methods/uncertain.md#Uncertain::pow` (kind: derived).
    /// - No outside source: the section gives the definition or the derivation.
    #[must_use]
    pub fn pow(&self, rhs: &Self) -> Self {
        let (value, left, right) = crate::math::d_pow(self.nominal, rhs.nominal);
        self.combine(rhs, value, left, right)
    }

    /// Returns `atan2(self, rhs)`, retaining correlations between both operands.
    ///
    /// # Usage
    /// Use for the angle, in radians, of the point (`x = rhs`, `y = self`); it keeps the
    /// quadrant, which [`Uncertain::atan`] of a quotient does not.
    /// `self` and `rhs` must have the same unit. The derivatives are NaN at the origin
    /// and on the branch cut (`y == 0` with `x < 0`).
    /// For `f32` use [`UncertainN`](crate::UncertainN).
    /// Mistakes: the receiver is `y`, not `x`; the result is not in degrees.
    ///
    /// # Examples
    /// ```
    /// use ricemath_uncertain::Uncertain;
    /// let y = Uncertain::new(1.0, 0.1).unwrap();
    /// let x = Uncertain::new(1.0, 0.1).unwrap();
    /// let angle = Uncertain::atan2(&y, &x);
    /// assert!((angle.nominal() - core::f64::consts::FRAC_PI_4).abs() < 1e-12);
    /// assert!((angle.std_dev() - 0.1 * core::f64::consts::FRAC_1_SQRT_2).abs() < 1e-12);
    /// ```
    ///
    /// # See also
    /// - [`Uncertain::atan`]: one argument, no quadrant.
    /// - [`Uncertain::hypot`]: the radius of the same point.
    /// - [`Uncertain::tan`]: tangent of an angle.
    /// - [`UncertainN::atan2`](crate::UncertainN::atan2): fixed-size form, also `f32`.
    ///
    /// Read more: [Atan2](https://en.wikipedia.org/wiki/Atan2).
    ///
    /// # References
    /// Method: `docs/methods/uncertain.md#Uncertain::atan2` (kind: derived).
    /// - No outside source: the section gives the definition or the derivation.
    #[must_use]
    pub fn atan2(&self, rhs: &Self) -> Self {
        let (value, left, right) = crate::math::d_atan2(self.nominal, rhs.nominal);
        self.combine(rhs, value, left, right)
    }

    /// Returns `hypot(self, rhs)`, retaining correlations between both operands.
    ///
    /// # Usage
    /// Use for the length `sqrt(self^2 + rhs^2)` of a vector; prefer it to squaring,
    /// adding and calling [`Uncertain::sqrt`], which can overflow in the squares.
    /// `self` and `rhs` must have the same unit; the result has that unit.
    /// The derivatives are NaN at the origin.
    /// For `f32` use [`UncertainN`](crate::UncertainN).
    /// Mistake: mixing units, for example metres with millimetres.
    ///
    /// # Examples
    /// ```
    /// use ricemath_uncertain::Uncertain;
    /// let a = Uncertain::new(3.0, 0.1).unwrap();
    /// let b = Uncertain::new(4.0, 0.1).unwrap();
    /// let length = Uncertain::hypot(&a, &b);
    /// assert!((length.nominal() - 5.0).abs() < 1e-12);
    /// assert!((length.std_dev() - 0.1).abs() < 1e-12);
    /// ```
    ///
    /// # See also
    /// - [`Uncertain::atan2`]: the angle of the same point.
    /// - [`Uncertain::sqrt`]: root of one value.
    /// - [`Uncertain::abs`]: magnitude of one value.
    /// - [`UncertainN::hypot`](crate::UncertainN::hypot): fixed-size form, also `f32`.
    ///
    /// Read more: [Hypot](https://en.wikipedia.org/wiki/Hypot).
    ///
    /// # References
    /// Method: `docs/methods/uncertain.md#Uncertain::hypot` (kind: derived).
    /// - No outside source: the section gives the definition or the derivation.
    #[must_use]
    pub fn hypot(&self, rhs: &Self) -> Self {
        let (value, left, right) = crate::math::d_hypot(self.nominal, rhs.nominal);
        self.combine(rhs, value, left, right)
    }

    /// Terms of the derivative list: id, derivative, input standard deviation.
    pub(crate) fn terms(&self) -> impl Iterator<Item = (VarId, f64, f64)> + '_ {
        self.derivatives
            .iter()
            .zip(&self.std_devs)
            .map(|(&(id, d), &s)| (id, d, s))
    }

    /// Builds a value from terms sorted by id with no zero derivative.
    pub(crate) fn from_terms(nominal: f64, parts: &[(VarId, f64, f64)]) -> Self {
        Self {
            nominal,
            derivatives: parts.iter().map(|p| (p.0, p.1)).collect(),
            std_devs: parts.iter().map(|p| p.2).collect(),
        }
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
            let (sd, sv) = (self.std_devs.get(i).copied(), rhs.std_devs.get(j).copied());
            match (self.derivatives.get(i), rhs.derivatives.get(j)) {
                (Some(&(ia, da)), Some(&(ib, db))) if ia == ib => {
                    (id, d, s) = (ia, left * da + right * db, sd.unwrap_or(0.0));
                    i += 1;
                    j += 1;
                }
                (Some(&(ia, da)), Some(&(ib, _))) if ia < ib => {
                    (id, d, s) = (ia, left * da, sd.unwrap_or(0.0));
                    i += 1;
                }
                (Some(&(ia, da)), None) => {
                    (id, d, s) = (ia, left * da, sd.unwrap_or(0.0));
                    i += 1;
                }
                (_, Some(&(ib, db))) => {
                    (id, d, s) = (ib, right * db, sv.unwrap_or(0.0));
                    j += 1;
                }
                (None, None) => break,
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
///
/// # Usage
/// Use to see how two results vary together; use [`correlation`] for a unitless
/// coefficient and [`covariance_matrix`] for many values.
/// The unit is the unit of `a` times the unit of `b`.
/// Only shared inputs count: values from separate [`Uncertain::new`] calls give 0.
/// For `f32` use [`UncertainN::covariance`](crate::UncertainN::covariance).
/// Mistake: reading a covariance as a correlation coefficient.
///
/// # Examples
/// ```
/// use ricemath_uncertain::{Uncertain, covariance};
/// let x = Uncertain::new(10.0, 0.5).unwrap();
/// let y = &x * 2.0;
/// assert!((covariance(&x, &y) - 0.5).abs() < 1e-12);
/// ```
///
/// # See also
/// - [`correlation`]: normalized by both deviations.
/// - [`covariance_matrix`]: every pair of a slice.
/// - [`Uncertain::variance`]: covariance of a value with itself.
/// - [`covariance_batch`](crate::covariance_batch): batch form for fixed-size values.
/// - [`correlated_values`]: the reverse, inputs from a covariance matrix.
///
/// Read more: [Covariance](https://en.wikipedia.org/wiki/Covariance).
///
/// # References
/// Method: `docs/methods/uncertain.md#covariance` (kind: derived).
/// - No outside source: the section gives the definition or the derivation.
#[must_use]
pub fn covariance(a: &Uncertain, b: &Uncertain) -> f64 {
    scaled_covariance(a, b, 1.0, 1.0)
}

fn scaled_covariance(a: &Uncertain, b: &Uncertain, sa: f64, sb: f64) -> f64 {
    let (mut i, mut j, mut sum) = (0, 0, 0.0);
    while let (Some(&(ia, da)), Some(&(ib, db))) = (a.derivatives.get(i), b.derivatives.get(j)) {
        match ia.cmp(&ib) {
            core::cmp::Ordering::Less => i += 1,
            core::cmp::Ordering::Greater => j += 1,
            core::cmp::Ordering::Equal => {
                let (sda, sdb) = (at_vec(&a.std_devs, i), at_vec(&b.std_devs, j));
                sum += (da * sda / sa) * (db * sdb / sb);
                i += 1;
                j += 1;
            }
        }
    }
    sum
}

/// Returns the correlation coefficient, or NaN if either deviation is zero.
///
/// # Usage
/// Use for the unitless strength of the linear relation of two values; use
/// [`covariance`] when you need the value in units.
/// `a` and `b` may have different units. Only shared inputs correlate them.
/// An exact value has deviation 0, so the result is NaN.
/// For `f32` use [`UncertainN::correlation`](crate::UncertainN::correlation).
/// Mistake: comparing the result with `==`; allow for rounding and check for NaN.
///
/// # Examples
/// ```
/// use ricemath_uncertain::{Uncertain, correlation};
/// let x = Uncertain::new(10.0, 0.5).unwrap();
/// let y = -&x;
/// assert!((correlation(&x, &y) + 1.0).abs() < 1e-12);
/// assert!(correlation(&x, &Uncertain::exact(1.0)).is_nan());
/// ```
///
/// # See also
/// - [`covariance`]: not normalized, has units.
/// - [`covariance_matrix`]: covariances of every pair.
/// - [`UncertainN::correlation`](crate::UncertainN::correlation): fixed-size form, also `f32`.
///
/// Read more: [Pearson correlation coefficient](https://en.wikipedia.org/wiki/Pearson_correlation_coefficient).
///
/// # References
/// Method: `docs/methods/uncertain.md#correlation` (kind: derived).
/// - No outside source: the section gives the definition or the derivation.
#[must_use]
pub fn correlation(a: &Uncertain, b: &Uncertain) -> f64 {
    let (sa, sb) = (a.std_dev(), b.std_dev());
    if sa == 0.0 || sb == 0.0 {
        f64::NAN
    } else if sa.is_finite() && a.derivatives == b.derivatives && a.std_devs == b.std_devs {
        1.0
    } else {
        let direct = covariance(a, b) / (sa * sb);
        // Overflow or underflow of the product: fall back to the pre-scaled sum.
        let r = if direct.is_finite() && direct != 0.0 {
            direct
        } else {
            scaled_covariance(a, b, sa, sb)
        };
        r.clamp(-1.0, 1.0)
    }
}

/// Returns the symmetric covariance matrix of the given values.
///
/// # Usage
/// Use for all pairs of several results; for one pair use [`covariance`].
/// Entry `[i][j]` has the unit of `values[i]` times the unit of `values[j]`.
/// The diagonal holds variances, not standard deviations.
/// An empty slice gives an empty matrix.
/// For `f32` use [`UncertainN::covariance`](crate::UncertainN::covariance) for each pair.
///
/// # Examples
/// ```
/// use ricemath_uncertain::{Uncertain, covariance_matrix};
/// let x = Uncertain::new(10.0, 0.5).unwrap();
/// let y = &x * 2.0;
/// let matrix = covariance_matrix(&[x, y]);
/// assert_eq!(matrix, [[0.25, 0.5], [0.5, 1.0]]);
/// ```
///
/// # See also
/// - [`correlated_values`]: the inverse, inputs from a covariance matrix.
/// - [`covariance`]: one pair.
/// - [`correlation`]: one pair, normalized.
/// - [`covariance_batch`](crate::covariance_batch): element-wise pairs, not all pairs.
///
/// Read more: [Covariance matrix](https://en.wikipedia.org/wiki/Covariance_matrix).
///
/// # References
/// Method: `docs/methods/uncertain.md#covariance_matrix` (kind: definition).
/// - No outside source: the section gives the definition or the derivation.
#[must_use]
pub fn covariance_matrix(values: &[Uncertain]) -> Vec<Vec<f64>> {
    let mut result = vec![vec![0.0; values.len()]; values.len()];
    for (i, vi) in values.iter().enumerate() {
        for (j, vj) in values.iter().enumerate().take(i + 1) {
            let value = covariance(vi, vj);
            set(&mut result, i, j, value);
            set(&mut result, j, i, value);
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
/// # Usage
/// Use when inputs are correlated, for example from one fit; for independent inputs
/// use [`Uncertain::new`]. `nominals[i]` is in its own unit and `cov[i][j]` in the unit
/// of `i` times the unit of `j`. `cov` must be `n` by `n` for `n` nominals.
/// For `f32` use [`UncertainN::correlated`](crate::UncertainN::correlated), whose tolerance
/// factor is `64 * f32::EPSILON` (7.63e-6), not `1e-12`.
/// Mistake: putting standard deviations on the diagonal; it takes variances.
///
/// # Errors
/// Empty slices return `Ok` with an empty vector; a mismatched or ragged matrix
/// returns `Err(UncertainError::DimensionMismatch)`; a non-finite entry returns
/// `Err(UncertainError::NonFiniteCovariance)`; an asymmetric matrix returns
/// `Err(UncertainError::NotSymmetric)`; a matrix that is not positive semidefinite
/// returns `Err(UncertainError::NotPositiveSemidefinite)`; a zero matrix returns
/// `Ok` with standard deviation 0. Exhausted input identities return
/// `Err(UncertainError::VarIdExhausted)`.
///
/// # Examples
/// ```
/// use ricemath_uncertain::{UncertainError, correlated_values, covariance};
/// fn main() -> Result<(), UncertainError> {
///     let cov = [vec![4.0, 2.0], vec![2.0, 9.0]];
///     let values = correlated_values(&[1.0, 5.0], &cov)?;
///     assert_eq!(values[1].nominal(), 5.0);
///     // Tolerance: 1e-12 times the largest entry of the matrix.
///     assert!((covariance(&values[0], &values[1]) - 2.0).abs() <= 9e-12);
///     Ok(())
/// }
/// ```
///
/// # See also
/// - [`covariance_matrix`]: the inverse, the matrix of existing values.
/// - [`Uncertain::new`]: one independent input.
/// - [`correlation`]: coefficient of two results.
/// - [`UncertainN::correlated`](crate::UncertainN::correlated): fixed-size form, returns `Option`.
///
/// Read more: [Cholesky decomposition](https://en.wikipedia.org/wiki/Cholesky_decomposition).
///
/// # References
/// Method: `docs/methods/uncertain.md#correlated_values` (kind: derived).
/// - No outside source: the section gives the definition or the derivation.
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
            for (&entry, base) in row(&lower, i).iter().zip(&bases).take(i + 1) {
                if let Some(&(id, _)) = base.derivatives.first().filter(|_| entry != 0.0) {
                    value.derivatives.push((id, entry));
                    value.std_devs.push(1.0);
                }
            }
            value
        })
        .collect())
}

/// Element `i` of a slice, or 0.0 when out of range (callers check the shape first).
fn at_vec(v: &[f64], i: usize) -> f64 {
    v.get(i).copied().unwrap_or(0.0)
}

/// Entry `(i, j)` of a matrix, or 0.0 when out of range (callers check the shape first).
fn at(m: &[Vec<f64>], i: usize, j: usize) -> f64 {
    m.get(i).map_or(0.0, |r| at_vec(r, j))
}

/// Row `i` of a matrix, or an empty row when out of range.
fn row(m: &[Vec<f64>], i: usize) -> &[f64] {
    m.get(i).map_or(&[], Vec::as_slice)
}

/// Sets entry `(i, j)`; a position outside the matrix is ignored.
fn set(m: &mut [Vec<f64>], i: usize, j: usize, value: f64) {
    if let Some(cell) = m.get_mut(i).and_then(|r| r.get_mut(j)) {
        *cell = value;
    }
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
            if (at_vec(row, j) - at_vec(other_row, i)).abs() > tolerance {
                return Err(UncertainError::NotSymmetric);
            }
        }
    }
    let mut lower = vec![vec![0.0; n]; n];
    for i in 0..n {
        for j in 0..=i {
            let mut residual = if i == j {
                at(cov, i, i)
            } else {
                0.5 * at(cov, i, j) + 0.5 * at(cov, j, i)
            };
            for (&left, &right) in row(&lower, i).iter().zip(row(&lower, j)).take(j) {
                residual -= left * right;
            }
            if !residual.is_finite() {
                return Err(UncertainError::NotPositiveSemidefinite);
            }
            if i == j {
                if residual < -tolerance {
                    return Err(UncertainError::NotPositiveSemidefinite);
                }
                set(&mut lower, i, j, crate::math::sqrt(residual.max(0.0)));
            } else if at(&lower, j, j) == 0.0 {
                if residual.abs() > tolerance {
                    return Err(UncertainError::NotPositiveSemidefinite);
                }
            } else {
                let entry = residual / at(&lower, j, j);
                set(&mut lower, i, j, entry);
                if !at(&lower, i, j).is_finite() {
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
///
/// # Usage
/// Use for the error function; use [`erfc`] for `1 - erf(x)`, above all for large
/// positive `x`, where the subtraction loses digits.
/// `value` is dimensionless; the derivative is defined for every finite argument.
/// For `f32` use [`UncertainN::erf`](crate::UncertainN::erf).
/// Mistake: using it as the normal CDF without scaling the argument by `1 / sqrt(2)`.
///
/// # Examples
/// ```
/// use ricemath_uncertain::{Uncertain, erf};
/// let y = erf(&Uncertain::new(0.0, 0.1).unwrap());
/// assert_eq!(y.nominal(), 0.0);
/// let expected = core::f64::consts::FRAC_2_SQRT_PI * 0.1;
/// assert!((y.std_dev() - expected).abs() < 1e-12);
/// ```
///
/// # See also
/// - [`erfc`]: the complement.
/// - [`gamma`]: the other special function.
/// - [`UncertainN::erf`](crate::UncertainN::erf): fixed-size form, also `f32`.
///
/// Read more: [Error function](https://en.wikipedia.org/wiki/Error_function).
///
/// # References
/// Method: `docs/methods/uncertain.md#erf` (kind: derived).
/// - No outside source: the section gives the definition or the derivation.
#[must_use]
pub fn erf(value: &Uncertain) -> Uncertain {
    let (nominal, derivative) = crate::math::d_erf(value.nominal);
    value.unary(nominal, derivative)
}

/// Returns the erfc function with first-order uncertainty propagation.
///
/// # Usage
/// Use for the complementary error function, `1 - erf(x)` computed directly, so small
/// tails keep their digits; use [`erf`] near zero when you need `erf` itself.
/// `value` is dimensionless; the derivative is defined for every finite argument.
/// For `f32` use [`UncertainN::erfc`](crate::UncertainN::erfc).
/// Mistake: forgetting that the slope is negative, which flips correlations.
///
/// # Examples
/// ```
/// use ricemath_uncertain::{Uncertain, erfc};
/// let y = erfc(&Uncertain::new(0.0, 0.1).unwrap());
/// assert_eq!(y.nominal(), 1.0);
/// let expected = core::f64::consts::FRAC_2_SQRT_PI * 0.1;
/// assert!((y.std_dev() - expected).abs() < 1e-12);
/// ```
///
/// # See also
/// - [`erf`]: the complement.
/// - [`gamma`]: the other special function.
/// - [`UncertainN::erfc`](crate::UncertainN::erfc): fixed-size form, also `f32`.
///
/// Read more: [Error function](https://en.wikipedia.org/wiki/Error_function).
///
/// # References
/// Method: `docs/methods/uncertain.md#erfc` (kind: derived).
/// - No outside source: the section gives the definition or the derivation.
#[must_use]
pub fn erfc(value: &Uncertain) -> Uncertain {
    let (nominal, derivative) = crate::math::d_erfc(value.nominal);
    value.unary(nominal, derivative)
}

/// Returns the gamma function with first-order uncertainty propagation.
///
/// # Usage
/// Use for the gamma function of a dimensionless `value`; for the error function use
/// [`erf`]. The nonpositive integers are poles, where the derivative is NaN.
/// Near a pole the slope is large and a first-order deviation is a poor estimate.
/// Large arguments overflow as `f64` does.
/// For `f32` use [`UncertainN::gamma`](crate::UncertainN::gamma).
/// Mistake: expecting `n!`; `gamma(n)` is `(n - 1)!`.
///
/// # Examples
/// ```
/// use ricemath_uncertain::{Uncertain, gamma};
/// let y = gamma(&Uncertain::new(5.0, 0.01).unwrap());
/// assert!((y.nominal() - 24.0).abs() < 1e-10);
/// // Check the deviation against a central difference of the nominal.
/// let at = |x| gamma(&Uncertain::exact(x)).nominal();
/// let slope = (at(5.0 + 1e-5) - at(5.0 - 1e-5)) / 2e-5;
/// assert!((y.std_dev() / (slope * 0.01) - 1.0).abs() < 1e-8);
/// ```
///
/// # See also
/// - [`erf`]: error function.
/// - [`erfc`]: complementary error function.
/// - [`UncertainN::gamma`](crate::UncertainN::gamma): fixed-size form, also `f32`.
///
/// Read more: [Gamma function](https://en.wikipedia.org/wiki/Gamma_function).
///
/// # References
/// Method: `docs/methods/uncertain.md#gamma` (kind: algorithm).
#[must_use]
pub fn gamma(value: &Uncertain) -> Uncertain {
    let (nominal, derivative) = crate::math::d_gamma(value.nominal);
    value.unary(nominal, derivative)
}

/// Returns `value` as an `f64` when an `f64` holds it exactly, else `None`.
///
/// A whole number is exact when its significant bits (from the top set bit to the
/// lowest set bit) fit in the 53 bits of the mantissa. No float-to-integer cast is used.
pub(crate) fn whole_to_f64(value: i64) -> Option<f64> {
    let magnitude = value.unsigned_abs();
    if magnitude != 0 && 64 - magnitude.leading_zeros() - magnitude.trailing_zeros() > 53 {
        return None;
    }
    let high = u32::try_from(magnitude >> 32).ok()?;
    let low = u32::try_from(magnitude & 0xFFFF_FFFF).ok()?;
    // Both terms and their sum are exact: the sum is a number that an f64 holds.
    let unsigned = f64::from(high) * 4_294_967_296.0 + f64::from(low);
    Some(if value < 0 { -unsigned } else { unsigned })
}

impl From<i32> for Uncertain {
    /// Creates an exact value from a 32-bit whole number. Every `i32` is exact in an `f64`.
    fn from(value: i32) -> Self {
        Self::exact(f64::from(value))
    }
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
