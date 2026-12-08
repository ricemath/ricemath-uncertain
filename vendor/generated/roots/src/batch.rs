//! Batch solvers: each lane gets the same bits as the scalar solver on its bracket, with no heap.
//!
//! `f(first, xs, values)` writes `values[i]` for lane `first + i` at `xs[i]`. `xs` has at most
//! [`BATCH_CHUNK`] elements (it can be 1). A lane that has finished or never started is passed
//! `0`; its value is ignored and not counted in `evaluations`.

pub(crate) mod kernel;

use core::fmt;

use crate::float::{BatchFloat, Float};
use crate::options::Options;
use crate::outcome::{Error, Root, Start, Stop, start};

/// The largest number of lanes of one call of the callback.
pub const BATCH_CHUNK: usize = 64;

/// Why a batch call did not run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum BatchError {
    /// The slices differ in length.
    LengthMismatch {
        /// The length of `a`.
        a: usize,
        /// The length of `b`.
        b: usize,
        /// The length of `out`.
        out: usize,
    },
}

impl fmt::Display for BatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self::LengthMismatch { a, b, out } = self;
        write!(f, "batch lengths differ: a {a}, b {b}, out {out}")
    }
}

impl core::error::Error for BatchError {}

/// The selected batch kernel: `"scalar"`, `"x86-64-v3 avx2"` or `"aarch64 neon"`.
///
/// # Usage
///
/// Use this to identify the kernel used by the batch solvers. It takes no inputs.
/// For root estimates, call [`bisect_batch()`] or [`chandrupatla_batch()`].
/// Without the opt-in `simd` feature, this always returns `"scalar"`.
/// The kernel name describes the implementation, not a requested solver method.
///
/// # Examples
///
/// ```
/// use ricemath_roots::batch::batch_kernel;
/// let mut expected = "scalar";
/// #[cfg(all(feature = "std", feature = "simd"))] if std::env::var("RICEMATH_ROOTS_BATCH_KERNEL").as_deref() != Ok("scalar") {
///     #[cfg(target_arch = "x86_64")] if std::is_x86_feature_detected!("avx2") && std::is_x86_feature_detected!("fma") {
///         expected = "x86-64-v3 avx2";
///     }
///     #[cfg(all(target_arch = "aarch64", target_feature = "neon"))] { expected = "aarch64 neon"; }
/// }
/// assert_eq!(batch_kernel(), expected);
/// ```
///
/// # See also
///
/// [`bisect_batch()`] solves lanes by halving;
/// [`chandrupatla_batch()`] uses quadratic interpolation with bisection.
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

/// [`crate::bisect()`] on every lane: `out[k]` is the result on `[a[k], b[k]]`.
///
/// # Usage
///
/// Use this for multiple brackets; choose [`crate::bisect()`] for a single function.
/// `a`, `b`, and `out` must have equal lengths; empty slices succeed without a callback.
/// Each lane needs finite ends (either order), a continuous function, and a sign change or zero.
/// Ends and `xtol` share `x` units; `rtol` is dimensionless. Tolerances must be finite
/// and nonnegative, and `max_iter` at least 1. The same options apply to every lane.
/// The callback `(first, x, values)` must fill every `values[j]` for lane `first + j`;
/// inactive lanes may appear with `x[j] == 0`, so do not assume every entry is active.
///
/// # Errors
///
/// [`BatchError::LengthMismatch`] if slice lengths differ, before calling `f`.
/// Per-lane `out` errors are [`Error::InvalidInput`] for invalid ends or options,
/// [`Error::NoSignChange`] for same-sign nonzero end values, [`Error::NonFiniteValue`]
/// for NaN or infinite function values, and [`Error::IterationLimit`] for an exhausted budget.
///
/// # Examples
///
/// ```
/// use ricemath_roots::{Error, Options, batch::bisect_batch};
/// let mut out = [Err(Error::InvalidInput { reason: "unset" })];
/// let f = |_, x: &[f64], v: &mut [f64]| v.iter_mut().zip(x).for_each(|(v, x)| *v = x - 1.5);
/// bisect_batch(f, &[0.0], &[2.0], &Options::default(), &mut out).unwrap();
/// assert_eq!(out[0].unwrap().root, 1.5);
/// ```
///
/// # See also
///
/// [`crate::bisect()`] solves one bracket; [`chandrupatla_batch()`] uses
/// quadratic interpolation with bisection for each lane; [`batch_kernel()`] identifies the kernel.
pub fn bisect_batch<T: BatchFloat, F: FnMut(usize, &[T], &mut [T])>(
    f: F,
    a: &[T],
    b: &[T],
    options: &Options<T>,
    out: &mut [Result<Root<T>, Error<T>>],
) -> Result<(), BatchError> {
    run(Method::Bisect, f, a, b, options, out)
}

/// [`crate::chandrupatla()`] on every lane: `out[k]` is the result on `[a[k], b[k]]`.
///
/// # Usage
///
/// Use this for multiple brackets; choose [`crate::chandrupatla()`] for a single function.
/// `a`, `b`, and `out` must have equal lengths; empty slices succeed without a callback.
/// Each lane needs finite ends (either order), a continuous function, and a sign change or zero.
/// Ends and `xtol` share `x` units; `rtol` is dimensionless. Tolerances must be finite
/// and nonnegative, and `max_iter` at least 1. The same options apply to every lane.
/// The callback `(first, x, values)` must fill every `values[j]` for lane `first + j`;
/// inactive lanes may appear with `x[j] == 0`, so do not assume every entry is active.
///
/// # Errors
///
/// [`BatchError::LengthMismatch`] if slice lengths differ, before calling `f`.
/// Per-lane `out` errors are [`Error::InvalidInput`] for invalid ends or options,
/// [`Error::NoSignChange`] for same-sign nonzero end values, [`Error::NonFiniteValue`]
/// for NaN or infinite function values, and [`Error::IterationLimit`] for an exhausted budget.
///
/// # Examples
///
/// ```
/// use ricemath_roots::{Error, Options, batch::chandrupatla_batch};
/// let mut out = [Err(Error::InvalidInput { reason: "unset" })];
/// let f = |_, x: &[f64], v: &mut [f64]| v.iter_mut().zip(x).for_each(|(v, x)| *v = x - 1.5);
/// chandrupatla_batch(f, &[0.0], &[2.0], &Options::default(), &mut out).unwrap();
/// assert_eq!(out[0].unwrap().root, 1.5);
/// ```
///
/// # See also
///
/// [`crate::chandrupatla()`] solves one bracket; [`bisect_batch()`] uses
/// interval halving for each lane; [`batch_kernel()`] identifies the kernel.
pub fn chandrupatla_batch<T: BatchFloat, F: FnMut(usize, &[T], &mut [T])>(
    f: F,
    a: &[T],
    b: &[T],
    options: &Options<T>,
    out: &mut [Result<Root<T>, Error<T>>],
) -> Result<(), BatchError> {
    run(Method::Chandrupatla, f, a, b, options, out)
}

#[derive(Clone, Copy)]
enum Method {
    Bisect,
    Chandrupatla,
}

fn ordered<T: Float>(a: T, b: T) -> (T, T) {
    if a < b { (a, b) } else { (b, a) }
}

/// A live lane holds three points, then their values: bisection `lo`, `hi` and an unused
/// point; Chandrupatla `a`, `b`, `c`. All live lanes have made the same number of iterations.
type State<T> = [T; 6];

type Outcome<T> = Result<Root<T>, Error<T>>;

/// The checks before an evaluation: the result of a lane that ends here.
fn finish<T: Float>(
    [x0, x1, _, v0, v1, _]: State<T>,
    code: u8,
    iterations: u32,
    max_iter: u32,
) -> Option<Outcome<T>> {
    let (root, value) = if v0.abs() <= v1.abs() {
        (x0, v0)
    } else {
        (x1, v1)
    };
    let (bracket, evaluations) = (ordered(x0, x1), iterations + 2);
    let done = |stop| Root {
        root,
        value,
        bracket,
        iterations,
        evaluations,
        stop,
    };
    match code {
        kernel::TOLERANCE => Some(Ok(done(Stop::Tolerance))),
        kernel::NO_PROGRESS => Some(Ok(done(Stop::NoProgress))),
        _ if iterations == max_iter => Some(Err(Error::IterationLimit {
            best: root,
            bracket,
            iterations,
            evaluations,
        })),
        _ => None,
    }
}

/// Takes the value at `x`: the new state, or the result of a lane that ends here.
fn update<T: Float>(
    method: Method,
    [x0, x1, x2, v0, v1, v2]: State<T>,
    (x, value): (T, T),
    iterations: u32,
) -> Result<State<T>, Outcome<T>> {
    if !value.is_finite() {
        return Err(Err(Error::NonFiniteValue { x, value }));
    }
    if value == T::ZERO {
        return Err(Ok(Root {
            root: x,
            value,
            bracket: ordered(x0, x1),
            iterations: iterations + 1,
            evaluations: iterations + 3,
            stop: Stop::ExactZero,
        }));
    }
    let flips = crate::float::opposite_signs(v0, value);
    Ok(match method {
        Method::Bisect if flips => [x0, x, x2, v0, value, v2],
        Method::Bisect => [x, x1, x2, value, v1, v2],
        Method::Chandrupatla if flips => [x, x0, x1, value, v0, v1],
        Method::Chandrupatla => [x, x1, x0, value, v1, v0],
    })
}

/// Solves one chunk of at most [`BATCH_CHUNK`] lanes, the first one being lane `first`.
fn solve_chunk<T: BatchFloat, F: FnMut(usize, &[T], &mut [T])>(
    method: Method,
    f: &mut F,
    first: usize,
    (a, b): (&[T], &[T]),
    options: &Options<T>,
    out: &mut [Outcome<T>],
) {
    let mut lanes: [Option<State<T>>; BATCH_CHUNK] = [None; BATCH_CHUNK];
    let starts = out.iter_mut().zip(&mut lanes).zip(a.iter().zip(b));
    for (i, ((out, lane), (&a, &b))) in starts.enumerate() {
        let mut one = |x: T| {
            let mut value = [T::ZERO];
            f(first + i, &[x], &mut value);
            let [value] = value;
            value
        };
        match start(&mut one, a, b, options, &mut 0) {
            Err(error) => *out = Err(error),
            Ok(Start::Done(root)) => *out = Ok(root),
            Ok(Start::Bracket { lo, hi, f_lo, f_hi }) => {
                *lane = Some(match method {
                    Method::Bisect => [lo, hi, T::ZERO, f_lo, f_hi, T::ZERO],
                    Method::Chandrupatla => [hi, lo, lo, f_hi, f_lo, f_lo],
                });
            }
        }
    }
    let n = out.len();
    let (mut next, mut values) = ([T::ZERO; BATCH_CHUNK], [T::ZERO; BATCH_CHUNK]);
    let mut code = [kernel::CONTINUE; BATCH_CHUNK];
    let next = next.get_mut(..n).unwrap_or_default();
    let values = values.get_mut(..n).unwrap_or_default();
    for iterations in 0..=options.max_iter {
        let columns: [[T; BATCH_CHUNK]; 6] = core::array::from_fn(|field| {
            lanes.map(|l| l.and_then(|l| l.get(field).copied()).unwrap_or(T::ZERO))
        });
        let all = columns.each_ref().map(|c| c.get(..n).unwrap_or_default());
        let [x0, x1, _, v0, v1, _] = all;
        match method {
            Method::Bisect => (T::BISECT)([x0, x1, v0, v1], options, next, &mut code),
            Method::Chandrupatla => (T::CHANDRUPATLA)(all, options, next, &mut code),
        }
        let checks = out.iter_mut().zip(&mut lanes);
        for ((out, lane), (next, &code)) in checks.zip(next.iter_mut().zip(&code)) {
            if let Some(end) = lane.and_then(|l| finish(l, code, iterations, options.max_iter)) {
                (*out, *lane) = (end, None);
            }
            if lane.is_none() {
                *next = T::ZERO;
            }
        }
        if lanes.iter().all(Option::is_none) {
            return;
        }
        f(first, next, values);
        let updates = out.iter_mut().zip(&mut lanes);
        for ((out, lane), (&x, &value)) in updates.zip(next.iter().zip(&*values)) {
            match lane.map(|l| update(method, l, (x, value), iterations)) {
                Some(Ok(state)) => *lane = Some(state),
                Some(Err(end)) => (*out, *lane) = (end, None),
                None => {}
            }
        }
    }
}

fn run<T: BatchFloat, F: FnMut(usize, &[T], &mut [T])>(
    method: Method,
    mut f: F,
    a: &[T],
    b: &[T],
    options: &Options<T>,
    out: &mut [Result<Root<T>, Error<T>>],
) -> Result<(), BatchError> {
    if a.len() != out.len() || b.len() != out.len() {
        let (a, b, out) = (a.len(), b.len(), out.len());
        return Err(BatchError::LengthMismatch { a, b, out });
    }
    let chunks = a.chunks(BATCH_CHUNK).zip(b.chunks(BATCH_CHUNK));
    for (i, (ends, out)) in chunks.zip(out.chunks_mut(BATCH_CHUNK)).enumerate() {
        solve_chunk(method, &mut f, i * BATCH_CHUNK, ends, options, out);
    }
    Ok(())
}
