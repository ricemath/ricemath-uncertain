//! Numbers with uncertainty: first-order propagation with full correlation tracking.
#![cfg_attr(not(feature = "simd"), forbid(unsafe_code))]
#![cfg_attr(feature = "simd", deny(unsafe_code))]
#![cfg_attr(not(feature = "std"), no_std)]
#![doc = include_str!("../README.md")]

#[cfg(feature = "alloc")]
extern crate alloc;

mod math;
#[cfg(feature = "alloc")]
mod uncertain;
#[cfg(feature = "alloc")]
pub use uncertain::{
    Uncertain, UncertainError, VarId, correlated_values, correlation, covariance,
    covariance_matrix, erf, erfc, gamma,
};
#[cfg(feature = "mc")]
mod mc;
#[cfg(feature = "mc")]
pub use mc::{McResult, monte_carlo};

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

mod fixed;
pub use fixed::UncertainN;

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

mod fit;
#[cfg(feature = "alloc")]
pub use fit::fit_parameters;
pub use fit::{
    FitError, FitStats, fit_gls, fit_line_weighted, fit_line_york, fit_linear_model,
    fit_polynomial, line_predict, work_len_gls, work_len_normal,
};
