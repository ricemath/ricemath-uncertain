# PLAN: ricemath-uncertain

Status 2026-11-29: repository seeded from the ricemath-psychro template. Rows UNC-1 to UNC-6 are filed as
SkyBuild rows of project `uncertain`. Nothing is published. Plan source: the owner's `ricemathplan` directory
(domains/meas-uncertainty-units.md row MEAS-1, 17-quick-wins.md QW6, 08-owner-decisions.md).

## Scope

A Rust crate for numbers with uncertainty:

- First-order (linear) propagation with full correlation tracking, the behaviour of the Python package
  `uncertainties` 3.2.4: `x - x` has zero uncertainty, and values computed from the same inputs keep their
  covariance.
- Covariance and correlation of results, a covariance matrix of many results, and correlated inputs from a
  given covariance matrix.
- The math functions of `f64` (through `libm`) with their derivatives.
- A Monte Carlo mode (JCGM 101) to check the linear result where the function is not linear.
- `no_std`: with the default feature `std` (which turns on `alloc`) results track any number of inputs; without
  `alloc` a fixed-size type tracks up to `N` declared inputs and allocates nothing. `f32` and `f64`.

Later, not in 0.1: the `Real` trait of `ricemath-core` (catalog item F1), so every generic ricemath function
accepts uncertain inputs; a Python package in its own repository.

## Design points

| # | Point |
|---|---|
| U1 | An independent input gets a `VarId` from a global atomic counter (`core::sync::atomic`, no lock). |
| U2 | A value holds its nominal value and the derivatives with respect to the independent inputs it depends on: a sorted list of `(VarId, derivative)` with `alloc`, a dense array of length `N` without. |
| U3 | Standard deviation = sqrt of sum over inputs of (derivative * input std dev)^2, with input covariances added when the inputs were made correlated. |
| U4 | A derivative that is not defined (for example `sqrt` at 0) gives NaN for the uncertainty, as `uncertainties` does; the nominal value stays as `f64` gives it. |
| U5 | All transcendental math through `libm` (bit-identical on every platform). |
| U6 | No global state other than the VarId counter. No unsafe code in the core crate; the C library crate `capi/` and the WebAssembly crate `wasm/` use `unsafe` only at their boundary. |

## Rows

| Row | Content | Depends on |
|---|---|---|
| UNC-1 | Core type `Uncertain` (f64, alloc): inputs, + - * / and negation with `f64` and `Uncertain`, std dev, variance, covariance, correlation, covariance matrix, correlated inputs (Cholesky) | - |
| UNC-2 | Oracle generators (route X: `uncertainties` 3.2.4; route O: mpmath derivatives at 50 digits), fixtures for the arithmetic of UNC-1, replay test | UNC-1 |
| UNC-3 | Math functions through `libm` with derivatives; fixtures from the UNC-2 generators | UNC-2 |
| UNC-4 | Monte Carlo mode (feature `mc`, in-crate deterministic generator, no dependency) | UNC-3 |
| UNC-5 | `no_std` without alloc: `UncertainN<T, N>` for `f32` and `f64`; thumbv7em build in the gate | UNC-3 |
| UNC-6 | README, docs, validation report, release 0.1 dry run (the owner publishes) | UNC-4, UNC-5 |
| UNCERTAIN-C-LIBRARY-1 to -7 | C library `capi/`: handle type, arithmetic, math functions, correlated inputs, header, C test, case replay through C, thread test, docs/c-api.md, covariance matrix, Monte Carlo mode with a C callback | UNC-6 |
| UNCERTAIN-WASM-1 to -5 | WebAssembly module `wasm/` and JavaScript wrapper `wasm/js/`: exports of the C library, `.d.ts` with name check, case replay under Node, Monte Carlo mode through one host import, docs/wasm.md | UNCERTAIN-C-LIBRARY-1 to -7 |
| UNCERTAIN-EXACT-NUMBERS-IN-THE-NEW-FUNCTIONS-RS | Gate step `tools/check_exact_numbers.py` with `tools/exact_scope.txt`: no rounded decimal literal in `src/line_scatter.rs` and `src/line_bayes.rs`; note `docs/expansion/exact-numbers-rs.md` | UNCERTAIN-LINE-FITS-WITH-SCATTER-RS, UNCERTAIN-LINE-FIT-WITH-UPPER-LIMITS-RS |
