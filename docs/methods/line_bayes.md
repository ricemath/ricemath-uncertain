# Methods of src/line_bayes.rs

## line_bayes_work_len

Definition: the length of the work slice of `fit_line_bayes`, `4 n + 7 K` numbers of `f64` for `n` points and `K = components` normal components of the mixture of the true `x`. Unitless counts, no error.

## fit_line_bayes

Gibbs sampler for the line `eta = alpha + beta xi` with intrinsic scatter `sigma^2` in `y`, errors in both variables, optional correlation per point, upper limits in `y`, and a mixture of `K` normals for the distribution of the true `x`. The code draws, for each sweep, the true `x` and `y` (and the censored `y` of the upper limits), the mixture labels, the mixture parameters and `alpha`, `beta`, `sigma^2`; after `burn_in` sweeps it keeps every `thin`-th sweep, `samples` times, and returns the posterior means, the covariance of `alpha` and `beta`, and the mean and standard deviation of `sigma`. The generator is the crate generator, so the same seed gives the same bits. The source code cites Kelly 2007 for model and steps (see `docs/bibliography/functions.toml`); this register records its read state as none, because the equations were taken from the task text (PROVENANCE.md). The draws of the upper limits, the label, `alpha`, `beta` and `sigma^2` are derived from the model in `docs/expansion/line-fit-with-upper-limits-rs.md`. The function stays in the gap list until the paper is read for these equations. Errors as in the doc comment of the function.
