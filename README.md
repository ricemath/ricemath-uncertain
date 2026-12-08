# ricemath-uncertain

<!-- factory-progress:start -->
## Factory progress

Updated: 2026-12-07 18:51:49 UTC
Development branch: `dev-003`
Commits main..dev-003: 97
Commits to the 500 close: 403

| Done | Ready | Blocked | In work |
| ---: | ---: | ---: | ---: |
| 122 | 1 | 1 | 1 |

Last 10 merged tasks:
- None recorded.

In work now:
- `UNCERTAIN-OWNER-FIX-CRATES-IO-PACKAGE-AND-RELEASE-WORKFLOW`

Last cycle close: none recorded.
<!-- factory-progress:end -->

Compute measurement uncertainty and error propagation in Rust for engineers and scientists, using GUM first-order propagation with correlation tracking and JCGM 101 Monte Carlo propagation of distributions.

## What you can compute

- [Propagate measurement uncertainty through arithmetic](docs/guide/propagate-measurement-uncertainty.md), keeping correlations between results from shared inputs.
- [Compute covariance and construct correlated inputs](docs/guide/compute-covariance-and-correlated-inputs.md) with Cholesky factorization.
- [Propagate uncertainty through math functions](docs/guide/propagate-uncertainty-through-math-functions.md), including logarithms, powers, trigonometry, error functions, and gamma.
- [Check linear propagation with Monte Carlo](docs/guide/check-uncertainty-with-monte-carlo.md) for normally distributed inputs.
- [Propagate uncertainty without an allocator](docs/guide/propagate-uncertainty-without-alloc.md) using fixed-size `f32` or `f64` values and batch arithmetic.

- [Propagate uncertainty over slices with batch functions](docs/guide/propagate-uncertainty-over-slices-with-batch-functions.md) with `add_batch`, `mul_batch` and `variance_batch`.

See the [guide index](docs/guide/index.md) for a "Which function do I need?" map.

## Install and propagate measurement uncertainty

Version 0.1.0 is not published yet. After publication, add this dependency under `[dependencies]`:

```toml
ricemath-uncertain = "0.1.0"
```

For the current checkout, use a Cargo path dependency on its directory instead.
This quick start propagates independent length and width uncertainties into area.
Lengths and standard deviations are in metres; area and its standard deviation are in square metres.
The repeated input also demonstrates cancellation and shared covariance.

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

Cloning an `Uncertain` preserves input identities. Separate calls to `Uncertain::new` create independent inputs.
Arithmetic supports `+`, `-`, `*`, `/`, and negation with uncertain values and scalars.
Use Monte Carlo to check the linear approximation when the model varies nonlinearly across the input distributions.

A pure Go port is in `go/` (package `uncertain`, standard library only); see [docs/go.md](docs/go.md).

## Find a function and its units

The table lists every free function re-exported by `src/lib.rs`, including optional features.
The crate stores numbers without unit types: choose consistent units yourself.
Here `U` and `V` mean the units of two inputs; `1` means dimensionless.
Returned uncertainties have the same units as their nominal values.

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

For constructors and associated methods, start with `Uncertain` (`alloc`, `f64`) or `UncertainN<T, N>` (all feature sets).
Both expose `nominal`, `std_dev`, `variance`, and `derivatives`.
Nominals and deviations use the quantity's units, variances use squared units, and derivatives use output units divided by input units.
`UncertainN` also exposes `covariance` and `correlation` as methods.
Its `input(index, nominal, std_dev)` declares shared inputs by index; keep indices and their deviations consistent across a calculation.

Both types provide `exp`, `exp2`, `exp_m1`, `ln`, `ln_1p`, `log10`, `log2`, `log`, `sqrt`, `cbrt`, `powi`, `powf`, `pow`, `sin`, `cos`, `tan`, `asin`, `acos`, `atan`, `atan2`, `sinh`, `cosh`, `tanh`, `asinh`, `acosh`, `atanh`, `abs`, and `hypot`.
`UncertainN` provides `erf`, `erfc`, and `gamma` as methods; `Uncertain` uses the free functions above.
Trigonometric inputs and inverse-trigonometric outputs use radians; logarithms, exponentials, hyperbolic functions, and special functions use dimensionless arguments.
Powers and roots transform the units; `abs` and `hypot` preserve them, and `atan2` takes inputs with the same units.
See [derivative domains](docs/derivatives.md) for individual method rules.

## Handle errors and choose a floating-point type

`Uncertain::new` returns `UncertainError::InvalidStdDev` for a negative or NaN standard deviation.
Negative zero is accepted. Positive infinity is accepted, but may produce nonfinite propagated results.
`Uncertain::new` and `correlated_values` can return `VarIdExhausted` if independent input identities are exhausted.
`Uncertain::exact` creates a value with no uncertain inputs.

`correlated_values` returns these `UncertainError` variants:

| Error | Input rule |
|---|---|
| `DimensionMismatch` | Matrix dimensions must match the nominals; ragged matrices are invalid. |
| `NonFiniteCovariance` | All covariance entries must be finite. |
| `NotSymmetric` | Covariance must be symmetric within the documented tolerance. |
| `NotPositiveSemidefinite` | Cholesky residuals must satisfy the positive semidefinite check. |

Empty inputs and singular positive semidefinite matrices are accepted.
The matrix-relative tolerance and residual rules are in [the core specification](docs/core-spec.md).
`UncertainN::input` returns `None` for an index outside `0..N`, a negative deviation, or a NaN deviation.
`UncertainN::correlated` returns `None` for a nonfinite, asymmetric, or non-positive-semidefinite covariance matrix.
Its type-dependent tolerance is in [the f32 specification](docs/f32.md).
Batch functions return `BatchError::LengthMismatch` before writing output if slice lengths differ; empty slices are valid.

Math domain errors do not return `UncertainError`: nominal results follow `libm`, and undefined derivatives propagate NaN uncertainty.
For example, an uncertain `sqrt` at zero has an undefined derivative.
`monte_carlo` returns NaN summary fields for zero samples or an unfactorable input covariance matrix.
Its standard deviation uses the sample divisor `samples - 1`; one sample therefore gives NaN standard deviation.
Monte Carlo supports normal input distributions only; its output is a sample summary, not a general accuracy guarantee.

| Feature selection | Available types and functions |
|---|---|
| Default `std` | Enables `alloc`; `Uncertain` and the allocated root functions use `f64`. |
| `default-features = false` | `no_std`, no allocator; `UncertainN<f32, N>`, `UncertainN<f64, N>`, and batch functions. |
| No defaults, `features = ["alloc"]` | `no_std` with an allocator; also enables `Uncertain` and allocated root functions. |
| `features = ["mc"]` | Enables `alloc`, `monte_carlo`, and `McResult`; can also be used without `std`. |

`UncertainN` tracks at most `N` declared inputs without allocation.
All transcendental math goes through `libm`, the only library dependency.
The [f32 replay rule](docs/f32.md) distinguishes input rounding from arithmetic error; do not apply the f64 tolerances to f32.

## Check accuracy and validation coverage

[The validation report](docs/validation-report.json) records `Uncertain` f64 replay against route X (`uncertainties` 3.2.4, binary64) and independent route O (mpmath 1.3.0 derivatives at 50 decimal digits).
Each route has 2,048 arithmetic cases and 2,494 math cases; math includes 14 undefined-derivative endpoints, with 232 named components skipped only on route X.
Largest recorded relative errors are arithmetic X `2.12e-15`, arithmetic O `3.16e-15`, math X `9.53e-11`, and math O `9.42e-14`.
The metric takes the largest error over nominal values, standard deviations, and derivatives, using absolute error when the reference is zero; these are fixture results, not bounds for every input.
The gate regenerates the report and checks fixture-header tolerances; [route exclusions](docs/oracle-math.md#replay-contract), [function validation](docs/validation/README.md), [fixed-size replay](docs/f32.md), and [Monte Carlo checks](docs/monte-carlo.md) explain the separate contracts.

## Batch API and SIMD

`add_batch`, `sub_batch`, `mul_batch`, `div_batch`, `covariance_batch`, and
`variance_batch` work on slices of `UncertainN` without allocation, including
without `std`. Mismatched slice lengths return `BatchError::LengthMismatch`.
Results have the same bits as the scalar operators.

The default build uses scalar kernels and forbids unsafe code; enable the opt-in SIMD kernels with `cargo add ricemath-uncertain --features simd`, which compiles unsafe code only in `src/simd/`.
With `simd`, the x86-64-v3 AVX2 kernel is chosen at run time; aarch64 uses NEON. Other targets
use the scalar kernel, as does `no_std` without the required target feature.
The libm functions stay scalar. Set `RICEMATH_UNCERTAIN_BATCH_KERNEL=scalar`
to force the scalar kernel. See [measured benchmarks](docs/benchmarks.md).

## Use other languages

- C: [C library and C99 header](docs/c-api.md) in [capi/](capi/).
- JavaScript and WebAssembly: [build and wrapper instructions](docs/wasm.md) for [wasm/](wasm/) and [wasm/js/](wasm/js/).
- [Excel add-in](docs/excel.md)
- [Excel XLL](docs/excel-xll.md)
- Go: [standard-library-only Go module](go/) ports the public API.
- MATLAB/Octave: functions over the C library; see [docs/matlab.md](docs/matlab.md).
- Perl: [docs/perl.md](docs/perl.md) describes the pure-Perl dist in [perl/](perl/).

## Python

The `pyrmathuncertain` package in `python/` binds the whole C API with ctypes
(standard library only), replayed bit for bit against the Rust core. It is not
published. See [Python setup, API and example](docs/python.md).
The `PyPI` package name is `pyrmathuncertain` (platform wheels with the C library inside).

## Citations and licence

Read states identify the repository records used here; a missing source locator remains `missing`.

| Source | Locator | Recorded read state |
|---|---|---|
| JCGM 100:2008, Guide to the Expression of Uncertainty in Measurement (GUM) | missing | `via` [NOTICE](./NOTICE), which records its use for definitions. |
| JCGM 101:2008, propagation of distributions using a Monte Carlo method | missing | `via` the project plan, as recorded in [Monte Carlo documentation](docs/monte-carlo.md). |
| Eric O. Lebigot, Python `uncertainties` 3.2.4 | `core.py`: `AffineScalarFunc.error_components`, `AffineScalarFunc.std_dev`; `umath_core.py`: `fixed_derivatives`, `num_deriv_funcs`; `ops.py`: `partial_derivative` | `direct`, recorded in [oracle cause citations](docs/oracle-math.md#replay-contract). |
| mpmath 1.3.0 public API, route O | `gen_route_o_math.py`: `evaluate`, `rows` | `direct` (API execution), recorded in [oracle sources](docs/oracle-math.md). |

[PROVENANCE.md](PROVENANCE.md) records permitted sources and licences; [CITATION.cff](CITATION.cff) holds this crate's citation metadata.
Licence: **MIT OR Apache-2.0**, as stated in `Cargo.toml`; see [LICENSE-MIT](./LICENSE-MIT), [LICENSE-APACHE](./LICENSE-APACHE), and [NOTICE](./NOTICE).
