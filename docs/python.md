# Python

## Status

Parts 1 to 4 of the ctypes binding are done: loading and ownership, the whole C
API, equal-bit replay, thread checks and this checked example. The package is
not published and there is no wheel. A compiled pyo3 package follows in
`python/pyo3/`.

## Why ctypes

The owner chose both a ctypes package and a pyo3 package. This package uses only
the Python standard library. Users of a prebuilt C shared library need no
compiler; building that library from source requires Rust. No Cargo file is
changed for the Python binding. The C library supplies the calculations and
Rust `libm` supplies transcendental math.

## Setup

From the repository root, build the C library:

```sh
cargo build --release -p ricemath-uncertain-capi
PYTHONPATH=python python3 python/examples/example.py
```

`PYTHONPATH=python` makes the package importable. By default it loads the shared
library from `target/release/`: `libricemath_uncertain_capi.so` on Linux,
`libricemath_uncertain_capi.dylib` on macOS, or `ricemath_uncertain_capi.dll` on
Windows. To select a library elsewhere, set `RICEMATH_UNCERTAIN_LIB=<path>` as
well as making the package importable, for example:

```sh
PYTHONPATH=python RICEMATH_UNCERTAIN_LIB=/absolute/path/libricemath_uncertain_capi.so python3 python/examples/example.py
```

A missing or unloadable library raises `LibraryNotFoundError` at import time.

## API

All C function names below have the prefix `rm_uncertain_`. The tables cover
every name exported by `ricemath_uncertain.__all__` and the public methods of
`Uncertain`. C statuses are translated into exceptions; callers receive Python
objects and numbers rather than status/output-pointer pairs.

| Python name | C function or type | Result or purpose |
|---|---|---|
| `Uncertain(nominal, std_dev)` | `new` | Independent input; deviation must be nonnegative and not NaN |
| `Uncertain.exact(value)` | `exact` | Constant with zero uncertainty |
| `Uncertain.nominal` | `nominal` | Nominal float property |
| `Uncertain.std_dev` | `std_dev` | Standard deviation float property |
| `Uncertain.variance` | `variance` | Variance float property |
| `Uncertain.copy()`, `__copy__()` | `clone` | New owned handle with the same correlations |
| `+`, reflected `+` | `add` | Addition with an uncertain value or real scalar |
| `-`, reflected `-` | `sub` | Subtraction with an uncertain value or real scalar |
| `*`, reflected `*` | `mul` | Multiplication with an uncertain value or real scalar |
| `/`, reflected `/` | `div` | Division with an uncertain value or real scalar |
| Unary `-` | `neg` | Negation |
| `abs(x)`, `x.abs()` | `abs` | Absolute value |
| `x.exp()`, `x.exp2()`, `x.exp_m1()` | `exp`, `exp2`, `exp_m1` | Exponentials |
| `x.ln()`, `x.ln_1p()`, `x.log10()`, `x.log2()` | `ln`, `ln_1p`, `log10`, `log2` | Logarithms |
| `x.log(base)` | `log` | Logarithm with a constant base |
| `x.sqrt()`, `x.cbrt()` | `sqrt`, `cbrt` | Roots |
| `x.sin()`, `x.cos()`, `x.tan()` | `sin`, `cos`, `tan` | Trigonometric functions |
| `x.asin()`, `x.acos()`, `x.atan()` | `asin`, `acos`, `atan` | Inverse trigonometric functions |
| `x.sinh()`, `x.cosh()`, `x.tanh()` | `sinh`, `cosh`, `tanh` | Hyperbolic functions |
| `x.asinh()`, `x.acosh()`, `x.atanh()` | `asinh`, `acosh`, `atanh` | Inverse hyperbolic functions |
| `x.powf(exponent)` | `powf` | Constant real exponent |
| `x.powi(exponent)` | `powi` | Constant signed 32-bit integer exponent; otherwise `OverflowError` |
| `x.pow(y)` | `pow` | Uncertain exponent (use this method rather than `**`) |
| `x.atan2(y)`, `x.hypot(y)` | `atan2`, `hypot` | Two uncertain operands |
| `x.covariance(y)`, `covariance(x, y)` | `covariance` | Covariance float |
| `x.correlation(y)`, `correlation(x, y)` | `correlation` | Correlation float; NaN if either deviation is zero |
| `erf(x)`, `erfc(x)`, `gamma(x)` | `erf`, `erfc`, `gamma` | Uncertain math results |
| `correlated_values(nominals, cov)` | `correlated_values` | List of inputs from a square covariance matrix (nested rows) |
| `covariance_matrix(values)` | `covariance_matrix` | Nested list in input order |
| `monte_carlo(inputs, f, samples, seed)` | `monte_carlo` | `McResult`; unsigned native-size samples and 64-bit seed |
| `McResult` | `rm_uncertain_mc_result` | Frozen fields `mean`, `std_dev`, `low`, `high`, `samples`; low/high are 2.5%/97.5% quantiles |
| `McResult.agrees_with(linear, rel_tol)` | Python comparison of `std_dev` | Checks deviation difference against `rel_tol * mc.std_dev` |
| `__version__` | `version` | Library version string |
| `repr(x)` | `nominal`, `std_dev` | Python representation of both properties |

Errors retain `.status` and `.status_name`, resolved with
`rm_uncertain_status_name`. Status 0 means success, with no exception.

| Python error name | C status number and name | Meaning |
|---|---|---|
| `InvalidStdDevError` | 1 `invalid_std_dev` | Negative or NaN deviation |
| `DimensionMismatchError` | 2 `dimension_mismatch` | Covariance dimensions differ |
| `NonFiniteCovarianceError` | 3 `non_finite_covariance` | Nonfinite covariance entry |
| `NotSymmetricError` | 4 `not_symmetric` | Asymmetric covariance matrix |
| `UncertainError` | 5 `null_pointer`, 6 `panic`, 7 `unknown_error`; any unmapped nonzero status | Base class and fallback native error |
| `NotPositiveSemidefiniteError` | 8 `not_positive_semidefinite` | Indefinite covariance matrix |
| `VarIdExhaustedError` | 9 `var_id_exhausted` | Independent input identities exhausted |
| `LibraryNotFoundError` | No C status (loader error) | `OSError` subclass; library could not be loaded |

Floating-point domain errors can return NaN or infinity without raising a status
exception. An undefined derivative can give NaN uncertainty. See the
[C API rules](c-api.md#pointer-panic-and-thread-rules).

## Ownership

Each object owns one handle, freed by its weak-reference finalizer through
`rm_uncertain_free`. Arithmetic and math results own separate handles.
`copy()` retains the correlations of its source; constructing a new independent
input with the same nominal value and deviation does not. For example,
`x - x.copy()` has zero uncertainty. Keep Python objects alive while using them;
there is no public manual free operation.

## Monte Carlo callbacks

The callback takes one tuple of sampled floats and returns a real number. It
runs on the calling thread, one sample at a time. The first callback exception
is saved, later Python callback calls for that run are skipped, and the original
exception is raised after the C call returns. It affects only that invocation.
Zero samples or an unfactorable covariance matrix returns NaN fields without
calling Python. Invalid sample/seed ranges raise `OverflowError`.

C calls may run concurrently. The only global core state is the atomic input
identity counter. ctypes releases the Python lock during a C call and takes it
again for a Python callback. `python/tests/test_threads.py` uses eight workers,
each with its own inputs and handles, to replay math cases four times and check
serial bits, while checking that a failing Monte Carlo callback stays local.
It also checks successful concurrent Monte Carlo runs against serial results.

## Equal bits

`python/tests/test_replay.py` replays every case in `cases_arith.json` and
`cases_math.json` against the Rust core: nominal value, standard deviation and
covariance matrix entries are compared by binary64 bits, with NaNs classified
as NaNs. The four Monte Carlo runs (`linear`, `exp`, `sin_times`, `no_samples`)
compare mean, deviation, interval bounds and sample count. The nonlinear
callbacks use the C library math so their transcendental values use Rust
`libm` too. Python `math` functions may differ in the last bit; equal-bit replay
does not promise identical results for callbacks using a different math library.

## Example

[The checked example](../python/examples/example.py) uses the same correlated
inputs and computations as the C example, including the invalid deviation
status. It then repeats the Rust core example’s linear Monte Carlo run with
20,000 samples and seed 20261129, checking standard deviations at relative
tolerance 0.02 (the same check as `python/tests/test_monte_carlo.py`). Run it with
the setup command above. `python/tests/test_example.py` compares its complete
output to this block and its first six lines to the C example documentation.

<!-- expected output of python/examples/example.py -->
```text
x * y: 6 1.47309198626562
x / y: 1.5 0.213600093632938
x - x: 0 0
sin(x): 0.141120008059867 0.395996998640178
correlation: -0.13506960331637
status: 1 invalid_std_dev
monte carlo linear agrees: True
```
