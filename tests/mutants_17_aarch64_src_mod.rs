//! Mutation audit, row 17: `src/numeric.rs` and `src/simd/mod.rs`.
//!
//! `mod simd` exists only with the non-default feature `simd`, so this test crate also
//! compiles `src/simd/mod.rs` (and the scalar reference) through `#[path]`, as row 15
//! does for the AVX2 file. The unit tests of that file thus run in a plain `cargo test`.
//! Clippy skips that part for the reason given in `tests/mutants_15_x86_64.rs`.
#![cfg(feature = "std")]

use ricemath_uncertain::{NumericError, Uncertain};
use core::error::Error;

/// Stand-ins for the `crate::math` items that `src/batch/kernel.rs` imports.
#[cfg(all(target_arch = "x86_64", not(clippy)))]
pub mod math {
    use core::ops::{Add, Div, Mul, Neg, Sub};

    /// The float operations that the scalar kernels use.
    pub trait Float:
        Copy
        + PartialEq
        + Neg<Output = Self>
        + Add<Output = Self>
        + Sub<Output = Self>
        + Mul<Output = Self>
        + Div<Output = Self>
    {
        /// The value of `value` in this type.
        fn of(value: f64) -> Self;
    }

    impl Float for f64 {
        fn of(value: f64) -> Self {
            value
        }
    }

    impl Float for f32 {
        // The kernels use only the constants 0, 1 and -1, which are exact in f32.
        fn of(value: f64) -> Self {
            value as f32
        }
    }

    /// A constant in the type `T`.
    pub fn k<T: Float>(value: f64) -> T {
        T::of(value)
    }
}

/// The scalar reference kernels, as in the library.
#[cfg(all(target_arch = "x86_64", not(clippy)))]
#[doc(hidden)]
#[path = "../src/batch/kernel.rs"]
pub mod kernel;

/// The library path `crate::batch::kernel`.
#[cfg(all(target_arch = "x86_64", not(clippy)))]
pub mod batch {
    pub use super::kernel;
}

/// The dispatch module, as in the library.
#[cfg(all(target_arch = "x86_64", not(clippy)))]
#[doc(hidden)]
#[path = "../src/simd/mod.rs"]
pub mod simd;

/// Runs one uncertain input and returns the result with the points at which `f` ran.
fn run(x: f64, step: Option<f64>) -> (Option<NumericError<()>>, Vec<f64>) {
    let input = Uncertain::new(x, 0.125);
    assert!(input.is_ok(), "{x}");
    let mut points = Vec::new();
    let error = input.ok().and_then(|u| {
        Uncertain::propagate_numeric([&u], step.map(|h| [h]), |[a]| {
            points.push(a);
            Ok::<_, ()>(a)
        })
        .err()
    });
    (error, points)
}

#[test]
fn a_bad_step_is_rejected_before_any_call() {
    for h in [0.0, -0.0, -1.0, f64::INFINITY, f64::NAN] {
        let (error, points) = run(1.0, Some(h));
        assert_eq!(error, Some(NumericError::InvalidStep { index: 0 }), "{h}");
        assert!(points.is_empty(), "{h}: {points:?}");
    }
}

#[test]
fn a_step_must_move_the_input_on_both_sides() {
    // Half an epsilon at +1 or -1 moves only the point toward zero: the other one is a
    // tie that rounds back to the input.
    for x in [1.0, -1.0] {
        let (error, points) = run(x, Some(f64::EPSILON / 2.0));
        assert_eq!(error, Some(NumericError::InvalidStep { index: 0 }), "{x}");
        assert_eq!(points, [x]);
    }
}

#[test]
fn the_default_step_scales_with_the_input() {
    // The step is relative, so a power-of-two scale of the input scales every point.
    let (_, one) = run(1.0, None);
    let (_, big) = run(1024.0, None);
    assert_eq!(one.len(), 3);
    let scaled: Vec<f64> = one.iter().map(|p| p * 1024.0).collect();
    assert_eq!(big, scaled);
}

#[derive(Debug)]
struct Fail;
impl core::fmt::Display for Fail {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("it failed")
    }
}
impl Error for Fail {}

#[test]
fn errors_have_a_message_and_a_source() {
    type E = NumericError<Fail>;
    let bad = |index, upper| E::NonFiniteResult { index, upper };
    for (error, text) in [
        (
            E::StepRequired { index: 2 },
            "input 2 is zero and needs a step",
        ),
        (E::InvalidStep { index: 3 }, "invalid step for input 3"),
        (bad(None, false), "non-finite value at the centre"),
        (bad(Some(1), true), "non-finite value at input 1, plus step"),
        (
            bad(Some(0), false),
            "non-finite value at input 0, minus step",
        ),
    ] {
        assert_eq!(error.to_string(), text);
        assert!(error.source().is_none(), "{text}");
    }
    let error = E::Function(Fail);
    assert_eq!(error.to_string(), "function error: it failed");
    let source = error.source().map(ToString::to_string);
    assert_eq!(source.as_deref(), Some("it failed"));
}
