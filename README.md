# ricemath-uncertain

Numbers with uncertainty in Rust. A value carries its standard uncertainty and the derivatives with respect to
the measured inputs it came from, so correlations are kept: `x - x` is exactly zero with zero uncertainty, and
`(x + y) / x` uses the covariance of numerator and denominator. This is the first-order (linear) method of the
GUM, the behaviour of the Python package `uncertainties`, with a Monte Carlo mode to check it.

## Usage

The allocated core supports arithmetic and correlated inputs. The default `std`
feature enables `alloc`; `--no-default-features --features alloc` also supports the
core in `no_std` environments with an allocator. Nothing is published yet.

```rust
# #[cfg(feature = "alloc")]
# fn main() -> Result<(), ricemath_uncertain::UncertainError> {
use ricemath_uncertain::{Uncertain, covariance};

let x = Uncertain::new(10.0, 0.5)?;
let y = Uncertain::new(3.0, 0.2)?;
let total = &x + &y;
assert_eq!(total.nominal(), 13.0);
assert_eq!((&x - &x).std_dev(), 0.0);
assert_eq!(covariance(&x, &total), x.variance());
# Ok(())
# }
# #[cfg(not(feature = "alloc"))]
# fn main() {}
```

Planned for 0.1: arithmetic, the math functions of `f64` with derivatives, covariance and correlation,
correlated inputs, a Monte Carlo mode, `no_std` for microcontrollers, `f32` and `f64`, results bit-identical on
every platform (through `libm`), each function checked against `uncertainties` and against a 50-digit
calculation.

## Embedded use

Without default features the crate is `no_std` and needs no allocator
(`default-features = false`). `UncertainN<T, N>` holds a nominal value and a dense array of
derivatives with respect to `N` inputs declared by index, for `T = f32` or `f64`. It has the
arithmetic, the math functions, covariance and correlation of `Uncertain`, and correlated
inputs from a covariance matrix. With `f32` the math runs in the libm `f32` functions; the
accuracy rule and the measured errors are in `docs/f32.md`.

```rust
use ricemath_uncertain::UncertainN;

let x = UncertainN::<f32, 2>::input(0, 2.0, 0.1).unwrap();
let y = UncertainN::<f32, 2>::input(1, 3.0, 0.2).unwrap();
let z = x * y.sin() + 1.0;
assert_eq!((x - x).std_dev(), 0.0);
assert!(z.covariance(&x) > 0.0);
let cov = [[0.04, 0.01], [0.01, 0.09]];
let [a, b] = UncertainN::<f64, 2>::correlated([1.0, 2.0], cov).unwrap();
assert!((a.correlation(&b) - 1.0 / 6.0).abs() < 1e-12);
```

The gate builds `examples/no_std_check`, a `#![no_std]` crate that uses `UncertainN`
without `std` and `alloc`, for the host and, where the targets are installed, for
`thumbv7em-none-eabihf` (Cortex-M4F) and `wasm32-unknown-unknown`.

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.

Development cycle dev-001 started 2026-11-29 (standing pull request dev-001 to main).
