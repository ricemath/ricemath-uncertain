//! Numbers with uncertainty: first-order propagation with full correlation tracking.
#![forbid(unsafe_code)]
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

mod batch;
pub use batch::{
    BATCH_CHUNK, BatchError, add_batch, batch_kernel, covariance_batch, div_batch, mul_batch,
    sub_batch, variance_batch,
};
