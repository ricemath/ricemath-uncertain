//! Numbers with uncertainty: first-order propagation with full correlation tracking.
#![cfg_attr(not(feature = "simd"), forbid(unsafe_code))]
#![cfg_attr(feature = "simd", deny(unsafe_code))]
#![cfg_attr(not(feature = "std"), no_std)]
// The README examples use the alloc API (Uncertain), so the page is a doc only with alloc on.
#![cfg_attr(feature = "alloc", doc = include_str!("../README.md"))]

#[cfg(feature = "alloc")]
extern crate alloc;

mod math;
#[cfg(feature = "alloc")]
mod uncertain;
#[cfg(feature = "alloc")]
pub use uncertain::{
    Uncertain, VarId, correlated_values, correlation, covariance, covariance_matrix, erf, erfc,
    gamma,
};
#[cfg(feature = "mc")]
mod mc;
#[cfg(feature = "mc")]
pub use mc::{McResult, monte_carlo};

pub use num_core::Fraction;

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

mod fixed;
pub use fixed::{UncertainError, UncertainN};

#[cfg(feature = "alloc")]
mod numeric;
mod propagate;
#[cfg(feature = "alloc")]
pub use numeric::NumericError;

mod batch;
#[cfg(feature = "simd")]
#[cfg_attr(
    any(target_arch = "x86_64", target_arch = "aarch64"),
    expect(
        unsafe_code,
        reason = "SIMD kernels: std::arch intrinsics, scalar kernels are the reference"
    )
)]
mod simd;
pub use batch::{
    BATCH_CHUNK, BatchError, add_batch, batch_kernel, covariance_batch, div_batch, mul_batch,
    sub_batch, variance_batch,
};

/// Least-squares fits of data with uncertainties (not re-exported at the crate root).
pub mod fit;

/// Weighted mean of several measurements with the chi-squared check (not re-exported at the crate root).
pub mod combine;

/// Honest limits for the ratio of two measured numbers (not re-exported at the crate root).
pub mod ratio;

pub mod line_scatter;

pub mod line_bayes;
mod rng;

/// A value with its uncertainty as text, and back (not re-exported at the crate root).
pub mod format;
