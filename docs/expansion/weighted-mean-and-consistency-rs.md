# Weighted mean and consistency check (Rust, module `combine`)

Task UNCERTAIN-WEIGHTED-MEAN-AND-CONSISTENCY-RS. Code: `src/combine.rs`. Generator: `tools/oracle/gen_combine.py` (exact fractions and mpmath 1.3.0, shares no code with the crate). Fixture: `tests/fixtures/combine.json` (40 plain and 20 correlated cases). Tests: `tests/combine.rs`.

## Signatures (later tasks for other languages read these)

```rust
pub enum CombineError { Empty, DimensionMismatch, NonFinite, InvalidUncertainty, NotPositiveDefinite, WorkTooSmall }
pub struct CombineResult { pub mean: f64, pub u_internal: f64, pub chi2: f64, pub dof: usize, pub birge_ratio: f64, pub u_external: f64 }
pub fn weighted_mean(values: &[f64], uncertainties: &[f64]) -> Result<CombineResult, CombineError>;
pub fn weighted_mean_scaled(values: &[f64], uncertainties: &[f64]) -> Result<CombineResult, CombineError>;
pub const fn work_len_correlated(n: usize) -> usize; // n*n + 2*n
pub fn weighted_mean_correlated(values: &[f64], covariance: &[f64], work: &mut [f64]) -> Result<CombineResult, CombineError>;
pub fn weights_of_mean(uncertainties: &[f64], out: &mut [f64]) -> Result<(), CombineError>;
pub fn agrees_within(a: f64, u_a: f64, b: f64, u_b: f64, correlation: f64, k: f64) -> Result<bool, CombineError>;
#[cfg(feature = "alloc")]
pub fn weighted_mean_of(values: &[Uncertain]) -> Result<(Uncertain, CombineResult), CombineError>;
```

For one input, `dof = 0` and `birge_ratio = 1` (no evidence of scatter), so `u_external = u_internal`.

## Sources and derivation (citation rule)

The crate has no `spec/` folder, so the citations are here.

- Inverse-variance mean, `chi2`, `u_internal`: derived for this task as the least-squares estimate of a constant (the minimum of `sum w_i (x_i - m)^2` over `m`); not read from a source. Source: this task text, read: via.
- Generalised least squares for a constant (`weighted_mean_correlated`): derived in the same way; not read from a source. Source: this task text, read: via.
- Birge ratio and scaled uncertainty (`max(1, birge_ratio)`): the practice of data groups such as CODATA and the Particle Data Group. Their documents were not read for this task; locator: missing; read: via (this task text).
- `agrees_within`: the standard deviation of a difference of two correlated values, derived; not read from a source.
- No code of another library was read.

## Names and the drafts of `docs/sverif/proposed/`

- `weighted_mean` of `docs/sverif/expansion.md` (item A1, `weighted_mean(values: &[Uncertain]) -> Uncertain`) differs in meaning from `weighted_mean(values, uncertainties)` of this task (floats in, statistics out). The function of this task is built; the A1 job (values of the crate) is `weighted_mean_of`. The draft text stays where it is.
- `std_score.yaml` is a different job (one value against a nominal value and its own std dev); it is not `agrees_within`. Left as is.
- `correlation_matrix.yaml` and `correlated_values_norm.yaml` were not needed and not built.
- No draft was moved: the crate has no `spec/` folder.

## Measured accuracy

Every case of the fixture agrees with the exact reference within 1e-13 relative (mean, `u_internal`, `chi2`, `birge_ratio`, `u_external`, weights). For equal inputs, `chi2` is 0 up to rounding of the mean (about 1e-28; the test accepts an absolute 1e-13). With a diagonal covariance the correlated form equals the plain form (1e-12 in the test). For two inputs with r = 1 - 1e-9 and equal u, u of the mean is near u, not u/sqrt(2); with r = 1 exactly the matrix is not positive definite and gives `NotPositiveDefinite`.

## Languages that have the functions now (task UNCERTAIN-FORMAT-AND-WEIGHTED-MEAN-C-BINDINGS)

- C library (`rm_uncertain_weighted_mean`, `_scaled`, `_correlated`, `rm_uncertain_combine_work_len`, `rm_uncertain_weights_of_mean`, `rm_uncertain_agrees_within`, `rm_uncertain_weighted_mean_of`), C#, Java and Python over ctypes (`weighted_mean`, `weighted_mean_scaled`, `weighted_mean_correlated`, `weights_of_mean`, `agrees_within`, `weighted_mean_of`).
- Go (task UNCERTAIN-FORMAT-AND-WEIGHTED-MEAN-NATIVE-PORTS): native port in `go/combine.go` (`WeightedMean`, `WeightedMeanScaled`, `WeightedMeanCorrelated`, `WorkLenCorrelated`, `WeightsOfMean`, `AgreesWithin`, `WeightedMeanOf`); it replays `tests/fixtures/combine.json` with the tolerance of the Rust test and tests invalid input.
- Not yet: Ada, WebAssembly and JavaScript and the Excel add-in (the next runs of the native-ports task), the compiled Python module (pyo3), Perl, MATLAB and Octave, R, Fortran, COBOL and the Excel XLL; see the page of each language.
- Each language replays `tests/fixtures/combine.json` and tests one invalid input (a zero standard deviation, and inputs of different length).
- There is no `f32` form (see below), so no `float` export exists.

## Left out

- `p_value` (upper tail of chi-square): the crate has no chi-square or incomplete-gamma function in `src/` (`line_bayes` has a sampler only); the field is left out. No dependency was added.
- `_f32` versions: the chi-square sums lose too much in `f32` for the 1e-13 claim; not added. `weighted_mean_of` is the first-order form for values of the crate (the result goes on in a propagation); `weighted_mean_correlated` and `weights_of_mean` have no further `_u` form because their inputs are already the uncertainties.
- `capi/` and the language folders: the next tasks do that.
