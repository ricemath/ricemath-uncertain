//! Fixed-size values for `no_std` without `alloc`: `f32` and `f64`, no allocation.
use crate::math::{self, Float, k};
use core::fmt;

/// An invalid uncertainty or covariance specification.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum UncertainError {
    /// A standard deviation was negative or NaN.
    InvalidStdDev,
    /// The integer cannot be represented exactly in the destination float.
    InexactInteger(i64),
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
        if let Self::InexactInteger(value) = self {
            return write!(f, "integer {value} cannot be represented exactly");
        }
        f.write_str(match self {
            Self::InexactInteger(_) => "integer cannot be represented exactly",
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

/// Element `i`, or zero when out of range (callers keep `i < N`).
fn at1<T: Float, const N: usize>(a: &[T; N], i: usize) -> T {
    a.get(i).copied().unwrap_or_else(|| k(0.0))
}

/// Sets element `i`; an index outside the array is ignored.
fn set1<T: Float, const N: usize>(a: &mut [T; N], i: usize, value: T) {
    if let Some(cell) = a.get_mut(i) {
        *cell = value;
    }
}

/// Entry `(i, j)`, or zero when out of range (callers keep both below `N`).
fn at2<T: Float, const N: usize>(m: &[[T; N]; N], i: usize, j: usize) -> T {
    m.get(i).map_or_else(|| k(0.0), |r| at1(r, j))
}

/// Sets entry `(i, j)`; a position outside the matrix is ignored.
fn set2<T: Float, const N: usize>(m: &mut [[T; N]; N], i: usize, j: usize, value: T) {
    if let Some(r) = m.get_mut(i) {
        set1(r, j, value);
    }
}

/// Row `i`, or an empty row when out of range.
fn row<T: Float, const N: usize>(m: &[[T; N]; N], i: usize) -> &[T] {
    m.get(i).map_or(&[], |r| r.as_slice())
}

use core::ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Sub, SubAssign};

/// A nominal value and its first derivatives with respect to `N` declared inputs.
///
/// Input `i` is made by [`UncertainN::input`] with index `i`, or by
/// [`UncertainN::correlated`]. Values that use the same index use the same input,
/// so `x - x` is exactly zero and correlations are kept. The derivatives are a dense
/// array `[T; N]` and nothing is allocated. `T` is `f32` or `f64`; with `f32` all math
/// runs in the libm `f32` functions (see `docs/f32.md`).
#[must_use]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UncertainN<T, const N: usize> {
    pub(crate) nominal: T,
    pub(crate) derivatives: [T; N],
    pub(crate) std_devs: [T; N],
}

macro_rules! unary {
    ($($name:ident => $d:ident),+ $(,)?) => {$(
        #[doc = concat!("Returns `", stringify!($name), "(self)` with first-order propagation.")]
        /// Undefined real derivatives propagate NaN; see `docs/derivatives.md`.
        ///
        /// # Usage
        /// Use for a unary mathematical transform of a fixed-size uncertain value.
        /// The nominal follows the real function's domain; derivatives retain input
        /// identity. Trigonometric arguments use radians and logarithms require
        /// dimensionless values. Near singularities, check the linear approximation.
        ///
        /// # Examples
        /// ```
        /// use ricemath_uncertain::UncertainN;
        /// let value = UncertainN::<f64, 1>::input(0, 0.5, 0.01).unwrap();
        #[doc = concat!("let transformed = value.", stringify!($name), "();")]
        /// assert_eq!(transformed.derivatives().len(), 1);
        /// ```
        ///
        /// # See also
        /// [`Self::input`] declares a measurement; [`Self::derivatives`] exposes
        /// the propagated derivatives; [`Self::std_dev`] gives the uncertainty.
        ///
        /// Read more: [Chain rule](https://en.wikipedia.org/wiki/Chain_rule).
        pub fn $name(self) -> Self {
            let (value, derivative) = math::$d(self.nominal);
            self.unary(value, derivative)
        }
    )+};
}

impl<T: Float, const N: usize> UncertainN<T, N> {
    /// Declares input `index` with its nominal value and standard deviation.
    ///
    /// # Usage
    /// Use for an independent measured input; use [`Self::exact`] for a constant.
    /// `index` must be in `0..N`; the nominal and standard deviation have the same units.
    /// The deviation must be nonnegative and not NaN; infinity is accepted.
    /// Nominals are not restricted. Reuse an index only for the same input with the same
    /// standard deviation: equal indices share identity, rather than being independent.
    ///
    /// # Errors
    /// Returns `None` if `index >= N`, or `std_dev` is negative or NaN.
    ///
    /// # Examples
    /// ```
    /// use ricemath_uncertain::UncertainN;
    /// let length = UncertainN::<f64, 1>::input(0, 3.0, 0.5).unwrap();
    /// assert_eq!(length.nominal(), 3.0);
    /// assert_eq!(length.std_dev(), 0.5);
    /// ```
    ///
    /// # See also
    /// [`Self::exact`] creates a constant; [`Self::correlated`] accepts a covariance matrix.
    ///
    /// Read more: [Propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
    ///
    /// # References
    /// Method: `docs/methods/fixed.md#UncertainN::input` (kind: definition).
    /// - No outside source: the section gives the definition or the derivation.
    pub fn input(index: usize, nominal: T, std_dev: T) -> Option<Self> {
        if index >= N || std_dev.is_nan() || std_dev < k(0.0) {
            return None;
        }
        let mut value = Self::exact(nominal);
        set1(&mut value.derivatives, index, k(1.0));
        set1(&mut value.std_devs, index, std_dev);
        Some(value)
    }

    /// Creates a value with no uncertain inputs.
    ///
    /// # Usage
    /// Use for a constant with zero uncertainty; use [`Self::input`] for a measurement.
    /// `value` may be any `T`, including infinity or NaN, in the quantity's units.
    /// No input index is occupied. An exact value keeps zero uncertainty even when
    /// its nominal value or a subsequent derivative is NaN.
    ///
    /// # Examples
    /// ```
    /// use ricemath_uncertain::UncertainN;
    /// let conversion = UncertainN::<f64, 1>::exact(2.0);
    /// assert_eq!(conversion.nominal(), 2.0);
    /// assert_eq!(conversion.std_dev(), 0.0);
    /// ```
    ///
    /// # See also
    /// [`Self::input`] declares uncertainty; [`Self::nominal`] reads the stored value.
    ///
    /// Read more: [Constant](https://en.wikipedia.org/wiki/Constant_(mathematics)).
    ///
    /// # References
    /// Method: `docs/methods/fixed.md#UncertainN::exact` (kind: definition).
    /// - No outside source: the section gives the definition or the derivation.
    pub fn exact(value: T) -> Self {
        Self {
            nominal: value,
            derivatives: [k(0.0); N],
            std_devs: [k(0.0); N],
        }
    }

    /// Creates a constant from an integer without rounding.
    ///
    /// # Usage
    /// Accepts exactly representable integers, including `i64::MIN` (-2^63).
    /// The precision is that of `T`: `f32` checks 24 bits and `f64` checks 53.
    /// For infallible `i32` input use `UncertainN::<f64, N>::from(value)`.
    ///
    /// # Errors
    /// Returns [`UncertainError::InexactInteger`] carrying the original input
    /// when the integer would be rounded. No input index is occupied.
    ///
    /// # Examples
    /// ```
    /// use ricemath_uncertain::UncertainN;
    /// let value = UncertainN::<f64, 0>::exact_i64(1_i64 << 53).unwrap();
    /// assert_eq!(value.std_dev(), 0.0);
    /// assert!(UncertainN::<f64, 0>::exact_i64((1_i64 << 53) + 1).is_err());
    /// ```
    ///
    /// # See also
    /// [`Self::exact`] accepts a float; [`Self::from_fraction`] rounds a ratio.
    ///
    /// # References
    /// Method: `docs/methods/fixed.md#UncertainN::exact_i64` (kind: definition).
    /// - No outside source: the section gives the definition or the derivation.
    pub fn exact_i64(value: i64) -> Result<Self, UncertainError> {
        let precision = if T::EPSILON == k(f64::EPSILON) {
            53
        } else {
            24
        };
        math::exact_integer(value, precision)
            .map(|nominal| Self::exact(k(nominal)))
            .ok_or(UncertainError::InexactInteger(value))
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
    /// use ricemath_uncertain::{Fraction, UncertainN};
    ///
    /// let length = UncertainN::<f64, 1>::input(0, 9.0, 0.3).unwrap(); // metres
    /// let third = UncertainN::<f64, 1>::from_fraction(Fraction::new(1, 3).unwrap()).unwrap();
    /// let part = length * third;
    /// assert!((part.nominal() - 3.0).abs() < 1e-6);
    /// assert!((part.std_dev() - 0.1).abs() < 1e-6);
    /// ```
    ///
    /// # See also
    /// [[`Self::exact`] takes a float that you rounded yourself.
    ///
    /// # References
    /// Method: `docs/methods/fixed.md#UncertainN::from_fraction` (kind: definition).
    /// - No outside source: the section gives the definition or the derivation.
    pub fn from_fraction(fraction: num_core::Fraction) -> Option<Self> {
        T::from_fraction(fraction).map(Self::exact)
    }

    /// Creates `N` correlated inputs from nominal values and a covariance matrix.
    ///
    /// # Usage
    /// Use for measurements whose covariance is known; use [`Self::input`] for
    /// independent inputs. Nominals have each quantity's units; `cov[i][j]` has the
    /// product of units of quantities `i` and `j`. Nominals are not restricted.
    /// The finite matrix must be symmetric and positive semidefinite within absolute
    /// tolerance `max(1e-12, 64 * T::EPSILON) * max(abs(cov[i][j]))`.
    /// Empty and singular matrices are valid. Prefer `f64` for tighter checks:
    /// `f32` uses about `7.63e-6` times the matrix scale instead of `1e-12`.
    /// Treat the returned values as one input basis; do not mix unrelated index bases.
    ///
    /// # Errors
    /// Returns `None` for a nonfinite covariance entry, asymmetry beyond tolerance,
    /// or a matrix that fails the positive semidefinite check. Nonfinite Cholesky
    /// residuals or factors also return `None`. Nominals are not validated.
    ///
    /// # Examples
    /// ```
    /// use ricemath_uncertain::UncertainN;
    /// let [a, b] = UncertainN::<f64, 2>::correlated(
    ///     [3.0, 2.0], [[1.0, 0.5], [0.5, 1.0]],
    /// ).unwrap();
    /// assert_eq!(a.covariance(&b), 0.5);
    /// ```
    ///
    /// # See also
    /// [`Self::input`] declares an indexed input; [`Self::covariance`] checks a pair's covariance.
    ///
    /// Read more: [Cholesky decomposition](https://en.wikipedia.org/wiki/Cholesky_decomposition).
    ///
    /// # References
    /// Method: `docs/methods/fixed.md#UncertainN::correlated` (kind: derived).
    /// - No outside source: the section gives the definition or the derivation.
    pub fn correlated(nominals: [T; N], cov: [[T; N]; N]) -> Option<[Self; N]> {
        let finite = |value: T| T::fabs(value) < k(f64::INFINITY);
        let mut scale = k(0.0);
        for &value in cov.iter().flatten() {
            if !finite(value) {
                return None;
            }
            scale = T::fmax(scale, T::fabs(value));
        }
        let tolerance = T::fmax(k(1e-12), k::<T>(64.0) * T::EPSILON) * scale;
        let mut lower = [[k::<T>(0.0); N]; N];
        for i in 0..N {
            for j in 0..=i {
                if T::fabs(at2(&cov, i, j) - at2(&cov, j, i)) > tolerance {
                    return None;
                }
                let mut residual = if i == j {
                    at2(&cov, i, i)
                } else {
                    k::<T>(0.5) * at2(&cov, i, j) + k::<T>(0.5) * at2(&cov, j, i)
                };
                for (&left, &right) in row(&lower, i).iter().zip(row(&lower, j)).take(j) {
                    residual = residual - left * right;
                }
                if !finite(residual) || (i == j && residual < -tolerance) {
                    return None;
                }
                if i == j {
                    set2(&mut lower, i, i, T::sqrt(T::fmax(residual, k(0.0))));
                } else if at2(&lower, j, j) == k(0.0) {
                    if T::fabs(residual) > tolerance {
                        return None;
                    }
                } else {
                    let entry = residual / at2(&lower, j, j);
                    set2(&mut lower, i, j, entry);
                    if !finite(entry) {
                        return None;
                    }
                }
            }
        }
        let mut out = [Self::exact(k(0.0)); N];
        for ((value, &nominal), row) in out.iter_mut().zip(&nominals).zip(lower) {
            value.nominal = nominal;
            value.derivatives = row;
            value.std_devs = [k(1.0); N];
        }
        Some(out)
    }

    /// Returns the nominal value.
    ///
    /// # Usage
    /// Use to read the central value in the quantity's units, including NaN or infinity.
    /// This does not include uncertainty; read [`Self::std_dev`] alongside it when
    /// reporting a measurement. No range check or unit conversion is performed.
    ///
    /// # Examples
    /// ```
    /// use ricemath_uncertain::UncertainN;
    /// let length = UncertainN::<f64, 1>::input(0, 3.0, 0.5).unwrap();
    /// assert_eq!(length.nominal(), 3.0);
    /// ```
    ///
    /// # See also
    /// [`Self::std_dev`] gives uncertainty in the same units; [`Self::derivatives`] gives sensitivities.
    ///
    /// Read more: [Measurement uncertainty](https://en.wikipedia.org/wiki/Measurement_uncertainty).
    ///
    /// # References
    /// Method: `docs/methods/fixed.md#UncertainN::nominal` (kind: definition).
    /// - No outside source: the section gives the definition or the derivation.
    pub fn nominal(&self) -> T {
        self.nominal
    }

    /// Returns the derivatives with respect to the inputs `0..N`.
    ///
    /// # Usage
    /// Use to inspect sensitivities in index order `0..N`; use [`Self::std_dev`] for
    /// total uncertainty. Each derivative has output units divided by its input units.
    /// Unused inputs have zero derivative; undefined active derivatives may be NaN.
    /// After [`Self::correlated`], indices refer to independent unit inputs, not the
    /// original correlated measurements. These are derivatives, not uncertainty contributions.
    ///
    /// # Examples
    /// ```
    /// use ricemath_uncertain::UncertainN;
    /// let length = UncertainN::<f64, 1>::input(0, 3.0, 0.5).unwrap();
    /// let doubled = length + length;
    /// assert_eq!(doubled.derivatives(), &[2.0]);
    /// ```
    ///
    /// # See also
    /// [`Self::std_dev`] combines sensitivities with deviations; [`Self::correlated`] changes the input basis.
    ///
    /// Read more: [Partial derivative](https://en.wikipedia.org/wiki/Partial_derivative).
    ///
    /// # References
    /// Method: `docs/methods/fixed.md#UncertainN::derivatives` (kind: definition).
    /// - No outside source: the section gives the definition or the derivation.
    pub fn derivatives(&self) -> &[T; N] {
        &self.derivatives
    }

    /// Returns the standard deviation, using a scaled norm to avoid overflow.
    ///
    /// # Usage
    /// Use for the first-order standard uncertainty in the nominal value's units.
    /// A scaled norm avoids intermediate squaring overflow; [`Self::variance`] gives
    /// squared units and can overflow sooner. Undefined active derivatives yield NaN,
    /// including when an input deviation is zero. Exact values give zero.
    /// Use `f64` when `f32` rounding, overflow, or underflow would affect the result.
    ///
    /// # Examples
    /// ```
    /// use ricemath_uncertain::UncertainN;
    /// let length = UncertainN::<f64, 1>::input(0, 3.0, 0.5).unwrap();
    /// assert_eq!(length.std_dev(), 0.5);
    /// ```
    ///
    /// # See also
    /// [`Self::variance`] gives squared uncertainty; [`Self::nominal`] gives the central value.
    ///
    /// Read more: [Standard deviation](https://en.wikipedia.org/wiki/Standard_deviation).
    ///
    /// # References
    /// Method: `docs/methods/fixed.md#UncertainN::std_dev` (kind: derived).
    /// - No outside source: the section gives the definition or the derivation.
    pub fn std_dev(&self) -> T {
        self.terms(k(1.0)).fold(k(0.0), |norm, term| {
            // Preserve undefined derivatives even if another term is infinite.
            if norm.is_nan() || term.is_nan() {
                k(f64::NAN)
            } else {
                T::hypot(norm, term)
            }
        })
    }

    /// Returns the variance of the linear approximation.
    ///
    /// # Usage
    /// Use for first-order uncertainty in squared nominal units; use [`Self::std_dev`]
    /// for reporting in the original units. This is self-covariance, so products can
    /// overflow or underflow even when the standard deviation is representable.
    /// Undefined active derivatives yield NaN; exact values give zero.
    /// Prefer `f64` if the squared result is outside the normal `f32` range.
    ///
    /// # Examples
    /// ```
    /// use ricemath_uncertain::UncertainN;
    /// let length = UncertainN::<f64, 1>::input(0, 3.0, 0.5).unwrap();
    /// assert_eq!(length.variance(), 0.25);
    /// ```
    ///
    /// # See also
    /// [`Self::std_dev`] uses a scaled norm; [`Self::covariance`] compares two values;
    /// [`crate::variance_batch`] processes slices.
    ///
    /// Read more: [Variance](https://en.wikipedia.org/wiki/Variance).
    ///
    /// # References
    /// Method: `docs/methods/fixed.md#UncertainN::variance` (kind: derived).
    /// - No outside source: the section gives the definition or the derivation.
    pub fn variance(&self) -> T {
        self.covariance(self)
    }

    /// Returns the covariance contributed by the inputs both values depend on.
    ///
    /// # Usage
    /// Use for shared-input covariance, in the product of the two quantities' units;
    /// use [`Self::correlation`] for a dimensionless measure. Both values must use the
    /// same indexed input basis and consistent input deviations. Separate measurements
    /// need separate indices; equal indices are treated as the same input.
    /// Unused inputs contribute zero; undefined shared derivatives can yield NaN.
    /// Products can overflow or underflow; prefer `f64` when `f32` range is insufficient.
    ///
    /// # Examples
    /// ```
    /// use ricemath_uncertain::UncertainN;
    /// let length = UncertainN::<f64, 1>::input(0, 3.0, 0.5).unwrap();
    /// let doubled = length + length;
    /// assert_eq!(length.covariance(&doubled), 0.5);
    /// ```
    ///
    /// # See also
    /// [`Self::correlation`] normalizes covariance; [`Self::variance`] gives self-covariance;
    /// [`crate::covariance_batch`] processes corresponding slice elements.
    ///
    /// Read more: [Covariance](https://en.wikipedia.org/wiki/Covariance).
    ///
    /// # References
    /// Method: `docs/methods/fixed.md#UncertainN::covariance` (kind: derived).
    /// - No outside source: the section gives the definition or the derivation.
    pub fn covariance(&self, other: &Self) -> T {
        self.scaled_covariance(other, k(1.0), k(1.0))
    }

    /// Returns the correlation coefficient, or NaN if either deviation is zero.
    ///
    /// # Usage
    /// Use for a dimensionless correlation coefficient; use [`Self::covariance`] when
    /// units matter. Both values must share an indexed input basis with consistent
    /// deviations. For finite, defined inputs with nonzero deviations the mathematical
    /// coefficient lies in `[-1, 1]`; floating-point results are not clamped.
    /// Zero deviation on either side returns NaN, not zero correlation.
    /// Undefined derivatives and nonfinite arithmetic can also yield NaN.
    ///
    /// # Examples
    /// ```
    /// use ricemath_uncertain::UncertainN;
    /// let length = UncertainN::<f64, 1>::input(0, 3.0, 0.5).unwrap();
    /// let doubled = length + length;
    /// assert_eq!(length.correlation(&doubled), 1.0);
    /// ```
    ///
    /// # See also
    /// [`Self::covariance`] retains units; [`Self::std_dev`] supplies the normalization.
    ///
    /// Read more: [Pearson correlation coefficient](https://en.wikipedia.org/wiki/Pearson_correlation_coefficient).
    ///
    /// # References
    /// Method: `docs/methods/fixed.md#UncertainN::correlation` (kind: derived).
    /// - No outside source: the section gives the definition or the derivation.
    pub fn correlation(&self, other: &Self) -> T {
        let (sa, sb) = (self.std_dev(), other.std_dev());
        if sa == k(0.0) || sb == k(0.0) {
            k(f64::NAN)
        } else {
            self.scaled_covariance(other, sa, sb)
        }
    }

    unary!(exp => d_exp, exp2 => d_exp2, exp_m1 => d_exp_m1, ln => d_ln, ln_1p => d_ln_1p,
        log10 => d_log10, log2 => d_log2, sqrt => d_sqrt, cbrt => d_cbrt, sin => d_sin,
        cos => d_cos, tan => d_tan, asin => d_asin, acos => d_acos, atan => d_atan,
        sinh => d_sinh, cosh => d_cosh, tanh => d_tanh, asinh => d_asinh, acosh => d_acosh,
        atanh => d_atanh, abs => d_abs, erf => d_erf, erfc => d_erfc, gamma => d_gamma);

    /// Returns `log(self, base)` with first-order propagation.
    ///
    /// # Usage
    /// Use for a dimensionless positive value with an exact, dimensionless base;
    /// use [`Self::ln`] or [`Self::log10`] for those common bases.
    /// The base must be positive and different from one. Invalid domains propagate
    /// NaN derivatives for active inputs, rather than returning an error.
    /// Do not pass a dimensional quantity or treat an uncertain base as exact.
    /// Prefer `f64` if `f32` rounding would move the value or base across a domain edge.
    ///
    /// # Examples
    /// ```
    /// use ricemath_uncertain::UncertainN;
    /// let ratio = UncertainN::<f64, 1>::input(0, 1.0, 0.5).unwrap();
    /// let result = UncertainN::log(ratio, 2.0);
    /// assert_eq!(result.nominal(), 0.0);
    /// assert!(result.std_dev() > 0.0);
    /// ```
    ///
    /// # See also
    /// [`Self::ln`] uses the natural base; [`Self::log10`] uses base ten;
    /// [`Self::log2`] uses base two.
    ///
    /// Read more: [Logarithm](https://en.wikipedia.org/wiki/Logarithm).
    ///
    /// # References
    /// Method: `docs/methods/fixed.md#UncertainN::log` (kind: derived).
    /// - No outside source: the section gives the definition or the derivation.
    pub fn log(self, base: T) -> Self {
        let (value, derivative) = math::d_log(self.nominal, base);
        self.unary(value, derivative)
    }

    /// Returns `powi(self, exponent)` with first-order propagation.
    ///
    /// # Usage
    /// Use for an exact integer exponent; use [`Self::powf`] for a fractional exponent
    /// or [`Self::pow`] for an uncertain one. The exponent is dimensionless `i32`;
    /// output units are the base units raised to that power. Negative bases are valid.
    /// At zero base, a negative exponent has an undefined derivative; exponents zero
    /// and one have derivatives zero and one. Overflow follows the scalar arithmetic.
    /// With `f32`, large `i32` exponents can round when converted to the scalar type;
    /// use `f64` when that loss of integer precision matters.
    ///
    /// # Examples
    /// ```
    /// use ricemath_uncertain::UncertainN;
    /// let length = UncertainN::<f64, 1>::input(0, 3.0, 0.5).unwrap();
    /// let area = UncertainN::powi(length, 2);
    /// assert_eq!(area.nominal(), 9.0);
    /// assert_eq!(area.std_dev(), 3.0);
    /// ```
    ///
    /// # See also
    /// [`Self::powf`] accepts a scalar exponent; [`Self::pow`] propagates exponent uncertainty;
    /// [`Self::sqrt`] computes a square root.
    ///
    /// Read more: [Exponentiation](https://en.wikipedia.org/wiki/Exponentiation).
    ///
    /// # References
    /// Method: `docs/methods/fixed.md#UncertainN::powi` (kind: derived).
    /// - No outside source: the section gives the definition or the derivation.
    pub fn powi(self, exponent: i32) -> Self {
        let (value, derivative) = math::d_powi(self.nominal, exponent);
        self.unary(value, derivative)
    }

    /// Returns `powf(self, exponent)` with first-order propagation.
    ///
    /// # Usage
    /// Use for an exact, dimensionless scalar exponent; use [`Self::powi`] for an
    /// integer or [`Self::pow`] for an uncertain exponent. Output units are base units
    /// raised to the exponent. Negative bases require an integer exponent.
    /// At zero base, exponents below one except zero have undefined derivatives;
    /// exponents zero and one have derivatives zero and one. Invalid real derivatives
    /// propagate NaN for active inputs. Prefer `f64` when `f32` rounding changes the
    /// domain or the result is outside the normal `f32` range.
    ///
    /// # Examples
    /// ```
    /// use ricemath_uncertain::UncertainN;
    /// let length = UncertainN::<f64, 1>::input(0, 3.0, 0.5).unwrap();
    /// let area = UncertainN::powf(length, 2.0);
    /// assert_eq!(area.nominal(), 9.0);
    /// assert_eq!(area.std_dev(), 3.0);
    /// ```
    ///
    /// # See also
    /// [`Self::powi`] accepts an integer exponent; [`Self::pow`] includes exponent uncertainty;
    /// [`Self::sqrt`] computes a square root.
    ///
    /// Read more: [Exponentiation](https://en.wikipedia.org/wiki/Exponentiation).
    ///
    /// # References
    /// Method: `docs/methods/fixed.md#UncertainN::powf` (kind: derived).
    /// - No outside source: the section gives the definition or the derivation.
    pub fn powf(self, exponent: T) -> Self {
        let (value, derivative) = math::d_powf(self.nominal, exponent);
        self.unary(value, derivative)
    }

    /// Returns `pow(self, rhs)`, retaining correlations between both operands.
    ///
    /// # Usage
    /// Use when the dimensionless exponent is uncertain; use [`Self::powf`] for an
    /// exact scalar exponent. Use a dimensionless, positive base for both partials
    /// to be defined. The exponent partial is undefined for a nonpositive base;
    /// the base partial follows [`Self::powf`], including its zero-base exceptions.
    /// Both operands must share an indexed input basis with consistent deviations.
    /// Undefined active partials propagate NaN. Prefer `f64` when `f32` rounding
    /// would cross a domain edge or cause overflow or underflow.
    ///
    /// # Examples
    /// ```
    /// use ricemath_uncertain::UncertainN;
    /// let base = UncertainN::<f64, 2>::input(0, 1.0, 0.5).unwrap();
    /// let exponent = UncertainN::<f64, 2>::input(1, 2.0, 0.5).unwrap();
    /// let result = UncertainN::pow(base, exponent);
    /// assert_eq!(result.nominal(), 1.0);
    /// assert_eq!(result.std_dev(), 1.0);
    /// ```
    ///
    /// # See also
    /// [`Self::powf`] holds the exponent exact; [`Self::powi`] accepts an integer exponent;
    /// [`Self::log`] computes a logarithm with an exact base.
    ///
    /// Read more: [Exponentiation](https://en.wikipedia.org/wiki/Exponentiation).
    ///
    /// # References
    /// Method: `docs/methods/fixed.md#UncertainN::pow` (kind: derived).
    /// - No outside source: the section gives the definition or the derivation.
    pub fn pow(self, rhs: Self) -> Self {
        let (value, left, right) = math::d_pow(self.nominal, rhs.nominal);
        self.combine(&rhs, value, left, right)
    }

    /// Returns `atan2(self, rhs)`, retaining correlations between both operands.
    ///
    /// # Usage
    /// Use `UncertainN::atan2(y, x)` for a quadrant-aware angle in radians; use [`Self::atan`]
    /// when a dimensionless ratio alone suffices. Coordinates must have the same units
    /// and share an indexed input basis with consistent deviations.
    /// The origin and branch cut `y == 0` with `x < 0` have undefined partials;
    /// active dependencies then propagate NaN. Do not swap the coordinate order
    /// or interpret the result as degrees. Prefer `f64` if `f32` rounding would
    /// move a coordinate onto the origin or branch cut.
    ///
    /// # Examples
    /// ```
    /// use ricemath_uncertain::UncertainN;
    /// let y = UncertainN::<f64, 1>::input(0, 0.0, 0.5).unwrap();
    /// let x = UncertainN::<f64, 1>::exact(2.0);
    /// let angle = UncertainN::atan2(y, x);
    /// assert_eq!(angle.nominal(), 0.0);
    /// assert_eq!(angle.std_dev(), 0.25);
    /// ```
    ///
    /// # See also
    /// [`Self::atan`] accepts a ratio; [`Self::hypot`] gives the radial magnitude;
    /// [`Self::sin`] takes an angle in radians.
    ///
    /// Read more: [Atan2](https://en.wikipedia.org/wiki/Atan2).
    ///
    /// # References
    /// Method: `docs/methods/fixed.md#UncertainN::atan2` (kind: derived).
    /// - No outside source: the section gives the definition or the derivation.
    pub fn atan2(self, rhs: Self) -> Self {
        let (value, left, right) = math::d_atan2(self.nominal, rhs.nominal);
        self.combine(&rhs, value, left, right)
    }

    /// Returns `hypot(self, rhs)`, retaining correlations between both operands.
    ///
    /// # Usage
    /// Use for the magnitude of two components with the same units; the result has
    /// those units. The scalar norm is scaled to avoid intermediate squaring overflow.
    /// Both operands must share an indexed input basis with consistent deviations.
    /// At the origin both partials are undefined and active inputs propagate NaN,
    /// even if their deviations are zero. Use [`Self::std_dev`] to combine a value's
    /// uncertainty contributions. Prefer `f64` when `f32` range is insufficient.
    ///
    /// # Examples
    /// ```
    /// use ricemath_uncertain::UncertainN;
    /// let x = UncertainN::<f64, 1>::input(0, 3.0, 0.5).unwrap();
    /// let y = UncertainN::<f64, 1>::exact(0.0);
    /// let radius = UncertainN::hypot(x, y);
    /// assert_eq!(radius.nominal(), 3.0);
    /// assert_eq!(radius.std_dev(), 0.5);
    /// ```
    ///
    /// # See also
    /// [`Self::atan2`] gives the direction; [`Self::sqrt`] takes a square root;
    /// [`Self::std_dev`] computes standard uncertainty.
    ///
    /// Read more: [Hypot](https://en.wikipedia.org/wiki/Hypot).
    ///
    /// # References
    /// Method: `docs/methods/fixed.md#UncertainN::hypot` (kind: derived).
    /// - No outside source: the section gives the definition or the derivation.
    pub fn hypot(self, rhs: Self) -> Self {
        let (value, left, right) = math::d_hypot(self.nominal, rhs.nominal);
        self.combine(&rhs, value, left, right)
    }

    // A zero derivative means "does not depend on this input", as an absent entry of `Uncertain`.
    fn terms(&self, scale: T) -> impl Iterator<Item = T> + '_ {
        let pairs = self.derivatives.iter().zip(&self.std_devs);
        pairs
            .filter(|(d, _)| **d != k(0.0))
            .map(move |(&d, &s)| d * s / scale)
    }

    fn scaled_covariance(&self, other: &Self, sa: T, sb: T) -> T {
        let pairs = self.derivatives.iter().zip(&other.derivatives);
        let sigmas = self.std_devs.iter().zip(&other.std_devs);
        pairs
            .zip(sigmas)
            .fold(k(0.0), |sum, ((&da, &db), (&ia, &ib))| {
                if da == k(0.0) || db == k(0.0) {
                    sum
                } else {
                    sum + (da * ia / sa) * (db * ib / sb)
                }
            })
    }

    fn unary(mut self, nominal: T, derivative: T) -> Self {
        self.nominal = nominal;
        for d in self.derivatives.iter_mut().filter(|d| **d != k(0.0)) {
            *d = *d * derivative;
        }
        self
    }

    fn combine(&self, rhs: &Self, nominal: T, left: T, right: T) -> Self {
        let mut out = Self::exact(nominal);
        for i in 0..N {
            let (a, b) = (at1(&self.derivatives, i), at1(&rhs.derivatives, i));
            let part = |factor: T, d: T| if d == k(0.0) { k(0.0) } else { factor * d };
            set1(&mut out.derivatives, i, part(left, a) + part(right, b));
            let std_dev = if a == k(0.0) {
                at1(&rhs.std_devs, i)
            } else {
                at1(&self.std_devs, i)
            };
            set1(&mut out.std_devs, i, std_dev);
        }
        out
    }
}

macro_rules! ops {
    ($($trait:ident $method:ident $assign:ident $assign_method:ident |$a:ident, $b:ident| $body:expr;)+) => {$(
        impl<T: Float, const N: usize> $trait for UncertainN<T, N> {
            type Output = Self;
            fn $method(self, rhs: Self) -> Self {
                let ($a, $b) = (self, rhs);
                $body
            }
        }
        impl<T: Float, const N: usize> $trait<T> for UncertainN<T, N> {
            type Output = Self;
            fn $method(self, rhs: T) -> Self {
                <Self as $trait>::$method(self, Self::exact(rhs))
            }
        }
        impl<T: Float, const N: usize> $assign for UncertainN<T, N> {
            fn $assign_method(&mut self, rhs: Self) {
                *self = <Self as $trait>::$method(*self, rhs);
            }
        }
        impl<T: Float, const N: usize> $assign<T> for UncertainN<T, N> {
            fn $assign_method(&mut self, rhs: T) {
                *self = <Self as $trait<T>>::$method(*self, rhs);
            }
        }
        ops!(@scalar $trait $method f32 f64);
    )+};
    (@scalar $trait:ident $method:ident $($t:ty)+) => {$(
        impl<const N: usize> $trait<UncertainN<$t, N>> for $t {
            type Output = UncertainN<$t, N>;
            fn $method(self, rhs: UncertainN<$t, N>) -> UncertainN<$t, N> {
                <UncertainN<$t, N> as $trait>::$method(UncertainN::exact(self), rhs)
            }
        }
    )+};
}
ops! {
    Add add AddAssign add_assign |a, b| a.combine(&b, a.nominal + b.nominal, k(1.0), k(1.0));
    Sub sub SubAssign sub_assign |a, b| a.combine(&b, a.nominal - b.nominal, k(1.0), k(-1.0));
    Mul mul MulAssign mul_assign |a, b| a.combine(&b, a.nominal * b.nominal, b.nominal, a.nominal);
    Div div DivAssign div_assign |a, b| {
        let q = a.nominal / b.nominal;
        a.combine(&b, q, k::<T>(1.0) / b.nominal, -(q / b.nominal))
    };
}

impl<T: Float, const N: usize> Neg for UncertainN<T, N> {
    type Output = Self;
    fn neg(self) -> Self {
        self.combine(&Self::exact(k(0.0)), -self.nominal, k(-1.0), k(0.0))
    }
}

impl<const N: usize> From<i32> for UncertainN<f64, N> {
    fn from(value: i32) -> Self {
        Self::exact(f64::from(value))
    }
}
