# Bayesian line fit with upper limits (Rust)

Module `ricemath_uncertain::line_bayes` (public module, as `line_scatter`; nothing new at the crate root).

## Signatures

```rust
pub struct LineBayesData<'a> { pub x: &'a [f64], pub y: &'a [f64], pub sx: &'a [f64], pub sy: &'a [f64],
    pub rho: Option<&'a [f64]>, pub upper_limit: Option<&'a [bool]> }
pub struct LineBayesOptions { pub components: usize, pub burn_in: usize, pub samples: usize, pub thin: usize, pub seed: u64 }
// Default: components 3, burn_in 5000, samples 20000, thin 1, seed 0
pub struct LineBayesFit { pub scatter_mean: f64, pub scatter_sd: f64, pub samples: usize }
pub fn fit_line_bayes(data: &LineBayesData<'_>, options: &LineBayesOptions, work: &mut [f64],
    chain: Option<&mut [f64]>, params: &mut [f64; 2], cov: &mut [f64; 4]) -> Result<LineBayesFit, FitError>
pub const fn line_bayes_work_len(n: usize, components: usize) -> usize   // 4 n + 7 K
```

Errors: `DimensionMismatch`, `TooFewPoints` (fewer than 5 points that are no upper limit), `NonFinite`,
`InvalidUncertainty` (also an upper limit with `sy = 0` or `rho != 0`), `NoDegreesOfFreedom` (an option out of
range: `components` 0, `thin` 0, `samples` below 2), `WorkTooSmall` (work or chain slice too short),
`Singular`. No new error variant was added, so the C header and the other languages stay unchanged.

## Generator

The xoshiro256** / SplitMix64 / Box-Muller generator moved from `src/mc.rs` to the private module `src/rng.rs`
(now compiled without the feature `mc`); the code is the same, so the stream of `monte_carlo` is unchanged.
`box_muller` in `src/math.rs` lost its `mc` gate for the same reason.

## Sources

Kelly 2007 (`docs/sources/arxiv-0705.2774.pdf`, arXiv:0705.2774). The model, priors and the Gibbs steps follow the
readings of the task (Eq. 1-3, 12-15, 43-49, 53-58, 66-68, 81-97, 101-103). In this run the document was not read
again: the equations were used as given in the task text, and the sampler agrees with an independent Python
implementation of that text. The step for the upper limits, the labels, `alpha`, `beta` and `sigma^2` are derived
from the model (no source). The rate of `w^2` follows the task text (`b` is a rate).

## Accuracy

`tools/oracle/gen_line_bayes.py` (Python, no Rust code) writes `tests/fixtures/line_bayes.json`:
- the first 50 sweeps for one seed (errors in both variables, one correlation, two upper limits); `tests/line_bayes.rs` agrees to a relative 1e-8;
- exact data (n = 24): closed-form posterior of the slope variance and of `sigma^2` (exact fractions); the mean of 4 seeds agrees within 5 % of the posterior sd (slope), 10 % (slope variance) and 4 % (`sigma^2`);
- `sx = 0` with two upper limits: a grid integration of the likelihood; the mean of 3 seeds agrees within 10 % of the posterior sd for `alpha` and `beta` (15 % for `sigma`), and the sds within 10 % (15 %).

## Languages

C library: `rm_uncertain_fit_line_bayes` and `rm_uncertain_line_bayes_work_len` (the callback-free options struct `rm_uncertain_line_bayes_options`; `upper_limit` is one byte per point). C# (`FitLineBayes`), Java (`fitLineBayes`) and Python ctypes (`fit_line_bayes`) have them, tested against the first 50 sweeps of `tests/fixtures/line_bayes.json`. Not offered in the pyo3 package, Perl, R, MATLAB and Octave, Fortran, COBOL and the Excel XLL, for the same reason as in `line-fits-with-scatter-rs.md`.

## Left out

- Versions with uncertainties (`_u`, `_propagate`) and `_f32`: the function takes a whole data set and gives a
  posterior with its own covariance; there is no first-order rule. No `docs/uncertainty-scope.md` exists.
- More than one covariate (Inv-Wishart steps), upper limits in `x`, selection effects.
- Language pages: nothing is re-exported at the crate root, so the page check needs no new line in other languages.

## Other languages

Go, WebAssembly and JavaScript (`wasm/src/scatter.rs`) and the Excel add-in have these functions now. Each is tested against the reference files and with one invalid input. Ada follows in a later task (UNCERTAIN-SCATTER-FITS-ADA-PORT); until then the Ada package has none of them.
