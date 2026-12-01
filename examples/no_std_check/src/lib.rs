//! Build check: `UncertainN` in a `#![no_std]` crate with no allocator, for `f32` and `f64`.
//!
//! The gate builds it for the host and, where the targets are installed, for
//! `thumbv7em-none-eabihf` and `wasm32-unknown-unknown`. The library is built without
//! default features, so neither `std` nor `alloc` is linked.
#![no_std]
#![forbid(unsafe_code)]

use ricemath_uncertain::UncertainN;

/// Nominal value, standard deviation and the covariance of two results.
pub type Report<T> = (T, T, T);

/// Propagates two measured inputs through math and arithmetic in `f32`.
#[must_use]
pub fn propagate_f32(x: f32, ux: f32, y: f32, uy: f32) -> Option<Report<f32>> {
    let x = UncertainN::<f32, 2>::input(0, x, ux)?;
    let y = UncertainN::<f32, 2>::input(1, y, uy)?;
    let z = (x * y).sin() + x.exp() / y.sqrt() - 2.0 * y.atan2(x).powi(2);
    Some((z.nominal(), z.std_dev(), z.covariance(&x)))
}

/// Propagates two correlated inputs in `f64`.
#[must_use]
pub fn propagate_f64(nominals: [f64; 2], cov: [[f64; 2]; 2]) -> Option<Report<f64>> {
    let [x, y] = UncertainN::correlated(nominals, cov)?;
    let z = x.ln().hypot(y.cosh()) * y.powf(1.5).tanh();
    Some((z.nominal(), z.std_dev(), z.correlation(&y)))
}
