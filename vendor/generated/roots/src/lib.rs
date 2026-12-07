//! One-dimensional root finding for `f32` and `f64`.
//!
//! Bracketing solvers take a closure `f` and a bracket `[a, b]` where `f` changes sign, and
//! return a [`Root`] with the final bracket, the counts and the reason why the run ended, or
//! an [`Error`]. Every solver takes the same [`Options`] (absolute and relative tolerance,
//! iteration limit) and is generic over the sealed trait [`Float`].
//!
//! Solvers are available at the crate root and through their public modules.
//!
//! The crate is `no_std` without the default feature `std`. It allocates nothing. All
//! transcendental math goes through `libm`, so results are the same bits on every platform.
//!
//! ```
//! use ricemath_roots::{Options, Stop, bisect, brent, toms748, chandrupatla, itp,
//!     ridders, newton, halley, expand_bracket};
//! let r = bisect(|x: f64| x * x * x - 2.0 * x - 5.0, 2.0, 3.0, &Options::default()).unwrap();
//! assert_eq!(r.stop, Stop::Tolerance);
//! assert!((r.root - 2.0945514815423265).abs() < 1e-11);
//! ```
#![cfg_attr(not(feature = "simd"), forbid(unsafe_code))]
#![cfg_attr(feature = "simd", deny(unsafe_code))]
#![cfg_attr(not(feature = "std"), no_std)]

mod float;
mod options;
mod outcome;
#[cfg(feature = "simd")]
#[cfg_attr(
    any(target_arch = "x86_64", target_arch = "aarch64"),
    expect(
        unsafe_code,
        reason = "SIMD kernels: std::arch intrinsics, scalar kernels are the reference"
    )
)]
mod simd;

pub mod batch;
pub mod bisect;
pub mod bracket;
pub mod brent;
pub mod chandrupatla;
pub mod implicit;
pub mod itp;
pub mod newton;
pub mod ridders;
pub mod toms748;

pub use float::{BatchFloat, Float, Scalar};
pub use options::Options;
pub use outcome::{Bracket, Error, Root, Stop};

// Root-level re-exports of the solvers.
pub use bisect::bisect;
pub use bracket::expand_bracket;
pub use brent::brent;
pub use chandrupatla::chandrupatla;
pub use implicit::attach_derivative;
pub use itp::itp;
pub use newton::{halley, newton};
pub use ridders::ridders;
pub use toms748::toms748;

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_ne!(super::VERSION, "");
    }
}
