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
    /// # Errors
    /// A NaN or negative deviation returns `Err(UncertainError::InvalidStdDev)`; `-0.0` returns `Ok`.
    /// Exhausted input identities return `Err(UncertainError::VarIdExhausted)`.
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
    #[must_use]
    pub fn exact(value: f64) -> Self {
        Self {
            nominal: value,
            derivatives: Vec::new(),
            std_devs: Vec::new(),
        }
    }

    /// Returns the nominal value.
    #[must_use]
    pub fn nominal(&self) -> f64 {
        self.nominal
    }

    /// Returns the standard deviation, using a scaled norm to avoid overflow.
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
    #[must_use]
    pub fn variance(&self) -> f64 {
        covariance(self, self)
    }

    /// Iterates over `(input identity, derivative)` in increasing identity order.
    pub fn derivatives(&self) -> impl ExactSizeIterator<Item = (VarId, f64)> + '_ {
        self.derivatives.iter().copied()
    }

    /// Returns `exp(self)` with first-order uncertainty propagation.
    /// Undefined real derivatives propagate NaN; see `docs/derivatives.md`.
    #[must_use]
    pub fn exp(&self) -> Self {
        let (value, derivative) = crate::math::d_exp(self.nominal);
        self.unary(value, derivative)
    }

    /// Returns `exp2(self)` with first-order uncertainty propagation.
    /// Undefined real derivatives propagate NaN; see `docs/derivatives.md`.
    #[must_use]
    pub fn exp2(&self) -> Self {
        let (value, derivative) = crate::math::d_exp2(self.nominal);
        self.unary(value, derivative)
    }

    /// Returns `exp_m1(self)` with first-order uncertainty propagation.
    /// Undefined real derivatives propagate NaN; see `docs/derivatives.md`.
    #[must_use]
    pub fn exp_m1(&self) -> Self {
        let (value, derivative) = crate::math::d_exp_m1(self.nominal);
        self.unary(value, derivative)
    }

    /// Returns `ln(self)` with first-order uncertainty propagation.
    /// Undefined real derivatives propagate NaN; see `docs/derivatives.md`.
    #[must_use]
    pub fn ln(&self) -> Self {
        let (value, derivative) = crate::math::d_ln(self.nominal);
        self.unary(value, derivative)
    }

    /// Returns `ln_1p(self)` with first-order uncertainty propagation.
    /// Undefined real derivatives propagate NaN; see `docs/derivatives.md`.
    #[must_use]
    pub fn ln_1p(&self) -> Self {
        let (value, derivative) = crate::math::d_ln_1p(self.nominal);
        self.unary(value, derivative)
    }

    /// Returns `log10(self)` with first-order uncertainty propagation.
    /// Undefined real derivatives propagate NaN; see `docs/derivatives.md`.
    #[must_use]
    pub fn log10(&self) -> Self {
        let (value, derivative) = crate::math::d_log10(self.nominal);
        self.unary(value, derivative)
    }

    /// Returns `log2(self)` with first-order uncertainty propagation.
    /// Undefined real derivatives propagate NaN; see `docs/derivatives.md`.
    #[must_use]
    pub fn log2(&self) -> Self {
        let (value, derivative) = crate::math::d_log2(self.nominal);
        self.unary(value, derivative)
    }

    /// Returns `sqrt(self)` with first-order uncertainty propagation.
    /// Undefined real derivatives propagate NaN; see `docs/derivatives.md`.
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
