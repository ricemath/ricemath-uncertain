//! AVX2 kernel mutation audit, row 15.
//!
//! The library declares `mod simd` only with feature `simd`, which is not a default
//! feature, so a plain `cargo test` (the run of cargo-mutants) does not compile
//! `src/simd/x86_64.rs`. This test crate compiles that file and the scalar reference
//! `src/batch/kernel.rs` itself through `#[path]`, with a small stand-in for the
//! `crate::math` items that the reference imports. A mutation of `src/simd/x86_64.rs`
//! thus changes this test binary, and the unit tests of the file (the split helpers,
//! the test helpers, and the bit-for-bit match of every kernel with the scalar
//! reference) run against the mutated code in every build.
//! Clippy does not build this file: in a test crate clippy does not report the lints
//! that the `expect` at the top of the test module of `src/simd/x86_64.rs` names, so
//! that `expect` would be unfulfilled. The library build is linted with `--features simd`.
#![cfg(all(target_arch = "x86_64", feature = "std", not(clippy)))]

/// Stand-ins for the `crate::math` items that `src/batch/kernel.rs` imports.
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
        #[expect(
            clippy::cast_possible_truncation,
            reason = "the kernels use only the constants 0, 1 and -1, exact in f32"
        )]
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
/// Hidden from the docs: the library documents it, not this test crate.
#[doc(hidden)]
#[path = "../src/batch/kernel.rs"]
pub mod kernel;

/// The library path `crate::batch::kernel`.
pub mod batch {
    pub use super::kernel;
}

#[path = "../src/simd/x86_64.rs"]
mod x86_64;

/// Each kernel name is reachable, so the file compiles as in the library.
#[test]
fn kernels_are_compiled() {
    let names = [
        core::any::type_name_of_val(&x86_64::nominal_and_factors_f64),
        core::any::type_name_of_val(&x86_64::combine_f64),
        core::any::type_name_of_val(&x86_64::covariance_step_f64),
        core::any::type_name_of_val(&x86_64::nominal_and_factors_f32),
        core::any::type_name_of_val(&x86_64::combine_f32),
        core::any::type_name_of_val(&x86_64::covariance_step_f32),
    ];
    assert!(names.iter().all(|n| n.contains("x86_64")));
}
