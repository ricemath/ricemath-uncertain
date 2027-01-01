# uncertain, for R

**Languages:** [Rust](https://github.com/ricemath/ricemath-uncertain/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-uncertain/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-uncertain/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-uncertain/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-uncertain/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-uncertain/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-uncertain/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-uncertain/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-uncertain/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-uncertain/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-uncertain/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-uncertain/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-uncertain/blob/main/cobol/README.md)

This package lets you work with measured values and their uncertainty in R.
Each value has a best guess and a standard deviation.
A formula that uses such values gives the uncertainty of its answer.
Values that share an input stay linked, so the answer is correct.
The package calls the C library of this project, so it gives the same results as the Rust library.

## Install

You need R, a C compiler and GNU make.
Build the C library once, then install the package from the folder `r/` of this repository:

    cargo build --release -p ricemath-uncertain-capi
    RM_ROOT=$PWD R CMD INSTALL r

`RM_ROOT` is the path of this repository.
The package links the static C library from `target/release`.

## Example

Save this as `example.R` and run it with `Rscript example.R`:

```r
library(ricemathuncertain)

room_length <- uncertain_new(4.00, 0.02)
room_width <- uncertain_new(3.00, 0.01)
area <- room_length * room_width
cat(sprintf("area: %.2f +/- %.4f\n", nominal(area), std_dev(area)))

diagonal <- sqrt(room_length^2 + room_width^2)
cat(sprintf("diagonal: %.2f +/- %.4f\n", nominal(diagonal), std_dev(diagonal)))

failure <- tryCatch(uncertain_new(1, -1), uncertain_error = function(e) e)
cat("error: ", conditionMessage(failure), "\n", sep = "")
```

The output is:

```
area: 12.00 +/- 0.0721
diagonal: 5.00 +/- 0.0171
error: uncertain_new failed: invalid_std_dev (status 1)
```

## How to read an error

A call that the C library rejects stops with an R error of class `uncertain_error`.
The error has the fields `status` (a number) and `status_name` (a word, such as `invalid_std_dev`).
Catch it with `tryCatch(..., uncertain_error = function(e) e)`.
Other mistakes, such as a list that holds a plain number, stop with an ordinary R error.
The status names are `invalid_std_dev`, `dimension_mismatch`, `non_finite_covariance`, `not_symmetric`, `null_pointer`, `panic`, `unknown_error`, `not_positive_semidefinite`, `var_id_exhausted` and `not_an_input`.

## Functions

An uncertain number is an R object of class `uncertain`.
The operators `+ - * / ^` and the usual math functions work on it.
A plain number in a formula counts as a value without uncertainty.
Units: the best guess and the standard deviation are in the same unit, which you choose.
Angles are in radians.

Not in this language: add_batch, sub_batch, mul_batch, div_batch, covariance_batch, variance_batch, batch_kernel

The batch functions work on arrays, and R code can loop over values instead.
The text function `format_f32` has no R form because R uses double precision. `format()` writes a value with its uncertainty; `parse_uncertain()` reads a pair from text.

### uncertain_new

**In plain words:** Makes a measured value from your best guess and its uncertainty.

**Inputs:** `nominal`, one number in any unit; `std_dev`, one number of zero or more, in the same unit.

**Result:** An uncertain number that is independent of all others.

**It fails when:** `std_dev` is negative or NaN (`invalid_std_dev`).

### uncertain_exact

**In plain words:** Makes a constant that has no uncertainty.

**Inputs:** `value`, one number.

**Result:** An uncertain number with a standard deviation of zero.

**It fails when:** the C library rejects the input.

### nominal, std_dev and variance

**In plain words:** Read the best guess, the standard deviation and the variance of a value.

**Inputs:** `x`, an uncertain number or one number.

**Result:** One number. The best guess and the standard deviation are in the unit of the value. The variance is in the square of that unit.

**It fails when:** the C library rejects the input (error class `uncertain_error`).

### derivative

**In plain words:** Gives the slope of a result with respect to one input.

**Inputs:** `value`, an uncertain number; `input`, an uncertain number made by `uncertain_new`.

**Result:** One number, in the unit of `value` divided by the unit of `input`.

**It fails when:** `input` is not one independent input (`not_an_input`).

### Operators and math functions

**In plain words:** Work with uncertain numbers as with plain numbers, and carry the uncertainty through.

**Inputs:** uncertain numbers or single numbers. `abs`, `sqrt`, `exp`, `expm1`, `log`, `log1p`, `log10`, `log2`, `sin`, `cos`, `tan`, `asin`, `acos`, `atan`, `sinh`, `cosh`, `tanh`, `asinh`, `acosh`, `atanh` and `gamma` take one value. `log(x, base)` takes a plain number as the base. `x^2` with a whole number uses `uncertain_powi`; other plain exponents use `uncertain_powf`.

**Result:** An uncertain number.

**It fails when:** the input is outside the domain of the function (for example `sqrt` of a negative best guess), or the C library rejects the input (error class `uncertain_error`).

### uncertain_pow, uncertain_powi, uncertain_powf and uncertain_log

**In plain words:** Raise a value to a power, or take a logarithm to a given base.

**Inputs:** `a, b` or `x`, uncertain numbers; `exponent` or `base`, one plain number (a whole number for `uncertain_powi`).

**Result:** An uncertain number.

**It fails when:** the power or logarithm is not defined for the input.

### atan2_uncertain, hypot_uncertain, cbrt and exp2

**In plain words:** The two-argument arctangent (radians), the length of the hypotenuse, the cube root and two to the power of the value.

**Inputs:** uncertain numbers or single numbers.

**Result:** An uncertain number.

**It fails when:** the C library rejects the input (error class `uncertain_error`).

### erf

**In plain words:** Finds the error function, which gives the chance that a normal measurement falls within a range. Use it when your formula has this step and the input is a measured value.

**Inputs:** `x`, an uncertain number or one number.

**Result:** An uncertain number.

**It fails when:** the input is rejected by the C library.

### erfc

**In plain words:** Finds the complementary error function, which is one minus the error function. Use it when your formula has this step and the input is a measured value.

**Inputs:** `x`, an uncertain number or one number.

**Result:** An uncertain number.

**It fails when:** the input is rejected by the C library.

### gamma

**In plain words:** Finds the gamma function, which extends the factorial to real numbers. Use it when your formula has this step and the input is a measured value.

**Inputs:** `x`, an uncertain number or one number.

**Result:** An uncertain number.

**It fails when:** the gamma function is not defined at the best guess.

### covariance

**In plain words:** Tells you how much two results move together. Use it when you add or compare results that share an input.

**Inputs:** `a`, `b`, uncertain numbers.

**Result:** One number, in the product of the units of `a` and `b`.

**It fails when:** the C library rejects the input.

### correlation

**In plain words:** Tells you how strongly two results move together, as a number from -1 to 1. Use it to see if two results are linked.

**Inputs:** `a`, `b`, uncertain numbers.

**Result:** One number from -1 to 1, with no unit.

**It fails when:** the C library rejects the input.

### covariance_matrix

**In plain words:** Gives a table of how every pair in a list of results moves together. Use it to keep the full picture of a set of results.

**Inputs:** `values`, a list of uncertain numbers.

**Result:** A matrix with one row for each value. The diagonal holds the variances.

**It fails when:** `values` is not a list of uncertain numbers.

### correlated_values

**In plain words:** Makes a set of measured values that you know move together. Use it when you have a covariance table from an earlier fit or measurement.

**Inputs:** `nominals`, a numeric vector of best guesses; `covariance`, a square symmetric matrix with one row for each best guess (the diagonal holds the variances).

**Result:** A list of uncertain numbers that carry the given covariance.

**It fails when:** the matrix is not square, not symmetric, not positive semidefinite or not finite (`dimension_mismatch`, `not_symmetric`, `not_positive_semidefinite`, `non_finite_covariance`).

### monte_carlo

**In plain words:** Tries many random inputs through your formula. Use it to check that the quick method is good for your formula. The feature `mc` must be on.

**Inputs:** `inputs`, a list of uncertain numbers; `f`, a function that takes a numeric vector of the input values and gives one number; `samples`, a whole number of tries; `seed`, a whole number of zero or more, at most 2^53. The same seed gives the same result.

**Result:** A list with `mean`, `std_dev`, `low`, `high` and `samples`.

**It fails when:** `inputs` is not a list of uncertain numbers, or `f` fails or does not give one number.

### is_uncertain and library_version

**In plain words:** Tell if a value is an uncertain number, and give the version of the C library.

**Inputs:** `x`, any R value; none for `library_version`.

**Result:** `TRUE` or `FALSE`; a version text.

**It fails when:** it does not fail.

### Fits: fit_line_weighted, fit_line_york, fit_polynomial, fit_linear_model, fit_gls

**In plain words:** Fit a line, a polynomial or a linear model through points that have uncertainties.

**Inputs:** `x`, `y` and `sy` are numeric vectors of one length. `fit_line_york(x, y, sx, sy, rho = NULL)` also takes `sx` (uncertainty in x) and `rho` (correlation of x and y errors, or `NULL`). `fit_polynomial(x, y, sy, degree)` takes the highest power. `fit_linear_model(design, y, sy)` takes a matrix `design` with one row per point. `fit_gls(design, y, cov_y)` takes the n by n covariance matrix of `y`. Each function has `scale = FALSE`; `TRUE` multiplies the covariance by chi2 per degree of freedom.

**Result:** A list with `params`, `cov` (a matrix), `chi2`, `dof` and `scale`.

**It fails when:** there are too few points, a value is not finite, an uncertainty is not above 0, the matrix is singular or not positive definite, or the lengths differ (error class `uncertain_error`).

### line_predict and fit_parameters

**In plain words:** `line_predict(params, cov, x)` gives the value of a fitted line at `x` and its standard deviation. `fit_parameters(params, cov)` turns a fit into a list of correlated uncertain numbers.

**Inputs:** `params` and `cov` from a fit (a line for `line_predict`).

**Result:** `line_predict` gives a list with `value` and `std_dev`. `fit_parameters` gives a list of uncertain numbers.

**It fails when:** the lengths of `params` and `cov` do not match, or `cov` is not a covariance matrix (error class `uncertain_error`).

### Line fits with scatter: fit_line_bces, line_chi2, line_ln_likelihood, fit_line_scatter, line_scatter_at_chi2, fit_line_scatter_ml, fit_line_bayes

**In plain words:** Fit a line when both x and y have errors and the points scatter more than the errors say.

**Inputs:** `x`, `y`, `sx`, `sy` and `rho = NULL`. `fit_line_bces(..., line)` takes `line` 0 (y on x), 1 (x on y), 2 (bisector) or 3 (orthogonal). `line_chi2` and `line_ln_likelihood` take `params` (intercept and slope) and `intrinsic_sd`. `line_scatter_at_chi2` takes `target_chi2`. `fit_line_bayes` takes `upper_limit` (logical vector or `NULL`), `components = 3`, `burn_in = 5000`, `samples = 20000`, `thin = 1`, `seed = 0` and `keep_chain = FALSE`.

**Result:** `line_chi2` and `line_ln_likelihood` give one number. The fits give a list with `params`, `cov` and the extra values of the fit (for example `intrinsic_sd`, `chi2`, `dof`, `ln_likelihood`, `scatter_mean`, `scatter_sd`, `samples`, `chain`).

**It fails when:** the input is too short, not finite, has a bad uncertainty, `line` is not 0 to 3, or the lengths differ (error class `uncertain_error`).

### Ratio interval: ratio_interval, ratio_interval_of

**In plain words:** Gives the interval of a / b at the factor k, also when the denominator may be 0.

**Inputs:** `ratio_interval(a, u_a, b, u_b, correlation = 0, k = 1)` takes numbers. `ratio_interval_of(a, b, k = 1)` takes two uncertain numbers; their shared inputs set the correlation.

**Result:** A list with `kind` (`"Bounded"`, `"Outside"`, `"AtMost"`, `"AtLeast"` or `"Unlimited"`), `low` and `high`. A limit that does not exist is `NA`. For `"Outside"` the limits are not a range: every ratio at most `low` or at least `high`. For an exact fraction, divide two exact numbers: R has no fraction type here.

**Errors:** an invalid input stops with an `uncertain_error`.

```r
ratio_interval(10, 0.5, 4, 0.8, 0, 1.96)$kind
```

```text
[1] "Bounded"
```

### Weighted means: weighted_mean, weighted_mean_scaled, weighted_mean_correlated, weights_of_mean, agrees_within, weighted_mean_of

**In plain words:** Combine measurements of one quantity, and test whether two values agree.

**Inputs:** `weighted_mean(values, u)` and `weighted_mean_scaled(values, u)` take values and uncertainties above 0. `weighted_mean_correlated(values, cov)` takes a covariance matrix. `weights_of_mean(u)` gives weights that sum to 1. `agrees_within(a, u_a, b, u_b, correlation = 0, k = 1)` is `TRUE` when the values are within `k` sigma. `weighted_mean_of(values)` takes a list of uncertain numbers.

**Result:** A list with `mean`, `u_internal`, `chi2`, `dof`, `birge_ratio` and `u_external` (`weighted_mean_of`: a list with `value`, an uncertain number, and `stats`).

**It fails when:** there are no values, a value is not finite, an uncertainty is not above 0, or the matrix is not positive definite (error class `uncertain_error`).

### parse_uncertain

**In plain words:** Reads a value with its uncertainty from text such as `1.234(56)`, `1.234 +/- 0.056` or `(1.234 ± 0.056) × 10^5`.

`parse_uncertain(text, implied_last_digit = FALSE)` calls the C parser and returns a named numeric pair, `value` and `uncertainty`. Text must be one non-missing string. The optional flag assigns one last-place unit to a plain number. Bad syntax or uncertainty stops with an `uncertain_error`. This call creates no input handle; use `uncertain_new` when an independent uncertain number is needed.

## Release notes

This is the first release of the R package.
It has the functions on this page.
The status name `not an input` of the C library is written `not_an_input` in R.

## More

The same functions with more detail are in [the function list](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/functions.md).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-uncertain/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-uncertain/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

Whole numbers: `uncertain_exact` accepts 2^53 exactly with zero uncertainty. R core integers are signed 32-bit and numeric values are binary64, so neither can carry 2^53 + 1 to a checked 64-bit constructor.
