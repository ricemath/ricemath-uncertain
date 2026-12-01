//! Fixed-size values for `no_std` without `alloc`: `f32` and `f64`, no allocation.
#![expect(
    clippy::indexing_slicing,
    reason = "lint standard v1 baseline: refactory clears it"
)]
use crate::math::{self, Float, k};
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
        pub fn $name(self) -> Self {
            let (value, derivative) = math::$d(self.nominal);
            self.unary(value, derivative)
        }
    )+};
}

impl<T: Float, const N: usize> UncertainN<T, N> {
    /// Declares input `index` with its nominal value and standard deviation.
    ///
    /// Returns `None` if `index >= N` or the deviation is negative or NaN.
    pub fn input(index: usize, nominal: T, std_dev: T) -> Option<Self> {
        if index >= N || std_dev.is_nan() || std_dev < k(0.0) {
            return None;
        }
        let mut value = Self::exact(nominal);
        value.derivatives[index] = k(1.0);
        value.std_devs[index] = std_dev;
        Some(value)
    }

    /// Creates a value with no uncertain inputs.
    pub fn exact(value: T) -> Self {
        Self {
            nominal: value,
            derivatives: [k(0.0); N],
            std_devs: [k(0.0); N],
        }
    }

    /// Creates `N` correlated inputs from nominal values and a covariance matrix.
    ///
    /// The Cholesky factorization and its checks are those of `correlated_values`, with
    /// the absolute tolerance `max(1e-12, 64 * T::EPSILON) * max(abs(cov[i][j]))`. Returns
    /// `None` for a non-finite entry, an asymmetric or a not positive semidefinite matrix.
    /// The derivatives of the results are with respect to `N` independent unit inputs.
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
                if T::fabs(cov[i][j] - cov[j][i]) > tolerance {
                    return None;
                }
                let mut residual = if i == j {
                    cov[i][i]
                } else {
                    k::<T>(0.5) * cov[i][j] + k::<T>(0.5) * cov[j][i]
                };
                for (&left, &right) in lower[i].iter().zip(&lower[j]).take(j) {
                    residual = residual - left * right;
                }
                if !finite(residual) || (i == j && residual < -tolerance) {
                    return None;
                }
                if i == j {
                    lower[i][i] = T::sqrt(T::fmax(residual, k(0.0)));
                } else if lower[j][j] == k(0.0) {
                    if T::fabs(residual) > tolerance {
                        return None;
                    }
                } else {
                    lower[i][j] = residual / lower[j][j];
                    if !finite(lower[i][j]) {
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
    pub fn nominal(&self) -> T {
        self.nominal
    }

    /// Returns the derivatives with respect to the inputs `0..N`.
    pub fn derivatives(&self) -> &[T; N] {
        &self.derivatives
    }

    /// Returns the standard deviation, using a scaled norm to avoid overflow.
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
    pub fn variance(&self) -> T {
        self.covariance(self)
    }

    /// Returns the covariance contributed by the inputs both values depend on.
    pub fn covariance(&self, other: &Self) -> T {
        self.scaled_covariance(other, k(1.0), k(1.0))
    }

    /// Returns the correlation coefficient, or NaN if either deviation is zero.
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
    pub fn log(self, base: T) -> Self {
        let (value, derivative) = math::d_log(self.nominal, base);
        self.unary(value, derivative)
    }

    /// Returns `powi(self, exponent)` with first-order propagation.
    pub fn powi(self, exponent: i32) -> Self {
        let (value, derivative) = math::d_powi(self.nominal, exponent);
        self.unary(value, derivative)
    }

    /// Returns `powf(self, exponent)` with first-order propagation.
    pub fn powf(self, exponent: T) -> Self {
        let (value, derivative) = math::d_powf(self.nominal, exponent);
        self.unary(value, derivative)
    }

    /// Returns `pow(self, rhs)`, retaining correlations between both operands.
    pub fn pow(self, rhs: Self) -> Self {
        let (value, left, right) = math::d_pow(self.nominal, rhs.nominal);
        self.combine(&rhs, value, left, right)
    }

    /// Returns `atan2(self, rhs)`, retaining correlations between both operands.
    pub fn atan2(self, rhs: Self) -> Self {
        let (value, left, right) = math::d_atan2(self.nominal, rhs.nominal);
        self.combine(&rhs, value, left, right)
    }

    /// Returns `hypot(self, rhs)`, retaining correlations between both operands.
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
            let (a, b) = (self.derivatives[i], rhs.derivatives[i]);
            let part = |factor: T, d: T| if d == k(0.0) { k(0.0) } else { factor * d };
            out.derivatives[i] = part(left, a) + part(right, b);
            out.std_devs[i] = if a == k(0.0) {
                rhs.std_devs[i]
            } else {
                self.std_devs[i]
            };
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
