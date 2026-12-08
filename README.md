# ricemath-uncertain

This crate calculates measurement uncertainty and error propagation for engineers and scientists.
It uses GUM first-order propagation with correlation tracking.
It also uses JCGM 101 Monte Carlo propagation of distributions.

- It supports `no_std` without the default feature `std`.
- `UncertainN` uses no allocation.
- The default build has no unsafe code.
- `UncertainN` supports `f32` and `f64`. `Uncertain` uses `f64`.
- All transcendental math goes through `libm`, so results have the same bits on every platform.

## Install

```sh
cargo add ricemath-uncertain
```

Or add this line under `[dependencies]` in `Cargo.toml`:

```toml
ricemath-uncertain = "0.1"
```

For `no_std`, set `default-features = false`.

## Example

This example propagates independent length and width uncertainties into an area.
Lengths and their standard deviations are in metres.
The area and its standard deviation are in square metres.
The repeated input shows cancellation. The sum shows shared covariance.

```rust
# #[cfg(feature = "alloc")]
# fn main() -> Result<(), ricemath_uncertain::UncertainError> {
use ricemath_uncertain::{Uncertain, covariance};
let length = Uncertain::new(10.0, 0.5)?;
let width = Uncertain::new(3.0, 0.2)?;
let area = &length * &width;
assert_eq!(area.nominal(), 30.0);
assert!(area.std_dev() > 0.0);
let repeated = &length - &length;
assert_eq!(repeated.std_dev(), 0.0);
let sum = &length + &width;
assert_eq!(covariance(&length, &sum), length.variance());
# Ok(())
# }
# #[cfg(not(feature = "alloc"))]
# fn main() {}
```

A clone of an `Uncertain` keeps its input identities.
Each call to `Uncertain::new` creates an independent input.
You can use `+`, `-`, `*`, `/` and negation with uncertain values and scalars.
The model can be nonlinear across the input distributions.
In that condition, use Monte Carlo to check the linear approximation.

## What you can calculate

- [Propagate measurement uncertainty through arithmetic](docs/guide/propagate-measurement-uncertainty.md). Results from shared inputs stay correlated.
- [Compute covariance and construct correlated inputs](docs/guide/compute-covariance-and-correlated-inputs.md) with Cholesky factorization.
- [Propagate uncertainty through math functions](docs/guide/propagate-uncertainty-through-math-functions.md): logarithms, powers, trigonometry, error functions and gamma.
- [Check linear propagation with Monte Carlo](docs/guide/check-uncertainty-with-monte-carlo.md) for normally distributed inputs.
- [Propagate uncertainty without an allocator](docs/guide/propagate-uncertainty-without-alloc.md) with fixed-size `f32` or `f64` values and batch arithmetic.
- [Propagate uncertainty over slices](docs/guide/propagate-uncertainty-over-slices-with-batch-functions.md) with `add_batch`, `mul_batch` and `variance_batch`.

The [guide index](docs/guide/index.md) has a "Which function do I need?" map.

## Functions and units

The table lists each free function that the crate root exports, with the optional features.
The crate has no unit types. Use consistent units.
`U` and `V` are the units of two inputs. `1` means dimensionless.
A returned uncertainty has the same units as its nominal value.

| Function | Returns (units) | Main inputs (units) | Note |
|---|---|---|---|
| `covariance` | Covariance (`U·V`) | Two `Uncertain` values (`U`, `V`) | `alloc`; uses shared input identities. |
| `correlation` | Correlation coefficient (`1`) | Two `Uncertain` values (`U`, `V`) | `alloc`; NaN if either standard deviation is zero. |
| `covariance_matrix` | Symmetric matrix (entry `i,j`: `U_i·U_j`) | Slice of `Uncertain` values (`U_i`) | `alloc`; diagonal entries are variances. |
| `correlated_values` | Correlated `Uncertain` inputs (`U_i`) | Nominals (`U_i`), covariance matrix (`U_i·U_j`) | `alloc`; Cholesky factorization accepts singular positive semidefinite matrices. |
| `erf` | Gaussian error function (`1`) | `Uncertain` argument (`1`) | `alloc`; first-order uncertainty propagation. |
| `erfc` | Complementary error function (`1`) | `Uncertain` argument (`1`) | `alloc`; computes erfc directly. |
| `gamma` | Euler gamma function (`1`) | `Uncertain` argument (`1`) | `alloc`; undefined derivatives propagate NaN. |
| `monte_carlo` | `McResult`: mean, standard deviation, quantiles (output units) | Inputs (`U_i`), model closure, sample count and seed (`1`) | `mc`; correlated normal draws; see [method](docs/monte-carlo.md). |
| `add_batch` | Writes sums (`U`); `Result<(), BatchError>` | Two `UncertainN` slices and output slice (`U`) | No feature required; scalar-equivalent lanes. |
| `sub_batch` | Writes differences (`U`); `Result<(), BatchError>` | Two `UncertainN` slices and output slice (`U`) | No feature required; scalar-equivalent lanes. |
| `mul_batch` | Writes products (`U·V`); `Result<(), BatchError>` | `UncertainN` slices (`U`, `V`), output (`U·V`) | No feature required; scalar-equivalent lanes. |
| `div_batch` | Writes ratios (`U/V`); `Result<(), BatchError>` | `UncertainN` slices (`U`, `V`), output (`U/V`) | No feature required; scalar-equivalent lanes. |
| `covariance_batch` | Writes covariances (`U·V`); `Result<(), BatchError>` | `UncertainN` slices (`U`, `V`), scalar output (`U·V`) | No feature required; one covariance per lane. |
| `variance_batch` | Writes variances (`U²`); `Result<(), BatchError>` | `UncertainN` slice (`U`), scalar output (`U²`) | No feature required; one variance per lane. |
| `batch_kernel` | Kernel name (text; no units) | None | Reports scalar, x86-64-v3 AVX2, or aarch64 NEON kernel. |

Use `Uncertain` (feature `alloc`, `f64`) or `UncertainN<T, N>` (all feature sets).
Both have `nominal`, `std_dev`, `variance` and `derivatives`.
Nominals and deviations use the units of the quantity. Variances use squared units.
Derivatives use output units divided by input units.
`UncertainN` also has the methods `covariance` and `correlation`.
`UncertainN::input(index, nominal, std_dev)` declares a shared input by its index.
Keep each index and its deviation the same through a calculation.

Both types have these methods: `exp`, `exp2`, `exp_m1`, `ln`, `ln_1p`, `log10`, `log2`, `log`, `sqrt`, `cbrt`, `powi`, `powf`, `pow`, `sin`, `cos`, `tan`, `asin`, `acos`, `atan`, `atan2`, `sinh`, `cosh`, `tanh`, `asinh`, `acosh`, `atanh`, `abs` and `hypot`.
`UncertainN` has `erf`, `erfc` and `gamma` as methods. For `Uncertain`, use the free functions.

- Trigonometric inputs and inverse trigonometric outputs use radians.
- Logarithms, exponentials, hyperbolic functions and special functions use dimensionless arguments.
- Powers and roots change the units.
- `abs` and `hypot` keep the units.
- `atan2` takes two inputs with the same units.

The [derivative domains](docs/derivatives.md) give the rules for each method.

## Errors and number types

`Uncertain::new` returns `UncertainError::InvalidStdDev` for a negative or NaN standard deviation.
It accepts negative zero.
It accepts positive infinity, but the propagated results can be nonfinite.
`Uncertain::new` and `correlated_values` can return `VarIdExhausted` when no input identity is left.
`Uncertain::exact` creates a value with no uncertain inputs.

`correlated_values` returns these `UncertainError` variants:

| Error | Input rule |
|---|---|
| `DimensionMismatch` | Matrix dimensions must match the nominals; ragged matrices are invalid. |
| `NonFiniteCovariance` | All covariance entries must be finite. |
| `NotSymmetric` | Covariance must be symmetric within the documented tolerance. |
| `NotPositiveSemidefinite` | Cholesky residuals must satisfy the positive semidefinite check. |

It accepts empty inputs and singular positive semidefinite matrices.
The [core specification](docs/core-spec.md) gives the matrix-relative tolerance and residual rules.

`UncertainN::input` returns `None` for an index outside `0..N`, or a negative or NaN deviation.
`UncertainN::correlated` returns `None` for a nonfinite, asymmetric or non-positive-semidefinite covariance matrix.
The [f32 specification](docs/f32.md) gives its tolerance for each type.

Batch functions return `BatchError::LengthMismatch` when slice lengths differ.
They return it before they write output. Empty slices are valid.

Math domain errors do not return `UncertainError`.
The nominal results follow `libm`. An undefined derivative gives a NaN uncertainty.
For example, `sqrt` of an uncertain zero has an undefined derivative.

`monte_carlo` returns NaN summary fields for zero samples.
It does the same for an input covariance matrix that it cannot factor.
Its standard deviation uses the sample divisor `samples - 1`.
Thus one sample gives a NaN standard deviation.
Monte Carlo supports normal input distributions only.
Its output is a sample summary. It is not a general accuracy guarantee.

| Feature selection | Available types and functions |
|---|---|
| Default `std` | Turns on `alloc`. `Uncertain` and the root functions that allocate use `f64`. |
| `default-features = false` | `no_std`, no allocator: `UncertainN<f32, N>`, `UncertainN<f64, N>` and batch functions. |
| No defaults, `features = ["alloc"]` | `no_std` with an allocator: also `Uncertain` and the root functions that allocate. |
| `features = ["mc"]` | Turns on `alloc`, `monte_carlo` and `McResult`. It also works without `std`. |

`UncertainN` tracks a maximum of `N` declared inputs.
The library depends on `libm` and `ricemath-core`.
The [f32 replay rule](docs/f32.md) separates input rounding from arithmetic error.
Do not apply the `f64` tolerances to `f32`.

## Accuracy and validation

The [validation report](docs/validation-report.json) records a replay of `Uncertain` (`f64`) against two routes:

- Route X: `uncertainties` 3.2.4, binary64.
- Route O: independent mpmath 1.3.0 derivatives at 50 decimal digits.

Each route has 2,048 arithmetic cases and 2,494 math cases.
The math cases include 14 endpoints with an undefined derivative.
Only route X skips 232 named components.

| Cases | Largest relative error, route X | Largest relative error, route O |
|---|---|---|
| Arithmetic | `2.12e-15` | `3.16e-15` |
| Math | `9.53e-11` | `9.42e-14` |

The error is the largest one over nominal values, standard deviations and derivatives.
It is an absolute error when the reference is zero.
These are fixture results. They are not bounds for each input.
The repository checks make the report again and check the tolerances in the fixture headers.

These documents give the separate contracts: [route exclusions](docs/oracle-math.md#replay-contract), [function validation](docs/validation/README.md), [fixed-size replay](docs/f32.md) and [Monte Carlo checks](docs/monte-carlo.md).

## Batch functions and SIMD

<<<<<<< HEAD
`add_batch`, `sub_batch`, `mul_batch`, `div_batch`, `covariance_batch` and `variance_batch` work on slices of `UncertainN`.
They do not allocate, and they work without `std`.
Their results have the same bits as the scalar operators.

The default build uses scalar kernels and forbids unsafe code.
To turn on the SIMD kernels, run this command:

```sh
cargo add ricemath-uncertain --features simd
```

The `simd` feature compiles unsafe code only in `src/simd/`.
On x86-64, it selects the x86-64-v3 AVX2 kernel at run time. On aarch64, it uses NEON.
Other targets use the scalar kernel.
`no_std` without the necessary target feature also uses the scalar kernel.
The `libm` functions stay scalar.
To force the scalar kernel, set `RICEMATH_UNCERTAIN_BATCH_KERNEL=scalar`.
See the [measured benchmarks](docs/benchmarks.md).

## Other languages

### Python

The repository of this crate also contains a binding over the C library for Python. Status: complete, not yet published. See [docs/python.md](docs/python.md).

### C

The repository of this crate also contains a binding over the C library for C. Status: partial. See [docs/c-api.md](docs/c-api.md).
The C library does not have `UncertainN`.

### WebAssembly and JavaScript

The repository of this crate also contains a binding over the C library for WebAssembly and JavaScript. Status: complete, not yet published. See [docs/wasm.md](docs/wasm.md).

### Go

The repository of this crate also contains a port for Go. Status: partial. See [docs/go.md](docs/go.md).
The Go port does not have the batch functions.

### Perl

The repository of this crate also contains a complete port for Perl. Status: complete, not yet published. See [docs/perl.md](docs/perl.md).

### Excel (Office add-in)

The repository of this crate also contains a binding over the C library for Excel (Office add-in). Status: complete, not yet published. See [docs/excel.md](docs/excel.md).

### Excel (XLL add-in)

The repository of this crate also contains a binding over the C library for Excel (XLL add-in). Status: complete, not yet published. See [docs/excel-xll.md](docs/excel-xll.md).

### MATLAB and Octave

The repository of this crate also contains a binding over the C library for MATLAB and Octave. Status: complete, not yet published. See [docs/matlab.md](docs/matlab.md).
=======
The `pyrmathuncertain` package in `python/` binds the whole C API with ctypes
(standard library only), replayed bit for bit against the Rust core. It is not
published. See [Python setup, API and example](docs/python.md).
The `PyPI` package name is `pyrmathuncertain` (platform wheels with the C library inside).
>>>>>>> 493060eda34cbcbcb8fa744fedbb6490f1c124fc

## Citations and licence

The read state shows how the repository records each source. A missing locator stays `missing`.

| Source | Locator | Recorded read state |
|---|---|---|
| JCGM 100:2008, Guide to the Expression of Uncertainty in Measurement (GUM) | missing | `via` [NOTICE](./NOTICE), which records its use for definitions. |
| JCGM 101:2008, propagation of distributions using a Monte Carlo method | missing | `via` the project plan, as recorded in [Monte Carlo documentation](docs/monte-carlo.md). |
| Eric O. Lebigot, Python `uncertainties` 3.2.4 | `core.py`: `AffineScalarFunc.error_components`, `AffineScalarFunc.std_dev`; `umath_core.py`: `fixed_derivatives`, `num_deriv_funcs`; `ops.py`: `partial_derivative` | `direct`, recorded in [oracle cause citations](docs/oracle-math.md#replay-contract). |
| mpmath 1.3.0 public API, route O | `gen_route_o_math.py`: `evaluate`, `rows` | `direct` (API execution), recorded in [oracle sources](docs/oracle-math.md). |

[PROVENANCE.md](PROVENANCE.md) records permitted sources and licences; [CITATION.cff](CITATION.cff) holds this crate's citation metadata.
Licence: **MIT OR Apache-2.0**, as stated in `Cargo.toml`; see [LICENSE-MIT](./LICENSE-MIT), [LICENSE-APACHE](./LICENSE-APACHE), and [NOTICE](./NOTICE).
