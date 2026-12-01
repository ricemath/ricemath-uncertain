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
