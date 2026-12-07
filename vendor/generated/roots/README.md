# ricemath-roots

<!-- factory-progress:start -->
## Factory progress

Updated: 2026-12-07 01:10:40 UTC
Development branch: `dev-003`
Commits main..dev-003: 86
Commits to the 500 close: 414

| Done | Ready | Blocked | In work |
| ---: | ---: | ---: | ---: |
| 111 | 3 | 0 | 2 |

Last 10 merged tasks:
- None recorded.

In work now:
- `ROOTS-CORE-0-VENDOR-IMPORT-NUM-CORE`
- `ROOTS-OWNER-FIX-GNATCHECK-GATE-STEP`

Last cycle close: none recorded.
<!-- factory-progress:end -->


One-dimensional root finding (zeros of real functions) in Rust for engineers and scientists, using bisection, Brent, TOMS 748, Chandrupatla, ITP, Ridders, and safeguarded Newton and Halley methods.

## What you can compute

Browse the [how-to guide index and function map](docs/guide/index.md) to choose a root-finding function.

- [Find a root without derivatives](docs/guide/find-root-without-derivatives.md): bisection, Brent, TOMS 748, Chandrupatla, ITP and Ridders.
- [Find a root with derivatives](docs/guide/find-root-with-derivatives.md): Newton with a first derivative; Halley with first and second derivatives.
- [Expand an interval to bracket a root](docs/guide/expand-interval-to-bracket-root.md): find a sign change before solving.

## Install and find a root with Brent's method

The package is `ricemath-roots`, version 0.1.0. It is not published yet.
From a project beside this checkout, add this dependency to your `Cargo.toml`:

```toml
[dependencies]
ricemath-roots = { path = "../ricemath-roots" }
```

This example finds the positive zero of `x² - 2`. Both `x` and `f(x)` are dimensionless here.
The code is a function body that returns `Result`; `?` propagates solver errors.

```rust
use ricemath_roots::{Options, brent};

let f = |x: f64| x * x - 2.0;
let options = Options::<f64>::default();
let root = brent(f, 0.0, 2.0, &options)?;

assert!(root.bracket.0 <= root.root && root.root <= root.bracket.1);
assert!(root.value.abs() < 1e-10);

Ok::<(), ricemath_roots::Error<f64>>(())
```

The example runs as `readme_quick_start_block_1` in [tests/doc_examples.rs](tests/doc_examples.rs).
`Root<T>` contains `root`, `value = f(root)`, the final `bracket`, `iterations`,
`evaluations` and `stop`. One closure call counts as one evaluation, including a call that returns derivatives.

## Choose a root-finding function

Every free function re-exported by [src/lib.rs](src/lib.rs) appears below.
All solvers return `Result<Root<T>, Error<T>>`; expansion returns `Result<Bracket<T>, Error<T>>`.
Let U be the unit of `x` and V the unit of `f(x)`. The crate assigns no physical units.
Root estimates and bracket ends have unit U; function values have unit V.
For every solver, `Options.xtol` has unit U, `rtol` is dimensionless, and `max_iter` is a count.

| Function | Returns (units) | Main inputs (units) | Method and note |
|---|---|---|---|
| `bisect` | Root and bracket (U), value (V) | `f: U → V`, `a, b` (U), options | Bisection; halves a bracket with a sign change. |
| `brent` | Root and bracket (U), value (V) | `f: U → V`, `a, b` (U), options | Brent (1973), the `brentq` form; interpolation with bisection. |
| `toms748` | Root and bracket (U), value (V) | `f: U → V`, `a, b` (U), options | TOMS Algorithm 748, Alefeld–Potra–Shi (1995); bracketed interpolation. |
| `chandrupatla` | Root and bracket (U), value (V) | `f: U → V`, `a, b` (U), options | Chandrupatla (1997); hybrid quadratic interpolation and bisection. |
| `itp` | Root and bracket (U), value (V) | `f: U → V`, `a, b` (U), options | Interpolate–truncate–project, Oliveira–Takahashi (2020). |
| `ridders` | Root and bracket (U), value (V) | `f: U → V`, `a, b` (U), options | Ridders (1979); exponential interpolation with a bracket safeguard. |
| `newton` | Root and bracket (U), value (V) | Closure `(f, f′)` (V, V/U); `a, b, x0` (U), options | Newton; refused derivative steps use bisection. |
| `halley` | Root and bracket (U), value (V) | Closure `(f, f′, f″)` (V, V/U, V/U²); `a, b, x0` (U), options | Halley; refused derivative steps use bisection. |
| `expand_bracket` | `lo, hi` (U), `f_lo, f_hi` (V), evaluation count | `f: U → V`, `a, b` (U), `factor` (dimensionless), `max_steps` (count) | Expand about the fixed centre; pass the returned ends to a solver. |

## Check inputs, handle errors and choose precision

Supply finite bracket ends in either order. Solvers require opposite endpoint signs
or an endpoint zero. The function must be continuous on the bracket; the crate does
not detect a pole or flat zone. It finds one root, rather than enumerating all roots.
Newton and Halley also need a finite `x0` inside the closed bracket. Their closures
return `(f(x), f′(x))` and `(f(x), f′(x), f″(x))`, respectively.
Zero or non-finite derivatives cause bisection. Non-finite function values are errors.

All functions use the root-level `Error<T>` type:

| Error variant | When it is returned |
|---|---|
| `InvalidInput { reason }` | Invalid options, non-finite bracket ends, or invalid derivative start. Expansion also rejects a non-finite `factor`, `factor <= 1`, or overflow of expanded ends. |
| `NoSignChange { lo, hi, f_lo, f_hi }` | A solver's endpoints have equal nonzero signs, or expansion exhausts `max_steps` without a zero or sign change. |
| `NonFiniteValue { x, value }` | A function evaluation returns NaN or infinity. |
| `IterationLimit { best, bracket, iterations, evaluations }` | A solver exhausts `Options.max_iter` before it can stop successfully. |

`Options::default()` uses `xtol = 2e-12`, `rtol = 4 * EPSILON` of the chosen type,
and `max_iter = 100`. Both tolerances must be finite and nonnegative; `max_iter`
must be at least 1. Change fields after constructing the default options.
The tolerance rule is `|hi - lo| <= xtol + rtol * |root|`.
`Stop::ExactZero` means a computed function value is exactly zero;
`Stop::Tolerance` means the bracket meets that rule;
`Stop::NoProgress` means the bracket ends are neighbouring floats.

The sealed `Float` trait supports `f32` and `f64`. Use `Options::<f32>::default()`
and a closure accepting and returning `f32` to select that precision; the quick start uses `f64`.
Disable the default `std` feature with `default-features = false` in the dependency
entry for `no_std`. The library allocates nothing.
Transcendental operations go through `libm` via `Float`.

## Check accuracy and validation coverage

[The validation report](docs/validation-report.json) checks 204 f64 / 193 f32 rows per derivative-free solver and expansion plus bisection; Newton and Halley each use 157 / 147 rows with derivatives.
Route O compares against 60-digit mpmath bisection; route X compares against SciPy 1.16.3 `brentq` and `toms748` on SciPy's own functions.
Route P checks the returned bracket, function value, stopping rule and evaluation bounds; [the replay helper](tests/common/replay.rs) defines the tolerances.
Every reported error is within its replay tolerance; this is fixture coverage, not an accuracy guarantee for arbitrary inputs. f32 fixtures evaluate functions in f64 and round to f32; 11 catalog problems are omitted for rounded poles or overflow.
Bisection totals are 9492 f64 / 6156 f32 closure evaluations; the report lists each solver's counts and worst errors. These counts are not timing benchmarks.
The gate regenerates and compares the report, and tests default and host `no_std` modes; see [platform checks](docs/platforms.md) and the [release checklist](docs/release-checklist-0.1.md).

## Batch API and SIMD

`batch::bisect_batch` and `batch::chandrupatla_batch` solve many brackets in one call:
slices in, slices out, with a callback that evaluates up to 64 lanes at once.
Different slice lengths return `BatchError::LengthMismatch`.
Results have the same bits as the scalar solvers.
The default build uses scalar kernels and forbids unsafe code; enable SIMD with
`cargo add ricemath-roots --features simd` (unsafe code is confined to that opt-in feature).
With `simd`, kernels are x86-64-v3 AVX2 chosen at run time, aarch64 NEON, and scalar elsewhere
and in `no_std` without the target feature.
`RICEMATH_ROOTS_BATCH_KERNEL=scalar` forces the scalar kernel.
See the [measured batch benchmarks](docs/benchmarks.md) for timings and how to rerun them.

## Use C, Go, JavaScript or Python bindings

- [C library](docs/c-api.md): `capi/` provides static and shared libraries with a C99 header, for both precisions.
- [Go port](docs/go.md): `go/` provides the solvers for `float32` and `float64`, using the Go standard library.
- [Ada port](docs/ada.md): `ada/` (Alire crate `ricemath_roots`) provides every solver in Ada 2022, generic over the float type.
- [JavaScript and WebAssembly](docs/wasm.md): `wasm/` and its `wasm/js/` wrapper provide the solvers for both precisions.
- [Python bindings](python/ricemath_roots/): `python/` provides bisection for both precisions through `ctypes` and the C library.
- [MATLAB/Octave functions](docs/matlab.md): `matlab/` (namespace `ricemath.roots`) calls every solver for both precisions through a MEX gateway over the C library.
- [Perl binding](docs/perl.md): `perl/` (dist `Math::RiceMath::Roots`) binds every solver for both precisions through FFI::Platypus and the C library.

## Trace methods and citations

These are the read states recorded by the crate's authors in [spec/](spec/) and
[PROVENANCE.md](PROVENANCE.md), not claims that the papers were read for this README.
`direct` means the recorded author read the cited material; `via` names the intermediate source;
`none` means a classical method with no source text. Unrecorded locators remain `missing`.

| Source | Locator recorded by the crate | Read state |
|---|---|---|
| Classical bisection, Newton and Halley methods | `missing` | `none` ([bisection](spec/bisect.yaml), [Newton](spec/newton.yaml), [Halley](spec/halley.yaml)) |
| Brent (1973), *Algorithms for Minimization Without Derivatives* | ch. 3–4 | `via` SciPy 1.16.3 `brentq` references; book not read ([spec](spec/brent.yaml)) |
| Alefeld, Potra and Shi (1995), *Algorithm 748: Enclosing Zeros of Continuous Functions* | `missing` | `via` SciPy 1.16.3 `_tstutils.py` source list; paper not read ([spec](spec/toms748.yaml)) |
| Chandrupatla (1997), *A new hybrid quadratic/bisection algorithm for finding the zero of a nonlinear function without using derivatives* | `missing` | `via` SciPy 1.16.3 `_chandrupatla.py` references; paper not read ([spec](spec/chandrupatla.yaml)) |
| Oliveira and Takahashi (2020), the ITP method | `missing` | `via` the plan; paper not read ([spec](spec/itp.yaml)) |
| Ridders (1979), *A New Algorithm for Computing a Single Root of a Real Continuous Function* | `missing` | `via` SciPy 1.16.3 `ridder` references; paper not read ([spec](spec/ridders.yaml)) |
| SciPy 1.16.3 `brentq` behaviour | `_zeros_py.py`, `brentq` docstring | `direct` ([spec](spec/brent.yaml)) |
| SciPy 1.16.3 Newton and Halley behaviour | `_zeros_py.py`, `newton` and its Halley step | `direct` ([Newton spec](spec/newton.yaml), [Halley spec](spec/halley.yaml)) |
| SciPy 1.16.3 interval expansion behaviour | `_bracket.py`, signature and parameter text | `direct` ([spec](spec/expand_bracket.yaml)) |

SciPy 1.16.3 supplies the test problem definitions and cross-checks; mpmath 1.3.0
supplies the independent oracle. Both are BSD-3-Clause; [PROVENANCE.md](PROVENANCE.md)
records their uses and the directly read `libm` sources used by the Go port.

## Python

The package `ricemath_roots` in `python/` binds the C library with ctypes
(standard library only). It provides every solver in f64 and f32, replayed bit
for bit against the catalog. It is not published. See [the Python guide](docs/python.md).

Licence: **MIT OR Apache-2.0**, as declared in [Cargo.toml](Cargo.toml).
See [LICENSE-MIT](LICENSE-MIT), [LICENSE-APACHE](LICENSE-APACHE) and [NOTICE](NOTICE).
