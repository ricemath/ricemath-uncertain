# Fits of data with uncertainties (Rust): note for later language tasks

Module `ricemath_uncertain::fit` (file `src/fit.rs`). It is a public module and is **not** re-exported at the crate
root, so the check of the C header against the Java methods and the language pages stay green. The next tasks
that bind a language read the signatures below. All numbers are `f64`; the core needs no allocation
(the caller gives the output slices and the work memory).

## Signatures

```rust
pub enum FitError { TooFewPoints, DimensionMismatch, NonFinite, InvalidUncertainty, Singular,
                    NotPositiveDefinite, WorkTooSmall, NoDegreesOfFreedom, NoConvergence }
pub struct FitStats { pub chi2: f64, pub dof: usize, pub scale: f64 }

pub fn fit_line_weighted(x: &[f64], y: &[f64], sy: &[f64], scale_by_reduced_chi2: bool,
                         params: &mut [f64; 2], cov: &mut [f64; 4]) -> Result<FitStats, FitError>;
pub fn fit_line_york(x: &[f64], y: &[f64], sx: &[f64], sy: &[f64], rho: Option<&[f64]>,
                     scale_by_reduced_chi2: bool, params: &mut [f64; 2], cov: &mut [f64; 4])
                     -> Result<FitStats, FitError>;
pub fn fit_polynomial(x: &[f64], y: &[f64], sy: &[f64], degree: usize, scale_by_reduced_chi2: bool,
                      params: &mut [f64], cov: &mut [f64], work: &mut [f64]) -> Result<FitStats, FitError>;
pub fn fit_linear_model(design: &[f64], p: usize, y: &[f64], sy: &[f64], scale_by_reduced_chi2: bool,
                        params: &mut [f64], cov: &mut [f64], work: &mut [f64]) -> Result<FitStats, FitError>;
pub fn fit_gls(design: &[f64], p: usize, y: &[f64], cov_y: &[f64], scale_by_reduced_chi2: bool,
               params: &mut [f64], cov: &mut [f64], work: &mut [f64]) -> Result<FitStats, FitError>;
pub fn line_predict(params: &[f64; 2], cov: &[f64; 4], x: f64) -> (f64, f64);
#[cfg(feature = "alloc")]
pub fn fit_parameters(params: &[f64], cov: &[f64]) -> Result<Vec<Uncertain>, UncertainError>;
pub const fn work_len_normal(p: usize) -> usize;          // p * p
pub const fn work_len_gls(n: usize, p: usize) -> usize;   // n*n + n*p + n + p*p
```

Layout: `design` is row-major `n` by `p`; `cov` and `cov_y` are row-major. `scale_by_reduced_chi2` is explicit
and `false` in the plain call; `true` multiplies `cov` by chi2 / dof (error `NoDegreesOfFreedom` when dof is 0).

## Method (derived, no paper and no library code read)

Citation: weighted least squares, effective-variance straight-line fit with uncertainties in both coordinates
(the York equations), generalised least squares. Source: method names only; `read: none`; `locator: missing`.
No constant is typed from memory.

* Linear fits minimise `chi2 = r^T V^-1 r`. The normal equations `A b = c` with `A = X^T V^-1 X` are solved by a
  Cholesky factorisation; the covariance of the parameters is `A^-1`. GLS whitens `y` and `X` with the
  Cholesky factor of `V` first.
* Weighted line: closed form about the weighted mean of x.
* York line: with the true x of each point removed, `S(a,b) = sum r^2 / v`, `r = y - a - b x`,
  `v = sy^2 + b^2 sx^2 - 2 b rho sx sy`. `dS/da = 0` gives `a = ybar - b xbar` with weights `1/v`. `dS/db = 0` reads
  `sum w r (x + w r (b sx^2 - rho sx sy)) = 0`; with `beta = u + w r c` (`u = x - xbar`, `c = b sx^2 - rho sx sy`,
  `r` from the last step) this gives `b = sum w beta v / sum w beta u`, iterated to a relative change of 1e-14 (at
  most 1000 steps). The covariance is `2 H^-1` with `H` the matrix of second derivatives of `S` at the minimum
  (written out in `src/fit.rs`).
* Nonlinear fits stay in the library optim-small. Bring its best-fit values and covariance matrix in with
  `fit_parameters(&best, &cov_flat)`: the result is a list of correlated `Uncertain` values.

## Accuracy

Reference values: `tools/oracle/gen_fit.py` (exact rational arithmetic and mpmath at 50 digits; the York
covariance uses `mpmath.diff` of the sum, independent of the equations above) writes `tests/fixtures/fit.json`.
Test `tests/fit.rs::replay_every_case_within_fixture_tolerance` requires relative agreement of 1e-9 (relative to the
largest entry of each group) for parameters, covariance and chi2 of all 7 cases; the test passes. The accuracy falls
with the condition number of the normal equations (the square of the condition number of the design): shift x to
its mean for polynomial degree above 4. Other checks in the same file: York with `sx = 0` equals the weighted line
(1e-12); GLS with a diagonal matrix equals the linear model (1e-12); a fixed-seed Monte Carlo (4000 runs) agrees with
the reported slope variance within 8 %; one invalid input per limited argument gives an error.

## Languages that have the functions now

* C library (`capi/`, header, `docs/c-api.md`): all nine functions as `rm_uncertain_fit_line_weighted`, `_fit_line_york`,
  `_fit_polynomial`, `_fit_linear_model`, `_fit_gls`, `_line_predict`, `_fit_parameters`, `_fit_work_len_normal`,
  `_fit_work_len_gls`. `double` only (Rust has no `f32` form); no callback. Status codes 11 to 18 are new.
* Java (`java/`) and C# (`csharp/`): all nine, with a `FitResult` record.
* Not done yet: Python (ctypes and pyo3), Perl, MATLAB and Octave, R, Fortran, COBOL, the Excel XLL, and the Go cgo layer
  and the wasm export list, which also read the C header.

## Left out, with the reason

* `_u` versions: the crate has no `_u` function family in `src/`, so none was added. `fit_parameters` is the
  uncertainty-carrying form; `line_predict` gives the first-order uncertainty of a prediction.
* No x-uncertainty for the polynomial and the general model: only the straight line has the effective-variance
  form used here; the general case is a nonlinear fit, which stays in optim-small.
* No QR or SVD solver: not needed for the accuracy above; the limit is documented.
* Languages with the fit functions now: Go, Ada, WebAssembly and JavaScript, and the Excel add-in. Other language folders and `capi/` are not done.
* (Older note) Nothing in `capi/` or another language folder at the time of the Rust task. The "later" list of `PLAN.md` holds no fit item, so it
  was not changed.
