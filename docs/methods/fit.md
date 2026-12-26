# Methods of src/fit.rs

## work_len_normal

Definition: the work length `p*p` (numbers of `f64`) for the normal equations of a fit with `p` parameters. It holds the `p` by `p` matrix `A` of the normal equations, which the Cholesky factorisation overwrites with its factor. `const fn`, no error.

## work_len_gls

Definition: the work length `n*n + n*p + n + p*p` (numbers of `f64`) of `fit_gls` for `n` points and `p` parameters: the Cholesky factor of the data covariance (`n*n`), the whitened design matrix (`n*p`), the whitened data (`n`) and the matrix of the normal equations (`p*p`). `const fn`, no error.

## fit_line_weighted

Model `y_i = a + b x_i`, errors in `y` only, independent, `sy_i > 0`.

Derivation. `S(a,b) = sum w_i (y_i - a - b x_i)^2`, `w_i = 1/sy_i^2`. Let `sw = sum w`, `xbar = sum w x / sw`, `ybar = sum w y / sw`, `stt = sum w (x - xbar)^2` and `sty = sum w (x - xbar)(y - ybar)`. The equation `dS/da = 0` gives `a = ybar - b xbar`; with it `dS/db = 0` gives `b = sty / stt`. The estimates are linear in `y`, so the covariance follows from the weights: `var b = 1/stt`, `var a = 1/sw + xbar^2/stt`, `cov ab = -xbar/stt`. The code computes `chi2 = sum ((y_i - a - b x_i)/sy_i)^2` and, with `scale_by_reduced_chi2`, multiplies the covariance by `chi2/dof`, `dof = n - 2`.

Range and errors: fewer than 2 points `TooFewPoints`; lengths `DimensionMismatch`; `NonFinite`; `InvalidUncertainty`; all `x` equal `Singular` (`D = 0`); scaling with 2 points `NoDegreesOfFreedom`.

## fit_line_york

Model `y = a + b x` with errors in `x` and `y` and a correlation `rho_i` per point. The sum minimised is `S = sum (y_i - a - b x_i)^2 / v_i` with `v_i = sy_i^2 + b^2 sx_i^2 - 2 b rho_i sx_i sy_i`. The slope comes from an iteration of the stationarity condition `dS/db = 0` with `a` the weighted mean of `y - b x`; the covariance matrix is twice the inverse of the second derivatives of `S` at the minimum. Errors as `fit_line_weighted`, also a negative `sx` or `|rho| >= 1` (`InvalidUncertainty`) and an iteration that does not converge (`NoConvergence`). This section does not yet derive the iteration step and its stop rule, so the function stays in the gap list.

## fit_polynomial

Model `y = c0 + c1 x + ... + cd x^d`, errors in `y` only. It is the linear model of `fit_linear_model` with the design matrix `design[i][j] = x_i^j`, `j = 0..d`; the derivation is there. The normal equations are solved with a Cholesky factorisation in the work slice (`work_len_normal(d+1)`); accuracy falls with the degree or when `x` is far from 0 relative to its spread. Errors: fewer points than `d + 1` `TooFewPoints`, `DimensionMismatch`, `WorkTooSmall`, others as `fit_line_weighted`.

## fit_linear_model

Model `y_i = sum_j p_j G_ij` with the design matrix `G` (`n` by `p`) and weights `w_i = 1/sy_i^2`.

Derivation. `S(p) = (y - G p)' W (y - G p)`, `W = diag(w)`. `dS/dp = -2 G' W (y - G p) = 0` gives the normal equations `A p = G' W y` with `A = G' W G`. The estimate is linear in `y`, `p = A^-1 G' W y`, so `cov p = A^-1 G' W W^-1 W G A^-1 = A^-1`. With `scale_by_reduced_chi2` the covariance is multiplied by `chi2/dof`, `dof = n - p`.

Steps of the code: sum `A` in the work slice and `G' W y` in `params`, factor `A` by Cholesky in place (a failure gives `Singular`), solve for `params`, then solve against each unit vector for the rows of `cov`; a non-finite result gives `Singular`. Dependent columns give `Singular`. Errors as `fit_polynomial`.

## fit_gls

Model as `fit_linear_model` with a full data covariance `C` (`n` by `n`).

Derivation. `S(p) = (y - G p)' C^-1 (y - G p)`. With the Cholesky factor `C = L L'`, whiten: `y~ = L^-1 y`, `G~ = L^-1 G`; then `S = |y~ - G~ p|^2`, the unweighted problem. The normal equations are `G~' G~ p = G~' y~` and `cov p = (G~' G~)^-1`. Only the lower triangle of `C` is read. A `C` that is not positive definite gives `NotPositiveDefinite`. Scaling as `fit_linear_model`.

## line_predict

Derivation. The fitted line at `x` is `f = a + b x`, linear in the parameters, so `var f = var a + 2 x cov ab + x^2 var b`. The function returns `(f, sqrt(var f))`. `x` is in the unit of the fitted `x`; results in the unit of `y`.

## fit_parameters

Definition: turns `params` and the row-major covariance matrix `cov` (`cov.len() == params.len()^2`) into correlated `Uncertain` values by a call of `correlated_values`. A wrong length gives `DimensionMismatch`; an asymmetric or not positive semidefinite matrix gives the matching `UncertainError`. It does no other calculation.
