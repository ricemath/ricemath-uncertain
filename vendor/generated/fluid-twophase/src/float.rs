//! The float trait of the crate: the checked shared number trait for `f32` and `f64`.
//!
//! Design point C1 (`PLAN.md`): the trait is sealed, so only `f32` and `f64` implement it.
//! It comes from the checked copy of the shared number crate (alias `num_core`), where every
//! function that is not exact in IEEE 754 arithmetic goes through `libm`.

pub use num_core::Float;
