//! Scalar libm boundary and analytic first derivatives, for `f32` and `f64`.
#[cfg(not(feature = "simd"))]
use crate::batch::kernel::{self, Lane, Op};
#[cfg(feature = "simd")]
use crate::simd::Kernels;

/// Scalar lane dispatch when the optional SIMD module is absent.
#[cfg(not(feature = "simd"))]
pub trait Kernels: Sized {
    /// Compute nominal values and derivative factors with the scalar reference.
    fn batch_nominal_and_factors(
        op: Op,
        a: &[Self],
        b: &[Self],
        nom: &mut [Self],
        left: &mut [Self],
        right: &mut [Self],
    ) where
        Self: Float,
    {
        kernel::nominal_and_factors(op, a, b, nom, left, right);
    }
    /// Combine derivatives with the scalar reference.
    fn batch_combine(lane: &Lane<'_, Self>, out_d: &mut [Self], out_s: &mut [Self])
    where
        Self: Float,
    {
        kernel::combine(lane, out_d, out_s);
    }
    /// Accumulate covariance with the scalar reference.
    fn batch_covariance_step(da: &[Self], db: &[Self], ia: &[Self], ib: &[Self], sum: &mut [Self])
    where
        Self: Float,
    {
        kernel::covariance_step(da, db, ia, ib, sum);
    }
}
#[cfg(not(feature = "simd"))]
impl Kernels for f64 {}
#[cfg(not(feature = "simd"))]
impl Kernels for f32 {}

use core::f64::consts::{LN_2, LN_10, PI};
use core::ops::{Add, Div, Mul, Neg, Sub};
#[cfg(feature = "alloc")]
pub(crate) use libm::hypot;
pub(crate) use libm::log;
pub(crate) use libm::sqrt;

/// Round-to-nearest-even `f64` to `f32`, the same bits as an `as` cast, made from the
/// bit patterns so that no lossy cast is needed.
fn f64_to_f32(value: f64) -> f32 {
    let bits = value.to_bits();
    let sign = u32::try_from(bits >> 63).unwrap_or(0) << 31;
    let exp = (bits >> 52) & 0x7FF;
    let mant = bits & ((1u64 << 52) - 1);
    let round = |m: u64, shift: u32| -> u64 {
        let (q, rem, half) = (m >> shift, m & ((1u64 << shift) - 1), 1u64 << (shift - 1));
        q + u64::from(rem > half || (rem == half && q & 1 == 1))
    };
    let magnitude: u64 = if exp == 0x7FF {
        if mant == 0 {
            0x7F80_0000
        } else {
            0x7FC0_0000 | (mant >> 29)
        }
    } else if exp >= 1151 {
        0x7F80_0000
    } else if exp >= 897 {
        let q = round(mant | (1u64 << 52), 29);
        (((exp - 896) << 23) + q - (1u64 << 23)).min(0x7F80_0000)
    } else if exp == 0 || exp < 873 {
        0
    } else {
        let shift = u32::try_from(926 - exp).unwrap_or(63);
        round(mant | (1u64 << 52), shift)
    };
    f32::from_bits(sign | u32::try_from(magnitude).unwrap_or(0x7F80_0000))
}

macro_rules! float {
    ($($name:ident($($arg:ident),+) = $f64:ident, $f32:ident;)+) => {
        /// `f32` or `f64`. Every operation calls the libm function of that type, so
        /// `f32` math runs in the libm `f32` functions. Not nameable outside the crate.
        pub trait Float:
            Copy
            + PartialOrd
            + Neg<Output = Self>
            + Add<Output = Self>
            + Sub<Output = Self>
            + Mul<Output = Self>
            + Div<Output = Self>
            + Kernels
        {
            /// The machine epsilon of the type.
            const EPSILON: Self;
            /// Rounds an `f64` constant to the type.
            fn of(value: f64) -> Self;
            /// Returns true for NaN.
            fn is_nan(self) -> bool;
            /// Rounds an exact fraction to the type once; `None` when out of range.
            fn from_fraction(fraction: num_core::Fraction) -> Option<Self>;
            $(#[doc = concat!("libm `", stringify!($f64), "` or `", stringify!($f32), "`.")]
            fn $name($($arg: Self),+) -> Self;)+
        }
        impl Float for f64 {
            const EPSILON: Self = f64::EPSILON;
            fn of(value: f64) -> Self {
                value
            }
            fn is_nan(self) -> bool {
                f64::is_nan(self)
            }
            fn from_fraction(fraction: num_core::Fraction) -> Option<Self> {
                fraction.to_float::<f64>()
            }
            $(fn $name($($arg: Self),+) -> Self {
                libm::$f64($($arg),+)
            })+
        }
        impl Float for f32 {
            const EPSILON: Self = f32::EPSILON;
            fn of(value: f64) -> Self {
                f64_to_f32(value)
            }
            fn is_nan(self) -> bool {
                f32::is_nan(self)
            }
            fn from_fraction(fraction: num_core::Fraction) -> Option<Self> {
                fraction.to_float::<f32>()
            }
            $(fn $name($($arg: Self),+) -> Self {
                libm::$f32($($arg),+)
            })+
        }
    };
}
float! {
    exp(x) = exp, expf; exp2(x) = exp2, exp2f; exp_m1(x) = expm1, expm1f; ln(x) = log, logf;
    ln_1p(x) = log1p, log1pf; log10(x) = log10, log10f; log2(x) = log2, log2f;
    sqrt(x) = sqrt, sqrtf; cbrt(x) = cbrt, cbrtf; pow(x, y) = pow, powf; sin(x) = sin, sinf;
    cos(x) = cos, cosf; tan(x) = tan, tanf; asin(x) = asin, asinf; acos(x) = acos, acosf;
    atan(x) = atan, atanf; atan2(y, x) = atan2, atan2f; sinh(x) = sinh, sinhf;
    cosh(x) = cosh, coshf; tanh(x) = tanh, tanhf; asinh(x) = asinh, asinhf;
    acosh(x) = acosh, acoshf; atanh(x) = atanh, atanhf; hypot(x, y) = hypot, hypotf;
    erf(x) = erf, erff; erfc(x) = erfc, erfcf; tgamma(x) = tgamma, tgammaf;
    lgamma(x) = lgamma, lgammaf; floor(x) = floor, floorf; round(x) = round, roundf;
    fabs(x) = fabs, fabsf; fmax(x, y) = fmax, fmaxf; copysign(x, y) = copysign, copysignf;
}

/// Convert a slice length to `f64` without an `as` cast; the result is exact below 2^53.
pub(crate) fn len_to_f64(n: usize) -> f64 {
    let n = u64::try_from(n).unwrap_or(u64::MAX);
    let lo = u32::try_from(n & 0xFFFF_FFFF).unwrap_or(u32::MAX);
    let hi = u32::try_from(n >> 32).unwrap_or(u32::MAX);
    f64::from(hi) * (f64::from(u32::MAX) + 1.0) + f64::from(lo)
}

/// Rounds an `f64` constant to `T`.
pub(crate) fn k<T: Float>(value: f64) -> T {
    T::of(value)
}

pub(crate) fn d_exp<T: Float>(x: T) -> (T, T) {
    let y = T::exp(x);
    (y, y)
}
pub(crate) fn d_exp2<T: Float>(x: T) -> (T, T) {
    let y = T::exp2(x);
    (y, y * k(LN_2))
}
pub(crate) fn d_exp_m1<T: Float>(x: T) -> (T, T) {
    (T::exp_m1(x), T::exp(x))
}
fn defined<T: Float>(condition: bool, derivative: T) -> T {
    if condition { derivative } else { k(f64::NAN) }
}
pub(crate) fn d_ln<T: Float>(x: T) -> (T, T) {
    (T::ln(x), defined(x > k(0.0), k::<T>(1.0) / x))
}
pub(crate) fn d_ln_1p<T: Float>(x: T) -> (T, T) {
    (
        T::ln_1p(x),
        defined(x > k(-1.0), k::<T>(1.0) / (k::<T>(1.0) + x)),
    )
}
pub(crate) fn d_log10<T: Float>(x: T) -> (T, T) {
    (
        T::log10(x),
        defined(x > k(0.0), (k::<T>(1.0) / x) / k(LN_10)),
    )
}
pub(crate) fn d_log2<T: Float>(x: T) -> (T, T) {
    (T::log2(x), defined(x > k(0.0), (k::<T>(1.0) / x) / k(LN_2)))
}
pub(crate) fn d_log<T: Float>(x: T, base: T) -> (T, T) {
    let b = T::ln(base);
    (
        T::ln(x) / b,
        defined(
            x > k(0.0) && base > k(0.0) && base != k(1.0),
            (k::<T>(1.0) / x) / b,
        ),
    )
}
pub(crate) fn d_sqrt<T: Float>(x: T) -> (T, T) {
    let y = T::sqrt(x);
    (y, defined(x > k(0.0), k::<T>(0.5) / y))
}
pub(crate) fn d_cbrt<T: Float>(x: T) -> (T, T) {
    let y = T::cbrt(x);
    (y, defined(x != k(0.0), (k::<T>(1.0) / y) / y / k(3.0)))
}
pub(crate) fn d_powf<T: Float>(x: T, p: T) -> (T, T) {
    let derivative = if p == k(0.0) {
        k(0.0)
    } else if p == k(1.0) {
        k(1.0)
    } else {
        defined(x != k(0.0) || p > k(1.0), p * T::pow(x, p - k(1.0)))
    };
    (T::pow(x, p), derivative)
}
pub(crate) fn d_powi<T: Float>(x: T, p: i32) -> (T, T) {
    d_powf(x, k(f64::from(p)))
}
pub(crate) fn d_pow<T: Float>(x: T, p: T) -> (T, T, T) {
    let (y, dx) = d_powf(x, p);
    (y, dx, defined(x > k(0.0), y * T::ln(x)))
}
pub(crate) fn d_sin<T: Float>(x: T) -> (T, T) {
    (T::sin(x), T::cos(x))
}
pub(crate) fn d_cos<T: Float>(x: T) -> (T, T) {
    (T::cos(x), -T::sin(x))
}
pub(crate) fn d_tan<T: Float>(x: T) -> (T, T) {
    let c = T::cos(x);
    (T::tan(x), k::<T>(1.0) / c / c)
}
pub(crate) fn d_asin<T: Float>(x: T) -> (T, T) {
    (
        T::asin(x),
        defined(
            T::fabs(x) < k(1.0),
            k::<T>(1.0) / T::sqrt((k::<T>(1.0) - x) * (k::<T>(1.0) + x)),
        ),
    )
}
pub(crate) fn d_acos<T: Float>(x: T) -> (T, T) {
    (T::acos(x), -d_asin(x).1)
}
pub(crate) fn d_atan<T: Float>(x: T) -> (T, T) {
    let h = T::hypot(k(1.0), x);
    (T::atan(x), (k::<T>(1.0) / h) / h)
}
pub(crate) fn d_atan2<T: Float>(y: T, x: T) -> (T, T, T) {
    let h = T::hypot(x, y);
    let valid = h != k(0.0) && !(y == k(0.0) && x < k(0.0));
    (
        T::atan2(y, x),
        defined(valid, (x / h) / h),
        defined(valid, -(y / h) / h),
    )
}
pub(crate) fn d_sinh<T: Float>(x: T) -> (T, T) {
    (T::sinh(x), T::cosh(x))
}
pub(crate) fn d_cosh<T: Float>(x: T) -> (T, T) {
    (T::cosh(x), T::sinh(x))
}
pub(crate) fn d_tanh<T: Float>(x: T) -> (T, T) {
    let e = T::exp(k::<T>(-2.0) * T::fabs(x));
    let one = k::<T>(1.0);
    (T::tanh(x), k::<T>(4.0) * e / ((one + e) * (one + e)))
}
pub(crate) fn d_asinh<T: Float>(x: T) -> (T, T) {
    (T::asinh(x), k::<T>(1.0) / T::hypot(x, k(1.0)))
}
pub(crate) fn d_acosh<T: Float>(x: T) -> (T, T) {
    (
        T::acosh(x),
        defined(
            x > k(1.0),
            (k::<T>(1.0) / T::sqrt(x - k(1.0))) / T::sqrt(x + k(1.0)),
        ),
    )
}
pub(crate) fn d_atanh<T: Float>(x: T) -> (T, T) {
    let one = k::<T>(1.0);
    (
        T::atanh(x),
        defined(T::fabs(x) < one, (one / (one - x)) / (one + x)),
    )
}
pub(crate) fn d_hypot<T: Float>(x: T, y: T) -> (T, T, T) {
    let h = T::hypot(x, y);
    (h, defined(h != k(0.0), x / h), defined(h != k(0.0), y / h))
}
pub(crate) fn d_abs<T: Float>(x: T) -> (T, T) {
    let sign = if x > k(0.0) { k(1.0) } else { k(-1.0) };
    (T::fabs(x), defined(x != k(0.0), sign))
}
pub(crate) fn d_erf<T: Float>(x: T) -> (T, T) {
    (T::erf(x), k::<T>(2.0) / T::sqrt(k(PI)) * T::exp(-x * x))
}
pub(crate) fn d_erfc<T: Float>(x: T) -> (T, T) {
    (T::erfc(x), -d_erf(x).1)
}

const DIGAMMA_ROOT_HI: f64 = 1.461_632_144_968_362_2;
const DIGAMMA_ROOT_LO: f64 = 9.549_995_429_965_697e-17;
const DIGAMMA_ROOT_SERIES: [f64; 16] = [
    0.967_672_245_447_621_2,
    -0.442_763_168_983_592_1,
    0.258_499_760_955_651,
    -0.163_942_705_442_406_52,
    0.107_824_050_691_262_37,
    -0.072_199_561_256_454_71,
    0.048_804_288_164_143_11,
    -0.033_161_126_474_847_36,
    0.022_597_648_232_218_104,
    -0.015_424_765_904_948_96,
    0.010_538_791_616_612_175,
    -0.007_204_534_386_356_869,
    0.004_926_781_395_729_853,
    -0.003_369_801_655_439_328,
    0.002_305_126_326_734_928,
    -0.001_576_936_771_430_197_2,
];

// Logarithmic derivative of gamma: recurrence to a positive asymptotic region,
// followed by the Bernoulli series through x^-16. Reflection bounds work for
// large negative arguments; reduction before sin/cos preserves pole distance.
fn digamma<T: Float>(mut x: T) -> T {
    if x.is_nan() || x == k(f64::NEG_INFINITY) || (x <= k(0.0) && x == T::floor(x)) {
        return k(f64::NAN);
    }
    if x < k(-32.0) {
        let r = x - T::round(x);
        return digamma(k::<T>(1.0) - x)
            - k::<T>(PI) * T::cos(k::<T>(PI) * r) / T::sin(k::<T>(PI) * r);
    }
    // Near the positive root x0 the recurrence below cancels to a small result (SVERIF F2);
    // a Taylor series about x0 keeps the relative error near one ulp. x0 = ROOT_HI + ROOT_LO
    // and the coefficients psi^(n)(x0) / n! come from mpmath 1.3.0 at 50 digits. The split
    // of x0 needs f64 precision, so f32 keeps the recurrence.
    let d = x - k(DIGAMMA_ROOT_HI);
    if T::EPSILON < k(1e-10) && T::fabs(d) < k(0.0625) {
        let d = d - k(DIGAMMA_ROOT_LO);
        let sum = DIGAMMA_ROOT_SERIES
            .iter()
            .rev()
            .fold(k::<T>(0.0), |acc, &c| acc * d + k(c));
        return sum * d;
    }
    let mut correction = k::<T>(0.0);
    while x < k(16.0) {
        correction = correction - k::<T>(1.0) / x;
        x = x + k(1.0);
    }
    let z = k::<T>(1.0) / x / x;
    let c = |value: f64| k::<T>(value);
    let series = z
        * (c(1.0 / 12.0)
            - z * (c(1.0 / 120.0)
                - z * (c(1.0 / 252.0)
                    - z * (c(1.0 / 240.0)
                        - z * (c(1.0 / 132.0)
                            - z * (c(691.0 / 32760.0)
                                - z * (c(1.0 / 12.0) - z * c(3617.0 / 8160.0))))))));
    correction + T::ln(x) - k::<T>(0.5) / x - series
}
pub(crate) fn d_gamma<T: Float>(x: T) -> (T, T) {
    let y = T::tgamma(x);
    let derivative = T::exp(T::lgamma(x)) * digamma(x);
    (
        y,
        if T::copysign(k(1.0), y) < k(0.0) {
            -derivative
        } else {
            derivative
        },
    )
}

/// Natural exponential for the Bayesian line fit (the only `libm` call it needs here).
pub(crate) fn exp_f64(x: f64) -> f64 {
    libm::exp(x)
}

/// Box-Muller transform: two independent standard normals from two uniforms in (0, 1].
pub(crate) fn box_muller(u1: f64, u2: f64) -> (f64, f64) {
    let r = sqrt(-2.0 * log(u1));
    let t = 2.0 * PI * u2;
    (r * libm::cos(t), r * libm::sin(t))
}
/// Checks significant binary digits before assembling an exact float from two words.
pub(crate) fn exact_integer(value: i64, precision: u32) -> Option<f64> {
    let magnitude = value.unsigned_abs();
    if magnitude != 0 && 64 - magnitude.leading_zeros() - magnitude.trailing_zeros() > precision {
        return None;
    }
    let high = u32::try_from(magnitude >> 32).ok()?;
    let low = u32::try_from(magnitude & u64::from(u32::MAX)).ok()?;
    let nominal = f64::from(high) * (f64::from(u32::MAX) + 1.0) + f64::from(low);
    Some(if value < 0 { -nominal } else { nominal })
}

#[cfg(test)]
mod mutants_math {
    use super::*;
    // Bounds and independent routes are specified in docs/mutants/math.md.
    fn close(actual: f64, expected: f64) {
        let header: serde_json::Value = serde_json::from_str(
            include_str!("../tests/fixtures/math_o.jsonl")
                .lines()
                .next()
                .unwrap(),
        )
        .unwrap();
        let tolerance = header["tolerance_rel"].as_f64().unwrap();
        assert!(
            actual.is_finite() && (actual - expected).abs() <= tolerance * expected.abs().max(1.0),
            "{actual:.17e} != {expected:.17e}"
        );
    }
    #[test]
    fn derivative_domain_endpoints() {
        for zero in [0.0_f64, -0.0] {
            assert!(d_log10(zero).1.is_nan());
            assert!(d_log2(zero).1.is_nan());
            assert!(d_log(zero, 2.0).1.is_nan());
            assert!(d_log(2.0, zero).1.is_nan());
            assert!(d_abs(zero).1.is_nan());
            assert!(d_pow(zero, -1.0).2.is_nan());
            assert!(d_atan2(zero, zero).1.is_nan());
            assert!(d_atan2(zero, -2.0).1.is_nan());
            assert!(d_atan2(zero, -2.0).2.is_nan());
            assert_eq!(d_atan2(zero, 2.0).1, 0.5);
        }
        for (x, base) in [(-2.0, 2.0), (2.0, 1.0), (2.0, -2.0)] {
            assert!(d_log(x, base).1.is_nan());
        }
        assert_eq!(d_powf(0.0_f64, 1.0).1, 1.0);
        assert!(d_powf(0.0_f64, 0.5).1.is_nan());
    }
    fn close_numerical(actual: f64, expected: f64) {
        let header: serde_json::Value = serde_json::from_str(
            include_str!("../tests/fixtures/math_x.jsonl")
                .lines()
                .next()
                .unwrap(),
        )
        .unwrap();
        let tolerance = header["tolerance_rel"].as_f64().unwrap();
        assert!(
            actual.is_finite() && (actual - expected).abs() <= tolerance * expected.abs().max(1.0)
        );
    }
    fn central(f: impl Fn(f64) -> f64, x: f64) -> f64 {
        let h = 1.0 / 256.0;
        let slope = |step| (f(x + step) - f(x - step)) / (2.0 * step);
        (4.0 * slope(h / 2.0) - slope(h)) / 3.0
    }
    #[test]
    fn smooth_partials_from_central_differences() {
        for (y, x) in [(3.0, 4.0), (-3.0, -4.0), (0.0, 4.0)] {
            let (_, dy, dx) = d_atan2(y, x);
            close_numerical(dy, central(|v| libm::atan2(v, x), y));
            close_numerical(dx, central(|v| libm::atan2(y, v), x));
        }
        for x in [2.0, 4.0, 8.0] {
            close_numerical(d_log10(x).1, central(libm::log10, x));
            close_numerical(d_log2(x).1, central(libm::log2, x));
            close_numerical(d_log(x, 3.0).1, central(|v| f64::ln(v) / f64::ln(3.0), x));
            close_numerical(d_powf(x, 2.0).1, central(|v| v * v, x));
            close_numerical(d_abs(-x).1, central(libm::fabs, -x));
        }
        // Saturation must retain a finite derivative even when exp(2*abs(x)) overflows.
        assert_eq!(d_tanh(400.0_f64).1.to_bits(), 0.0_f64.to_bits());
        assert_eq!(d_tanh(-400.0_f32).1.to_bits(), 0.0_f32.to_bits());
    }
    #[test]
    fn digamma_poles_recurrence_and_reflection() {
        for x in [f64::NAN, f64::NEG_INFINITY, -33.0, -32.0, -1.0, -0.0, 0.0] {
            assert!(digamma(x).is_nan(), "pole {x}");
        }
        assert_eq!(digamma(f64::INFINITY), f64::INFINITY);
        for bits in [0x7ff8_0000_0000_0001, 0xfff8_0000_0000_0001] {
            assert_eq!(digamma(f64::from_bits(bits)).to_bits(), f64::NAN.to_bits());
        }
        for x in [-31.75, -0.25, 0.25, 15.5, 16.0, 16.5, 32.25] {
            close(digamma(x + 1.0) - digamma(x), 1.0 / x);
        }
        // At negative half integers the cotangent term is exactly zero.
        for x in [-32.5, -33.5, -100.5] {
            close(digamma(x), digamma(1.0 - x));
        }
        // At quarter integers cot(pi*x) is exactly +/-1.
        for (x, cot) in [
            (-32.25, -1.0),
            (-32.75, 1.0),
            (-100.25, -1.0),
            (-1_048_576.25, -1.0),
        ] {
            close(digamma(x) - digamma(1.0 - x), -PI * cot);
        }
    }
    fn add_wide(a: (f64, f64), b: (f64, f64)) -> (f64, f64) {
        let sum = a.0 + b.0;
        let v = sum - a.0;
        let error = (a.0 - (sum - v)) + (b.0 - v) + a.1 + b.1;
        let high = sum + error;
        (high, error - (high - sum))
    }
    fn decimal_wide(text: &str) -> (f64, f64) {
        let negative = text.starts_with('-');
        let mut value = (0.0, 0.0);
        let mut scale = (1.0, 0.0);
        let mut fractional = false;
        let times_ten = |a: (f64, f64)| {
            let high = a.0 * 10.0;
            add_wide((high, libm::fma(a.0, 10.0, -high)), (a.1 * 10.0, 0.0))
        };
        for byte in text.bytes().filter(|b| *b != b'-') {
            if byte == b'.' {
                fractional = true;
            } else {
                assert!(byte.is_ascii_digit());
                value = add_wide(times_ten(value), (f64::from(byte - b'0'), 0.0));
                if fractional {
                    scale = times_ten(scale);
                }
            }
        }
        let high = value.0 / scale.0;
        let low = (libm::fma(-high, scale.0, value.0) + value.1 - high * scale.1) / scale.0;
        let result = add_wide((high, 0.0), (low, 0.0));
        if negative {
            (-result.0, -result.1)
        } else {
            result
        }
    }
    fn scale_wide(a: (f64, f64), factor: f64) -> (f64, f64) {
        let high = a.0 * factor;
        add_wide((high, libm::fma(a.0, factor, -high)), (a.1 * factor, 0.0))
    }
    fn divide_wide(a: (f64, f64), denominator: f64) -> (f64, f64) {
        let high = a.0 / denominator;
        add_wide(
            (high, 0.0),
            (
                (libm::fma(-high, denominator, a.0) + a.1) / denominator,
                0.0,
            ),
        )
    }
    // Independent convergent harmonic limit, extrapolated in 1/N; no Bernoulli series.
    fn harmonic_reference(x: f64) -> f64 {
        let ln_two = include_str!("../tests/fixtures/math_o.jsonl")
            .lines()
            .skip(1)
            .map(|line| serde_json::from_str::<serde_json::Value>(line).unwrap())
            .find(|row| {
                row["function"] == "exp2"
                    && row["nominal"].as_str().and_then(|s| s.parse::<f64>().ok()) == Some(1.0)
            })
            .unwrap();
        let ln_two = decimal_wide(ln_two["derivatives"][0].as_str().unwrap());
        let mut sum = (0.0, 0.0);
        let mut table = [(0.0, 0.0); 12];
        let first_power = if x < 0.0 { 6 } else { 5 };
        let mut next = 1 << first_power;
        let mut index = 0;
        for k in 0..(1 << (first_power + 11)) {
            // Retain the low part when adding a large integer to x.
            let denominator = add_wide((x, 0.0), (f64::from(k), 0.0));
            let high = 1.0 / denominator.0;
            let low = (libm::fma(-high, denominator.0, 1.0) - high * denominator.1) / denominator.0;
            sum = add_wide(sum, (high, low));
            if k + 1 == next {
                table[index] = add_wide(
                    scale_wide(
                        ln_two,
                        f64::from(u32::try_from(index + first_power).unwrap()),
                    ),
                    (-sum.0, -sum.1),
                );
                next *= 2;
                index += 1;
            }
        }
        for order in 1..table.len() {
            let factor = f64::from(1 << order);
            for j in 0..table.len() - order {
                table[j] = divide_wide(
                    add_wide(scale_wide(table[j + 1], factor), (-table[j].0, -table[j].1)),
                    factor - 1.0,
                );
            }
        }
        assert_eq!(
            (table[0].0 + table[0].1).to_bits(),
            (table[1].0 + table[1].1).to_bits()
        );
        table[0].0 + table[0].1
    }
    #[test]
    fn digamma_small_terms_against_harmonic_limit() {
        for line in include_str!("../docs/mutants/math.md").lines() {
            if let Some(probe) = line.strip_prefix("harmonic-probe: ") {
                let (input, bound) = probe.split_once(' ').unwrap();
                let x: f64 = input.parse().unwrap();
                let bound: f64 = bound.parse().unwrap();
                let expected = harmonic_reference(x);
                let ulp = (f64::from_bits(expected.to_bits() + 1) - expected).abs();
                assert!((digamma(x) - expected).abs() <= bound * ulp, "x={x}");
            }
        }
    }
    // Row 16: the smallest series terms move only the last bit, and only at some inputs. At
    // these inputs the result is the correctly rounded harmonic limit, so a lost bit shows.
    // The first two are in the root window; the last needs no recurrence step (x >= 16).
    #[test]
    fn digamma_last_bit_against_harmonic_limit() {
        for x in [
            1.497_124_235_368_362_3_f64,
            1.518_985_888_168_362_2,
            16.005_357_742_309_57,
        ] {
            let expected = harmonic_reference(x).to_bits();
            assert_eq!(digamma(x).to_bits(), expected, "x={x}");
        }
    }
    // Row 14: the high-order root-series terms matter most at the edge of the series window
    // (|x - x0| just below 1/16), so check both edges against the harmonic limit.
    #[test]
    fn digamma_root_series_window_edges_against_harmonic_limit() {
        // Inputs and ulp bounds are specified in docs/mutants/14-math.md.
        let mut checked = 0;
        for line in include_str!("../docs/mutants/14-math.md").lines() {
            if let Some(probe) = line.strip_prefix("window-probe: ") {
                let (input, bound) = probe.split_once(' ').unwrap();
                let x: f64 = input.parse().unwrap();
                let bound: f64 = bound.parse().unwrap();
                assert!(
                    (x - DIGAMMA_ROOT_HI).abs() < 0.0625,
                    "x={x} is outside the window"
                );
                let expected = harmonic_reference(x);
                let ulp = (f64::from_bits(expected.to_bits() + 1) - expected).abs();
                assert!((digamma(x) - expected).abs() <= bound * ulp, "x={x}");
                checked += 1;
            }
        }
        assert_eq!(checked, 4);
    }
    #[test]
    fn digamma_rounding_against_oracle_quotients() {
        let cases: serde_json::Value =
            serde_json::from_str(include_str!("../tools/oracle/cases_math.json")).unwrap();
        let mut checked = 0;
        for line in include_str!("../tests/fixtures/math_o.jsonl")
            .lines()
            .skip(1)
        {
            let row: serde_json::Value = serde_json::from_str(line).unwrap();
            let id = row["id"].as_u64().unwrap();
            let case = &cases["cases"][usize::try_from(id).unwrap()];
            if case["function"] != "gamma" || case["composed"] == true {
                continue;
            }
            let x = case["nominals"][0].as_f64().unwrap();
            let nominal: f64 = row["nominal"].as_str().unwrap().parse().unwrap();
            let slope: f64 = row["derivatives"][0].as_str().unwrap().parse().unwrap();
            close(digamma(x), slope / nominal);
            if ![2443, 2465].contains(&id) {
                continue;
            }
            let numerator = decimal_wide(row["derivatives"][0].as_str().unwrap());
            let denominator = decimal_wide(row["nominal"].as_str().unwrap());
            let high = numerator.0 / denominator.0;
            let low = (libm::fma(-high, denominator.0, numerator.0) + numerator.1
                - high * denominator.1)
                / denominator.0;
            let expected = high + low;
            assert_eq!(
                harmonic_reference(x).to_bits(),
                expected.to_bits(),
                "reference {id}"
            );
            assert_eq!(digamma(x).to_bits(), expected.to_bits(), "case {id}");
            checked += 1;
        }
        assert_eq!(checked, 2);
    }
    #[cfg(feature = "mc")]
    #[test]
    fn box_muller_unit_circle_geometry() {
        // Given radii one and two and a thirty-degree angle, both components
        // follow from a 30-60-90 triangle, independently of the transform formula.
        for (uniform, radius) in [(libm::exp(-0.5), 1.0), (libm::exp(-2.0), 2.0)] {
            let (x, y) = box_muller(uniform, 1.0 / 12.0);
            close(x, radius * sqrt(3.0) / 2.0);
            close(y, radius / 2.0);
            let (opposite_x, opposite_y) = box_muller(uniform, 7.0 / 12.0);
            close(opposite_x, -x);
            close(opposite_y, -y);
        }
    }
    #[cfg(feature = "mc")]
    #[test]
    fn box_muller_radius_quadrants_and_endpoint() {
        for u in [0.25, 0.5, 0.75, 1.0] {
            for (angle, sx, sy) in [
                (0.125, 1.0, 1.0),
                (0.375, -1.0, 1.0),
                (0.625, -1.0, -1.0),
                (0.875, 1.0, -1.0),
            ] {
                let (x, y) = box_muller(u, angle);
                close(libm::exp(-(x * x + y * y) / 2.0), u);
                close(x.abs(), y.abs());
                if u < 1.0 {
                    assert_eq!(x.signum(), sx);
                    assert_eq!(y.signum(), sy);
                } else {
                    assert_eq!(x.abs().to_bits(), 0.0_f64.to_bits());
                    assert_eq!(y.abs().to_bits(), 0.0_f64.to_bits());
                }
            }
        }
    }
}
