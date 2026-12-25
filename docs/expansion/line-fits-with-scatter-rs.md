# Line fits with intrinsic scatter (Rust)

Module `ricemath_uncertain::line_scatter`. `data` is `x, y, sx, sy, rho: Option<&[f64]>`.

## Signatures

```rust
pub enum BcesLine { YOnX, XOnY, Bisector, Orthogonal }
pub struct BcesStats { pub mean_x: f64, pub mean_y: f64, pub intrinsic_variance: f64 }
pub struct LineScatterFit { pub intrinsic_sd: f64, pub chi2: f64, pub dof: usize }
pub struct LineScatterMlFit { pub intrinsic_sd: f64, pub intrinsic_variance: f64,
    pub intrinsic_variance_sd: Option<f64>, pub ln_likelihood: f64 }
pub fn fit_line_bces(x, y, sx, sy, rho, line: BcesLine, params: &mut [f64;2], cov: &mut [f64;4]) -> Result<BcesStats, FitError>
pub fn line_chi2(x, y, sx, sy, rho, params: &[f64;2], intrinsic_sd: f64) -> Result<f64, FitError>
pub fn line_ln_likelihood(x, y, sx, sy, rho, params: &[f64;2], intrinsic_sd: f64) -> Result<f64, FitError>
pub fn fit_line_scatter(x, y, sx, sy, rho, params: &mut [f64;2], cov: &mut [f64;4]) -> Result<LineScatterFit, FitError>
pub fn line_scatter_at_chi2(x, y, sx, sy, rho, target_chi2: f64, params: &mut [f64;2], cov: &mut [f64;4]) -> Result<LineScatterFit, FitError>
pub fn fit_line_scatter_ml(x, y, sx, sy, rho, params: &mut [f64;2], cov: &mut [f64;4]) -> Result<LineScatterMlFit, FitError>
```

`fit::fit_line_york` now calls a private `york_core` with a scatter variance of 0; its results are unchanged.

## Sources

Akritas & Bershady 1996 (`docs/sources/arxiv-astro-ph-9605002.pdf`), Eq. 9-14 and 22-31, read directly; the readings of the task equal the document. The task writes Eq. 24 with the denominator `S12 - mean(V12)`, as in the document. The slopes of the bisector and the orthogonal line, the likelihood and the scoring steps are derived.

`fit_line_scatter` is `line_scatter_at_chi2` with the target `n - 2`. Tremaine et al. 2002 (`docs/sources/arxiv-astro-ph-0203468.pdf`), Section 2 approach (ii), read directly: it replaces `eps_yi` by `(eps_yi^2 + eps_0^2)^(1/2)` and adjusts `eps_0` until chi squared per degree of freedom is 1; the reading of the task equals the document.

## Languages

C library (`capi/`, `docs/c-api.md`): `rm_uncertain_fit_line_bces`, `_line_chi2`, `_line_ln_likelihood`, `_fit_line_scatter`, `_line_scatter_at_chi2`, `_fit_line_scatter_ml`. C# (`FitLineBces` and the rest), Java (`fitLineBces` and the rest) and Python ctypes have them, tested against `tests/fixtures/line_scatter.json`. Not offered: the pyo3 package, Perl, R, MATLAB and Octave, Fortran, COBOL and the Excel XLL; none of them has any fit function yet (not even `fit_line_york`), so there is no finished function to copy. Go, Ada, WebAssembly and the Excel add-in are outside the list of this task.

## Left out

- Versions with uncertainties (`_u`, `_propagate`) and `_f32` versions: the functions take whole data sets and the results are fits with their own covariance; there is no useful first-order rule for the inputs. No `docs/uncertainty-scope.md` exists.

## Accuracy

`tools/oracle/gen_line_scatter.py` (mpmath, 50 digits, own equations; the maximum is found from numerical derivatives of the log-likelihood) writes `tests/fixtures/line_scatter.json`. `tests/line_scatter.rs` replays it with the relative tolerance in the fixture header (1e-7, scaled by the largest entry of a group); chi squared and likelihood agree within 1e-12.

## Other languages

Go, WebAssembly and JavaScript (`wasm/src/scatter.rs`) and the Excel add-in have these functions now. Each is tested against the reference files and with one invalid input. Ada follows in a later task (UNCERTAIN-SCATTER-FITS-ADA-PORT); until then the Ada package has none of them.
