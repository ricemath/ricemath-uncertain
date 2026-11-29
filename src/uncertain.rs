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
impl std::error::Error for UncertainError {}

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
    /// Creates an independent input. Negative and NaN deviations are rejected.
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
    pub fn exact(value: f64) -> Self {
        Self {
            nominal: value,
            derivatives: Vec::new(),
            std_devs: Vec::new(),
        }
    }

    /// Returns the nominal value.
    pub fn nominal(&self) -> f64 {
        self.nominal
    }

    /// Returns the standard deviation, using a scaled norm to avoid overflow.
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
                    libm::hypot(norm, term)
                }
            })
    }

    /// Returns the variance of the linear approximation.
    pub fn variance(&self) -> f64 {
        covariance(self, self)
    }

    /// Iterates over `(input identity, derivative)` in increasing identity order.
    pub fn derivatives(&self) -> impl ExactSizeIterator<Item = (VarId, f64)> + '_ {
        self.derivatives.iter().copied()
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
pub fn correlation(a: &Uncertain, b: &Uncertain) -> f64 {
    let (sa, sb) = (a.std_dev(), b.std_dev());
    if sa == 0.0 || sb == 0.0 {
        f64::NAN
    } else {
        scaled_covariance(a, b, sa, sb)
    }
}

/// Returns the symmetric covariance matrix of the given values.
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
pub fn correlated_values(
    nominals: &[f64],
    cov: &[Vec<f64>],
) -> Result<Vec<Uncertain>, UncertainError> {
    let n = nominals.len();
    if cov.len() != n || cov.iter().any(|row| row.len() != n) {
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
    for i in 0..n {
        for j in 0..i {
            if (cov[i][j] - cov[j][i]).abs() > tolerance {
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
            for k in 0..j {
                residual -= lower[i][k] * lower[j][k];
            }
            if !residual.is_finite() {
                return Err(UncertainError::NotPositiveSemidefinite);
            }
            if i == j {
                if residual < -tolerance {
                    return Err(UncertainError::NotPositiveSemidefinite);
                }
                lower[i][j] = libm::sqrt(residual.max(0.0));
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
