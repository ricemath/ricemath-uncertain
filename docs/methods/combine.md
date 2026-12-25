# Methods of src/combine.rs

## weighted_mean

Inputs: values `x_i` and standard uncertainties `u_i > 0` of one unit, `n >= 1`, independent.

Derivation. Take the model `x_i = m + e_i` with independent errors of variance `u_i^2`. The chi squared is `S(m) = sum w_i (x_i - m)^2` with `w_i = 1/u_i^2`. Setting `dS/dm = -2 sum w_i (x_i - m) = 0` gives `m = sum w_i x_i / sum w_i`. The mean is a linear combination `sum c_i x_i` with `c_i = w_i / sum w`, so its variance is `sum c_i^2 u_i^2 = sum w_i / (sum w)^2 = 1/sum w`. Hence `u_internal = 1/sqrt(sum w_i)`.

Steps of the code: check the inputs (errors below), sum the weights, compute the mean, `chi2 = sum w_i (x_i - m)^2`, `dof = n - 1`, `birge_ratio = sqrt(chi2/dof)` and `u_external = u_internal * birge_ratio`. For `n = 1` there is no degree of freedom (`dof = 0`) and the code sets the ratio to 1. The Birge ratio and its use as a scale factor follow the practice of data groups; the documents of those groups were not read, so the section does not cite them. The ratio is a definition of this library.

Range and errors: `Empty` for `n = 0`, `DimensionMismatch` for different lengths, `NonFinite` for a value that is not finite, `InvalidUncertainty` for an uncertainty that is not finite or not above 0.

## weighted_mean_scaled

Definition: the result of `weighted_mean` with `u_external = u_internal * max(1, birge_ratio)`. The scale factor is never under 1, so the quoted uncertainty is never smaller than the internal one. The rule follows the practice of data groups; their documents were not read, so the rule is a definition of this library, not a citation. Range and errors as `weighted_mean`.

## work_len_correlated

Definition: the length of the work slice, `n*n + 2*n` numbers of `f64`, for `n` inputs. `n*n` holds the Cholesky factor of the covariance matrix, and `2*n` holds two vectors of length `n`, the solves of `V y = 1` and `V z = x` (see `weighted_mean_correlated`). It is a `const fn` and has no error.

## weighted_mean_correlated

Inputs: values `x` (length `n`) and the row-major covariance matrix `V` (`n` by `n`, unit of the values squared), positive definite.

Derivation. Generalised least squares for a constant: `S(m) = (x - m 1)' V^-1 (x - m 1)`. `dS/dm = -2 1' V^-1 (x - m 1) = 0` gives `m = (1' V^-1 x) / (1' V^-1 1)`. The mean is linear in `x`, `m = c' x` with `c' = 1' V^-1 / (1' V^-1 1)`, so `var m = c' V c = 1 / (1' V^-1 1)`. `chi2` is `S(m)` and `dof = n - 1`.

Steps of the code: factor `V` by a Cholesky factorisation in the work slice (a matrix that is not positive definite gives `NotPositiveDefinite`), solve `V y = 1` and `V z = x` by substitution, form `sy = sum y` (this is `1' V^-1 1`) and `sz = sum z`, then the mean `sz/sy`, `u_internal = 1/sqrt(sy)`, `chi2`, `birge_ratio = sqrt(chi2/dof)` and `u_external = u_internal * birge_ratio`.

Range and errors: `Empty`, `DimensionMismatch` (covariance length not `n*n`), `NonFinite`, `WorkTooSmall`, `NotPositiveDefinite`.

## weights_of_mean

Definition: writes `w_i / sum w` with `w_i = 1/u_i^2` into `out`, so that the user sees which input dominates the mean of `weighted_mean` (it is the coefficient `c_i` of the derivation there). The weights add up to 1. Errors: `Empty`, `DimensionMismatch` (`out` of other length), `InvalidUncertainty`.

## agrees_within

Derivation. For two measurements `a`, `b` with standard uncertainties `u_a`, `u_b` and correlation `r`, the variance of the difference is `var(a - b) = u_a^2 + u_b^2 - 2 r u_a u_b`. The test is `|a - b| <= k sqrt(var(a - b))`; `k` is the number of standard deviations. Inputs `a`, `b`, `u_a`, `u_b` have one unit; `r` and `k` have no unit. Errors: `NonFinite` for a value that is not finite; `InvalidUncertainty` for `u <= 0`, `r` outside [-1, 1] or `k < 0`.

## weighted_mean_of

Definition: the weighted mean of values of the crate that share sources of uncertainty. Steps: build the covariance matrix of the inputs with `covariance_matrix`, call `weighted_mean_correlated`, and return the mean as an `Uncertain` that is the linear combination `sum c_i x_i` of the inputs (so the shared sources go on into later calculations) together with the statistics. Inputs that are fully correlated or exact give `NotPositiveDefinite`. Other errors as `weighted_mean_correlated`.
