# ricemath-uncertain, for Fortran

**Languages:** [Rust](https://github.com/ricemath/ricemath-uncertain/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-uncertain/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-uncertain/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-uncertain/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-uncertain/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-uncertain/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-uncertain/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-uncertain/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-uncertain/blob/main/cobol/README.md)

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
| [`rm_uncertain_status_name`](#rm_uncertain_status_name) | Status text, or "unknown". |
| [`rm_uncertain_version`](#rm_uncertain_version) | Core version text. |

Not in this language: add_batch, sub_batch, mul_batch, div_batch, covariance_batch, variance_batch, batch_kernel

Use a loop over the single-value calls. The fixed-size type `UncertainN` and single precision (`f32`) are not in this module.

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

## Not offered yet: text forms and the weighted mean

The Fortran module does not yet bind `rm_uncertain_format`, `rm_uncertain_parse` and the weighted mean functions of the C library. The binding needs `iso_c_binding` interfaces for a text buffer and a result type, and a run of the generator in `fortran/tools/`. A later task adds them.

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

