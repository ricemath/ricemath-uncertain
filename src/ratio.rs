//! Honest limits for the ratio of two measured numbers (the interval of Fieller).
//!
//! For `a / b` the usual result `r +/- u` is misleading when `b` has a large uncertainty: the
//! true range is not symmetric and it can have no end. [`ratio_interval`](crate::ratio::ratio_interval) gives every ratio `r`
//! that agrees with the data, as a [`RatioInterval`](crate::ratio::RatioInterval). The inputs are taken as normal; `k = 1.96`
//! gives about 95 %. For a standard deviation from few readings use the Student t factor for `k`.
//! The division of the crate and its standard deviation do not change.
//!
//! The method is derived in `docs/expansion/ratio-interval-rs.md` (derived again for that note,
//! no source read). The interval is every `r` with
//! `(a - r b)^2 <= k^2 (ua^2 - 2 r c + r^2 ub^2)`, where `c` is the covariance.
//!
//! The usual form is enough when `u_b / b` is below about 5 %; this is a guide, not a limit in code.
//!
//! # References
//! - Fieller, E. C. (1954). Some Problems in Interval Estimation. Journal of the Royal
//!   Statistical Society Series B 16(2), 175-185. doi:10.1111/j.2517-6161.1954.tb00159.x.
//!   Locator: missing. Read: none (the publication data were checked in the Crossref register;
//!   the text was not read). The code uses the method of that work; the derivation is in the
//!   note named above.

use crate::math::{Float, k};
use core::fmt;

/// Error of an interval calculation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum RatioError {
    /// A value is NaN or infinite.
    NonFinite,
    /// A standard deviation is negative.
    NegativeStdDev,
    /// The correlation is outside [-1, 1].
    InvalidCorrelation,
    /// The factor `k` is not above 0.
    InvalidFactor,
    /// The denominator is 0 and has no uncertainty.
    ZeroDenominator,
}

impl fmt::Display for RatioError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::NonFinite => "a value is not finite",
            Self::NegativeStdDev => "a standard deviation is negative",
            Self::InvalidCorrelation => "the correlation is outside [-1, 1]",
            Self::InvalidFactor => "the factor k is not above 0",
            Self::ZeroDenominator => "the denominator is 0 with standard deviation 0",
        })
    }
}

impl core::error::Error for RatioError {}

/// The set of ratios that agree with the data. Only the pairs of limits that are true can be read.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub enum RatioInterval<T> {
    /// Every `r` with `lower <= r <= upper`.
    Bounded {
        /// The lower limit.
        lower: T,
        /// The upper limit.
        upper: T,
    },
    /// Every `r <= at_most` or `r >= at_least` (the denominator may be 0).
    Outside {
        /// The end of the lower part.
        at_most: T,
        /// The start of the upper part.
        at_least: T,
    },
    /// Every `r <= x`.
    AtMost(T),
    /// Every `r >= x`.
    AtLeast(T),
    /// Every ratio agrees with the data.
    Unlimited,
}

impl<T: Float> RatioInterval<T> {
    /// Returns true when the ratio `r` is in the set. NaN is never in it.
    ///
    /// # Usage
    /// Use to test a candidate ratio against the honest limits. The limits belong to the set.
    ///
    /// # Examples
    /// ```
    /// use ricemath_uncertain::ratio::ratio_interval;
    /// let i = ratio_interval(10.0_f64, 0.5, 4.0, 0.8, 0.0, 1.96).unwrap();
    /// assert!(i.contains(2.5));
    /// assert!(!i.contains(5.0));
    /// ```
    ///
    /// # See also
    /// - [`ratio_interval`]: makes the set.
    ///
    /// # References
    /// Method: `docs/methods/ratio.md#RatioInterval::contains` (kind: definition).
    /// - No outside source: the section gives the definition or the derivation.
    #[must_use]
    pub fn contains(&self, r: T) -> bool {
        if r.is_nan() {
            return false;
        }
        match *self {
            Self::Bounded { lower, upper } => r >= lower && r <= upper,
            Self::Outside { at_most, at_least } => r <= at_most || r >= at_least,
            Self::AtMost(x) => r <= x,
            Self::AtLeast(x) => r >= x,
            Self::Unlimited => true,
        }
    }
}

fn finite<T: Float>(x: T) -> bool {
    x * k(0.0) == k(0.0)
}

fn pair<T: Float>(x: T, y: T) -> (T, T) {
    if x <= y { (x, y) } else { (y, x) }
}

/// Interval of `a / b` for `a` and `b` with standard deviations and a correlation.
///
/// The calculation is in scaled values, so no square overflows or underflows for normal inputs.
///
/// # Usage
/// Use instead of `r +/- u` when `u_b / b` is not small (about 5 % or more). The inputs are taken
/// as normal; `k = 1.96` gives about 95 %. For a standard deviation from few readings use the
/// Student t factor. The kinds are: `Bounded` (the denominator is clearly not 0), `Outside` (the
/// data allow a denominator of 0 and a sign change: every ratio outside a gap), `AtMost` and
/// `AtLeast` (the edge case between them) and `Unlimited` (the data tell nothing).
///
/// # Errors
/// - [`RatioError::NonFinite`] for a value that is not finite.
/// - [`RatioError::NegativeStdDev`] for a negative standard deviation.
/// - [`RatioError::InvalidCorrelation`] for a correlation outside [-1, 1].
/// - [`RatioError::InvalidFactor`] when `k` is not above 0.
/// - [`RatioError::ZeroDenominator`] when `b` and `u_b` are both 0.
///
/// # Examples
/// ```
/// use ricemath_uncertain::ratio::{RatioInterval, ratio_interval};
/// let i = ratio_interval(10.0_f64, 0.5, 4.0, 0.8, 0.0, 1.96).unwrap();
/// match i {
///     RatioInterval::Bounded { lower, upper } => assert!(lower < 2.5 && 2.5 < upper),
///     _ => panic!("expected a bounded interval"),
/// }
/// ```
///
/// # See also
/// - [`ratio_interval_of`]: values of the crate that share inputs.
/// - [`RatioInterval::contains`]: test one ratio.
///
/// # References
/// Method: `docs/methods/ratio.md#ratio_interval` (kind: derived).
/// - see-also: Fieller, E. C., Some Problems in Interval Estimation (1954), locator missing, not read.
pub fn ratio_interval<T: Float>(
    a: T,
    u_a: T,
    b: T,
    u_b: T,
    correlation: T,
    k_factor: T,
) -> Result<RatioInterval<T>, RatioError> {
    let zero: T = k(0.0);
    let one: T = k(1.0);
    for v in [a, u_a, b, u_b, correlation, k_factor] {
        if !finite(v) {
            return Err(RatioError::NonFinite);
        }
    }
    if u_a < zero || u_b < zero {
        return Err(RatioError::NegativeStdDev);
    }
    if correlation < -one || correlation > one {
        return Err(RatioError::InvalidCorrelation);
    }
    if k_factor <= zero {
        return Err(RatioError::InvalidFactor);
    }
    if b == zero && u_b == zero {
        return Err(RatioError::ZeroDenominator);
    }
    // Scaling: r = rho * r1, with every input of order 1 (derived in the note).
    let mut s_a = T::fmax(T::fabs(a), u_a);
    if s_a == zero {
        s_a = one;
    }
    let s_b = T::fmax(T::fabs(b), u_b);
    let (a1, ua1, b1, ub1) = (a / s_a, u_a / s_a, b / s_b, u_b / s_b);
    let k2 = k_factor * k_factor;
    let big_a = (b1 - k_factor * ub1) * (b1 + k_factor * ub1);
    let big_c = (a1 - k_factor * ua1) * (a1 + k_factor * ua1);
    let big_b = a1 * b1 - k2 * correlation * ua1 * ub1;
    // D / k^2 = S - k^2 w, with S a sum of squares and w = (1 - rho^2) ua^2 ub^2.
    let p = b1 * ua1;
    let q = a1 * ub1;
    let m = p - correlation * q;
    let g = (one - correlation) * (one + correlation);
    let s = m * m + g * q * q;
    let w = g * ua1 * ua1 * ub1 * ub1;
    let d = s - k2 * w;
    let rho = s_a / s_b;
    let back = |r: T| if r == zero { zero } else { r * rho };
    let sign = if big_b < zero { -one } else { one };
    if big_a == zero {
        if big_b == zero {
            return Ok(RatioInterval::Unlimited);
        }
        let x = back(big_c / (big_b + big_b));
        return Ok(if big_b > zero {
            RatioInterval::AtLeast(x)
        } else {
            RatioInterval::AtMost(x)
        });
    }
    if big_a < zero && d <= zero {
        return Ok(RatioInterval::Unlimited);
    }
    let root = if d > zero { T::sqrt(d) } else { zero };
    let t = big_b + sign * k_factor * root;
    let r1 = t / big_a;
    let r2 = if t == zero { zero } else { big_c / t };
    let (lo, hi) = pair(back(r1), back(r2));
    Ok(if big_a > zero {
        RatioInterval::Bounded {
            lower: lo,
            upper: hi,
        }
    } else {
        RatioInterval::Outside {
            at_most: lo,
            at_least: hi,
        }
    })
}

fn correlation_of<T: Float>(cov: T, u_a: T, u_b: T) -> T {
    let zero: T = k(0.0);
    if !(u_a > zero && u_b > zero) {
        return zero;
    }
    let c = cov / u_a / u_b;
    if c > k(1.0) {
        k(1.0)
    } else if c < k(-1.0) {
        k(-1.0)
    } else {
        c
    }
}

/// Interval of `a / b` for values of the crate; the covariance comes from the shared inputs.
///
/// # Usage
/// Use when `a` and `b` come from the same measurements, for example a value divided by itself
/// (both limits are 1 when `b` is more than `k` standard deviations from 0). The covariance is
/// read from the shared inputs; see [`ratio_interval`] for the kinds and the factor `k`.
///
/// # Errors
/// As [`ratio_interval`].
///
/// # Examples
/// ```
/// use ricemath_uncertain::{Uncertain, ratio::{RatioInterval, ratio_interval_of}};
/// let x = Uncertain::new(10.0, 0.5).unwrap();
/// let i = ratio_interval_of(&x, &x, 1.96).unwrap();
/// assert_eq!(i, RatioInterval::Bounded { lower: 1.0, upper: 1.0 });
/// ```
///
/// # See also
/// - [`ratio_interval`]: plain numbers.
/// - [`ratio_interval_of_n`]: fixed-size values without allocation.
///
/// # References
/// Method: `docs/methods/ratio.md#ratio_interval_of` (kind: definition).
/// - No outside source: the section gives the definition or the derivation.
#[cfg(feature = "alloc")]
pub fn ratio_interval_of(
    a: &crate::Uncertain,
    b: &crate::Uncertain,
    k_factor: f64,
) -> Result<RatioInterval<f64>, RatioError> {
    let (ua, ub) = (a.std_dev(), b.std_dev());
    let corr = correlation_of(crate::covariance(a, b), ua, ub);
    ratio_interval(a.nominal(), ua, b.nominal(), ub, corr, k_factor)
}

/// Interval of `a / b` for fixed-size values; no allocation.
///
/// # Usage
/// As [`ratio_interval_of`], for [`crate::UncertainN`] with `f32` or `f64`.
///
/// # Errors
/// As [`ratio_interval`].
///
/// # Examples
/// ```
/// use ricemath_uncertain::{UncertainN, ratio::ratio_interval_of_n};
/// let x = UncertainN::<f64, 1>::input(0, 10.0, 0.5).unwrap();
/// let i = ratio_interval_of_n(&x, &x, 1.96).unwrap();
/// assert!(i.contains(1.0));
/// ```
///
/// # See also
/// - [`ratio_interval_of`]: the form with allocation.
///
/// # References
/// Same method and sources as [`ratio_interval_of`].
pub fn ratio_interval_of_n<T: Float, const N: usize>(
    a: &crate::UncertainN<T, N>,
    b: &crate::UncertainN<T, N>,
    k_factor: T,
) -> Result<RatioInterval<T>, RatioError> {
    let (ua, ub) = (a.std_dev(), b.std_dev());
    let corr = correlation_of(a.covariance(b), ua, ub);
    ratio_interval(a.nominal(), ua, b.nominal(), ub, corr, k_factor)
}
