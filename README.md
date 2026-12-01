# ricemath-uncertain

Numbers with uncertainty in Rust. A value carries its standard uncertainty and the derivatives with respect to
the measured inputs it came from, so correlations are kept: `x - x` is exactly zero with zero uncertainty, and
`(x + y) / x` uses the covariance of numerator and denominator. This is the first-order (linear) method of the
GUM, the behaviour of the Python package `uncertainties`, with a Monte Carlo mode to check it.

- `Uncertain` (feature `alloc`): arithmetic with `f64` and `Uncertain`, the math functions of `f64` with their
  derivatives, covariance, correlation, covariance matrix of many results, correlated inputs from a covariance
  matrix (Cholesky, singular matrices accepted).
- `UncertainN<T, N>` (no feature): the same for `f32` and `f64` with up to `N` declared inputs, `no_std`
  without an allocator.
- `monte_carlo` (feature `mc`): propagation of distributions with an in-crate deterministic generator.
- All transcendental math goes through `libm`, so results are bit-identical on every platform. The only
  dependency is `libm`. No unsafe code in the library; the C library in `capi/` and the WebAssembly module in `wasm/` use `unsafe` only at their boundary.

Version 0.1.0. Nothing is published yet.

## Features

| Feature | Default | Gives |
|---|---|---|
| `std` | yes | turns on `alloc` |
| `alloc` | through `std` | `Uncertain`, `correlated_values`, `covariance`, `correlation`, `covariance_matrix`, `erf`, `erfc`, `gamma` |
| `mc` | no | turns on `alloc`; `monte_carlo`, `McResult` |
| none | | `UncertainN<T, N>`, `no_std` without an allocator |

## Usage

### Arithmetic and correlations (`alloc`, on by default)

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

### Math functions, correlated inputs and the covariance matrix (`alloc`)

```rust
# #[cfg(feature = "alloc")]
# fn main() -> Result<(), ricemath_uncertain::UncertainError> {
use ricemath_uncertain::{Uncertain, correlated_values, correlation, covariance_matrix};

// sin(x) at x = 0.5 +/- 0.1: the deviation is |cos(0.5)| * 0.1.
let x = Uncertain::new(0.5, 0.1)?;
let s = x.sin();
assert!((s.std_dev() - libm::cos(0.5) * 0.1).abs() < 1e-15);

// Two inputs with variances 0.04 and 0.09 and covariance 0.012.
let cov = vec![vec![0.04, 0.012], vec![0.012, 0.09]];
let ab = correlated_values(&[2.0, 3.0], &cov)?;
assert!((correlation(&ab[0], &ab[1]) - 0.2).abs() < 1e-12);
let ratio = &ab[0] / &ab[1];
let product = &ab[0] * &ab[1].exp();
let m = covariance_matrix(&[ratio, product]);
assert_eq!(m.len(), 2);
assert!(m[0][1] == m[1][0]);
# Ok(())
# }
# #[cfg(not(feature = "alloc"))]
# fn main() {}
```

### Monte Carlo check (`mc`)

```rust
# #[cfg(feature = "mc")]
# fn main() -> Result<(), ricemath_uncertain::UncertainError> {
use ricemath_uncertain::{Uncertain, monte_carlo};

// exp(x) with a relative deviation of 50 %: the linear method is too small here.
let x = Uncertain::new(1.0, 0.5)?;
let linear = x.exp();
let mc = monte_carlo(&[x], |v| libm::exp(v[0]), 20_000, 20261129);
assert!(!mc.agrees_with(&linear, 0.02));
assert!(linear.std_dev() < mc.std_dev);
# Ok(())
# }
# #[cfg(not(feature = "mc"))]
# fn main() {}
```

The same seed gives the same bits on every platform. Method, test settings and measured numbers:
`docs/monte-carlo.md`.

### Embedded use (no features)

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

## Validation

Every function is checked against two routes of different kinds. Route X is the Python package
`uncertainties` 3.2.4 (binary64); route O is an mpmath 1.3.0 calculation of the derivatives at 50
decimal digits that shares no code with the crate. The fixtures are written by the committed generators
in `tools/oracle/` (`tools/oracle/README.md`, `docs/oracle-math.md`).

`cargo run --example validation_report -- validation-report.json` replays all fixture cases through
`Uncertain` and writes `validation-report.json`: per function and route the number of cases, the largest
relative error over nominal value, standard deviation and derivatives, and the tolerance of the fixture
header. The gate regenerates it and compares it with the committed file. Summary of that file:

| Fixture | Route | Cases | Largest relative error | Where | Tolerance |
|---|---|---:|---:|---|---|
| arith (+ - * / neg) | X | 2048 | 2.12e-15 | div, case 1601 | 1e-12 |
| arith (+ - * / neg) | O | 2048 | 3.16e-15 | add, case 607 | 1e-13 |
| math (31 functions) | X | 2494 | 9.53e-11 | gamma, case 2488 | 1e-12; tanh 2.40e-10, gamma 9.53e-10 |
| math (31 functions) | O | 2494 | 9.42e-14 | hypot, case 2157 | 1e-13 |

Without gamma and tanh the largest route X error of the math fixture is 5.13e-14 (cbrt). The larger
gamma and tanh values on route X are errors of route X: `uncertainties` takes the derivative of gamma by
a numerical difference and that of tanh as `1 - tanh(x)^2` (`docs/oracle-math.md`, section "Replay
contract"); route O agrees with the crate to 5.56e-14 (gamma) and 4.15e-16 (tanh). The math fixture
holds 14 singular endpoints (U4: the deviation is NaN) and route X excludes 232 named components
(`x_skip`, reasons in `docs/oracle-math.md`).

`UncertainN<f64, 4>` replays the same cases with the same tolerances, and `UncertainN<f32, 4>` replays
them against route O with the `f32` rule of `docs/f32.md`.

## Limitations

- First-order method: the result is exact only for a function that is linear over the width of the input
  distributions. For a non-linear case (large relative uncertainties, exponentials, powers, a division by a
  value near zero, a function near an extremum) check the result with the Monte Carlo mode.
- The Monte Carlo mode draws normal inputs only.
- A derivative that is not defined (for example `sqrt` at 0) gives a NaN uncertainty (design point U4).
- This crate is not a GUM certificate and not a calibration tool. It computes the propagation; it does not
  check a measurement model, the input uncertainties or their degrees of freedom, and it gives no coverage
  factor or expanded uncertainty.
- `UncertainN` tracks at most `N` inputs declared by index; with `f32` its accuracy follows `docs/f32.md`.

## C library

The C library in `capi/` provides static and shared libraries with a C99 header.
Build, linking, ownership rules and an executable example are in `docs/c-api.md`.

## JavaScript and WebAssembly

The WebAssembly module in `wasm/` exposes the C library through the JavaScript wrapper in `wasm/js/`.
Build and load instructions, ownership rules and a Node example are in `docs/wasm.md`; nothing is published.

## Citation

`CITATION.cff` holds the citation data of this crate.

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.

Development cycle dev-001 started 2026-11-29 (standing pull request dev-001 to main).
Development cycle dev-002 started 2026-11-30 (standing pull request dev-002 to main).

Development cycle 3 (dev-003) starts from the dev-002 close-out (96c948e16a30).
