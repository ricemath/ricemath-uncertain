//! Scalar libm boundary and analytic first derivatives.
use core::f64::consts::{LN_2, LN_10, PI};
pub(crate) use libm::{hypot, sqrt};

pub(crate) fn d_exp(x: f64) -> (f64, f64) {
    let y = libm::exp(x);
    (y, y)
}
pub(crate) fn d_exp2(x: f64) -> (f64, f64) {
    let y = libm::exp2(x);
    (y, y * LN_2)
}
pub(crate) fn d_exp_m1(x: f64) -> (f64, f64) {
    (libm::expm1(x), libm::exp(x))
}
fn defined(condition: bool, derivative: f64) -> f64 {
    if condition { derivative } else { f64::NAN }
}
fn ln(x: f64) -> f64 {
    if (0.5..=1.5).contains(&x) {
        libm::log1p(x - 1.0)
    } else {
        libm::log(x)
    }
}
pub(crate) fn d_ln(x: f64) -> (f64, f64) {
    (ln(x), defined(x > 0.0, 1.0 / x))
}
pub(crate) fn d_ln_1p(x: f64) -> (f64, f64) {
    (libm::log1p(x), defined(x > -1.0, 1.0 / (1.0 + x)))
}
pub(crate) fn d_log10(x: f64) -> (f64, f64) {
    (
        if (0.5..=1.5).contains(&x) {
            ln(x) / LN_10
        } else {
            libm::log10(x)
        },
        defined(x > 0.0, (1.0 / x) / LN_10),
    )
}
pub(crate) fn d_log2(x: f64) -> (f64, f64) {
    (
        if (0.5..=1.5).contains(&x) {
            ln(x) / LN_2
        } else {
            libm::log2(x)
        },
        defined(x > 0.0, (1.0 / x) / LN_2),
    )
}
pub(crate) fn d_log(x: f64, base: f64) -> (f64, f64) {
    let b = ln(base);
    (
        ln(x) / b,
        defined(x > 0.0 && base > 0.0 && base != 1.0, (1.0 / x) / b),
    )
}
pub(crate) fn d_sqrt(x: f64) -> (f64, f64) {
    let y = sqrt(x);
    (y, defined(x > 0.0, 0.5 / y))
}
pub(crate) fn d_cbrt(x: f64) -> (f64, f64) {
    let y = libm::cbrt(x);
    (y, defined(x != 0.0, (1.0 / y) / y / 3.0))
}
pub(crate) fn d_powf(x: f64, p: f64) -> (f64, f64) {
    let derivative = if p == 0.0 {
        0.0
    } else if p == 1.0 {
        1.0
    } else {
        defined(x != 0.0 || p > 1.0, p * libm::pow(x, p - 1.0))
    };
    (libm::pow(x, p), derivative)
}
pub(crate) fn d_powi(x: f64, p: i32) -> (f64, f64) {
    d_powf(x, f64::from(p))
}
pub(crate) fn d_pow(x: f64, p: f64) -> (f64, f64, f64) {
    let (y, dx) = d_powf(x, p);
    (y, dx, defined(x > 0.0, y * ln(x)))
}
pub(crate) fn d_sin(x: f64) -> (f64, f64) {
    (libm::sin(x), libm::cos(x))
}
pub(crate) fn d_cos(x: f64) -> (f64, f64) {
    (libm::cos(x), -libm::sin(x))
}
pub(crate) fn d_tan(x: f64) -> (f64, f64) {
    let c = libm::cos(x);
    (libm::tan(x), 1.0 / c / c)
}
pub(crate) fn d_asin(x: f64) -> (f64, f64) {
    (
        libm::asin(x),
        defined(x.abs() < 1.0, 1.0 / sqrt((1.0 - x) * (1.0 + x))),
    )
}
pub(crate) fn d_acos(x: f64) -> (f64, f64) {
    (libm::acos(x), -d_asin(x).1)
}
pub(crate) fn d_atan(x: f64) -> (f64, f64) {
    let h = hypot(1.0, x);
    (libm::atan(x), (1.0 / h) / h)
}
pub(crate) fn d_atan2(y: f64, x: f64) -> (f64, f64, f64) {
    let h = hypot(x, y);
    let valid = h != 0.0 && !(y == 0.0 && x < 0.0);
    (
        libm::atan2(y, x),
        defined(valid, (x / h) / h),
        defined(valid, -(y / h) / h),
    )
}
pub(crate) fn d_sinh(x: f64) -> (f64, f64) {
    (libm::sinh(x), libm::cosh(x))
}
pub(crate) fn d_cosh(x: f64) -> (f64, f64) {
    (libm::cosh(x), libm::sinh(x))
}
pub(crate) fn d_tanh(x: f64) -> (f64, f64) {
    let e = libm::exp(-2.0 * x.abs());
    (libm::tanh(x), 4.0 * e / ((1.0 + e) * (1.0 + e)))
}
pub(crate) fn d_asinh(x: f64) -> (f64, f64) {
    (libm::asinh(x), 1.0 / hypot(x, 1.0))
}
pub(crate) fn d_acosh(x: f64) -> (f64, f64) {
    (
        libm::acosh(x),
        defined(x > 1.0, (1.0 / sqrt(x - 1.0)) / sqrt(x + 1.0)),
    )
}
pub(crate) fn d_atanh(x: f64) -> (f64, f64) {
    (
        libm::atanh(x),
        defined(x.abs() < 1.0, (1.0 / (1.0 - x)) / (1.0 + x)),
    )
}
pub(crate) fn d_hypot(x: f64, y: f64) -> (f64, f64, f64) {
    let h = hypot(x, y);
    (h, defined(h != 0.0, x / h), defined(h != 0.0, y / h))
}
pub(crate) fn d_abs(x: f64) -> (f64, f64) {
    (x.abs(), defined(x != 0.0, if x > 0.0 { 1.0 } else { -1.0 }))
}
pub(crate) fn d_erf(x: f64) -> (f64, f64) {
    (libm::erf(x), 2.0 / sqrt(PI) * libm::exp(-x * x))
}
pub(crate) fn d_erfc(x: f64) -> (f64, f64) {
    (libm::erfc(x), -d_erf(x).1)
}

// Logarithmic derivative of gamma: recurrence to a positive asymptotic region,
// followed by the Bernoulli series through x^-16. Reflection bounds work for
// large negative arguments; reduction before sin/cos preserves pole distance.
fn digamma(mut x: f64) -> f64 {
    if x.is_nan() || x == f64::NEG_INFINITY || (x <= 0.0 && x == libm::floor(x)) {
        return f64::NAN;
    }
    if x < -32.0 {
        let r = x - libm::round(x);
        return digamma(1.0 - x) - PI * libm::cos(PI * r) / libm::sin(PI * r);
    }
    let mut correction = 0.0;
    while x < 16.0 {
        correction -= 1.0 / x;
        x += 1.0;
    }
    let z = 1.0 / x / x;
    let series = z
        * (1.0 / 12.0
            - z * (1.0 / 120.0
                - z * (1.0 / 252.0
                    - z * (1.0 / 240.0
                        - z * (1.0 / 132.0
                            - z * (691.0 / 32760.0 - z * (1.0 / 12.0 - z * (3617.0 / 8160.0))))))));
    correction + libm::log(x) - 0.5 / x - series
}
pub(crate) fn d_gamma(x: f64) -> (f64, f64) {
    let y = libm::tgamma(x);
    let derivative = libm::exp(libm::lgamma(x)) * digamma(x);
    (
        y,
        if y.is_sign_negative() {
            -derivative
        } else {
            derivative
        },
    )
}
