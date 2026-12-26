# Methods of src/line_scatter.rs

Model: `y = a + b x`, residual `r_i = y_i - a - b x_i`, variance `V_i = sy_i^2 + b^2 sx_i^2 - 2 b c_i + s`, with `c_i = rho_i sx_i sy_i` and `s = eps^2` the variance of the intrinsic scatter in `y`.

## fit_line_bces

BCES estimators of Akritas and Bershady 1996 (Eq. 9-14 for the regression of `y` on `x`, Eq. 22-31 for `x` on `y`, the bisector and the orthogonal line), as the code reads them. The method of moments gives slope and intercept and their asymptotic variances for large `n`; `intrinsic_variance` is the method-of-moments estimate of the scatter variance for the selected line. The slopes of the bisector and the orthogonal line are derived from the two regression slopes (`docs/expansion/line-fits-with-scatter-rs.md`). Errors: fewer than 3 points, length mismatch, non-finite values, negative `sx` or `sy`, `|rho| >= 1`, and a corrected variance or covariance not above 0 where the line needs it.

## line_chi2

Derivation. For `r_i` normal with variance `V_i`, `chi2 = sum r_i^2 / V_i`. The variance of `r_i` follows from `var(y_i - b x_i) = sy^2 + b^2 sx^2 - 2 b cov(x, y)` with `cov = c_i`, plus the independent scatter variance `s`. Adding the scatter to `sy^2` is the practice of Tremaine et al. 2002, which is cited by name only here (locator missing, read: none); the term with `c_i` is derived above. Dimensionless.

## line_ln_likelihood

Derivation. If `r_i` is normal with variance `V_i` (flat distribution of the true `x`), its density is `exp(-r_i^2/(2 V_i)) / sqrt(2 pi V_i)`. The log of the product is `-(1/2) sum (ln(2 pi V_i) + r_i^2 / V_i)`. Dimensionless; it depends on the unit of `y` through `ln V_i`.

## fit_line_scatter

Method (ii) of Tremaine et al. 2002, Section 2: the intrinsic scatter is the value for which the reduced chi squared of the fit is 1. The function is `line_scatter_at_chi2` with the target `n - 2`. Errors: fewer than 3 points and the errors of `line_scatter_at_chi2`.

## line_scatter_at_chi2

Derivation. The York fit at a given `s` has a minimum chi squared `M(s)` that falls when `s` grows (each `V_i` grows with `s`). The result is the smallest `eps >= 0` with `M(eps^2) <= target`. If `M(0) <= target` the answer is `eps = 0`. Otherwise `s` is found by bisection between 0 and `RSS / target_chi2`, with `RSS` the sum of squared residuals of ordinary least squares; the covariance is that of the York fit at the final scatter, taken as known. Targets `nu +- sqrt(2 nu)`, `nu = n - 2`, give the limits of the scatter (a chi-square value with `nu` degrees of freedom has the variance `2 nu`). Errors: fewer than 3 points, a target that is not above 0 or not finite (`InvalidUncertainty`), and the errors of `fit_line_york`.

## fit_line_scatter_ml

Maximum of `line_ln_likelihood` over `a`, `b` and `s >= 0` by Fisher scoring, started from `line_scatter_at_chi2` with target `n - 2`; the step is halved until the likelihood does not fall by more than rounding, and a negative `s` becomes 0. `cov` is the `a, b` block of the inverse information matrix. The code works with `x` minus its mean. This section does not yet derive the score and the information matrix, so the function stays in the gap list. Errors: fewer than 4 points, the input errors of `fit_line_york`, `NoConvergence`, `Singular`.
