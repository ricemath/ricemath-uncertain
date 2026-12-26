//! Batch arithmetic over slices of [`UncertainN`]. Every lane gives the same bits as the
//! scalar operator. No allocation: lanes run in chunks of [`BATCH_CHUNK`] on the stack.
use crate::UncertainN;
use crate::math::{Float, k};
use core::fmt;
use kernel::{Lane, Op};

pub(crate) mod kernel;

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

/// Name of the kernel in use: `"x86-64-v3 avx2"`, `"aarch64 neon"` or `"scalar"`.
///
/// # Usage
/// Use to identify the selected batch implementation for diagnostics. There are
/// no inputs or units. Kernel selection does not change the scalar-equivalent
/// results; a kernel name is not a promise of a particular speedup.
///
/// # Examples
/// ```
/// use ricemath_uncertain::batch_kernel;
/// assert!(["x86-64-v3 avx2", "aarch64 neon", "scalar"].contains(&batch_kernel()));
/// ```
///
/// # See also
/// [`add_batch`] adds corresponding lanes; [`covariance_batch`] computes pairwise
/// covariance; [`variance_batch`] computes lane variances.
///
/// Read more: [SIMD](https://en.wikipedia.org/wiki/Single_instruction,_multiple_data).
///
/// # References
/// Method: `docs/methods/batch.md#batch_kernel` (kind: definition).
/// - No outside source: the section gives the definition or the derivation.
#[must_use]
pub fn batch_kernel() -> &'static str {
    #[cfg(feature = "simd")]
    {
        crate::simd::kernel_name()
    }
    #[cfg(not(feature = "simd"))]
    {
        "scalar"
    }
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

fn binary<T: Float, const N: usize>(
    op: Op,
    a: &[UncertainN<T, N>],
    b: &[UncertainN<T, N>],
    out: &mut [UncertainN<T, N>],
) -> Result<(), BatchError> {
    if !(a.len() == b.len() && b.len() == out.len()) {
        return Err(BatchError::LengthMismatch {
            a: a.len(),
            b: b.len(),
            out: out.len(),
        });
    }
    let z = k::<T>(0.0);
    let chunks = a.chunks(BATCH_CHUNK).zip(b.chunks(BATCH_CHUNK));
    for ((a, b), out) in chunks.zip(out.chunks_mut(BATCH_CHUNK)) {
        let n = a.len();
        let [mut an, mut bn, mut nom, mut left, mut right] = [[z; BATCH_CHUNK]; 5];
        gather(a, &mut an, |v| v.nominal);
        gather(b, &mut bn, |v| v.nominal);
        T::batch_nominal_and_factors(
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
            T::batch_combine(&lane, head_mut(&mut od, n), head_mut(&mut os, n));
            for ((o, &d), &s) in out.iter_mut().zip(&od).zip(&os) {
                if let (Some(dd), Some(ss)) = (o.derivatives.get_mut(i), o.std_devs.get_mut(i)) {
                    (*dd, *ss) = (d, s);
                }
            }
        }
    }
    Ok(())
}

macro_rules! batch_op {
    ($($name:ident $op:ident $sym:literal;)+) => {$(
        #[doc = concat!("Sets `out[k] = a[k] ", $sym, " b[k]`, bit for bit as the scalar operator.")]
        ///
        /// # Usage
        /// Use for elementwise arithmetic on equally sized slices, including empty slices.
        /// Each pair retains the scalar operator's input identities and units.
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
        ///
        /// # See also
        /// [`covariance_batch`] measures covariance between corresponding elements;
        /// [`variance_batch`] measures each element's variance.
        ///
        /// Read more: [Chain rule](https://en.wikipedia.org/wiki/Chain_rule).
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
/// # Usage
/// Use for corresponding pairs of slice elements; use [`variance_batch`] for
/// self-covariance. All three slices must have equal length; empty slices are valid.
/// Output units are the product of each pair's units. Each pair must share an
/// indexed input basis with consistent deviations; equal indices share identity.
/// Undefined shared derivatives can yield NaN, not an error. Products can overflow
/// or underflow; prefer `f64` when the normal `f32` range is insufficient.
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
///
/// # See also
/// [`UncertainN::covariance`] handles one pair; [`variance_batch`] computes
/// self-covariance; [`batch_kernel`] identifies the selected implementation.
///
/// Read more: [Covariance](https://en.wikipedia.org/wiki/Covariance).
///
/// # References
/// Same method and sources as [`UncertainN::covariance`].
pub fn covariance_batch<T: Float, const N: usize>(
    a: &[UncertainN<T, N>],
    b: &[UncertainN<T, N>],
    out: &mut [T],
) -> Result<(), BatchError> {
    if !(a.len() == b.len() && b.len() == out.len()) {
        return Err(BatchError::LengthMismatch {
            a: a.len(),
            b: b.len(),
            out: out.len(),
        });
    }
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
            T::batch_covariance_step(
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

/// Sets `out[k] = values[k].variance()`.
///
/// # Usage
/// Use for variances of slice elements; use [`covariance_batch`] for pairs of
/// distinct values. The input and output lengths must match; empty slices are valid.
/// Outputs have squared nominal units. Undefined active derivatives yield NaN,
/// not an error. Squaring can overflow or underflow; use [`UncertainN::std_dev`]
/// for a scaled norm in the original units, or `f64` when `f32` range is insufficient.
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
///
/// # See also
/// [`UncertainN::variance`] handles one value; [`covariance_batch`] compares pairs;
/// [`UncertainN::std_dev`] returns uncertainty in the original units.
///
/// Read more: [Variance](https://en.wikipedia.org/wiki/Variance).
///
/// # References
/// Same method and sources as [`UncertainN::variance`].
pub fn variance_batch<T: Float, const N: usize>(
    values: &[UncertainN<T, N>],
    out: &mut [T],
) -> Result<(), BatchError> {
    covariance_batch(values, values, out)
}
