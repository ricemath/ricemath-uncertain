# Python

## Install

```sh
pip install pyrmathuncertain
```

```python
import pyrmathuncertain
```

The package is named `pyrmathuncertain` on PyPI. You need Python 3.11 or later.
The platform wheels have the tag `cp311-abi3-<platform>`.
Wheels are built for Linux (x86_64, aarch64), macOS (x86_64, arm64) and Windows (amd64).
A wheel holds the compiled pyo3 module `pyrmathuncertain._native_pyo3`.
Thus you need no compiler and no Rust. A wheel has no runtime dependency.
The workflow `.github/workflows/wheels.yml` builds and tests the wheels for Linux, macOS
and Windows with maturin. On a `py-v*` tag it publishes the wheels to PyPI by
trusted publishing, with no token and no secret; see [python-release.md](python-release.md).

### Build from source

You need Rust and maturin. To build a wheel from the repository root, run this command:

```sh
cd python && maturin build --release -o ../target/wheels
```

### Which layer loads

`import pyrmathuncertain` loads `pyrmathuncertain._native_pyo3` when it is present.
The ctypes layer (`pyrmathuncertain._ctypes`) remains for a self-built C library.
Without the compiled module (for example `PYTHONPATH=python` in a checkout), the ctypes layer loads.
It loads the C library from the first of these locations:

1. `RICEMATH_UNCERTAIN_LIB`.
2. The `_lib/` folder next to `pyrmathuncertain/_native.py`.
3. `target/release/` of the repository.

Both layers have the same names, signatures and error classes (`python/pyo3/tests/test_parity.py`).

## Status

The ctypes binding has loading, ownership, the whole C API, equal-bit replay, thread checks and a checked example.
The compiled pyo3 package in `python/pyo3/` has the full API, typed errors and batch functions.
It also has equal-bit replay, a wheel test and an overhead benchmark.

## Why ctypes

There is a ctypes layer and a pyo3 module.
The ctypes layer uses only the Python standard library.
With a prebuilt C shared library, you need no compiler.
To build that library from source, you need Rust.
The Python binding changes no Cargo file.
The C library does the calculations. Rust `libm` does the transcendental math.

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
every name exported by `pyrmathuncertain.__all__` and the public methods of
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
| `x ** exponent` | `powi`, `powf`, `pow` | An int in the i32 range uses `powi`; other int or float uses `powf(float(exponent))`; `Uncertain` uses `pow`; modulo raises `TypeError` |
| `a ** x` (reflected `**`) | `exact`, `pow` | An int or float base uses `Uncertain.exact(float(a)).pow(x)`; modulo raises `TypeError` |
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
| `x.pow(y)` | `pow` | Uncertain exponent |
| `x.atan2(y)`, `x.hypot(y)` | `atan2`, `hypot` | Two uncertain operands |
| `x.covariance(y)`, `covariance(x, y)` | `covariance` | Covariance float |
| `x.correlation(y)`, `correlation(x, y)` | `correlation` | Correlation float; NaN if either deviation is zero |
| `x.derivative(input)` | `derivative` | Float sensitivity to one independent input; raises `NotAnInputError` if the argument does not depend on exactly one input |
| `erf(x)`, `erfc(x)`, `gamma(x)` | `erf`, `erfc`, `gamma` | Uncertain math results |
| `correlated_values(nominals, cov)` | `correlated_values` | List of inputs from a square covariance matrix (nested rows) |
| `covariance_matrix(values)` | `covariance_matrix` | Nested list in input order |
| `monte_carlo(inputs, f, samples, seed)` | `monte_carlo` | `McResult`; unsigned native-size samples and 64-bit seed |
| `McResult` | `rm_uncertain_mc_result` | Frozen fields `mean`, `std_dev`, `low`, `high`, `samples`; low/high are 2.5%/97.5% quantiles |
| `McResult.agrees_with(linear, rel_tol)` | Python comparison of `std_dev` | Checks deviation difference against `rel_tol * mc.std_dev` |
| `ratio_interval(a, u_a, b, u_b, correlation, k)` | `ratio_interval` | `RatioInterval`; fields `kind`, `low`, `high`; a limit that does not exist is `None` |
| `ratio_interval_of(a, b, k)` | `ratio_interval_of` | `RatioInterval` for two values; the correlation comes from the shared inputs |
| `RatioInterval` | `rm_uncertain_ratio_result` | Frozen fields `kind` (`Bounded`, `Outside`, `AtMost`, `AtLeast`, `Unlimited`), `low`, `high` |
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
| `InexactIntegerError` | 33 `inexact_integer` | The integer cannot be represented exactly; the message names it |
| `VarIdExhaustedError` | 9 `var_id_exhausted` | Independent input identities exhausted |
| `NotAnInputError` | 10 `not an input` | Value does not depend on exactly one independent input |
| `LibraryNotFoundError` | No C status (loader error) | `OSError` subclass; library could not be loaded |

Floating-point domain errors can return NaN or infinity without raising a status
exception. An undefined derivative can give NaN uncertainty. See the
[C API rules](c-api.md#pointer-panic-and-thread-rules).

## Text forms and the weighted mean

The ctypes layer (`pyrmathuncertain._text`) has `format_uncertain(value, uncertainty, options)`, `format_uncertain_f32`, `parse_uncertain(text)`, `weighted_mean`, `weighted_mean_scaled`, `weighted_mean_correlated`, `weights_of_mean`, `agrees_within` and `weighted_mean_of`. The method `Uncertain.format(options)` writes the text of a value; `__str__` stays the same as `__repr__`. A negative uncertainty raises `UncertainError`. Invalid text raises `ParseError`, and `position` is the byte position. Example: `format_uncertain(0.2, 0.01)` gives `0.200+/-0.010`.

The compiled module (pyo3) does not offer these functions yet. It has no fit functions either; both groups wait for a later task that adds them to `python/pyo3/src/`.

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

## pyo3 package

`python/pyo3/` holds a second binding: the module `ricemath_uncertain_pyo3`, written with pyo3. It
has its own `Cargo.lock` and is not in the workspace; the library itself still depends on `libm`
only.

Build an abi3 wheel for Python 3.11 and newer:

```sh
maturin build --offline --release -m python/pyo3/Cargo.toml
```

It has the same names, parameters and exception classes as the ctypes package. Values of the two
packages do not mix: pass a value only to the package that made it.

The batch functions `add_batch`, `sub_batch`, `mul_batch` and `div_batch` take seven buffers: four
input columns, two output columns and a status buffer. They use the buffer protocol with the
formats `d`, `f` and `i`. numpy arrays work through it; numpy is not needed.

Equal bits: `python/pyo3/tests/test_replay.py` replays every oracle case, the four Monte Carlo runs
and the two-input arithmetic cases as batch lanes against `RICEMATH_UNCERTAIN_CORE`. All bits equal
the Rust core.

Overhead, measured with `python/pyo3/bench/overhead.py` (the batch row is in ns per lane, as a
Python loop of `x * y` against `mul_batch`):

| function | ctypes ns/call | pyo3 ns/call | ratio |
|---|---|---|---|
| Uncertain(2, 0.3) | 4720.4 | 298.5 | 15.81 |
| x * y | 6435.1 | 309.6 | 20.78 |
| x.sin() | 5117.9 | 209.7 | 24.40 |
| mul_batch, 10000 lanes (loop of x * y vs batch) | 298.6 | 125.2 | 2.38 |

Machine: x86_64, Python 3.14.4, batch kernel x86-64-v3 avx2

The numbers vary per machine and the gate does not compare them.

## Line fits with scatter and upper limits

The ctypes module has `fit_line_bces`, `line_chi2`, `line_ln_likelihood`, `fit_line_scatter` (with `target_chi2` for a chosen chi squared), `fit_line_scatter_ml`, `fit_line_bayes` and `line_bayes_work_len`. Each takes a `LineData(x, y, sx, sy, rho)` first (`rho` may be left out). `fit_line_bces` takes `line="y_on_x"`, `"x_on_y"`, `"bisector"` or `"orthogonal"`. `fit_line_bayes` takes `upper_limit`, `options=BayesOptions(...)` (the Rust defaults) and `keep_chain`. An invalid input raises `UncertainError`. These functions are not in the pyo3 package, because the pyo3 package has no fit function at all.

```python
from pyrmathuncertain._fit import LineData, fit_line_scatter_ml
r = fit_line_scatter_ml(LineData([0, 1, 2, 3, 4, 5], [1.3, 2.6, 5.4, 6.5, 9.4, 10.5], [0.1] * 6, [0.2] * 6))
print(round(r.intrinsic_sd, 4))  # 0.2894
```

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

`Uncertain.exact(value)` accepts Python `int` directly and refuses silent rounding,
including `2**53 + 1`. Exactly representable integers outside i64 are accepted.
