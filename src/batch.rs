//! Batch arithmetic over slices of [`UncertainN`]. Every lane gives the same bits as the
//! scalar operator. No allocation: lanes run in chunks of [`BATCH_CHUNK`] on the stack.
use crate::UncertainN;
use crate::math::{Float, k};
use core::fmt;
use kernel::{Lane, Op};

mod kernel;

/// The most lanes processed together on the stack.
pub const BATCH_CHUNK: usize = 64;

/// Error of a batch function.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum BatchError {
    /// The slices have different lengths.
    LengthMismatch {
        /// Length of the first input.
        a: usize,
        /// Length of the second input.
        b: usize,
        /// Length of the output.
        out: usize,
    },
}

impl fmt::Display for BatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self::LengthMismatch { a, b, out } = *self;
        write!(f, "batch length mismatch: a {a}, b {b}, out {out}")
    }
}

impl core::error::Error for BatchError {}

/// Name of the kernel in use: `"scalar"`.
#[must_use]
pub fn batch_kernel() -> &'static str {
    "scalar"
}

type Lanes<T> = [T; BATCH_CHUNK];

fn head<T>(lanes: &Lanes<T>, n: usize) -> &[T] {
    lanes.get(..n).unwrap_or_default()
}

fn head_mut<T>(lanes: &mut Lanes<T>, n: usize) -> &mut [T] {
    lanes.get_mut(..n).unwrap_or_default()
}

fn gather<T: Float, const N: usize>(
    lanes: &[UncertainN<T, N>],
    buf: &mut Lanes<T>,
    f: impl Fn(&UncertainN<T, N>) -> T,
) {
    for (dst, v) in buf.iter_mut().zip(lanes) {
        *dst = f(v);
    }
}

fn check(a: usize, b: usize, out: usize) -> Result<(), BatchError> {
    if a == b && b == out {
        Ok(())
    } else {
        Err(BatchError::LengthMismatch { a, b, out })
    }
}

fn binary<T: Float, const N: usize>(
    op: Op,
    a: &[UncertainN<T, N>],
    b: &[UncertainN<T, N>],
    out: &mut [UncertainN<T, N>],
) -> Result<(), BatchError> {
    check(a.len(), b.len(), out.len())?;
    let z = k::<T>(0.0);
    let chunks = a.chunks(BATCH_CHUNK).zip(b.chunks(BATCH_CHUNK));
    for ((a, b), out) in chunks.zip(out.chunks_mut(BATCH_CHUNK)) {
        let n = a.len();
        let [mut an, mut bn, mut nom, mut left, mut right] = [[z; BATCH_CHUNK]; 5];
        gather(a, &mut an, |v| v.nominal);
        gather(b, &mut bn, |v| v.nominal);
        kernel::nominal_and_factors(
            op,
            head(&an, n),
            head(&bn, n),
            head_mut(&mut nom, n),
            head_mut(&mut left, n),
            head_mut(&mut right, n),
        );
        for (o, &v) in out.iter_mut().zip(&nom) {
            *o = UncertainN::exact(v);
        }
        for i in 0..N {
            let [mut ad, mut bd, mut asd, mut bsd, mut od, mut os] = [[z; BATCH_CHUNK]; 6];
            gather(a, &mut ad, |v| v.derivatives.get(i).copied().unwrap_or(z));
            gather(b, &mut bd, |v| v.derivatives.get(i).copied().unwrap_or(z));
            gather(a, &mut asd, |v| v.std_devs.get(i).copied().unwrap_or(z));
            gather(b, &mut bsd, |v| v.std_devs.get(i).copied().unwrap_or(z));
            let lane = Lane {
                left: head(&left, n),
                right: head(&right, n),
                a_d: head(&ad, n),
                b_d: head(&bd, n),
                a_s: head(&asd, n),
                b_s: head(&bsd, n),
            };
            kernel::combine(&lane, head_mut(&mut od, n), head_mut(&mut os, n));
            for ((o, &d), &s) in out.iter_mut().zip(&od).zip(&os) {
                if let (Some(dd), Some(ss)) = (o.derivatives.get_mut(i), o.std_devs.get_mut(i)) {
                    (*dd, *ss) = (d, s);
                }
            }
        }
    }
    Ok(())
}

fn covariance_into<T: Float, const N: usize>(
    a: &[UncertainN<T, N>],
    b: &[UncertainN<T, N>],
    out: &mut [T],
) -> Result<(), BatchError> {
    check(a.len(), b.len(), out.len())?;
    let z = k::<T>(0.0);
    let chunks = a.chunks(BATCH_CHUNK).zip(b.chunks(BATCH_CHUNK));
    for ((a, b), out) in chunks.zip(out.chunks_mut(BATCH_CHUNK)) {
        let n = a.len();
        let mut sum = [z; BATCH_CHUNK];
        for i in 0..N {
            let [mut da, mut db, mut ia, mut ib] = [[z; BATCH_CHUNK]; 4];
            gather(a, &mut da, |v| v.derivatives.get(i).copied().unwrap_or(z));
            gather(b, &mut db, |v| v.derivatives.get(i).copied().unwrap_or(z));
            gather(a, &mut ia, |v| v.std_devs.get(i).copied().unwrap_or(z));
            gather(b, &mut ib, |v| v.std_devs.get(i).copied().unwrap_or(z));
            kernel::covariance_step(
                head(&da, n),
                head(&db, n),
                head(&ia, n),
                head(&ib, n),
                head_mut(&mut sum, n),
            );
        }
        for (o, &s) in out.iter_mut().zip(&sum) {
            *o = s;
        }
    }
    Ok(())
}

macro_rules! batch_op {
    ($($name:ident $op:ident $sym:literal;)+) => {$(
        #[doc = concat!("Sets `out[k] = a[k] ", $sym, " b[k]`, bit for bit as the scalar operator.")]
        ///
        /// # Errors
        /// Returns [`BatchError::LengthMismatch`] before any write if the lengths differ.
        ///
        /// # Examples
        /// ```
        #[doc = concat!("use ricemath_uncertain::{UncertainN, ", stringify!($name), "};")]
        /// let a = [UncertainN::<f64, 1>::input(0, 3.0, 0.5).unwrap()];
        /// let b = [UncertainN::<f64, 1>::exact(2.0)];
        /// let mut out = [UncertainN::<f64, 1>::exact(0.0)];
        #[doc = concat!(stringify!($name), "(&a, &b, &mut out).unwrap();")]
        #[doc = concat!("assert_eq!(out[0], a[0] ", $sym, " b[0]);")]
        /// ```
        pub fn $name<T: Float, const N: usize>(
            a: &[UncertainN<T, N>],
            b: &[UncertainN<T, N>],
            out: &mut [UncertainN<T, N>],
        ) -> Result<(), BatchError> {
            binary(Op::$op, a, b, out)
        }
    )+};
}
batch_op! { add_batch Add "+"; sub_batch Sub "-"; mul_batch Mul "*"; div_batch Div "/"; }

/// Sets `out[k] = a[k].covariance(&b[k])`.
///
/// # Errors
/// Returns [`BatchError::LengthMismatch`] before any write if the lengths differ.
///
/// # Examples
/// ```
/// use ricemath_uncertain::{UncertainN, covariance_batch};
/// let a = [UncertainN::<f64, 1>::input(0, 3.0, 0.5).unwrap()];
/// let mut out = [0.0];
/// covariance_batch(&a, &a, &mut out).unwrap();
/// assert_eq!(out[0], a[0].variance());
/// ```
pub fn covariance_batch<T: Float, const N: usize>(
    a: &[UncertainN<T, N>],
    b: &[UncertainN<T, N>],
    out: &mut [T],
) -> Result<(), BatchError> {
    covariance_into(a, b, out)
}

/// Sets `out[k] = values[k].variance()`.
///
/// # Errors
/// Returns [`BatchError::LengthMismatch`] before any write if the lengths differ.
///
/// # Examples
/// ```
/// use ricemath_uncertain::{UncertainN, variance_batch};
/// let v = [UncertainN::<f64, 1>::input(0, 3.0, 0.5).unwrap()];
/// let mut out = [0.0];
/// variance_batch(&v, &mut out).unwrap();
/// assert_eq!(out[0], 0.25);
/// ```
pub fn variance_batch<T: Float, const N: usize>(
    values: &[UncertainN<T, N>],
    out: &mut [T],
) -> Result<(), BatchError> {
    if values.len() != out.len() {
        return Err(BatchError::LengthMismatch {
            a: values.len(),
            b: values.len(),
            out: out.len(),
        });
    }
    covariance_into(values, values, out)
}
