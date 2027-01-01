# ricemath-uncertain, for Fortran

**Languages:** [Rust](https://github.com/ricemath/ricemath-uncertain/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-uncertain/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-uncertain/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-uncertain/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-uncertain/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-uncertain/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-uncertain/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-uncertain/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-uncertain/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-uncertain/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-uncertain/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-uncertain/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-uncertain/blob/main/cobol/README.md)

`ricemath-uncertain` finds how big the error in an answer is, when the inputs are measured values with small errors. Each number has a best guess and an uncertainty. The library follows the uncertainty through each step of your formula.

For example, you measure a room that is 4.00 m long, with an error of 0.02 m, and 3.00 m wide, with an error of 0.01 m. The library gives an area of 12.00 square metres, and tells you the area is uncertain by about 0.072 square metres.

The Fortran module `ricemath_uncertain` calls the C library of this repository through `iso_c_binding`. It gives the same results as the Rust library.

## Install

The Fortran module is in this repository. It is not in a package registry. Build it from a checkout of the repository. You need Rust 1.85 or later, `gfortran` and the Fortran package manager `fpm`.

```sh
git clone https://github.com/ricemath/ricemath-uncertain
cd ricemath-uncertain
cargo build --release -p ricemath-uncertain-capi
mkdir -p target/fortran/lib
cp target/release/libricemath_uncertain_capi.a target/fortran/lib/
cd fortran
fpm build --link-flag "-L$PWD/../target/fortran/lib"
fpm test --link-flag "-L$PWD/../target/fortran/lib"
```

- Platform: the steps here are for Linux.
- Language: Fortran 2018.
- Import lines: `use, intrinsic :: iso_c_binding` and `use ricemath_uncertain`.
- To use the module in your own project, name the folder `fortran` as a dependency in your `fpm.toml`, and pass the same `--link-flag` to `fpm`.

## Quick start

This program finds the area of a room from two measured sides:

```fortran
program area
  use, intrinsic :: iso_c_binding
  use ricemath_uncertain
  implicit none
  type(c_ptr) :: length, width, area_value
  real(c_double) :: nominal, std_dev
  integer(c_int32_t) :: status

  status = rm_uncertain_new(4.00_c_double, 0.02_c_double, length)
  if (status /= RM_OK) stop 1
  status = rm_uncertain_new(3.00_c_double, 0.01_c_double, width)
  if (status /= RM_OK) stop 1
  status = rm_uncertain_mul(length, width, area_value)
  if (status /= RM_OK) stop 1
  status = rm_uncertain_nominal(area_value, nominal)
  status = rm_uncertain_std_dev(area_value, std_dev)
  print '(a,f5.2,a,f5.3)', 'area: ', nominal, ' +/- ', std_dev
  call rm_uncertain_free(length)
  call rm_uncertain_free(width)
  call rm_uncertain_free(area_value)
end program area
```

```text
area: 12.00 +/- 0.072
```

## How to read an error

Each function that can fail returns a status number. Zero (`RM_OK`) means success. Any other number is an error. The process does not stop. A failed call leaves its outputs unchanged, so check the status before you use a result. The function `rm_status_name` gives the text of a status.

```fortran
program bad_input
  use, intrinsic :: iso_c_binding
  use ricemath_uncertain
  implicit none
  type(c_ptr) :: x
  integer(c_int32_t) :: status

  status = rm_uncertain_new(1.0_c_double, -0.1_c_double, x)
  print '(a,i0,2a)', 'status: ', status, ' ', rm_status_name(status)
  if (status == RM_INVALID_STD_DEV) print '(a)', 'the standard deviation was negative'
  print '(a)', 'the program goes on'
end program bad_input
```

```text
status: 1 invalid_std_dev
the standard deviation was negative
the program goes on
```

The names of the statuses are `RM_OK` (0), `RM_INVALID_STD_DEV` (1), `RM_DIMENSION_MISMATCH` (2), `RM_NON_FINITE_COVARIANCE` (3), `RM_NOT_SYMMETRIC` (4), `RM_NULL_POINTER` (5), `RM_PANIC` (6), `RM_UNKNOWN_ERROR` (7), `RM_NOT_POSITIVE_SEMIDEFINITE` (8), `RM_VAR_ID_EXHAUSTED` (9) and `RM_NOT_AN_INPUT` (10).

## Functions

Names follow `rm_uncertain_<name>`, as in the C library. This section tells how a handle works. Then it gives one section for each function.

- A handle is a value of type `type(c_ptr)`. It holds a value and its correlation data. The caller owns every handle that a call returns.
- Free each returned handle exactly once with `rm_uncertain_free`. Do not use a freed handle.
- Most calls return an `integer(c_int32_t)` status and write their result through the last argument. Check the status before you use the result.
- A call writes its outputs only on success. An error or a caught panic leaves every output unchanged.
- A null input or output pointer gives status 5. The one exception is `rm_uncertain_free(c_null_ptr)`, which does nothing. A non-null pointer must be valid: the library cannot check it.
- An output pointer may point to the variable of an input handle. Keep the original handle, so that you can still free it.
- A clone has its own owner and keeps the correlations of the original. A new independent input from `rm_uncertain_new` has none.
- Calls may run at the same time, including reads of the same handle. Do not free a handle while another thread uses it. Do not write to shared output storage from two threads.
- Angles are in radians. A math domain error, such as `rm_uncertain_ln` of a negative value, gives NaN or infinity with status 0.
- An exact value has no input derivatives, so its uncertainty is zero. Where a derivative is not defined, such as `sqrt` at zero for an uncertain input, the standard deviation is NaN.

Index:

| Function | In short |
|---|---|
| [`rm_uncertain_new`](#rm_uncertain_new) | Independent input. |
| [`rm_uncertain_exact`](#rm_uncertain_exact) | Value with zero uncertainty. |
| [`rm_uncertain_exact_i64`](#rm_uncertain_exact_i64) | Exact whole number; status 33 inexact_integer when an f64 would round it. |
| [`rm_uncertain_free`](#rm_uncertain_free) | Frees one owned handle; null does nothing. |
| [`rm_uncertain_clone`](#rm_uncertain_clone) | Clone retaining correlations. |
| [`rm_uncertain_neg`](#rm_uncertain_neg) | Negates a value. |
| [`rm_uncertain_exp`](#rm_uncertain_exp) | Natural exponential. |
| [`rm_uncertain_exp2`](#rm_uncertain_exp2) | Base-two exponential. |
| [`rm_uncertain_exp_m1`](#rm_uncertain_exp_m1) | exp(x) minus one. |
| [`rm_uncertain_ln`](#rm_uncertain_ln) | Natural logarithm. |
| [`rm_uncertain_ln_1p`](#rm_uncertain_ln_1p) | Natural log of one plus x. |
| [`rm_uncertain_log10`](#rm_uncertain_log10) | Base-ten logarithm. |
| [`rm_uncertain_log2`](#rm_uncertain_log2) | Base-two logarithm. |
| [`rm_uncertain_sqrt`](#rm_uncertain_sqrt) | Square root. |
| [`rm_uncertain_cbrt`](#rm_uncertain_cbrt) | Cube root. |
| [`rm_uncertain_sin`](#rm_uncertain_sin) | Sine. |
| [`rm_uncertain_cos`](#rm_uncertain_cos) | Cosine. |
| [`rm_uncertain_tan`](#rm_uncertain_tan) | Tangent. |
| [`rm_uncertain_asin`](#rm_uncertain_asin) | Inverse sine. |
| [`rm_uncertain_acos`](#rm_uncertain_acos) | Inverse cosine. |
| [`rm_uncertain_atan`](#rm_uncertain_atan) | Inverse tangent. |
| [`rm_uncertain_sinh`](#rm_uncertain_sinh) | Hyperbolic sine. |
| [`rm_uncertain_cosh`](#rm_uncertain_cosh) | Hyperbolic cosine. |
| [`rm_uncertain_tanh`](#rm_uncertain_tanh) | Hyperbolic tangent. |
| [`rm_uncertain_asinh`](#rm_uncertain_asinh) | Inverse hyperbolic sine. |
| [`rm_uncertain_acosh`](#rm_uncertain_acosh) | Inverse hyperbolic cosine. |
| [`rm_uncertain_atanh`](#rm_uncertain_atanh) | Inverse hyperbolic tangent. |
| [`rm_uncertain_abs`](#rm_uncertain_abs) | Absolute value. |
| [`rm_uncertain_erf`](#rm_uncertain_erf) | Error function. |
| [`rm_uncertain_erfc`](#rm_uncertain_erfc) | Complementary error function. |
| [`rm_uncertain_gamma`](#rm_uncertain_gamma) | Gamma function. |
| [`rm_uncertain_add`](#rm_uncertain_add) | Adds values. |
| [`rm_uncertain_sub`](#rm_uncertain_sub) | Subtracts b from a. |
| [`rm_uncertain_mul`](#rm_uncertain_mul) | Multiplies values. |
| [`rm_uncertain_div`](#rm_uncertain_div) | Divides a by b. |
| [`rm_uncertain_pow`](#rm_uncertain_pow) | Uncertain power. |
| [`rm_uncertain_atan2`](#rm_uncertain_atan2) | atan2(a, b). |
| [`rm_uncertain_hypot`](#rm_uncertain_hypot) | Hypotenuse. |
| [`rm_uncertain_log`](#rm_uncertain_log) | Logarithm in base. |
| [`rm_uncertain_powf`](#rm_uncertain_powf) | Real power. |
| [`rm_uncertain_powi`](#rm_uncertain_powi) | Integer power. |
| [`rm_uncertain_nominal`](#rm_uncertain_nominal) | Nominal value. |
| [`rm_uncertain_std_dev`](#rm_uncertain_std_dev) | Standard deviation. |
| [`rm_uncertain_variance`](#rm_uncertain_variance) | Variance. |
| [`rm_uncertain_derivative`](#rm_uncertain_derivative) | d value / d input; input needs exactly one independent input, else status 10. |
| [`rm_uncertain_covariance`](#rm_uncertain_covariance) | Covariance. |
| [`rm_uncertain_correlation`](#rm_uncertain_correlation) | Correlation; NaN for zero deviation. |
| [`rm_uncertain_covariance_matrix`](#rm_uncertain_covariance_matrix) |  |
| [`rm_uncertain_correlated_values`](#rm_uncertain_correlated_values) | Writes the row-major n*n covariance matrix of n values to out. |
| [`rm_uncertain_monte_carlo`](#rm_uncertain_monte_carlo) |  |
| [`rm_uncertain_agrees_within`](#rm_uncertain_agrees_within) | Tests if two values agree within k sigma. |
| [`rm_uncertain_combine_work_len`](#rm_uncertain_combine_work_len) | Work size of the correlated weighted mean. |
| [`rm_uncertain_fit_gls`](#rm_uncertain_fit_gls) | Generalised least squares fit. |
| [`rm_uncertain_fit_line_bayes`](#rm_uncertain_fit_line_bayes) | Bayesian line fit with upper limits. |
| [`rm_uncertain_fit_line_bces`](#rm_uncertain_fit_line_bces) | BCES line fit. |
| [`rm_uncertain_fit_line_scatter`](#rm_uncertain_fit_line_scatter) | Line fit with scatter, chi2 per dof 1. |
| [`rm_uncertain_fit_line_scatter_ml`](#rm_uncertain_fit_line_scatter_ml) | Line fit with scatter by maximum likelihood. |
| [`rm_uncertain_fit_line_weighted`](#rm_uncertain_fit_line_weighted) | Weighted line fit. |
| [`rm_uncertain_fit_line_york`](#rm_uncertain_fit_line_york) | York line fit, errors in x and y. |
| [`rm_uncertain_fit_linear_model`](#rm_uncertain_fit_linear_model) | Weighted linear model fit. |
| [`rm_uncertain_fit_parameters`](#rm_uncertain_fit_parameters) | Correlated handles from fit parameters. |
| [`rm_uncertain_fit_polynomial`](#rm_uncertain_fit_polynomial) | Weighted polynomial fit. |
| [`rm_uncertain_fit_work_len_gls`](#rm_uncertain_fit_work_len_gls) | Work size of `rm_uncertain_fit_gls`. |
| [`rm_uncertain_fit_work_len_normal`](#rm_uncertain_fit_work_len_normal) | Work size of the normal equations. |
| [`rm_uncertain_format`](#rm_uncertain_format) | Text form of a value with uncertainty. |
| [`rm_uncertain_format_f32`](#rm_uncertain_format_f32) | Text form of a single precision value. |
| [`rm_uncertain_line_bayes_work_len`](#rm_uncertain_line_bayes_work_len) | Work size of `rm_uncertain_fit_line_bayes`. |
| [`rm_uncertain_line_chi2`](#rm_uncertain_line_chi2) | Chi squared of a line. |
| [`rm_uncertain_line_ln_likelihood`](#rm_uncertain_line_ln_likelihood) | Log likelihood of a line. |
| [`rm_uncertain_line_predict`](#rm_uncertain_line_predict) | Value of a line at x, with deviation. |
| [`rm_uncertain_line_scatter_at_chi2`](#rm_uncertain_line_scatter_at_chi2) | Scatter for a chi2 target. |
| [`rm_uncertain_parse`](#rm_uncertain_parse) | Reads a value with uncertainty from text. |
| [`rm_uncertain_weighted_mean`](#rm_uncertain_weighted_mean) | Weighted mean with checks. |
| [`rm_uncertain_weighted_mean_correlated`](#rm_uncertain_weighted_mean_correlated) | Weighted mean with a covariance matrix. |
| [`rm_uncertain_weighted_mean_of`](#rm_uncertain_weighted_mean_of) | Weighted mean of handles. |
| [`rm_uncertain_weighted_mean_scaled`](#rm_uncertain_weighted_mean_scaled) | Weighted mean with error scaled up. |
| [`rm_uncertain_weights_of_mean`](#rm_uncertain_weights_of_mean) | Weights of the weighted mean. |
| [`rm_uncertain_status_name`](#rm_uncertain_status_name) | Status text, or "unknown". |
| [`rm_uncertain_version`](#rm_uncertain_version) | Core version text. |

Not in this language: add_batch, sub_batch, mul_batch, div_batch, covariance_batch, variance_batch, batch_kernel

Use a loop over the single-value calls. The fixed-size type `UncertainN` is not in this module. Single precision has only the text function `rm_uncertain_format_f32`.

### `rm_uncertain_new`

**In plain words:** Makes a measured value from your best guess and its uncertainty. Use it for each input that you measured.

**Call:**

```fortran
function rm_uncertain_new(nominal, std_dev, out)
  integer(c_int32_t) :: rm_uncertain_new
  real(c_double), value :: nominal, std_dev
  type(c_ptr), intent(out) :: out
end function
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nominal` | `real(c_double)` | any | the best guess | any finite or non-finite `real(c_double)` |
| `std_dev` | `real(c_double)` | same as `nominal` | the standard deviation | zero or more, not NaN |
| `out` | `type(c_ptr)` | - | receives the new handle | not null |

**Result:** A new handle in `out`. It is independent of all other handles. You own it.

**Errors:**

- `RM_INVALID_STD_DEV` (1): `std_dev` is negative or NaN. Pass zero or a positive number.
- `RM_VAR_ID_EXHAUSTED` (9): the library has no free input identity. Restart the program.
- `RM_NULL_POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM_PANIC` (6): the library caught a panic. Nothing was written. This is a fault in the library: report it.

**Method:** It stores the value and gives it a new identity with derivative 1.

### `rm_uncertain_exact`

**In plain words:** Makes a constant for a fixed-size calculation.

**Call:**

```fortran
function rm_uncertain_exact(value, out)
  integer(c_int32_t) :: rm_uncertain_exact
  real(c_double), value :: value
  type(c_ptr), intent(out) :: out
end function
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `value` | `real(c_double)` | any | the exact value | any `real(c_double)` |
| `out` | `type(c_ptr)` | - | receives the new handle | not null |

**Result:** A new handle in `out` with standard deviation zero. You own it.

**Errors:**

- `RM_NULL_POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM_PANIC` (6): the library caught a panic. Nothing was written. This is a fault in the library: report it.

**Method:** It stores the value with no input identity, so every derivative is zero.

### `rm_uncertain_exact_i64`

**In plain words:** Makes a constant from a whole number (`i64`). The number goes in exactly, or the call fails. There is no silent rounding. For an `i32`, use `Uncertain::from(n)`, which always works.

**Call:**

```fortran
function rm_uncertain_exact_i64(value, out)
  integer(c_int32_t) :: rm_uncertain_exact_i64
  integer(c_int64_t), value :: value
  type(c_ptr), intent(out) :: out
end function
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `value` | `integer(c_int64_t)` | any | the whole number | exact in a `real(c_double)`: 2^53 goes in, 2^53 + 1 is refused |
| `out` | `type(c_ptr)` | - | receives the new handle | not null |

**Result:** A new handle in `out` with standard deviation zero. You own it. `-2^63` goes in; `2^63 - 1` is refused.

**Errors:**

- `RM_INEXACT_INTEGER` (33): `real(c_double)` cannot hold the whole number without rounding. `out` is unchanged.
- `RM_NULL_POINTER` (5): the output pointer is null. Pass a writable output.
- `RM_PANIC` (6): the library caught a panic. Nothing was written. This is a fault in the library: report it.

**Method:** It checks that `real(c_double)` holds the 64-bit integer with no loss and stores it with zero derivatives.

### `rm_uncertain_free`

**In plain words:** Gives back the memory of one handle.

**Call:**

```fortran
subroutine rm_uncertain_free(x)
  type(c_ptr), value :: x
end subroutine
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `type(c_ptr)` | - | the handle to free | a handle that you own and have not freed, or null |

**Result:** Nothing. The function returns `void`.

**Errors:**

- It gives no status. Null does nothing. A caught panic is ignored. Do not free a handle twice, and do not use it after you free it.

**Method:** It drops the owned value, and the memory of its correlation data.

### `rm_uncertain_clone`

**In plain words:** Makes a second handle for the same value.

**Call:**

```fortran
function rm_uncertain_clone(x, out)
  integer(c_int32_t) :: rm_uncertain_clone
  type(c_ptr), value :: x
  type(c_ptr), intent(out) :: out
end function
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `type(c_ptr)` | - | the handle to copy | live, not null |
| `out` | `type(c_ptr)` | - | receives the copy | not null |

**Result:** A new handle in `out`. You own it. It keeps the correlations of `x`.

**Errors:**

- `RM_NULL_POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM_PANIC` (6): the library caught a panic. Nothing was written. This is a fault in the library: report it.

**Method:** It copies the value and its derivatives with the same input identities.

### `rm_uncertain_neg`

**In plain words:** Changes the sign of a value. Use it for the opposite of a measured value.

**Call:**

```fortran
function rm_uncertain_neg(x, out)
  integer(c_int32_t) :: rm_uncertain_neg
  type(c_ptr), value :: x
  type(c_ptr), intent(out) :: out
end function
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `type(c_ptr)` | any | the value | any value |
| `out` | `type(c_ptr)` | - | receives the result | not null |

**Result:** A new handle in `out` with the nominal value and the standard deviation of the result. You own it. Angles are in radians.

**Errors:**

- `RM_NULL_POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM_PANIC` (6): the library caught a panic. Nothing was written. This is a fault in the library: report it.

**Method:** It negates the nominal value and the derivatives, so the standard deviation stays the same.

### `rm_uncertain_exp`

**In plain words:** Finds e raised to the value. Use it when your formula has this step and the input is a measured value.

**Call:**

```fortran
function rm_uncertain_exp(x, out)
  integer(c_int32_t) :: rm_uncertain_exp
  type(c_ptr), value :: x
  type(c_ptr), intent(out) :: out
end function
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `type(c_ptr)` | any | the value | any value |
| `out` | `type(c_ptr)` | - | receives the result | not null |

**Result:** A new handle in `out` with the nominal value and the standard deviation of the result. You own it. Angles are in radians.

**Errors:**

- `RM_NULL_POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM_PANIC` (6): the library caught a panic. Nothing was written. This is a fault in the library: report it.

**Method:** It applies natural exponential to the nominal value. It multiplies the standard deviation by the absolute derivative of the function.

### `rm_uncertain_exp2`

**In plain words:** Finds 2 raised to the value. Use it when your formula has this step and the input is a measured value.

**Call:**

```fortran
function rm_uncertain_exp2(x, out)
  integer(c_int32_t) :: rm_uncertain_exp2
  type(c_ptr), value :: x
  type(c_ptr), intent(out) :: out
end function
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `type(c_ptr)` | any | the value | any value |
| `out` | `type(c_ptr)` | - | receives the result | not null |

**Result:** A new handle in `out` with the nominal value and the standard deviation of the result. You own it. Angles are in radians.

**Errors:**

- `RM_NULL_POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM_PANIC` (6): the library caught a panic. Nothing was written. This is a fault in the library: report it.

**Method:** It applies base-two exponential to the nominal value. It multiplies the standard deviation by the absolute derivative of the function.

### `rm_uncertain_exp_m1`

**In plain words:** Finds e raised to the value, minus 1, exact for small values. Use it when your formula has this step and the input is a measured value.

**Call:**

```fortran
function rm_uncertain_exp_m1(x, out)
  integer(c_int32_t) :: rm_uncertain_exp_m1
  type(c_ptr), value :: x
  type(c_ptr), intent(out) :: out
end function
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `type(c_ptr)` | any | the value | any value |
| `out` | `type(c_ptr)` | - | receives the result | not null |

**Result:** A new handle in `out` with the nominal value and the standard deviation of the result. You own it. Angles are in radians.

**Errors:**

- `RM_NULL_POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM_PANIC` (6): the library caught a panic. Nothing was written. This is a fault in the library: report it.

**Method:** It applies exp(x) minus one to the nominal value. It multiplies the standard deviation by the absolute derivative of the function.

### `rm_uncertain_ln`

**In plain words:** Finds the natural logarithm of the value. Use it when your formula has this step and the input is a measured value.

**Call:**

```fortran
function rm_uncertain_ln(x, out)
  integer(c_int32_t) :: rm_uncertain_ln
  type(c_ptr), value :: x
  type(c_ptr), intent(out) :: out
end function
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `type(c_ptr)` | any | the value | more than 0 (outside this range the result is NaN or infinite, with status 0) |
| `out` | `type(c_ptr)` | - | receives the result | not null |

**Result:** A new handle in `out` with the nominal value and the standard deviation of the result. You own it. Angles are in radians.

**Errors:**

- `RM_NULL_POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM_PANIC` (6): the library caught a panic. Nothing was written. This is a fault in the library: report it.

**Method:** It applies natural logarithm to the nominal value. It multiplies the standard deviation by the absolute derivative of the function.

### `rm_uncertain_ln_1p`

**In plain words:** Finds the natural logarithm of 1 plus the value, exact for small values. Use it when your formula has this step and the input is a measured value.

**Call:**

```fortran
function rm_uncertain_ln_1p(x, out)
  integer(c_int32_t) :: rm_uncertain_ln_1p
  type(c_ptr), value :: x
  type(c_ptr), intent(out) :: out
end function
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `type(c_ptr)` | any | the value | more than -1 (outside this range the result is NaN or infinite, with status 0) |
| `out` | `type(c_ptr)` | - | receives the result | not null |

**Result:** A new handle in `out` with the nominal value and the standard deviation of the result. You own it. Angles are in radians.

**Errors:**

- `RM_NULL_POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM_PANIC` (6): the library caught a panic. Nothing was written. This is a fault in the library: report it.

**Method:** It applies natural log of one plus x to the nominal value. It multiplies the standard deviation by the absolute derivative of the function.

### `rm_uncertain_log10`

**In plain words:** Finds the logarithm to base 10 of the value. Use it when your formula has this step and the input is a measured value.

**Call:**

```fortran
function rm_uncertain_log10(x, out)
  integer(c_int32_t) :: rm_uncertain_log10
  type(c_ptr), value :: x
  type(c_ptr), intent(out) :: out
end function
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `type(c_ptr)` | any | the value | more than 0 (outside this range the result is NaN or infinite, with status 0) |
| `out` | `type(c_ptr)` | - | receives the result | not null |

**Result:** A new handle in `out` with the nominal value and the standard deviation of the result. You own it. Angles are in radians.

**Errors:**

- `RM_NULL_POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM_PANIC` (6): the library caught a panic. Nothing was written. This is a fault in the library: report it.

**Method:** It applies base-ten logarithm to the nominal value. It multiplies the standard deviation by the absolute derivative of the function.

### `rm_uncertain_log2`

**In plain words:** Finds the logarithm to base 2 of the value. Use it when your formula has this step and the input is a measured value.

**Call:**

```fortran
function rm_uncertain_log2(x, out)
  integer(c_int32_t) :: rm_uncertain_log2
  type(c_ptr), value :: x
  type(c_ptr), intent(out) :: out
end function
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `type(c_ptr)` | any | the value | more than 0 (outside this range the result is NaN or infinite, with status 0) |
| `out` | `type(c_ptr)` | - | receives the result | not null |

**Result:** A new handle in `out` with the nominal value and the standard deviation of the result. You own it. Angles are in radians.

**Errors:**

- `RM_NULL_POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM_PANIC` (6): the library caught a panic. Nothing was written. This is a fault in the library: report it.

**Method:** It applies base-two logarithm to the nominal value. It multiplies the standard deviation by the absolute derivative of the function.

### `rm_uncertain_sqrt`

**In plain words:** Finds the square root of the value. Use it when your formula has this step and the input is a measured value.

**Call:**

```fortran
function rm_uncertain_sqrt(x, out)
  integer(c_int32_t) :: rm_uncertain_sqrt
  type(c_ptr), value :: x
  type(c_ptr), intent(out) :: out
end function
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `type(c_ptr)` | any | the value | 0 or more (outside this range the result is NaN or infinite, with status 0) |
| `out` | `type(c_ptr)` | - | receives the result | not null |

**Result:** A new handle in `out` with the nominal value and the standard deviation of the result. You own it. Angles are in radians.

**Errors:**

- `RM_NULL_POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM_PANIC` (6): the library caught a panic. Nothing was written. This is a fault in the library: report it.

**Method:** It applies square root to the nominal value. It multiplies the standard deviation by the absolute derivative of the function.

### `rm_uncertain_cbrt`

**In plain words:** Finds the cube root of the value. Use it when your formula has this step and the input is a measured value.

**Call:**

```fortran
function rm_uncertain_cbrt(x, out)
  integer(c_int32_t) :: rm_uncertain_cbrt
  type(c_ptr), value :: x
  type(c_ptr), intent(out) :: out
end function
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `type(c_ptr)` | any | the value | any value |
| `out` | `type(c_ptr)` | - | receives the result | not null |

**Result:** A new handle in `out` with the nominal value and the standard deviation of the result. You own it. Angles are in radians.

**Errors:**

- `RM_NULL_POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM_PANIC` (6): the library caught a panic. Nothing was written. This is a fault in the library: report it.

**Method:** It applies cube root to the nominal value. It multiplies the standard deviation by the absolute derivative of the function.

### `rm_uncertain_sin`

**In plain words:** Finds the sine of an angle. Use it when your formula has this step and the input is a measured value.

**Call:**

```fortran
function rm_uncertain_sin(x, out)
  integer(c_int32_t) :: rm_uncertain_sin
  type(c_ptr), value :: x
  type(c_ptr), intent(out) :: out
end function
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `type(c_ptr)` | radians | the value | any value |
| `out` | `type(c_ptr)` | - | receives the result | not null |

**Result:** A new handle in `out` with the nominal value and the standard deviation of the result. You own it. Angles are in radians.

**Errors:**

- `RM_NULL_POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM_PANIC` (6): the library caught a panic. Nothing was written. This is a fault in the library: report it.

**Method:** It applies sine to the nominal value. It multiplies the standard deviation by the absolute derivative of the function.

### `rm_uncertain_cos`

**In plain words:** Finds the cosine of an angle. Use it when your formula has this step and the input is a measured value.

**Call:**

```fortran
function rm_uncertain_cos(x, out)
  integer(c_int32_t) :: rm_uncertain_cos
  type(c_ptr), value :: x
  type(c_ptr), intent(out) :: out
end function
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `type(c_ptr)` | radians | the value | any value |
| `out` | `type(c_ptr)` | - | receives the result | not null |

**Result:** A new handle in `out` with the nominal value and the standard deviation of the result. You own it. Angles are in radians.

**Errors:**

- `RM_NULL_POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM_PANIC` (6): the library caught a panic. Nothing was written. This is a fault in the library: report it.

**Method:** It applies cosine to the nominal value. It multiplies the standard deviation by the absolute derivative of the function.

### `rm_uncertain_tan`

**In plain words:** Finds the tangent of an angle. Use it when your formula has this step and the input is a measured value.

**Call:**

```fortran
function rm_uncertain_tan(x, out)
  integer(c_int32_t) :: rm_uncertain_tan
  type(c_ptr), value :: x
  type(c_ptr), intent(out) :: out
end function
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `type(c_ptr)` | radians | the value | any value |
| `out` | `type(c_ptr)` | - | receives the result | not null |

**Result:** A new handle in `out` with the nominal value and the standard deviation of the result. You own it. Angles are in radians.

**Errors:**

- `RM_NULL_POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM_PANIC` (6): the library caught a panic. Nothing was written. This is a fault in the library: report it.

**Method:** It applies tangent to the nominal value. It multiplies the standard deviation by the absolute derivative of the function.

### `rm_uncertain_asin`

**In plain words:** Finds the angle whose sine is the value. Use it when your formula has this step and the input is a measured value.

**Call:**

```fortran
function rm_uncertain_asin(x, out)
  integer(c_int32_t) :: rm_uncertain_asin
  type(c_ptr), value :: x
  type(c_ptr), intent(out) :: out
end function
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `type(c_ptr)` | any | the value | -1 to 1 (outside this range the result is NaN or infinite, with status 0) |
| `out` | `type(c_ptr)` | - | receives the result | not null |

**Result:** A new handle in `out` with the nominal value and the standard deviation of the result. You own it. Angles are in radians.

**Errors:**

- `RM_NULL_POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM_PANIC` (6): the library caught a panic. Nothing was written. This is a fault in the library: report it.

**Method:** It applies inverse sine to the nominal value. It multiplies the standard deviation by the absolute derivative of the function.

### `rm_uncertain_acos`

**In plain words:** Finds the angle whose cosine is the value. Use it when your formula has this step and the input is a measured value.

**Call:**

```fortran
function rm_uncertain_acos(x, out)
  integer(c_int32_t) :: rm_uncertain_acos
  type(c_ptr), value :: x
  type(c_ptr), intent(out) :: out
end function
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `type(c_ptr)` | any | the value | -1 to 1 (outside this range the result is NaN or infinite, with status 0) |
| `out` | `type(c_ptr)` | - | receives the result | not null |

**Result:** A new handle in `out` with the nominal value and the standard deviation of the result. You own it. Angles are in radians.

**Errors:**

- `RM_NULL_POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM_PANIC` (6): the library caught a panic. Nothing was written. This is a fault in the library: report it.

**Method:** It applies inverse cosine to the nominal value. It multiplies the standard deviation by the absolute derivative of the function.

### `rm_uncertain_atan`

**In plain words:** Finds the angle whose tangent is the value. Use it when your formula has this step and the input is a measured value.

**Call:**

```fortran
function rm_uncertain_atan(x, out)
  integer(c_int32_t) :: rm_uncertain_atan
  type(c_ptr), value :: x
  type(c_ptr), intent(out) :: out
end function
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `type(c_ptr)` | any | the value | any value |
| `out` | `type(c_ptr)` | - | receives the result | not null |

**Result:** A new handle in `out` with the nominal value and the standard deviation of the result. You own it. Angles are in radians.

**Errors:**

- `RM_NULL_POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM_PANIC` (6): the library caught a panic. Nothing was written. This is a fault in the library: report it.

**Method:** It applies inverse tangent to the nominal value. It multiplies the standard deviation by the absolute derivative of the function.

### `rm_uncertain_sinh`

**In plain words:** Finds the hyperbolic sine of the value. Use it when your formula has this step and the input is a measured value.

**Call:**

```fortran
function rm_uncertain_sinh(x, out)
  integer(c_int32_t) :: rm_uncertain_sinh
  type(c_ptr), value :: x
  type(c_ptr), intent(out) :: out
end function
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `type(c_ptr)` | any | the value | any value |
| `out` | `type(c_ptr)` | - | receives the result | not null |

**Result:** A new handle in `out` with the nominal value and the standard deviation of the result. You own it. Angles are in radians.

**Errors:**

- `RM_NULL_POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM_PANIC` (6): the library caught a panic. Nothing was written. This is a fault in the library: report it.

**Method:** It applies hyperbolic sine to the nominal value. It multiplies the standard deviation by the absolute derivative of the function.

### `rm_uncertain_cosh`

**In plain words:** Finds the hyperbolic cosine of the value. Use it when your formula has this step and the input is a measured value.

**Call:**

```fortran
function rm_uncertain_cosh(x, out)
  integer(c_int32_t) :: rm_uncertain_cosh
  type(c_ptr), value :: x
  type(c_ptr), intent(out) :: out
end function
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `type(c_ptr)` | any | the value | any value |
| `out` | `type(c_ptr)` | - | receives the result | not null |

**Result:** A new handle in `out` with the nominal value and the standard deviation of the result. You own it. Angles are in radians.

**Errors:**

- `RM_NULL_POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM_PANIC` (6): the library caught a panic. Nothing was written. This is a fault in the library: report it.

**Method:** It applies hyperbolic cosine to the nominal value. It multiplies the standard deviation by the absolute derivative of the function.

### `rm_uncertain_tanh`

**In plain words:** Finds the hyperbolic tangent of the value. Use it when your formula has this step and the input is a measured value.

**Call:**

```fortran
function rm_uncertain_tanh(x, out)
  integer(c_int32_t) :: rm_uncertain_tanh
  type(c_ptr), value :: x
  type(c_ptr), intent(out) :: out
end function
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `type(c_ptr)` | any | the value | any value |
| `out` | `type(c_ptr)` | - | receives the result | not null |

**Result:** A new handle in `out` with the nominal value and the standard deviation of the result. You own it. Angles are in radians.

**Errors:**

- `RM_NULL_POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM_PANIC` (6): the library caught a panic. Nothing was written. This is a fault in the library: report it.

**Method:** It applies hyperbolic tangent to the nominal value. It multiplies the standard deviation by the absolute derivative of the function.

### `rm_uncertain_asinh`

**In plain words:** Finds the inverse hyperbolic sine of the value. Use it when your formula has this step and the input is a measured value.

**Call:**

```fortran
function rm_uncertain_asinh(x, out)
  integer(c_int32_t) :: rm_uncertain_asinh
  type(c_ptr), value :: x
  type(c_ptr), intent(out) :: out
end function
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `type(c_ptr)` | any | the value | any value |
| `out` | `type(c_ptr)` | - | receives the result | not null |

**Result:** A new handle in `out` with the nominal value and the standard deviation of the result. You own it. Angles are in radians.

**Errors:**

- `RM_NULL_POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM_PANIC` (6): the library caught a panic. Nothing was written. This is a fault in the library: report it.

**Method:** It applies inverse hyperbolic sine to the nominal value. It multiplies the standard deviation by the absolute derivative of the function.

### `rm_uncertain_acosh`

**In plain words:** Finds the inverse hyperbolic cosine of the value. Use it when your formula has this step and the input is a measured value.

**Call:**

```fortran
function rm_uncertain_acosh(x, out)
  integer(c_int32_t) :: rm_uncertain_acosh
  type(c_ptr), value :: x
  type(c_ptr), intent(out) :: out
end function
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `type(c_ptr)` | any | the value | 1 or more (outside this range the result is NaN or infinite, with status 0) |
| `out` | `type(c_ptr)` | - | receives the result | not null |

**Result:** A new handle in `out` with the nominal value and the standard deviation of the result. You own it. Angles are in radians.

**Errors:**

- `RM_NULL_POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM_PANIC` (6): the library caught a panic. Nothing was written. This is a fault in the library: report it.

**Method:** It applies inverse hyperbolic cosine to the nominal value. It multiplies the standard deviation by the absolute derivative of the function.

### `rm_uncertain_atanh`

**In plain words:** Finds the inverse hyperbolic tangent of the value. Use it when your formula has this step and the input is a measured value.

**Call:**

```fortran
function rm_uncertain_atanh(x, out)
  integer(c_int32_t) :: rm_uncertain_atanh
  type(c_ptr), value :: x
  type(c_ptr), intent(out) :: out
end function
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `type(c_ptr)` | any | the value | more than -1 and less than 1 (outside this range the result is NaN or infinite, with status 0) |
| `out` | `type(c_ptr)` | - | receives the result | not null |

**Result:** A new handle in `out` with the nominal value and the standard deviation of the result. You own it. Angles are in radians.

**Errors:**

- `RM_NULL_POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM_PANIC` (6): the library caught a panic. Nothing was written. This is a fault in the library: report it.

**Method:** It applies inverse hyperbolic tangent to the nominal value. It multiplies the standard deviation by the absolute derivative of the function.

### `rm_uncertain_abs`

**In plain words:** Gives the size of a value and drops its sign. Use it when only the distance from zero matters.

**Call:**

```fortran
function rm_uncertain_abs(x, out)
  integer(c_int32_t) :: rm_uncertain_abs
  type(c_ptr), value :: x
  type(c_ptr), intent(out) :: out
end function
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `type(c_ptr)` | any | the value | any value |
| `out` | `type(c_ptr)` | - | receives the result | not null |

**Result:** A new handle in `out` with the nominal value and the standard deviation of the result. You own it. Angles are in radians.

**Errors:**

- `RM_NULL_POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM_PANIC` (6): the library caught a panic. Nothing was written. This is a fault in the library: report it.

**Method:** It applies absolute value to the nominal value. It multiplies the standard deviation by the absolute derivative of the function.

### `rm_uncertain_erf`

**In plain words:** Finds the error function, which gives the chance that a normal measurement falls within a range. Use it when your formula has this step and the input is a measured value.

**Call:**

```fortran
function rm_uncertain_erf(x, out)
  integer(c_int32_t) :: rm_uncertain_erf
  type(c_ptr), value :: x
  type(c_ptr), intent(out) :: out
end function
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `type(c_ptr)` | any | the value | any value |
| `out` | `type(c_ptr)` | - | receives the result | not null |

**Result:** A new handle in `out` with the nominal value and the standard deviation of the result. You own it. Angles are in radians.

**Errors:**

- `RM_NULL_POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM_PANIC` (6): the library caught a panic. Nothing was written. This is a fault in the library: report it.

**Method:** It applies error function to the nominal value. It multiplies the standard deviation by the absolute derivative of the function.

### `rm_uncertain_erfc`

**In plain words:** Finds the complementary error function, which is one minus the error function. Use it when your formula has this step and the input is a measured value.

**Call:**

```fortran
function rm_uncertain_erfc(x, out)
  integer(c_int32_t) :: rm_uncertain_erfc
  type(c_ptr), value :: x
  type(c_ptr), intent(out) :: out
end function
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `type(c_ptr)` | any | the value | any value |
| `out` | `type(c_ptr)` | - | receives the result | not null |

**Result:** A new handle in `out` with the nominal value and the standard deviation of the result. You own it. Angles are in radians.

**Errors:**

- `RM_NULL_POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM_PANIC` (6): the library caught a panic. Nothing was written. This is a fault in the library: report it.

**Method:** It applies complementary error function to the nominal value. It multiplies the standard deviation by the absolute derivative of the function.

### `rm_uncertain_gamma`

**In plain words:** Finds the gamma function, which extends the factorial to real numbers. Use it when your formula has this step and the input is a measured value.

**Call:**

```fortran
function rm_uncertain_gamma(x, out)
  integer(c_int32_t) :: rm_uncertain_gamma
  type(c_ptr), value :: x
  type(c_ptr), intent(out) :: out
end function
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `type(c_ptr)` | any | the value | not 0 or a negative whole number (outside this range the result is NaN or infinite, with status 0) |
| `out` | `type(c_ptr)` | - | receives the result | not null |

**Result:** A new handle in `out` with the nominal value and the standard deviation of the result. You own it. Angles are in radians.

**Errors:**

- `RM_NULL_POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM_PANIC` (6): the library caught a panic. Nothing was written. This is a fault in the library: report it.

**Method:** It applies gamma function to the nominal value. It multiplies the standard deviation by the absolute derivative of the function.

### `rm_uncertain_add`

**In plain words:** Adds two values. Use it to add two measured values.

**Call:**

```fortran
function rm_uncertain_add(a, b, out)
  integer(c_int32_t) :: rm_uncertain_add
  type(c_ptr), value :: a, b
  type(c_ptr), intent(out) :: out
end function
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `type(c_ptr)` | any | the first value | live, not null |
| `b` | `type(c_ptr)` | same as `a` | the second value | any value |
| `out` | `type(c_ptr)` | - | receives the result | not null |

**Result:** A new handle in `out`. You own it. It keeps the correlation of `a` and `b`.

**Errors:**

- `RM_NULL_POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM_PANIC` (6): the library caught a panic. Nothing was written. This is a fault in the library: report it.

**Method:** It adds the nominal values and the derivatives. Shared inputs cancel or add as the derivatives say.

### `rm_uncertain_sub`

**In plain words:** Subtracts b from a. Use it to find a difference of two measured values.

**Call:**

```fortran
function rm_uncertain_sub(a, b, out)
  integer(c_int32_t) :: rm_uncertain_sub
  type(c_ptr), value :: a, b
  type(c_ptr), intent(out) :: out
end function
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `type(c_ptr)` | any | the first value | live, not null |
| `b` | `type(c_ptr)` | same as `a` | the second value | any value |
| `out` | `type(c_ptr)` | - | receives the result | not null |

**Result:** A new handle in `out`. You own it. It keeps the correlation of `a` and `b`.

**Errors:**

- `RM_NULL_POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM_PANIC` (6): the library caught a panic. Nothing was written. This is a fault in the library: report it.

**Method:** It subtracts the nominal values and the derivatives.

### `rm_uncertain_mul`

**In plain words:** Multiplies two values. Use it for an area or a product of measured values.

**Call:**

```fortran
function rm_uncertain_mul(a, b, out)
  integer(c_int32_t) :: rm_uncertain_mul
  type(c_ptr), value :: a, b
  type(c_ptr), intent(out) :: out
end function
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `type(c_ptr)` | any | the first value | live, not null |
| `b` | `type(c_ptr)` | same as `a` | the second value | any value |
| `out` | `type(c_ptr)` | - | receives the result | not null |

**Result:** A new handle in `out`. You own it. It keeps the correlation of `a` and `b`.

**Errors:**

- `RM_NULL_POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM_PANIC` (6): the library caught a panic. Nothing was written. This is a fault in the library: report it.

**Method:** It uses the product rule: the derivative is a times the derivative of b plus b times the derivative of a.

### `rm_uncertain_div`

**In plain words:** Divides a by b. Use it for a ratio of measured values.

**Call:**

```fortran
function rm_uncertain_div(a, b, out)
  integer(c_int32_t) :: rm_uncertain_div
  type(c_ptr), value :: a, b
  type(c_ptr), intent(out) :: out
end function
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `type(c_ptr)` | any | the first value | live, not null |
| `b` | `type(c_ptr)` | same as `a` | the second value | not zero for a finite result |
| `out` | `type(c_ptr)` | - | receives the result | not null |

**Result:** A new handle in `out`. You own it. It keeps the correlation of `a` and `b`.

**Errors:**

- `RM_NULL_POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM_PANIC` (6): the library caught a panic. Nothing was written. This is a fault in the library: report it.

**Method:** It uses the quotient rule. The nominal value of b should not be zero (the result is then NaN or infinite, with status 0).

### `rm_uncertain_pow`

**In plain words:** Raises one uncertain value to the power of another uncertain value. Use it when the exponent is also measured.

**Call:**

```fortran
function rm_uncertain_pow(a, b, out)
  integer(c_int32_t) :: rm_uncertain_pow
  type(c_ptr), value :: a, b
  type(c_ptr), intent(out) :: out
end function
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `type(c_ptr)` | any | the first value | live, not null |
| `b` | `type(c_ptr)` | no unit | the second value | uses `a` more than 0 for a real result |
| `out` | `type(c_ptr)` | - | receives the result | not null |

**Result:** A new handle in `out`. You own it. It keeps the correlation of `a` and `b`.

**Errors:**

- `RM_NULL_POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM_PANIC` (6): the library caught a panic. Nothing was written. This is a fault in the library: report it.

**Method:** It uses the derivatives of a to the power b with respect to a and b.

### `rm_uncertain_atan2`

**In plain words:** Finds the angle of a point from its two coordinates. Use it for the direction of a vector with measured parts.

**Call:**

```fortran
function rm_uncertain_atan2(a, b, out)
  integer(c_int32_t) :: rm_uncertain_atan2
  type(c_ptr), value :: a, b
  type(c_ptr), intent(out) :: out
end function
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `type(c_ptr)` | any | the first value | live, not null |
| `b` | `type(c_ptr)` | same as `a` | the second value | not both zero |
| `out` | `type(c_ptr)` | - | receives the result | not null |

**Result:** A new handle in `out`. You own it. It keeps the correlation of `a` and `b`.

**Errors:**

- `RM_NULL_POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM_PANIC` (6): the library caught a panic. Nothing was written. This is a fault in the library: report it.

**Method:** It uses the partial derivatives of the two-argument arc tangent. `a` is the y coordinate and `b` is the x coordinate. The result is in radians.

### `rm_uncertain_hypot`

**In plain words:** Finds the length of the long side of a right triangle from the two short sides. Use it for the distance between two points.

**Call:**

```fortran
function rm_uncertain_hypot(a, b, out)
  integer(c_int32_t) :: rm_uncertain_hypot
  type(c_ptr), value :: a, b
  type(c_ptr), intent(out) :: out
end function
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `type(c_ptr)` | any | the first value | live, not null |
| `b` | `type(c_ptr)` | same as `a` | the second value | any value |
| `out` | `type(c_ptr)` | - | receives the result | not null |

**Result:** A new handle in `out`. You own it. It keeps the correlation of `a` and `b`.

**Errors:**

- `RM_NULL_POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM_PANIC` (6): the library caught a panic. Nothing was written. This is a fault in the library: report it.

**Method:** It uses the partial derivatives of the square root of the sum of squares.

### `rm_uncertain_log`

**In plain words:** Takes the logarithm of a value to a base that you choose. Use it to find how many times you multiply the base to reach the value.

**Call:**

```fortran
function rm_uncertain_log(x, base, out)
  integer(c_int32_t) :: rm_uncertain_log
  type(c_ptr), value :: x
  real(c_double), value :: base
  type(c_ptr), intent(out) :: out
end function
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `type(c_ptr)` | any | the value | live, not null |
| `base` | `real(c_double)` | no unit | the base | more than 0 and not 1 (else NaN or infinite, with status 0) |
| `out` | `type(c_ptr)` | - | receives the result | not null |

**Result:** A new handle in `out`. You own it.

**Errors:**

- `RM_NULL_POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM_PANIC` (6): the library caught a panic. Nothing was written. This is a fault in the library: report it.

**Method:** It divides the natural logarithm of the value by the natural logarithm of the base.

### `rm_uncertain_powf`

**In plain words:** Raises a value to a fixed real power. Use it for roots or other powers of a measured value.

**Call:**

```fortran
function rm_uncertain_powf(x, exponent, out)
  integer(c_int32_t) :: rm_uncertain_powf
  type(c_ptr), value :: x
  real(c_double), value :: exponent
  type(c_ptr), intent(out) :: out
end function
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `type(c_ptr)` | any | the value | live, not null |
| `exponent` | `real(c_double)` | no unit | the exponent | any `real(c_double)` (a negative value with a non-whole exponent gives NaN) |
| `out` | `type(c_ptr)` | - | receives the result | not null |

**Result:** A new handle in `out`. You own it.

**Errors:**

- `RM_NULL_POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM_PANIC` (6): the library caught a panic. Nothing was written. This is a fault in the library: report it.

**Method:** It uses the derivative n times x to the power n-1.

### `rm_uncertain_powi`

**In plain words:** Raises a value to a whole-number power. Use it for squares and cubes of a measured value.

**Call:**

```fortran
function rm_uncertain_powi(x, exponent, out)
  integer(c_int32_t) :: rm_uncertain_powi
  type(c_ptr), value :: x
  integer(c_int32_t), value :: exponent
  type(c_ptr), intent(out) :: out
end function
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `type(c_ptr)` | any | the value | live, not null |
| `exponent` | `integer(c_int32_t)` | no unit | the exponent | any `integer(c_int32_t)` (zero to a negative power gives infinity) |
| `out` | `type(c_ptr)` | - | receives the result | not null |

**Result:** A new handle in `out`. You own it.

**Errors:**

- `RM_NULL_POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM_PANIC` (6): the library caught a panic. Nothing was written. This is a fault in the library: report it.

**Method:** It multiplies the standard deviation by the absolute value of n times x to the power n-1.

### `rm_uncertain_nominal`

**In plain words:** Tells you the best guess of a value. Use it when you want the plain number.

**Call:**

```fortran
function rm_uncertain_nominal(x, out)
  integer(c_int32_t) :: rm_uncertain_nominal
  type(c_ptr), value :: x
  real(c_double), intent(out) :: out
end function
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `type(c_ptr)` | any | the value | live, not null |
| `out` | `double *` | same as the value | nominal value | not null |

**Result:** The nominal value in `out`.

**Errors:**

- `RM_NULL_POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM_PANIC` (6): the library caught a panic. Nothing was written. This is a fault in the library: report it.

**Method:** It reads the stored nominal value.

### `rm_uncertain_std_dev`

**In plain words:** Tells you how uncertain a value is. Use it when you want the size of the spread.

**Call:**

```fortran
function rm_uncertain_std_dev(x, out)
  integer(c_int32_t) :: rm_uncertain_std_dev
  type(c_ptr), value :: x
  real(c_double), intent(out) :: out
end function
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `type(c_ptr)` | any | the value | live, not null |
| `out` | `double *` | same as the value | standard deviation | not null |

**Result:** The standard deviation in `out`.

**Errors:**

- `RM_NULL_POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM_PANIC` (6): the library caught a panic. Nothing was written. This is a fault in the library: report it.

**Method:** It takes the square root of the variance.

### `rm_uncertain_variance`

**In plain words:** Tells you the spread of a value as a squared number. Use it when you add or compare spreads.

**Call:**

```fortran
function rm_uncertain_variance(x, out)
  integer(c_int32_t) :: rm_uncertain_variance
  type(c_ptr), value :: x
  real(c_double), intent(out) :: out
end function
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `type(c_ptr)` | any | the value | live, not null |
| `out` | `double *` | unit of the value, squared | variance | not null |

**Result:** The variance in `out`.

**Errors:**

- `RM_NULL_POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM_PANIC` (6): the library caught a panic. Nothing was written. This is a fault in the library: report it.

**Method:** It sums, over the inputs, the squared derivative times the input variance.

### `rm_uncertain_derivative`

**In plain words:** Tells how fast a result changes when one input changes.

**Call:**

```fortran
function rm_uncertain_derivative(a, b, out)
  integer(c_int32_t) :: rm_uncertain_derivative
  type(c_ptr), value :: a, b
  real(c_double), intent(out) :: out
end function
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `value` | `type(c_ptr)` | any | the result to study | live, not null |
| `input` | `type(c_ptr)` | any | the input to differentiate by | must depend on exactly one independent input |
| `out` | `double *` | unit of `value` per unit of `input` | receives the derivative | not null |

**Result:** The derivative of `value` with respect to `input`, in `out`.

**Errors:**

- `RM_NOT_AN_INPUT` (10): `input` does not depend on exactly one independent input. Pass a handle from `rm_uncertain_new`.
- `RM_NULL_POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM_PANIC` (6): the library caught a panic. Nothing was written. This is a fault in the library: report it.

**Method:** It reads the stored derivative of `value` for the identity of `input`.

### `rm_uncertain_covariance`

**In plain words:** Tells you how much two results move together. Use it when you add or compare results that share an input.

**Call:**

```fortran
function rm_uncertain_covariance(a, b, out)
  integer(c_int32_t) :: rm_uncertain_covariance
  type(c_ptr), value :: a, b
  real(c_double), intent(out) :: out
end function
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `type(c_ptr)` | any | the first value | live, not null |
| `b` | `type(c_ptr)` | any | the second value | live, not null |
| `out` | `double *` | unit of `a` times unit of `b` | receives the covariance | not null |

**Result:** The covariance in `out`.

**Errors:**

- `RM_NULL_POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM_PANIC` (6): the library caught a panic. Nothing was written. This is a fault in the library: report it.

**Method:** It sums, over the shared inputs, the two derivatives times the input variance.

### `rm_uncertain_correlation`

**In plain words:** Tells you how strongly two results move together, as a number from -1 to 1. Use it to see if two results are linked.

**Call:**

```fortran
function rm_uncertain_correlation(a, b, out)
  integer(c_int32_t) :: rm_uncertain_correlation
  type(c_ptr), value :: a, b
  real(c_double), intent(out) :: out
end function
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `type(c_ptr)` | any | the first value | live, not null |
| `b` | `type(c_ptr)` | any | the second value | live, not null |
| `out` | `double *` | no unit | receives the correlation | not null |

**Result:** The correlation in `out`. It is NaN if either standard deviation is zero.

**Errors:**

- `RM_NULL_POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM_PANIC` (6): the library caught a panic. Nothing was written. This is a fault in the library: report it.

**Method:** It divides the covariance by the product of the two standard deviations.

### `rm_uncertain_covariance_matrix`

**In plain words:** Gives a table of how every pair in a list of results moves together. Use it to keep the full picture of a set of results.

**Call:**

```fortran
function rm_uncertain_covariance_matrix(values, n, out)
  integer(c_int32_t) :: rm_uncertain_covariance_matrix
  type(c_ptr), intent(in) :: values(*)
  integer(c_size_t), value :: n
  real(c_double), intent(out) :: out(*)
end function
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `rm_uncertain *const *` | any | array of `n` handles | not null, no null element |
| `n` | `size_t` | count | number of handles | any; `n` too large gives status 2 |
| `out` | `double *` | unit of row times unit of column | receives `n * n` numbers, row by row | room for `n * n` doubles, not null |

**Result:** The `n * n` covariance matrix in `out`, row-major.

**Errors:**

- `RM_DIMENSION_MISMATCH` (2): `n * n` is too large. Use a smaller `n`.
- `RM_NULL_POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output. A null element also gives this status.
- `RM_PANIC` (6): the library caught a panic. Nothing was written. This is a fault in the library: report it.

**Method:** It finds the covariance of each pair.

### `rm_uncertain_correlated_values`

**In plain words:** Makes a set of measured values that you know move together. Use it when you have a covariance table from an earlier fit or measurement.

**Call:**

```fortran
function rm_uncertain_correlated_values(nominals, cov, n, out)
  integer(c_int32_t) :: rm_uncertain_correlated_values
  real(c_double), intent(in) :: nominals(*), cov(*)
  integer(c_size_t), value :: n
  type(c_ptr), intent(out) :: out(*)
end function
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nominals` | `const double *` | any | the `n` best guesses | not null |
| `cov` | `const double *` | unit products | `n * n` covariances, row by row | symmetric, finite, positive semidefinite, not null |
| `n` | `size_t` | count | number of values | any |
| `out` | `type(c_ptr)` | - | array of `n` slots for the new handles | not null |

**Result:** `n` new handles in `out[0]` to `out[n-1]`. You own each one and must free each one.

**Errors:**

- `RM_DIMENSION_MISMATCH` (2): the sizes do not fit. Check `n`.
- `RM_NON_FINITE_COVARIANCE` (3): an entry is NaN or infinite. Correct the matrix.
- `RM_NOT_SYMMETRIC` (4): the matrix is not symmetric. Make `cov[i][j]` equal `cov[j][i]`.
- `RM_NOT_POSITIVE_SEMIDEFINITE` (8): the matrix has a negative spread. Correct the matrix.
- `RM_NULL_POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output. This includes `n == 0`.
- `RM_PANIC` (6): the library caught a panic. Nothing was written. This is a fault in the library: report it.

**Method:** It splits the matrix with a Cholesky factorisation and builds each value from shared base inputs.

### `rm_uncertain_monte_carlo`

**In plain words:** Tries many random inputs through your formula. Use it to check that the quick method is good for your formula. The feature `mc` must be on.

**Call:**

```fortran
function rm_uncertain_monte_carlo(inputs, n, f, user_data, samples, seed, out)
  integer(c_int32_t) :: rm_uncertain_monte_carlo
  type(c_ptr), intent(in) :: inputs(*)
  integer(c_size_t), value :: n
  type(c_funptr), value :: f
  type(c_ptr), value :: user_data
  integer(c_size_t), value :: samples
  integer(c_int64_t), value :: seed
  type(rm_mc_result), intent(out) :: out
end function
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `inputs` | `rm_uncertain *const *` | any | array of `n` handles | not null, no null element |
| `n` | `size_t` | count | number of inputs | any |
| `f` | `rm_uncertain_mc_fn` | - | your formula: `double f(const double *x, size_t n, void *user_data)` | not null; must not unwind |
| `user_data` | `void *` | - | passed to `f`; the library never reads it | may be null |
| `samples` | `size_t` | count | number of calls to `f` | 0 gives NaN fields |
| `seed` | `uint64_t` | - | start of the random series | any |
| `out` | `rm_uncertain_mc_result *` | - | receives `mean`, `std_dev`, `low`, `high`, `samples` | not null |

**Result:** A `rm_uncertain_mc_result` in `out`: `mean`, `std_dev`, `low` (2.5 % quantile) and `high` (97.5 % quantile) as `real(c_double)`, and `samples` as `size_t`.

**Errors:**

- `RM_NULL_POINTER` (5): `inputs`, `f` or `out` is null, or an element is null. Pass valid pointers.
- `RM_DIMENSION_MISMATCH` (2): `n` is too large. Use a smaller `n`.
- `RM_PANIC` (6): the library caught a panic. Nothing was written. This is a fault in the library: report it.
- Zero `samples`, or a covariance that cannot be factored, gives NaN fields and status 0 without calling `f`.

**Method:** It draws `samples` points from the normal distribution of the inputs with a fixed generator, calls `f` for each, and reports the mean, the standard deviation and the 2.5 % and 97.5 % quantiles.

### `rm_uncertain_status_name`

**In plain words:** Turns a status code into a short word.

**Call:**

```fortran
function rm_status_name(status) result(text)
  integer(c_int32_t), intent(in) :: status
  character(len=:), allocatable :: text
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `status` | `integer(c_int32_t)` | - | a status code | any; an unknown code gives `unknown` |

**Result:** A `const char *` text such as `ok` or `invalid_std_dev`. It is static and ends with NUL. Do not free it.

**Errors:**

- It gives no error.

**Method:** It looks the code up in a fixed table.

### `rm_uncertain_version`

**In plain words:** Tells the version of the library.

**Call:**

```fortran
function rm_version() result(text)
  character(len=:), allocatable :: text
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| (none) | - | - | - | - |

**Result:** A `const char *` such as `0.1.1`. It is static and ends with NUL. Do not free it.

**Errors:**

- It gives no error.

**Method:** It returns the version text of the Rust core.

### `rm_uncertain_agrees_within`

**In plain words:** Tells if two values agree within k standard deviations.

**Call:**

```fortran
function rm_uncertain_agrees_within(a, u_a, b, u_b, correlation, k, agrees) &
  bind(C, name="rm_uncertain_agrees_within")
  import :: c_int32_t, c_double
  integer(c_int32_t) :: rm_uncertain_agrees_within
  real(c_double), value :: a, u_a, b, u_b, correlation, k
  integer(c_int32_t), intent(out) :: agrees
end function rm_uncertain_agrees_within
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `real(c_double), value` | - | first value | - |
| `u_a` | `real(c_double), value` | - | error of the first value | 0 or more |
| `b` | `real(c_double), value` | - | second value | - |
| `u_b` | `real(c_double), value` | - | error of the second value | 0 or more |
| `correlation` | `real(c_double), value` | - | correlation of the two values | -1 to 1 |
| `k` | `real(c_double), value` | - | number of standard deviations | above 0 |
| `agrees` | `integer(c_int32_t), intent(out)` | - | 1 when the values agree | a valid variable |

**Result:** An `integer(c_int32_t)` status. 0 is `RM_OK`. The outputs are written only on success.

**Errors:**

- A null pointer gives status 5. The fit, text and weighted mean functions give the statuses 11 to 27 (`RM_FIT_*`, `RM_FORMAT_*`, `RM_PARSE_ERROR`, `RM_COMBINE_*`, `RM_INVALID_OPTION`). Read the name with `rm_uncertain_status_name`.

**Method:** The binding calls the C function `rm_uncertain_agrees_within`; see `capi/include/ricemath_uncertain.h` and the page of the same function in `docs/pages/functions.md`.

### `rm_uncertain_combine_work_len`

**In plain words:** Gives the size of the work memory of `rm_uncertain_weighted_mean_correlated`.

**Call:**

```fortran
function rm_uncertain_combine_work_len(n, out) bind(C, name="rm_uncertain_combine_work_len")
  import :: c_int32_t, c_size_t
  integer(c_int32_t) :: rm_uncertain_combine_work_len
  integer(c_size_t), value :: n
  integer(c_size_t), intent(out) :: out
end function rm_uncertain_combine_work_len
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `integer(c_size_t), value` | - | number of points | as the arrays |
| `out` | `integer(c_size_t), intent(out)` | - | the result | a valid variable |

**Result:** An `integer(c_int32_t)` status. 0 is `RM_OK`. The outputs are written only on success.

**Errors:**

- A null pointer gives status 5. The fit, text and weighted mean functions give the statuses 11 to 27 (`RM_FIT_*`, `RM_FORMAT_*`, `RM_PARSE_ERROR`, `RM_COMBINE_*`, `RM_INVALID_OPTION`). Read the name with `rm_uncertain_status_name`.

**Method:** The binding calls the C function `rm_uncertain_combine_work_len`; see `capi/include/ricemath_uncertain.h` and the page of the same function in `docs/pages/functions.md`.

### `rm_uncertain_fit_gls`

**In plain words:** Fits a linear model when the errors of the y values are correlated.

**Call:**

```fortran
function rm_uncertain_fit_gls(design, p, y, cov_y, n, scale, params, cov, work, work_len, stats) &
  bind(C, name="rm_uncertain_fit_gls")
  import :: c_int32_t, c_size_t, c_double, rm_fit_stats
  integer(c_int32_t) :: rm_uncertain_fit_gls
  real(c_double), intent(in) :: design(*), y(*), cov_y(*)
  integer(c_size_t), value :: p, n
  integer(c_int32_t), value :: scale
  real(c_double), intent(out) :: params(*), cov(*)
  real(c_double), intent(inout) :: work(*)
  integer(c_size_t), value :: work_len
  type(rm_fit_stats), intent(out) :: stats
end function rm_uncertain_fit_gls
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `design` | `real(c_double), intent(in)` | - | design matrix, row-major, n by p | n*p numbers |
| `p` | `integer(c_size_t), value` | - | number of parameters | at least 1 |
| `y` | `real(c_double), intent(in)` | - | y values | length n |
| `cov_y` | `real(c_double), intent(in)` | - | covariance matrix of y, row-major n by n | symmetric |
| `n` | `integer(c_size_t), value` | - | number of points | as the arrays |
| `scale` | `integer(c_int32_t), value` | - | 1 scales the covariance by chi2 per dof, 0 does not | 0 or 1 |
| `params` | `real(c_double), intent(out)` | - | the fitted parameters | array of the size given in the C header |
| `cov` | `real(c_double), intent(out)` | - | the covariance matrix, row-major | array of the size given in the C header |
| `work` | `real(c_double), intent(inout)` | - | work memory | `work_len` numbers or more |
| `work_len` | `integer(c_size_t), value` | - | size of `work` | from the work-length function |
| `stats` | `type(rm_fit_stats), intent(out)` | - | fit statistics (`chi2`, `dof`, `scale`) | a variable of the type `rm_fit_stats` |

**Result:** An `integer(c_int32_t)` status. 0 is `RM_OK`. The outputs are written only on success.

**Errors:**

- A null pointer gives status 5. The fit, text and weighted mean functions give the statuses 11 to 27 (`RM_FIT_*`, `RM_FORMAT_*`, `RM_PARSE_ERROR`, `RM_COMBINE_*`, `RM_INVALID_OPTION`). Read the name with `rm_uncertain_status_name`.

**Method:** The binding calls the C function `rm_uncertain_fit_gls`; see `capi/include/ricemath_uncertain.h` and the page of the same function in `docs/pages/functions.md`.

### `rm_uncertain_fit_line_bayes`

**In plain words:** Fits a line with a Gibbs sampler. It accepts upper limits and gives the chain.

**Call:**

```fortran
function rm_uncertain_fit_line_bayes(x, y, sx, sy, rho, upper_limit, n, options, work, work_len, &
  chain, chain_len, params, cov, out) bind(C, name="rm_uncertain_fit_line_bayes")
  import :: c_ptr, c_int32_t, c_size_t, c_double, rm_line_bayes_options, rm_line_bayes_fit
  integer(c_int32_t) :: rm_uncertain_fit_line_bayes
  real(c_double), intent(in) :: x(*), y(*), sx(*), sy(*)
  type(c_ptr), value :: rho, upper_limit
  integer(c_size_t), value :: n
  type(rm_line_bayes_options), intent(in) :: options
  real(c_double), intent(inout) :: work(*)
  integer(c_size_t), value :: work_len
  type(c_ptr), value :: chain
  integer(c_size_t), value :: chain_len
  real(c_double), intent(out) :: params(*), cov(*)
  type(rm_line_bayes_fit), intent(out) :: out
end function rm_uncertain_fit_line_bayes
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `real(c_double), intent(in)` | - | x values | length n |
| `y` | `real(c_double), intent(in)` | - | y values | length n |
| `sx` | `real(c_double), intent(in)` | - | errors of x | length n, 0 or more |
| `sy` | `real(c_double), intent(in)` | - | errors of y | length n, 0 or more |
| `rho` | `type(c_ptr), value` | - | correlation of the x and y errors, or `c_null_ptr` for 0 | length n, each in (-1, 1) |
| `upper_limit` | `type(c_ptr), value` | - | 1 for an upper limit point, or `c_null_ptr` | n bytes |
| `n` | `integer(c_size_t), value` | - | number of points | as the arrays |
| `options` | `type(rm_line_bayes_options), intent(in)` | - | sampler options | a `rm_line_bayes_options` |
| `work` | `real(c_double), intent(inout)` | - | work memory | `work_len` numbers or more |
| `work_len` | `integer(c_size_t), value` | - | size of `work` | from the work-length function |
| `chain` | `type(c_ptr), value` | - | storage for the chain, or `c_null_ptr` | `chain_len` numbers |
| `chain_len` | `integer(c_size_t), value` | - | size of `chain` | 0 or more |
| `params` | `real(c_double), intent(out)` | - | the fitted parameters | array of the size given in the C header |
| `cov` | `real(c_double), intent(out)` | - | the covariance matrix, row-major | array of the size given in the C header |
| `out` | `type(rm_line_bayes_fit), intent(out)` | - | the result | a valid variable |

**Result:** An `integer(c_int32_t)` status. 0 is `RM_OK`. The outputs are written only on success.

**Errors:**

- A null pointer gives status 5. The fit, text and weighted mean functions give the statuses 11 to 27 (`RM_FIT_*`, `RM_FORMAT_*`, `RM_PARSE_ERROR`, `RM_COMBINE_*`, `RM_INVALID_OPTION`). Read the name with `rm_uncertain_status_name`.

**Method:** The binding calls the C function `rm_uncertain_fit_line_bayes`; see `capi/include/ricemath_uncertain.h` and the page of the same function in `docs/pages/functions.md`.

### `rm_uncertain_fit_line_bces`

**In plain words:** Fits a line with the BCES method for errors in both coordinates.

**Call:**

```fortran
function rm_uncertain_fit_line_bces(x, y, sx, sy, rho, n, line, params, cov, stats) &
  bind(C, name="rm_uncertain_fit_line_bces")
  import :: c_ptr, c_int32_t, c_size_t, c_double, rm_bces_stats
  integer(c_int32_t) :: rm_uncertain_fit_line_bces
  real(c_double), intent(in) :: x(*), y(*), sx(*), sy(*)
  type(c_ptr), value :: rho
  integer(c_size_t), value :: n
  integer(c_int32_t), value :: line
  real(c_double), intent(out) :: params(*), cov(*)
  type(rm_bces_stats), intent(out) :: stats
end function rm_uncertain_fit_line_bces
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `real(c_double), intent(in)` | - | x values | length n |
| `y` | `real(c_double), intent(in)` | - | y values | length n |
| `sx` | `real(c_double), intent(in)` | - | errors of x | length n, 0 or more |
| `sy` | `real(c_double), intent(in)` | - | errors of y | length n, 0 or more |
| `rho` | `type(c_ptr), value` | - | correlation of the x and y errors, or `c_null_ptr` for 0 | length n, each in (-1, 1) |
| `n` | `integer(c_size_t), value` | - | number of points | as the arrays |
| `line` | `integer(c_int32_t), value` | - | 0 Y on X, 1 X on Y, 2 bisector, 3 orthogonal | 0 to 3; else status 2 |
| `params` | `real(c_double), intent(out)` | - | the fitted parameters | array of the size given in the C header |
| `cov` | `real(c_double), intent(out)` | - | the covariance matrix, row-major | array of the size given in the C header |
| `stats` | `type(rm_bces_stats), intent(out)` | - | fit statistics (`chi2`, `dof`, `scale`) | a variable of the type `rm_fit_stats` |

**Result:** An `integer(c_int32_t)` status. 0 is `RM_OK`. The outputs are written only on success.

**Errors:**

- A null pointer gives status 5. The fit, text and weighted mean functions give the statuses 11 to 27 (`RM_FIT_*`, `RM_FORMAT_*`, `RM_PARSE_ERROR`, `RM_COMBINE_*`, `RM_INVALID_OPTION`). Read the name with `rm_uncertain_status_name`.

**Method:** The binding calls the C function `rm_uncertain_fit_line_bces`; see `capi/include/ricemath_uncertain.h` and the page of the same function in `docs/pages/functions.md`.

### `rm_uncertain_fit_line_scatter`

**In plain words:** Fits a line and finds the extra scatter that makes chi squared per degree of freedom equal to 1.

**Call:**

```fortran
function rm_uncertain_fit_line_scatter(x, y, sx, sy, rho, n, params, cov, out) &
  bind(C, name="rm_uncertain_fit_line_scatter")
  import :: c_ptr, c_int32_t, c_size_t, c_double, rm_line_scatter_fit
  integer(c_int32_t) :: rm_uncertain_fit_line_scatter
  real(c_double), intent(in) :: x(*), y(*), sx(*), sy(*)
  type(c_ptr), value :: rho
  integer(c_size_t), value :: n
  real(c_double), intent(out) :: params(*), cov(*)
  type(rm_line_scatter_fit), intent(out) :: out
end function rm_uncertain_fit_line_scatter
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `real(c_double), intent(in)` | - | x values | length n |
| `y` | `real(c_double), intent(in)` | - | y values | length n |
| `sx` | `real(c_double), intent(in)` | - | errors of x | length n, 0 or more |
| `sy` | `real(c_double), intent(in)` | - | errors of y | length n, 0 or more |
| `rho` | `type(c_ptr), value` | - | correlation of the x and y errors, or `c_null_ptr` for 0 | length n, each in (-1, 1) |
| `n` | `integer(c_size_t), value` | - | number of points | as the arrays |
| `params` | `real(c_double), intent(out)` | - | the fitted parameters | array of the size given in the C header |
| `cov` | `real(c_double), intent(out)` | - | the covariance matrix, row-major | array of the size given in the C header |
| `out` | `type(rm_line_scatter_fit), intent(out)` | - | the result | a valid variable |

**Result:** An `integer(c_int32_t)` status. 0 is `RM_OK`. The outputs are written only on success.

**Errors:**

- A null pointer gives status 5. The fit, text and weighted mean functions give the statuses 11 to 27 (`RM_FIT_*`, `RM_FORMAT_*`, `RM_PARSE_ERROR`, `RM_COMBINE_*`, `RM_INVALID_OPTION`). Read the name with `rm_uncertain_status_name`.

**Method:** The binding calls the C function `rm_uncertain_fit_line_scatter`; see `capi/include/ricemath_uncertain.h` and the page of the same function in `docs/pages/functions.md`.

### `rm_uncertain_fit_line_scatter_ml`

**In plain words:** Fits a line and its extra scatter together by maximum likelihood.

**Call:**

```fortran
function rm_uncertain_fit_line_scatter_ml(x, y, sx, sy, rho, n, params, cov, out) &
  bind(C, name="rm_uncertain_fit_line_scatter_ml")
  import :: c_ptr, c_int32_t, c_size_t, c_double, rm_line_scatter_ml_fit
  integer(c_int32_t) :: rm_uncertain_fit_line_scatter_ml
  real(c_double), intent(in) :: x(*), y(*), sx(*), sy(*)
  type(c_ptr), value :: rho
  integer(c_size_t), value :: n
  real(c_double), intent(out) :: params(*), cov(*)
  type(rm_line_scatter_ml_fit), intent(out) :: out
end function rm_uncertain_fit_line_scatter_ml
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `real(c_double), intent(in)` | - | x values | length n |
| `y` | `real(c_double), intent(in)` | - | y values | length n |
| `sx` | `real(c_double), intent(in)` | - | errors of x | length n, 0 or more |
| `sy` | `real(c_double), intent(in)` | - | errors of y | length n, 0 or more |
| `rho` | `type(c_ptr), value` | - | correlation of the x and y errors, or `c_null_ptr` for 0 | length n, each in (-1, 1) |
| `n` | `integer(c_size_t), value` | - | number of points | as the arrays |
| `params` | `real(c_double), intent(out)` | - | the fitted parameters | array of the size given in the C header |
| `cov` | `real(c_double), intent(out)` | - | the covariance matrix, row-major | array of the size given in the C header |
| `out` | `type(rm_line_scatter_ml_fit), intent(out)` | - | the result | a valid variable |

**Result:** An `integer(c_int32_t)` status. 0 is `RM_OK`. The outputs are written only on success.

**Errors:**

- A null pointer gives status 5. The fit, text and weighted mean functions give the statuses 11 to 27 (`RM_FIT_*`, `RM_FORMAT_*`, `RM_PARSE_ERROR`, `RM_COMBINE_*`, `RM_INVALID_OPTION`). Read the name with `rm_uncertain_status_name`.

**Method:** The binding calls the C function `rm_uncertain_fit_line_scatter_ml`; see `capi/include/ricemath_uncertain.h` and the page of the same function in `docs/pages/functions.md`.

### `rm_uncertain_fit_line_weighted`

**In plain words:** Fits a straight line `y = a + b x` when only y has errors.

**Call:**

```fortran
function rm_uncertain_fit_line_weighted(x, y, sy, n, scale, params, cov, stats) &
  bind(C, name="rm_uncertain_fit_line_weighted")
  import :: c_int32_t, c_size_t, c_double, rm_fit_stats
  integer(c_int32_t) :: rm_uncertain_fit_line_weighted
  real(c_double), intent(in) :: x(*), y(*), sy(*)
  integer(c_size_t), value :: n
  integer(c_int32_t), value :: scale
  real(c_double), intent(out) :: params(*), cov(*)
  type(rm_fit_stats), intent(out) :: stats
end function rm_uncertain_fit_line_weighted
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `real(c_double), intent(in)` | - | x values | length n |
| `y` | `real(c_double), intent(in)` | - | y values | length n |
| `sy` | `real(c_double), intent(in)` | - | errors of y | length n, 0 or more |
| `n` | `integer(c_size_t), value` | - | number of points | as the arrays |
| `scale` | `integer(c_int32_t), value` | - | 1 scales the covariance by chi2 per dof, 0 does not | 0 or 1 |
| `params` | `real(c_double), intent(out)` | - | the fitted parameters | array of the size given in the C header |
| `cov` | `real(c_double), intent(out)` | - | the covariance matrix, row-major | array of the size given in the C header |
| `stats` | `type(rm_fit_stats), intent(out)` | - | fit statistics (`chi2`, `dof`, `scale`) | a variable of the type `rm_fit_stats` |

**Result:** An `integer(c_int32_t)` status. 0 is `RM_OK`. The outputs are written only on success.

**Errors:**

- A null pointer gives status 5. The fit, text and weighted mean functions give the statuses 11 to 27 (`RM_FIT_*`, `RM_FORMAT_*`, `RM_PARSE_ERROR`, `RM_COMBINE_*`, `RM_INVALID_OPTION`). Read the name with `rm_uncertain_status_name`.

**Method:** The binding calls the C function `rm_uncertain_fit_line_weighted`; see `capi/include/ricemath_uncertain.h` and the page of the same function in `docs/pages/functions.md`.

### `rm_uncertain_fit_line_york`

**In plain words:** Fits a straight line when both x and y have errors.

**Call:**

```fortran
function rm_uncertain_fit_line_york(x, y, sx, sy, rho, n, scale, params, cov, stats) &
  bind(C, name="rm_uncertain_fit_line_york")
  import :: c_ptr, c_int32_t, c_size_t, c_double, rm_fit_stats
  integer(c_int32_t) :: rm_uncertain_fit_line_york
  real(c_double), intent(in) :: x(*), y(*), sx(*), sy(*)
  type(c_ptr), value :: rho
  integer(c_size_t), value :: n
  integer(c_int32_t), value :: scale
  real(c_double), intent(out) :: params(*), cov(*)
  type(rm_fit_stats), intent(out) :: stats
end function rm_uncertain_fit_line_york
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `real(c_double), intent(in)` | - | x values | length n |
| `y` | `real(c_double), intent(in)` | - | y values | length n |
| `sx` | `real(c_double), intent(in)` | - | errors of x | length n, 0 or more |
| `sy` | `real(c_double), intent(in)` | - | errors of y | length n, 0 or more |
| `rho` | `type(c_ptr), value` | - | correlation of the x and y errors, or `c_null_ptr` for 0 | length n, each in (-1, 1) |
| `n` | `integer(c_size_t), value` | - | number of points | as the arrays |
| `scale` | `integer(c_int32_t), value` | - | 1 scales the covariance by chi2 per dof, 0 does not | 0 or 1 |
| `params` | `real(c_double), intent(out)` | - | the fitted parameters | array of the size given in the C header |
| `cov` | `real(c_double), intent(out)` | - | the covariance matrix, row-major | array of the size given in the C header |
| `stats` | `type(rm_fit_stats), intent(out)` | - | fit statistics (`chi2`, `dof`, `scale`) | a variable of the type `rm_fit_stats` |

**Result:** An `integer(c_int32_t)` status. 0 is `RM_OK`. The outputs are written only on success.

**Errors:**

- A null pointer gives status 5. The fit, text and weighted mean functions give the statuses 11 to 27 (`RM_FIT_*`, `RM_FORMAT_*`, `RM_PARSE_ERROR`, `RM_COMBINE_*`, `RM_INVALID_OPTION`). Read the name with `rm_uncertain_status_name`.

**Method:** The binding calls the C function `rm_uncertain_fit_line_york`; see `capi/include/ricemath_uncertain.h` and the page of the same function in `docs/pages/functions.md`.

### `rm_uncertain_fit_linear_model`

**In plain words:** Fits any linear model with a design matrix and y errors.

**Call:**

```fortran
function rm_uncertain_fit_linear_model(design, p, y, sy, n, scale, params, cov, work, work_len, stats) &
  bind(C, name="rm_uncertain_fit_linear_model")
  import :: c_int32_t, c_size_t, c_double, rm_fit_stats
  integer(c_int32_t) :: rm_uncertain_fit_linear_model
  real(c_double), intent(in) :: design(*), y(*), sy(*)
  integer(c_size_t), value :: p, n
  integer(c_int32_t), value :: scale
  real(c_double), intent(out) :: params(*), cov(*)
  real(c_double), intent(inout) :: work(*)
  integer(c_size_t), value :: work_len
  type(rm_fit_stats), intent(out) :: stats
end function rm_uncertain_fit_linear_model
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `design` | `real(c_double), intent(in)` | - | design matrix, row-major, n by p | n*p numbers |
| `p` | `integer(c_size_t), value` | - | number of parameters | at least 1 |
| `y` | `real(c_double), intent(in)` | - | y values | length n |
| `sy` | `real(c_double), intent(in)` | - | errors of y | length n, 0 or more |
| `n` | `integer(c_size_t), value` | - | number of points | as the arrays |
| `scale` | `integer(c_int32_t), value` | - | 1 scales the covariance by chi2 per dof, 0 does not | 0 or 1 |
| `params` | `real(c_double), intent(out)` | - | the fitted parameters | array of the size given in the C header |
| `cov` | `real(c_double), intent(out)` | - | the covariance matrix, row-major | array of the size given in the C header |
| `work` | `real(c_double), intent(inout)` | - | work memory | `work_len` numbers or more |
| `work_len` | `integer(c_size_t), value` | - | size of `work` | from the work-length function |
| `stats` | `type(rm_fit_stats), intent(out)` | - | fit statistics (`chi2`, `dof`, `scale`) | a variable of the type `rm_fit_stats` |

**Result:** An `integer(c_int32_t)` status. 0 is `RM_OK`. The outputs are written only on success.

**Errors:**

- A null pointer gives status 5. The fit, text and weighted mean functions give the statuses 11 to 27 (`RM_FIT_*`, `RM_FORMAT_*`, `RM_PARSE_ERROR`, `RM_COMBINE_*`, `RM_INVALID_OPTION`). Read the name with `rm_uncertain_status_name`.

**Method:** The binding calls the C function `rm_uncertain_fit_linear_model`; see `capi/include/ricemath_uncertain.h` and the page of the same function in `docs/pages/functions.md`.

### `rm_uncertain_fit_parameters`

**In plain words:** Makes correlated handles from fitted parameters and their covariance.

**Call:**

```fortran
function rm_uncertain_fit_parameters(params, cov, p, out) bind(C, name="rm_uncertain_fit_parameters")
  import :: c_ptr, c_int32_t, c_size_t, c_double
  integer(c_int32_t) :: rm_uncertain_fit_parameters
  real(c_double), intent(in) :: params(*), cov(*)
  integer(c_size_t), value :: p
  type(c_ptr), intent(out) :: out(*)
end function rm_uncertain_fit_parameters
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `params` | `real(c_double), intent(in)` | - | the fitted parameters | array of the size given in the C header |
| `cov` | `real(c_double), intent(in)` | - | the covariance matrix, row-major | array of the size given in the C header |
| `p` | `integer(c_size_t), value` | - | number of parameters | at least 1 |
| `out` | `type(c_ptr), intent(out)` | - | the result | a valid variable |

**Result:** An `integer(c_int32_t)` status. 0 is `RM_OK`. The outputs are written only on success.

**Errors:**

- A null pointer gives status 5. The fit, text and weighted mean functions give the statuses 11 to 27 (`RM_FIT_*`, `RM_FORMAT_*`, `RM_PARSE_ERROR`, `RM_COMBINE_*`, `RM_INVALID_OPTION`). Read the name with `rm_uncertain_status_name`.

**Method:** The binding calls the C function `rm_uncertain_fit_parameters`; see `capi/include/ricemath_uncertain.h` and the page of the same function in `docs/pages/functions.md`.

### `rm_uncertain_fit_polynomial`

**In plain words:** Fits a polynomial of a chosen degree to values with y errors.

**Call:**

```fortran
function rm_uncertain_fit_polynomial(x, y, sy, n, degree, scale, params, cov, work, work_len, stats) &
  bind(C, name="rm_uncertain_fit_polynomial")
  import :: c_int32_t, c_size_t, c_double, rm_fit_stats
  integer(c_int32_t) :: rm_uncertain_fit_polynomial
  real(c_double), intent(in) :: x(*), y(*), sy(*)
  integer(c_size_t), value :: n, degree
  integer(c_int32_t), value :: scale
  real(c_double), intent(out) :: params(*), cov(*)
  real(c_double), intent(inout) :: work(*)
  integer(c_size_t), value :: work_len
  type(rm_fit_stats), intent(out) :: stats
end function rm_uncertain_fit_polynomial
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `real(c_double), intent(in)` | - | x values | length n |
| `y` | `real(c_double), intent(in)` | - | y values | length n |
| `sy` | `real(c_double), intent(in)` | - | errors of y | length n, 0 or more |
| `n` | `integer(c_size_t), value` | - | number of points | as the arrays |
| `degree` | `integer(c_size_t), value` | - | degree of the polynomial | below n |
| `scale` | `integer(c_int32_t), value` | - | 1 scales the covariance by chi2 per dof, 0 does not | 0 or 1 |
| `params` | `real(c_double), intent(out)` | - | the fitted parameters | array of the size given in the C header |
| `cov` | `real(c_double), intent(out)` | - | the covariance matrix, row-major | array of the size given in the C header |
| `work` | `real(c_double), intent(inout)` | - | work memory | `work_len` numbers or more |
| `work_len` | `integer(c_size_t), value` | - | size of `work` | from the work-length function |
| `stats` | `type(rm_fit_stats), intent(out)` | - | fit statistics (`chi2`, `dof`, `scale`) | a variable of the type `rm_fit_stats` |

**Result:** An `integer(c_int32_t)` status. 0 is `RM_OK`. The outputs are written only on success.

**Errors:**

- A null pointer gives status 5. The fit, text and weighted mean functions give the statuses 11 to 27 (`RM_FIT_*`, `RM_FORMAT_*`, `RM_PARSE_ERROR`, `RM_COMBINE_*`, `RM_INVALID_OPTION`). Read the name with `rm_uncertain_status_name`.

**Method:** The binding calls the C function `rm_uncertain_fit_polynomial`; see `capi/include/ricemath_uncertain.h` and the page of the same function in `docs/pages/functions.md`.

### `rm_uncertain_fit_work_len_gls`

**In plain words:** Gives the size of the work memory of `rm_uncertain_fit_gls`.

**Call:**

```fortran
function rm_uncertain_fit_work_len_gls(n, p, out) bind(C, name="rm_uncertain_fit_work_len_gls")
  import :: c_int32_t, c_size_t
  integer(c_int32_t) :: rm_uncertain_fit_work_len_gls
  integer(c_size_t), value :: n, p
  integer(c_size_t), intent(out) :: out
end function rm_uncertain_fit_work_len_gls
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `integer(c_size_t), value` | - | number of points | as the arrays |
| `p` | `integer(c_size_t), value` | - | number of parameters | at least 1 |
| `out` | `integer(c_size_t), intent(out)` | - | the result | a valid variable |

**Result:** An `integer(c_int32_t)` status. 0 is `RM_OK`. The outputs are written only on success.

**Errors:**

- A null pointer gives status 5. The fit, text and weighted mean functions give the statuses 11 to 27 (`RM_FIT_*`, `RM_FORMAT_*`, `RM_PARSE_ERROR`, `RM_COMBINE_*`, `RM_INVALID_OPTION`). Read the name with `rm_uncertain_status_name`.

**Method:** The binding calls the C function `rm_uncertain_fit_work_len_gls`; see `capi/include/ricemath_uncertain.h` and the page of the same function in `docs/pages/functions.md`.

### `rm_uncertain_fit_work_len_normal`

**In plain words:** Gives the size of the work memory of the normal equations (`rm_uncertain_fit_linear_model`, `rm_uncertain_fit_polynomial`).

**Call:**

```fortran
function rm_uncertain_fit_work_len_normal(p, out) bind(C, name="rm_uncertain_fit_work_len_normal")
  import :: c_int32_t, c_size_t
  integer(c_int32_t) :: rm_uncertain_fit_work_len_normal
  integer(c_size_t), value :: p
  integer(c_size_t), intent(out) :: out
end function rm_uncertain_fit_work_len_normal
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `integer(c_size_t), value` | - | number of parameters | at least 1 |
| `out` | `integer(c_size_t), intent(out)` | - | the result | a valid variable |

**Result:** An `integer(c_int32_t)` status. 0 is `RM_OK`. The outputs are written only on success.

**Errors:**

- A null pointer gives status 5. The fit, text and weighted mean functions give the statuses 11 to 27 (`RM_FIT_*`, `RM_FORMAT_*`, `RM_PARSE_ERROR`, `RM_COMBINE_*`, `RM_INVALID_OPTION`). Read the name with `rm_uncertain_status_name`.

**Method:** The binding calls the C function `rm_uncertain_fit_work_len_normal`; see `capi/include/ricemath_uncertain.h` and the page of the same function in `docs/pages/functions.md`.

### `rm_uncertain_format`

**In plain words:** Writes a value with its uncertainty as text.

**Call:**

```fortran
function rm_uncertain_format(value, uncertainty, options, buf, cap, needed) &
  bind(C, name="rm_uncertain_format")
  import :: c_ptr, c_int32_t, c_size_t, c_double, rm_format_options
  integer(c_int32_t) :: rm_uncertain_format
  real(c_double), value :: value, uncertainty
  type(rm_format_options), intent(in) :: options
  type(c_ptr), value :: buf
  integer(c_size_t), value :: cap
  integer(c_size_t), intent(out) :: needed
end function rm_uncertain_format
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `value` | `real(c_double), value` | - | see the C header | - |
| `uncertainty` | `real(c_double), value` | - | see the C header | - |
| `options` | `type(rm_format_options), intent(in)` | - | sampler options | a `rm_line_bayes_options` |
| `buf` | `type(c_ptr), value` | - | see the C header | - |
| `cap` | `integer(c_size_t), value` | - | see the C header | - |
| `needed` | `integer(c_size_t), intent(out)` | - | see the C header | - |

**Result:** An `integer(c_int32_t)` status. 0 is `RM_OK`. The outputs are written only on success.

**Errors:**

- A null pointer gives status 5. The fit, text and weighted mean functions give the statuses 11 to 27 (`RM_FIT_*`, `RM_FORMAT_*`, `RM_PARSE_ERROR`, `RM_COMBINE_*`, `RM_INVALID_OPTION`). Read the name with `rm_uncertain_status_name`.

**Method:** The binding calls the C function `rm_uncertain_format`; see `capi/include/ricemath_uncertain.h` and the page of the same function in `docs/pages/functions.md`.

### `rm_uncertain_format_f32`

**In plain words:** Writes a single precision value with its uncertainty as text.

**Call:**

```fortran
function rm_uncertain_format_f32(value, uncertainty, options, buf, cap, needed) &
  bind(C, name="rm_uncertain_format_f32")
  import :: c_ptr, c_int32_t, c_size_t, c_float, rm_format_options
  integer(c_int32_t) :: rm_uncertain_format_f32
  real(c_float), value :: value, uncertainty
  type(rm_format_options), intent(in) :: options
  type(c_ptr), value :: buf
  integer(c_size_t), value :: cap
  integer(c_size_t), intent(out) :: needed
end function rm_uncertain_format_f32
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `value` | `real(c_float), value` | - | see the C header | - |
| `uncertainty` | `real(c_float), value` | - | see the C header | - |
| `options` | `type(rm_format_options), intent(in)` | - | sampler options | a `rm_line_bayes_options` |
| `buf` | `type(c_ptr), value` | - | see the C header | - |
| `cap` | `integer(c_size_t), value` | - | see the C header | - |
| `needed` | `integer(c_size_t), intent(out)` | - | see the C header | - |

**Result:** An `integer(c_int32_t)` status. 0 is `RM_OK`. The outputs are written only on success.

**Errors:**

- A null pointer gives status 5. The fit, text and weighted mean functions give the statuses 11 to 27 (`RM_FIT_*`, `RM_FORMAT_*`, `RM_PARSE_ERROR`, `RM_COMBINE_*`, `RM_INVALID_OPTION`). Read the name with `rm_uncertain_status_name`.

**Method:** The binding calls the C function `rm_uncertain_format_f32`; see `capi/include/ricemath_uncertain.h` and the page of the same function in `docs/pages/functions.md`.

### `rm_uncertain_line_bayes_work_len`

**In plain words:** Gives the size of the work memory of `rm_uncertain_fit_line_bayes`.

**Call:**

```fortran
function rm_uncertain_line_bayes_work_len(n, components, out) bind(C, name="rm_uncertain_line_bayes_work_len")
  import :: c_int32_t, c_size_t
  integer(c_int32_t) :: rm_uncertain_line_bayes_work_len
  integer(c_size_t), value :: n, components
  integer(c_size_t), intent(out) :: out
end function rm_uncertain_line_bayes_work_len
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `integer(c_size_t), value` | - | number of points | as the arrays |
| `components` | `integer(c_size_t), value` | - |  | - |
| `out` | `integer(c_size_t), intent(out)` | - | the result | a valid variable |

**Result:** An `integer(c_int32_t)` status. 0 is `RM_OK`. The outputs are written only on success.

**Errors:**

- A null pointer gives status 5. The fit, text and weighted mean functions give the statuses 11 to 27 (`RM_FIT_*`, `RM_FORMAT_*`, `RM_PARSE_ERROR`, `RM_COMBINE_*`, `RM_INVALID_OPTION`). Read the name with `rm_uncertain_status_name`.

**Method:** The binding calls the C function `rm_uncertain_line_bayes_work_len`; see `capi/include/ricemath_uncertain.h` and the page of the same function in `docs/pages/functions.md`.

### `rm_uncertain_line_chi2`

**In plain words:** Gives chi squared of a given line, with an extra scatter if you want one.

**Call:**

```fortran
function rm_uncertain_line_chi2(x, y, sx, sy, rho, n, params, intrinsic_sd, out) &
  bind(C, name="rm_uncertain_line_chi2")
  import :: c_ptr, c_int32_t, c_size_t, c_double
  integer(c_int32_t) :: rm_uncertain_line_chi2
  real(c_double), intent(in) :: x(*), y(*), sx(*), sy(*), params(*)
  type(c_ptr), value :: rho
  integer(c_size_t), value :: n
  real(c_double), value :: intrinsic_sd
  real(c_double), intent(out) :: out
end function rm_uncertain_line_chi2
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `real(c_double), intent(in)` | - | x values | length n |
| `y` | `real(c_double), intent(in)` | - | y values | length n |
| `sx` | `real(c_double), intent(in)` | - | errors of x | length n, 0 or more |
| `sy` | `real(c_double), intent(in)` | - | errors of y | length n, 0 or more |
| `rho` | `type(c_ptr), value` | - | correlation of the x and y errors, or `c_null_ptr` for 0 | length n, each in (-1, 1) |
| `n` | `integer(c_size_t), value` | - | number of points | as the arrays |
| `params` | `real(c_double), intent(in)` | - | the fitted parameters | array of the size given in the C header |
| `intrinsic_sd` | `real(c_double), value` | - | extra scatter | 0 or more |
| `out` | `real(c_double), intent(out)` | - | the result | a valid variable |

**Result:** An `integer(c_int32_t)` status. 0 is `RM_OK`. The outputs are written only on success.

**Errors:**

- A null pointer gives status 5. The fit, text and weighted mean functions give the statuses 11 to 27 (`RM_FIT_*`, `RM_FORMAT_*`, `RM_PARSE_ERROR`, `RM_COMBINE_*`, `RM_INVALID_OPTION`). Read the name with `rm_uncertain_status_name`.

**Method:** The binding calls the C function `rm_uncertain_line_chi2`; see `capi/include/ricemath_uncertain.h` and the page of the same function in `docs/pages/functions.md`.

### `rm_uncertain_line_ln_likelihood`

**In plain words:** Gives the log likelihood of a given line, with an extra scatter if you want one.

**Call:**

```fortran
function rm_uncertain_line_ln_likelihood(x, y, sx, sy, rho, n, params, intrinsic_sd, out) &
  bind(C, name="rm_uncertain_line_ln_likelihood")
  import :: c_ptr, c_int32_t, c_size_t, c_double
  integer(c_int32_t) :: rm_uncertain_line_ln_likelihood
  real(c_double), intent(in) :: x(*), y(*), sx(*), sy(*), params(*)
  type(c_ptr), value :: rho
  integer(c_size_t), value :: n
  real(c_double), value :: intrinsic_sd
  real(c_double), intent(out) :: out
end function rm_uncertain_line_ln_likelihood
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `real(c_double), intent(in)` | - | x values | length n |
| `y` | `real(c_double), intent(in)` | - | y values | length n |
| `sx` | `real(c_double), intent(in)` | - | errors of x | length n, 0 or more |
| `sy` | `real(c_double), intent(in)` | - | errors of y | length n, 0 or more |
| `rho` | `type(c_ptr), value` | - | correlation of the x and y errors, or `c_null_ptr` for 0 | length n, each in (-1, 1) |
| `n` | `integer(c_size_t), value` | - | number of points | as the arrays |
| `params` | `real(c_double), intent(in)` | - | the fitted parameters | array of the size given in the C header |
| `intrinsic_sd` | `real(c_double), value` | - | extra scatter | 0 or more |
| `out` | `real(c_double), intent(out)` | - | the result | a valid variable |

**Result:** An `integer(c_int32_t)` status. 0 is `RM_OK`. The outputs are written only on success.

**Errors:**

- A null pointer gives status 5. The fit, text and weighted mean functions give the statuses 11 to 27 (`RM_FIT_*`, `RM_FORMAT_*`, `RM_PARSE_ERROR`, `RM_COMBINE_*`, `RM_INVALID_OPTION`). Read the name with `rm_uncertain_status_name`.

**Method:** The binding calls the C function `rm_uncertain_line_ln_likelihood`; see `capi/include/ricemath_uncertain.h` and the page of the same function in `docs/pages/functions.md`.

### `rm_uncertain_line_predict`

**In plain words:** Gives the value of a fitted line at one x, with its uncertainty.

**Call:**

```fortran
function rm_uncertain_line_predict(params, cov, x, value, std_dev) bind(C, name="rm_uncertain_line_predict")
  import :: c_int32_t, c_double
  integer(c_int32_t) :: rm_uncertain_line_predict
  real(c_double), intent(in) :: params(*), cov(*)
  real(c_double), value :: x
  real(c_double), intent(out) :: value, std_dev
end function rm_uncertain_line_predict
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `params` | `real(c_double), intent(in)` | - | the fitted parameters | array of the size given in the C header |
| `cov` | `real(c_double), intent(in)` | - | the covariance matrix, row-major | array of the size given in the C header |
| `x` | `real(c_double), value` | - | x values | length n |
| `value` | `real(c_double), intent(out)` | - | see the C header | - |
| `std_dev` | `real(c_double), intent(out)` | - | see the C header | - |

**Result:** An `integer(c_int32_t)` status. 0 is `RM_OK`. The outputs are written only on success.

**Errors:**

- A null pointer gives status 5. The fit, text and weighted mean functions give the statuses 11 to 27 (`RM_FIT_*`, `RM_FORMAT_*`, `RM_PARSE_ERROR`, `RM_COMBINE_*`, `RM_INVALID_OPTION`). Read the name with `rm_uncertain_status_name`.

**Method:** The binding calls the C function `rm_uncertain_line_predict`; see `capi/include/ricemath_uncertain.h` and the page of the same function in `docs/pages/functions.md`.

### `rm_uncertain_line_scatter_at_chi2`

**In plain words:** Fits a line and finds the extra scatter that makes chi squared equal to a target.

**Call:**

```fortran
function rm_uncertain_line_scatter_at_chi2(x, y, sx, sy, rho, n, target_chi2, params, cov, out) &
  bind(C, name="rm_uncertain_line_scatter_at_chi2")
  import :: c_ptr, c_int32_t, c_size_t, c_double, rm_line_scatter_fit
  integer(c_int32_t) :: rm_uncertain_line_scatter_at_chi2
  real(c_double), intent(in) :: x(*), y(*), sx(*), sy(*)
  type(c_ptr), value :: rho
  integer(c_size_t), value :: n
  real(c_double), value :: target_chi2
  real(c_double), intent(out) :: params(*), cov(*)
  type(rm_line_scatter_fit), intent(out) :: out
end function rm_uncertain_line_scatter_at_chi2
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `real(c_double), intent(in)` | - | x values | length n |
| `y` | `real(c_double), intent(in)` | - | y values | length n |
| `sx` | `real(c_double), intent(in)` | - | errors of x | length n, 0 or more |
| `sy` | `real(c_double), intent(in)` | - | errors of y | length n, 0 or more |
| `rho` | `type(c_ptr), value` | - | correlation of the x and y errors, or `c_null_ptr` for 0 | length n, each in (-1, 1) |
| `n` | `integer(c_size_t), value` | - | number of points | as the arrays |
| `target_chi2` | `real(c_double), value` | - | wanted chi squared | above 0 |
| `params` | `real(c_double), intent(out)` | - | the fitted parameters | array of the size given in the C header |
| `cov` | `real(c_double), intent(out)` | - | the covariance matrix, row-major | array of the size given in the C header |
| `out` | `type(rm_line_scatter_fit), intent(out)` | - | the result | a valid variable |

**Result:** An `integer(c_int32_t)` status. 0 is `RM_OK`. The outputs are written only on success.

**Errors:**

- A null pointer gives status 5. The fit, text and weighted mean functions give the statuses 11 to 27 (`RM_FIT_*`, `RM_FORMAT_*`, `RM_PARSE_ERROR`, `RM_COMBINE_*`, `RM_INVALID_OPTION`). Read the name with `rm_uncertain_status_name`.

**Method:** The binding calls the C function `rm_uncertain_line_scatter_at_chi2`; see `capi/include/ricemath_uncertain.h` and the page of the same function in `docs/pages/functions.md`.

### `rm_uncertain_parse`

**In plain words:** Reads a value with uncertainty from text.

**Call:**

```fortran
function rm_uncertain_parse(text, len, implied_last_digit, value, uncertainty, err_kind, err_pos) &
  bind(C, name="rm_uncertain_parse")
  import :: c_ptr, c_int32_t, c_size_t, c_double
  integer(c_int32_t) :: rm_uncertain_parse
  type(c_ptr), value :: text
  integer(c_size_t), value :: len
  integer(c_int32_t), value :: implied_last_digit
  real(c_double), intent(out) :: value, uncertainty
  integer(c_int32_t), intent(out) :: err_kind
  integer(c_size_t), intent(out) :: err_pos
end function rm_uncertain_parse
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `text` | `type(c_ptr), value` | - | see the C header | - |
| `len` | `integer(c_size_t), value` | - | see the C header | - |
| `implied_last_digit` | `integer(c_int32_t), value` | - | see the C header | - |
| `value` | `real(c_double), intent(out)` | - | see the C header | - |
| `uncertainty` | `real(c_double), intent(out)` | - | see the C header | - |
| `err_kind` | `integer(c_int32_t), intent(out)` | - | see the C header | - |
| `err_pos` | `integer(c_size_t), intent(out)` | - | see the C header | - |

**Result:** An `integer(c_int32_t)` status. 0 is `RM_OK`. The outputs are written only on success.

**Errors:**

- A null pointer gives status 5. The fit, text and weighted mean functions give the statuses 11 to 27 (`RM_FIT_*`, `RM_FORMAT_*`, `RM_PARSE_ERROR`, `RM_COMBINE_*`, `RM_INVALID_OPTION`). Read the name with `rm_uncertain_status_name`.

**Method:** The binding calls the C function `rm_uncertain_parse`; see `capi/include/ricemath_uncertain.h` and the page of the same function in `docs/pages/functions.md`.

### `rm_uncertain_weighted_mean`

**In plain words:** Combines values with weights 1/u^2 and checks that they agree. The quoted error is `u_internal * birge_ratio`.

**Call:**

```fortran
function rm_uncertain_weighted_mean(values, u, n, out) bind(C, name="rm_uncertain_weighted_mean")
  import :: c_int32_t, c_size_t, c_double, rm_combine_result
  integer(c_int32_t) :: rm_uncertain_weighted_mean
  real(c_double), intent(in) :: values(*), u(*)
  integer(c_size_t), value :: n
  type(rm_combine_result), intent(out) :: out
end function rm_uncertain_weighted_mean
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `real(c_double), intent(in)` | - | the values | length n |
| `u` | `real(c_double), intent(in)` | - | errors of the values | length n, above 0 |
| `n` | `integer(c_size_t), value` | - | number of points | as the arrays |
| `out` | `type(rm_combine_result), intent(out)` | - | the result | a valid variable |

**Result:** An `integer(c_int32_t)` status. 0 is `RM_OK`. The outputs are written only on success.

**Errors:**

- A null pointer gives status 5. The fit, text and weighted mean functions give the statuses 11 to 27 (`RM_FIT_*`, `RM_FORMAT_*`, `RM_PARSE_ERROR`, `RM_COMBINE_*`, `RM_INVALID_OPTION`). Read the name with `rm_uncertain_status_name`.

**Method:** The binding calls the C function `rm_uncertain_weighted_mean`; see `capi/include/ricemath_uncertain.h` and the page of the same function in `docs/pages/functions.md`.

### `rm_uncertain_weighted_mean_correlated`

**In plain words:** Combines values whose errors are correlated, with a covariance matrix.

**Call:**

```fortran
function rm_uncertain_weighted_mean_correlated(values, cov, n, work, work_len, out) &
  bind(C, name="rm_uncertain_weighted_mean_correlated")
  import :: c_int32_t, c_size_t, c_double, rm_combine_result
  integer(c_int32_t) :: rm_uncertain_weighted_mean_correlated
  real(c_double), intent(in) :: values(*), cov(*)
  integer(c_size_t), value :: n
  real(c_double), intent(inout) :: work(*)
  integer(c_size_t), value :: work_len
  type(rm_combine_result), intent(out) :: out
end function rm_uncertain_weighted_mean_correlated
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `real(c_double), intent(in)` | - | the values | length n |
| `cov` | `real(c_double), intent(in)` | - | the covariance matrix, row-major | array of the size given in the C header |
| `n` | `integer(c_size_t), value` | - | number of points | as the arrays |
| `work` | `real(c_double), intent(inout)` | - | work memory | `work_len` numbers or more |
| `work_len` | `integer(c_size_t), value` | - | size of `work` | from the work-length function |
| `out` | `type(rm_combine_result), intent(out)` | - | the result | a valid variable |

**Result:** An `integer(c_int32_t)` status. 0 is `RM_OK`. The outputs are written only on success.

**Errors:**

- A null pointer gives status 5. The fit, text and weighted mean functions give the statuses 11 to 27 (`RM_FIT_*`, `RM_FORMAT_*`, `RM_PARSE_ERROR`, `RM_COMBINE_*`, `RM_INVALID_OPTION`). Read the name with `rm_uncertain_status_name`.

**Method:** The binding calls the C function `rm_uncertain_weighted_mean_correlated`; see `capi/include/ricemath_uncertain.h` and the page of the same function in `docs/pages/functions.md`.

### `rm_uncertain_weighted_mean_of`

**In plain words:** Combines uncertain handles. The result handle keeps the correlation to the inputs.

**Call:**

```fortran
function rm_uncertain_weighted_mean_of(values, n, out, stats) bind(C, name="rm_uncertain_weighted_mean_of")
  import :: c_ptr, c_int32_t, c_size_t, rm_combine_result
  integer(c_int32_t) :: rm_uncertain_weighted_mean_of
  type(c_ptr), intent(in) :: values(*)
  integer(c_size_t), value :: n
  type(c_ptr), intent(out) :: out
  type(c_ptr), value :: stats   ! c_null_ptr or c_loc of a rm_combine_result
end function rm_uncertain_weighted_mean_of
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `type(c_ptr), intent(in)` | - | the values | length n |
| `n` | `integer(c_size_t), value` | - | number of points | as the arrays |
| `out` | `type(c_ptr), intent(out)` | - | the result | a valid variable |
| `stats` | `type(c_ptr), value` | - | fit statistics (`chi2`, `dof`, `scale`) | a variable of the type `rm_fit_stats` |

**Result:** An `integer(c_int32_t)` status. 0 is `RM_OK`. The outputs are written only on success.

**Errors:**

- A null pointer gives status 5. The fit, text and weighted mean functions give the statuses 11 to 27 (`RM_FIT_*`, `RM_FORMAT_*`, `RM_PARSE_ERROR`, `RM_COMBINE_*`, `RM_INVALID_OPTION`). Read the name with `rm_uncertain_status_name`.

**Method:** The binding calls the C function `rm_uncertain_weighted_mean_of`; see `capi/include/ricemath_uncertain.h` and the page of the same function in `docs/pages/functions.md`.

### `rm_uncertain_weighted_mean_scaled`

**In plain words:** Combines values like `rm_uncertain_weighted_mean`. The quoted error is `u_internal * max(1, birge_ratio)`.

**Call:**

```fortran
function rm_uncertain_weighted_mean_scaled(values, u, n, out) &
  bind(C, name="rm_uncertain_weighted_mean_scaled")
  import :: c_int32_t, c_size_t, c_double, rm_combine_result
  integer(c_int32_t) :: rm_uncertain_weighted_mean_scaled
  real(c_double), intent(in) :: values(*), u(*)
  integer(c_size_t), value :: n
  type(rm_combine_result), intent(out) :: out
end function rm_uncertain_weighted_mean_scaled
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `real(c_double), intent(in)` | - | the values | length n |
| `u` | `real(c_double), intent(in)` | - | errors of the values | length n, above 0 |
| `n` | `integer(c_size_t), value` | - | number of points | as the arrays |
| `out` | `type(rm_combine_result), intent(out)` | - | the result | a valid variable |

**Result:** An `integer(c_int32_t)` status. 0 is `RM_OK`. The outputs are written only on success.

**Errors:**

- A null pointer gives status 5. The fit, text and weighted mean functions give the statuses 11 to 27 (`RM_FIT_*`, `RM_FORMAT_*`, `RM_PARSE_ERROR`, `RM_COMBINE_*`, `RM_INVALID_OPTION`). Read the name with `rm_uncertain_status_name`.

**Method:** The binding calls the C function `rm_uncertain_weighted_mean_scaled`; see `capi/include/ricemath_uncertain.h` and the page of the same function in `docs/pages/functions.md`.

### `rm_uncertain_weights_of_mean`

**In plain words:** Gives the weight of each value in the weighted mean. The weights add up to 1.

**Call:**

```fortran
function rm_uncertain_weights_of_mean(u, n, weights) bind(C, name="rm_uncertain_weights_of_mean")
  import :: c_int32_t, c_size_t, c_double
  integer(c_int32_t) :: rm_uncertain_weights_of_mean
  real(c_double), intent(in) :: u(*)
  integer(c_size_t), value :: n
  real(c_double), intent(out) :: weights(*)
end function rm_uncertain_weights_of_mean
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `real(c_double), intent(in)` | - | errors of the values | length n, above 0 |
| `n` | `integer(c_size_t), value` | - | number of points | as the arrays |
| `weights` | `real(c_double), intent(out)` | - | the weights | length n |

**Result:** An `integer(c_int32_t)` status. 0 is `RM_OK`. The outputs are written only on success.

**Errors:**

- A null pointer gives status 5. The fit, text and weighted mean functions give the statuses 11 to 27 (`RM_FIT_*`, `RM_FORMAT_*`, `RM_PARSE_ERROR`, `RM_COMBINE_*`, `RM_INVALID_OPTION`). Read the name with `rm_uncertain_status_name`.

**Method:** The binding calls the C function `rm_uncertain_weights_of_mean`; see `capi/include/ricemath_uncertain.h` and the page of the same function in `docs/pages/functions.md`.

## Prebuilt archives

Prebuilt archives are on the release page: https://github.com/ricemath/ricemath-uncertain/releases

Each archive is named `ricemath-uncertain-capi-<version>-<target>.tar.gz`. On Windows, the name ends in `.zip`.

These targets are supported:

- `x86_64-unknown-linux-gnu`
- `aarch64-unknown-linux-gnu`
- `x86_64-apple-darwin`
- `aarch64-apple-darwin`
- `x86_64-pc-windows-msvc`

Each archive holds the C header, the shared library, the static library, and the licence files.

Download `SHA256SUMS.txt` from the same release. Then run this command in the download folder:

```
sha256sum -c SHA256SUMS.txt
```

## Ratio interval

`rm_uncertain_ratio_interval(a, u_a, b, u_b, correlation, k, out)` gives honest limits for `a / b` when `b` has a large uncertainty. `rm_uncertain_ratio_interval_of(a, b, k, out)` does the same for two uncertain values, and takes the correlation from the inputs that they share. `out` is a `type(rm_ratio_result)` with `kind`, `low` and `high`.

```fortran
type(rm_ratio_result) :: r
status = rm_uncertain_ratio_interval(10.0_c_double, 0.5_c_double, 4.0_c_double, 0.8_c_double, &
                                     0.0_c_double, 1.96_c_double, r)
if (status == RM_OK .and. r%kind == RM_RATIO_BOUNDED) print *, r%low, r%high
```

Read `r%kind` first. The kind is one of `RM_RATIO_BOUNDED`, `RM_RATIO_OUTSIDE`, `RM_RATIO_AT_MOST`, `RM_RATIO_AT_LEAST` and `RM_RATIO_UNLIMITED`. For `RM_RATIO_OUTSIDE` the two numbers are not a range. A limit that does not exist is NaN (test it with `ieee_is_nan`). The test replays every row of the ratio interval oracle (the reference file `ratio.json` of the repository) with the tolerance of its header. There is no fraction type in Fortran: to get an exact fraction, divide two exact numbers.

## What the module does not offer

The module binds every function of the C header under its C name. A test (`fortran/test/check.f90`, `test_coverage`) reads the header and fails when a function is not bound. It has no exceptions. The batch functions and the fixed-size type are not in this module (see the list above). Use a loop over the single-value calls.

## Errors

Most functions return an `integer(c_int32_t)` status. `RM_OK` (0) means success. Read the detail of an error with `rm_uncertain_status_name(status)`. It gives a short text such as `invalid_std_dev`, or `unknown` for a code that it does not know. Do not free that text. `rm_uncertain_version` also gives static text.

| Constant | Value | `rm_uncertain_status_name` | Cause and what to correct |
|---|---:|---|---|
| `RM_OK` | 0 | `ok` | Success |
| `RM_INVALID_STD_DEV` | 1 | `invalid_std_dev` | Negative or NaN standard deviation. Give zero or more. |
| `RM_DIMENSION_MISMATCH` | 2 | `dimension_mismatch` | Covariance dimensions differ or are too large. Fix `n`. |
| `RM_NON_FINITE_COVARIANCE` | 3 | `non_finite_covariance` | Nonfinite covariance entry. Fix the entry. |
| `RM_NOT_SYMMETRIC` | 4 | `not_symmetric` | Asymmetric covariance matrix. Make it symmetric. |
| `RM_NULL_POINTER` | 5 | `null_pointer` | Null input or output pointer. Pass a valid pointer. |
| `RM_PANIC` | 6 | `panic` | A panic was caught. Report it as a fault. |
| `RM_UNKNOWN_ERROR` | 7 | `unknown_error` | Unrecognized core error. Report it. |
| `RM_NOT_POSITIVE_SEMIDEFINITE` | 8 | `not_positive_semidefinite` | Indefinite covariance matrix. Correct it. |
| `RM_VAR_ID_EXHAUSTED` | 9 | `var_id_exhausted` | Independent input identities exhausted. Restart the program. |
| `RM_NOT_AN_INPUT` | 10 | `not an input` | Value does not depend on exactly one independent input. |

`rm_uncertain_free` gives no status. A failed memory allocation stops the process, and no code can catch that.

## Number types

- `real(c_double)` is an IEEE 754 binary64 number. All values, derivatives and results are `real(c_double)`.
- `size_t` gives counts and sizes. `uint64_t` gives the Monte Carlo `seed`. `integer(c_int32_t)` gives the exponent of `rm_uncertain_powi` (-2147483648 to 2147483647) and every status.
- `rm_uncertain_mc_result` has `double mean`, `std_dev`, `low`, `high` and `size_t samples`.
- `rm_uncertain_mc_fn` is `double (*)(const double *x, size_t n, void *user_data)`.
- Single precision (`f32`) is not in the C library. Use `real(c_double)`.
- Results have the same bits on every platform, because all math goes through the `libm` crate.

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/validation-report.json) records test results of the Rust core against two references. The references are `uncertainties` 3.2.4 and mpmath 1.3.0 derivatives at 50 decimal digits. For arithmetic, the largest relative errors are `2.12e-15` and `3.16e-15`, in that order. For math functions, they are `9.53e-11` and `9.42e-14`. These are results for test cases. They are not bounds for each input. The tests of the C library replay every test case through the C functions and compare the bits with the Rust core.

## Release notes

Newest first. The [full CHANGELOG.md](https://github.com/ricemath/ricemath-uncertain/blob/main/CHANGELOG.md) lists all changes.

- Unreleased: first version of the Fortran module `ricemath_uncertain`. It has every call of the C library, as `iso_c_binding` interfaces.
- The Rust core under it is version 0.1.1 (2026-12-08): first-order propagation with full correlation tracking, and the math functions of one and two values.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-uncertain/issues).

Source folder: [fortran](https://github.com/ricemath/ricemath-uncertain/tree/main/fortran)

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-uncertain/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-uncertain/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

