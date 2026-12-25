# ricemath-uncertain, for COBOL

**Languages:** [Rust](https://github.com/ricemath/ricemath-uncertain/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-uncertain/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-uncertain/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-uncertain/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-uncertain/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-uncertain/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-uncertain/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-uncertain/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-uncertain/blob/main/cobol/README.md)

`ricemath-uncertain` finds how big the error in an answer is, when the inputs are measured values with small errors. Each number has a best guess and an uncertainty. The library follows the uncertainty through each step of your formula.

COBOL programs built with GnuCOBOL call the C library of this repository. They get the same results as the Rust library.

## Install

The COBOL files are in this repository. They are not in a package registry. You need Linux, Rust 1.85 or later, and GnuCOBOL 3 or later.

```sh
git clone https://github.com/ricemath/ricemath-uncertain
cd ricemath-uncertain
cargo build --release -p ricemath-uncertain-capi
```

To build the example with the static library:

```sh
cobc -x -free -static -I cobol/copybooks -o example cobol/examples/example.cob \
  target/release/libricemath_uncertain_capi.a -ldl -lpthread -lm
./example
```

To use the shared library:

```sh
cobc -x -free -fstatic-call -I cobol/copybooks -o example cobol/examples/example.cob \
  -L target/release -lricemath_uncertain_capi
LD_LIBRARY_PATH=target/release ./example
```

The copybook `RMSTATUS` holds the status numbers. The copybook `RMTYPES` holds the result record of `rm_uncertain_monte_carlo` and lists the COBOL type for each C type.

## Complete example

This program finds the area of a room that is 10.0 m long, with an error of 0.5 m, and 3.0 m wide, with an error of 0.2 m. It also subtracts the length from itself. The answer has no error, because the library knows that both are the same measurement.

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. EXAMPLE.
DATA DIVISION.
WORKING-STORAGE SECTION.
COPY RMSTATUS.
01  LENGTH-NOMINAL               COMP-2 VALUE 10.0.
01  LENGTH-STD-DEV               COMP-2 VALUE 0.5.
01  WIDTH-NOMINAL                COMP-2 VALUE 3.0.
01  WIDTH-STD-DEV                COMP-2 VALUE 0.2.
01  H-LENGTH                     USAGE POINTER.
01  H-WIDTH                      USAGE POINTER.
01  H-AREA                       USAGE POINTER.
01  H-DIFF                       USAGE POINTER.
01  RM-STATUS                    BINARY-LONG.
01  AREA-NOMINAL                 COMP-2.
01  AREA-STD-DEV                 COMP-2.
01  DIFF-STD-DEV                 COMP-2.
01  ROUNDED-VALUE                PIC 9(4)V9.
01  EDITED-VALUE                 PIC ZZZ9.9.
01  AREA-TEXT                    PIC X(12).
01  SD-TEXT                      PIC X(12).
01  DIFF-TEXT                    PIC X(12).

PROCEDURE DIVISION.
MAIN-PARA.
    CALL "rm_uncertain_new" USING
        BY VALUE LENGTH-NOMINAL BY VALUE LENGTH-STD-DEV
        BY REFERENCE H-LENGTH RETURNING RM-STATUS
    PERFORM CHECK-STATUS
    CALL "rm_uncertain_new" USING
        BY VALUE WIDTH-NOMINAL BY VALUE WIDTH-STD-DEV
        BY REFERENCE H-WIDTH RETURNING RM-STATUS
    PERFORM CHECK-STATUS
    CALL "rm_uncertain_mul" USING
        BY VALUE H-LENGTH BY VALUE H-WIDTH
        BY REFERENCE H-AREA RETURNING RM-STATUS
    PERFORM CHECK-STATUS
    CALL "rm_uncertain_nominal" USING
        BY VALUE H-AREA BY REFERENCE AREA-NOMINAL RETURNING RM-STATUS
    PERFORM CHECK-STATUS
    CALL "rm_uncertain_std_dev" USING
        BY VALUE H-AREA BY REFERENCE AREA-STD-DEV RETURNING RM-STATUS
    PERFORM CHECK-STATUS
    CALL "rm_uncertain_sub" USING
        BY VALUE H-LENGTH BY VALUE H-LENGTH
        BY REFERENCE H-DIFF RETURNING RM-STATUS
    PERFORM CHECK-STATUS
    CALL "rm_uncertain_std_dev" USING
        BY VALUE H-DIFF BY REFERENCE DIFF-STD-DEV RETURNING RM-STATUS
    PERFORM CHECK-STATUS
    COMPUTE ROUNDED-VALUE ROUNDED = AREA-NOMINAL
    MOVE ROUNDED-VALUE TO EDITED-VALUE
    MOVE FUNCTION TRIM(EDITED-VALUE) TO AREA-TEXT
    COMPUTE ROUNDED-VALUE ROUNDED = AREA-STD-DEV
    MOVE ROUNDED-VALUE TO EDITED-VALUE
    MOVE FUNCTION TRIM(EDITED-VALUE) TO SD-TEXT
    COMPUTE ROUNDED-VALUE ROUNDED = DIFF-STD-DEV
    MOVE ROUNDED-VALUE TO EDITED-VALUE
    MOVE FUNCTION TRIM(EDITED-VALUE) TO DIFF-TEXT
    DISPLAY "area: " FUNCTION TRIM(AREA-TEXT) " m2, standard deviation "
        FUNCTION TRIM(SD-TEXT) " m2"
    DISPLAY "length - length: standard deviation "
        FUNCTION TRIM(DIFF-TEXT) " m"
    CALL "rm_uncertain_free" USING BY VALUE H-DIFF
    CALL "rm_uncertain_free" USING BY VALUE H-AREA
    CALL "rm_uncertain_free" USING BY VALUE H-WIDTH
    CALL "rm_uncertain_free" USING BY VALUE H-LENGTH
    STOP RUN.

CHECK-STATUS.
    IF RM-STATUS NOT = RM-UNCERTAIN-OK
        DISPLAY "error: status " RM-STATUS
        MOVE 1 TO RETURN-CODE
        STOP RUN
    END-IF.
```

It prints:

```text
area: 30.0 m2, standard deviation 2.5 m2
length - length: standard deviation 0.0 m
```

## How to read an error

Most functions give back a status number in `RM-STATUS`. Zero (`RM-UNCERTAIN-OK`) means success. Any other number is an error. The program does not stop. A failed call leaves its outputs unchanged, so check the status before you use a result.

```cobol
CALL "rm_uncertain_new" USING
    BY VALUE NOMINAL BY VALUE STD-DEV BY REFERENCE X
    RETURNING RM-STATUS
IF RM-STATUS NOT = RM-UNCERTAIN-OK
    DISPLAY "error: status " RM-STATUS
END-IF
```

A negative `STD-DEV` gives status 1 (`invalid_std_dev`).

## Functions

The names are the names of the C library. Pass a `double` as `COMP-2`. Pass a handle and a number BY VALUE. Pass each output and each table BY REFERENCE.

- A handle is a `USAGE POINTER`. You own every handle that a call returns. Free it exactly once with `rm_uncertain_free`, and do not use it after that.
- A null input or output gives status 5. Freeing a null handle does nothing.
- Angles are in radians. A math error, such as the logarithm of a negative value, gives NaN or infinity with status 0.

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

Not in this language: McResult::agrees_with, Uncertain::propagate_numeric, UncertainN::input, UncertainN::exact, UncertainN::correlated, UncertainN::propagate, UncertainN::propagate_many

Not in this language: fit_line_weighted, fit_line_york, fit_polynomial, fit_linear_model, fit_gls, line_predict, fit_parameters, work_len_normal, work_len_gls, fit_line_bces, line_chi2, line_ln_likelihood, line_scatter_at_chi2, fit_line_scatter, fit_line_scatter_ml, fit_line_bayes, line_bayes_work_len, ratio_interval, ratio_interval_of

Not in this language: write_uncertain, write_uncertain_f32, format_uncertain, format_uncertain_f32, parse_uncertain

Not in this language: weighted_mean, weighted_mean_scaled, weighted_mean_correlated, work_len_correlated, weights_of_mean, agrees_within, weighted_mean_of

The copybooks of COBOL bind none of the line fit, text and weighted mean functions above, so this page has no section for them. The section "Not offered yet" tells why.

Use a loop over the single-value calls. The fixed-size type `UncertainN` and single precision (`f32`) are not in this binding.

### `rm_uncertain_new`

**In plain words:** Makes a measured value from your best guess and its uncertainty. Use it for each input that you measured.

**Call:**

```cobol
CALL "rm_uncertain_new" USING
    BY VALUE NOMINAL
    BY VALUE STD-DEV
    BY REFERENCE OUT
    RETURNING RM-STATUS
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nominal` | `COMP-2` | any | the best guess | any finite or non-finite `COMP-2` |
| `std_dev` | `COMP-2` | same as `nominal` | the standard deviation | zero or more, not NaN |
| `out` | `USAGE POINTER` | - | receives the new handle | not null |

**Result:** A new handle in `out`. It is independent of all other handles. You own it.

**Errors:**

- `RM-UNCERTAIN-INVALID-STD-DEV` (1): `std_dev` is negative or NaN. Pass zero or a positive number.
- `RM-UNCERTAIN-VAR-ID-EXHAUSTED` (9): the library has no free input identity. Restart the program.
- `RM-UNCERTAIN-NULL-POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM-UNCERTAIN-PANIC` (6): the library caught a panic. Nothing was written. This is a fault in the library: report it.

**Method:** It stores the value and gives it a new identity with derivative 1.

### `rm_uncertain_exact`

**In plain words:** Makes a constant that has no uncertainty. Use it for a number that you know exactly, such as a conversion factor.

**Call:**

```cobol
CALL "rm_uncertain_exact" USING
    BY VALUE VALUE
    BY REFERENCE OUT
    RETURNING RM-STATUS
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `value` | `COMP-2` | any | the exact value | any `COMP-2` |
| `out` | `USAGE POINTER` | - | receives the new handle | not null |

**Result:** A new handle in `out` with standard deviation zero. You own it.

**Errors:**

- `RM-UNCERTAIN-NULL-POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM-UNCERTAIN-PANIC` (6): the library caught a panic. Nothing was written. This is a fault in the library: report it.

**Method:** It stores the value with no input identity, so every derivative is zero.

### `rm_uncertain_free`

**In plain words:** Gives back the memory of one handle.

**Call:**

```cobol
CALL "rm_uncertain_free" USING
    BY VALUE X
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `USAGE POINTER` | - | the handle to free | a handle that you own and have not freed, or null |

**Result:** Nothing. The function returns `void`.

**Errors:**

- It gives no status. Null does nothing. A caught panic is ignored. Do not free a handle twice, and do not use it after you free it.

**Method:** It drops the owned value, and the memory of its correlation data.

### `rm_uncertain_clone`

**In plain words:** Makes a second handle for the same value.

**Call:**

```cobol
CALL "rm_uncertain_clone" USING
    BY VALUE X
    BY REFERENCE OUT
    RETURNING RM-STATUS
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `USAGE POINTER` | - | the handle to copy | live, not null |
| `out` | `USAGE POINTER` | - | receives the copy | not null |

**Result:** A new handle in `out`. You own it. It keeps the correlations of `x`.

**Errors:**

- `RM-UNCERTAIN-NULL-POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM-UNCERTAIN-PANIC` (6): the library caught a panic. Nothing was written. This is a fault in the library: report it.

**Method:** It copies the value and its derivatives with the same input identities.

### `rm_uncertain_neg`

**In plain words:** Changes the sign of a value. Use it for the opposite of a measured value.

**Call:**

```cobol
CALL "rm_uncertain_neg" USING
    BY VALUE X
    BY REFERENCE OUT
    RETURNING RM-STATUS
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `USAGE POINTER` | any | the value | any value |
| `out` | `USAGE POINTER` | - | receives the result | not null |

**Result:** A new handle in `out` with the nominal value and the standard deviation of the result. You own it. Angles are in radians.

**Errors:**

- `RM-UNCERTAIN-NULL-POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM-UNCERTAIN-PANIC` (6): the library caught a panic. Nothing was written. This is a fault in the library: report it.

**Method:** It negates the nominal value and the derivatives, so the standard deviation stays the same.

### `rm_uncertain_exp`

**In plain words:** Finds e raised to the value. Use it when your formula has this step and the input is a measured value.

**Call:**

```cobol
CALL "rm_uncertain_exp" USING
    BY VALUE X
    BY REFERENCE OUT
    RETURNING RM-STATUS
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `USAGE POINTER` | any | the value | any value |
| `out` | `USAGE POINTER` | - | receives the result | not null |

**Result:** A new handle in `out` with the nominal value and the standard deviation of the result. You own it. Angles are in radians.

**Errors:**

- `RM-UNCERTAIN-NULL-POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM-UNCERTAIN-PANIC` (6): the library caught a panic. Nothing was written. This is a fault in the library: report it.

**Method:** It applies natural exponential to the nominal value. It multiplies the standard deviation by the absolute derivative of the function.

### `rm_uncertain_exp2`

**In plain words:** Finds 2 raised to the value. Use it when your formula has this step and the input is a measured value.

**Call:**

```cobol
CALL "rm_uncertain_exp2" USING
    BY VALUE X
    BY REFERENCE OUT
    RETURNING RM-STATUS
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `USAGE POINTER` | any | the value | any value |
| `out` | `USAGE POINTER` | - | receives the result | not null |

**Result:** A new handle in `out` with the nominal value and the standard deviation of the result. You own it. Angles are in radians.

**Errors:**

- `RM-UNCERTAIN-NULL-POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM-UNCERTAIN-PANIC` (6): the library caught a panic. Nothing was written. This is a fault in the library: report it.

**Method:** It applies base-two exponential to the nominal value. It multiplies the standard deviation by the absolute derivative of the function.

### `rm_uncertain_exp_m1`

**In plain words:** Finds e raised to the value, minus 1, exact for small values. Use it when your formula has this step and the input is a measured value.

**Call:**

```cobol
CALL "rm_uncertain_exp_m1" USING
    BY VALUE X
    BY REFERENCE OUT
    RETURNING RM-STATUS
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `USAGE POINTER` | any | the value | any value |
| `out` | `USAGE POINTER` | - | receives the result | not null |

**Result:** A new handle in `out` with the nominal value and the standard deviation of the result. You own it. Angles are in radians.

**Errors:**

- `RM-UNCERTAIN-NULL-POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM-UNCERTAIN-PANIC` (6): the library caught a panic. Nothing was written. This is a fault in the library: report it.

**Method:** It applies exp(x) minus one to the nominal value. It multiplies the standard deviation by the absolute derivative of the function.

### `rm_uncertain_ln`

**In plain words:** Finds the natural logarithm of the value. Use it when your formula has this step and the input is a measured value.

**Call:**

```cobol
CALL "rm_uncertain_ln" USING
    BY VALUE X
    BY REFERENCE OUT
    RETURNING RM-STATUS
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `USAGE POINTER` | any | the value | more than 0 (outside this range the result is NaN or infinite, with status 0) |
| `out` | `USAGE POINTER` | - | receives the result | not null |

**Result:** A new handle in `out` with the nominal value and the standard deviation of the result. You own it. Angles are in radians.

**Errors:**

- `RM-UNCERTAIN-NULL-POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM-UNCERTAIN-PANIC` (6): the library caught a panic. Nothing was written. This is a fault in the library: report it.

**Method:** It applies natural logarithm to the nominal value. It multiplies the standard deviation by the absolute derivative of the function.

### `rm_uncertain_ln_1p`

**In plain words:** Finds the natural logarithm of 1 plus the value, exact for small values. Use it when your formula has this step and the input is a measured value.

**Call:**

```cobol
CALL "rm_uncertain_ln_1p" USING
    BY VALUE X
    BY REFERENCE OUT
    RETURNING RM-STATUS
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `USAGE POINTER` | any | the value | more than -1 (outside this range the result is NaN or infinite, with status 0) |
| `out` | `USAGE POINTER` | - | receives the result | not null |

**Result:** A new handle in `out` with the nominal value and the standard deviation of the result. You own it. Angles are in radians.

**Errors:**

- `RM-UNCERTAIN-NULL-POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM-UNCERTAIN-PANIC` (6): the library caught a panic. Nothing was written. This is a fault in the library: report it.

**Method:** It applies natural log of one plus x to the nominal value. It multiplies the standard deviation by the absolute derivative of the function.

### `rm_uncertain_log10`

**In plain words:** Finds the logarithm to base 10 of the value. Use it when your formula has this step and the input is a measured value.

**Call:**

```cobol
CALL "rm_uncertain_log10" USING
    BY VALUE X
    BY REFERENCE OUT
    RETURNING RM-STATUS
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `USAGE POINTER` | any | the value | more than 0 (outside this range the result is NaN or infinite, with status 0) |
| `out` | `USAGE POINTER` | - | receives the result | not null |

**Result:** A new handle in `out` with the nominal value and the standard deviation of the result. You own it. Angles are in radians.

**Errors:**

- `RM-UNCERTAIN-NULL-POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM-UNCERTAIN-PANIC` (6): the library caught a panic. Nothing was written. This is a fault in the library: report it.

**Method:** It applies base-ten logarithm to the nominal value. It multiplies the standard deviation by the absolute derivative of the function.

### `rm_uncertain_log2`

**In plain words:** Finds the logarithm to base 2 of the value. Use it when your formula has this step and the input is a measured value.

**Call:**

```cobol
CALL "rm_uncertain_log2" USING
    BY VALUE X
    BY REFERENCE OUT
    RETURNING RM-STATUS
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `USAGE POINTER` | any | the value | more than 0 (outside this range the result is NaN or infinite, with status 0) |
| `out` | `USAGE POINTER` | - | receives the result | not null |

**Result:** A new handle in `out` with the nominal value and the standard deviation of the result. You own it. Angles are in radians.

**Errors:**

- `RM-UNCERTAIN-NULL-POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM-UNCERTAIN-PANIC` (6): the library caught a panic. Nothing was written. This is a fault in the library: report it.

**Method:** It applies base-two logarithm to the nominal value. It multiplies the standard deviation by the absolute derivative of the function.

### `rm_uncertain_sqrt`

**In plain words:** Finds the square root of the value. Use it when your formula has this step and the input is a measured value.

**Call:**

```cobol
CALL "rm_uncertain_sqrt" USING
    BY VALUE X
    BY REFERENCE OUT
    RETURNING RM-STATUS
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `USAGE POINTER` | any | the value | 0 or more (outside this range the result is NaN or infinite, with status 0) |
| `out` | `USAGE POINTER` | - | receives the result | not null |

**Result:** A new handle in `out` with the nominal value and the standard deviation of the result. You own it. Angles are in radians.

**Errors:**

- `RM-UNCERTAIN-NULL-POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM-UNCERTAIN-PANIC` (6): the library caught a panic. Nothing was written. This is a fault in the library: report it.

**Method:** It applies square root to the nominal value. It multiplies the standard deviation by the absolute derivative of the function.

### `rm_uncertain_cbrt`

**In plain words:** Finds the cube root of the value. Use it when your formula has this step and the input is a measured value.

**Call:**

```cobol
CALL "rm_uncertain_cbrt" USING
    BY VALUE X
    BY REFERENCE OUT
    RETURNING RM-STATUS
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `USAGE POINTER` | any | the value | any value |
| `out` | `USAGE POINTER` | - | receives the result | not null |

**Result:** A new handle in `out` with the nominal value and the standard deviation of the result. You own it. Angles are in radians.

**Errors:**

- `RM-UNCERTAIN-NULL-POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM-UNCERTAIN-PANIC` (6): the library caught a panic. Nothing was written. This is a fault in the library: report it.

**Method:** It applies cube root to the nominal value. It multiplies the standard deviation by the absolute derivative of the function.

### `rm_uncertain_sin`

**In plain words:** Finds the sine of an angle. Use it when your formula has this step and the input is a measured value.

**Call:**

```cobol
CALL "rm_uncertain_sin" USING
    BY VALUE X
    BY REFERENCE OUT
    RETURNING RM-STATUS
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `USAGE POINTER` | radians | the value | any value |
| `out` | `USAGE POINTER` | - | receives the result | not null |

**Result:** A new handle in `out` with the nominal value and the standard deviation of the result. You own it. Angles are in radians.

**Errors:**

- `RM-UNCERTAIN-NULL-POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM-UNCERTAIN-PANIC` (6): the library caught a panic. Nothing was written. This is a fault in the library: report it.

**Method:** It applies sine to the nominal value. It multiplies the standard deviation by the absolute derivative of the function.

### `rm_uncertain_cos`

**In plain words:** Finds the cosine of an angle. Use it when your formula has this step and the input is a measured value.

**Call:**

```cobol
CALL "rm_uncertain_cos" USING
    BY VALUE X
    BY REFERENCE OUT
    RETURNING RM-STATUS
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `USAGE POINTER` | radians | the value | any value |
| `out` | `USAGE POINTER` | - | receives the result | not null |

**Result:** A new handle in `out` with the nominal value and the standard deviation of the result. You own it. Angles are in radians.

**Errors:**

- `RM-UNCERTAIN-NULL-POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM-UNCERTAIN-PANIC` (6): the library caught a panic. Nothing was written. This is a fault in the library: report it.

**Method:** It applies cosine to the nominal value. It multiplies the standard deviation by the absolute derivative of the function.

### `rm_uncertain_tan`

**In plain words:** Finds the tangent of an angle. Use it when your formula has this step and the input is a measured value.

**Call:**

```cobol
CALL "rm_uncertain_tan" USING
    BY VALUE X
    BY REFERENCE OUT
    RETURNING RM-STATUS
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `USAGE POINTER` | radians | the value | any value |
| `out` | `USAGE POINTER` | - | receives the result | not null |

**Result:** A new handle in `out` with the nominal value and the standard deviation of the result. You own it. Angles are in radians.

**Errors:**

- `RM-UNCERTAIN-NULL-POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM-UNCERTAIN-PANIC` (6): the library caught a panic. Nothing was written. This is a fault in the library: report it.

**Method:** It applies tangent to the nominal value. It multiplies the standard deviation by the absolute derivative of the function.

### `rm_uncertain_asin`

**In plain words:** Finds the angle whose sine is the value. Use it when your formula has this step and the input is a measured value.

**Call:**

```cobol
CALL "rm_uncertain_asin" USING
    BY VALUE X
    BY REFERENCE OUT
    RETURNING RM-STATUS
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `USAGE POINTER` | any | the value | -1 to 1 (outside this range the result is NaN or infinite, with status 0) |
| `out` | `USAGE POINTER` | - | receives the result | not null |

**Result:** A new handle in `out` with the nominal value and the standard deviation of the result. You own it. Angles are in radians.

**Errors:**

- `RM-UNCERTAIN-NULL-POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM-UNCERTAIN-PANIC` (6): the library caught a panic. Nothing was written. This is a fault in the library: report it.

**Method:** It applies inverse sine to the nominal value. It multiplies the standard deviation by the absolute derivative of the function.

### `rm_uncertain_acos`

**In plain words:** Finds the angle whose cosine is the value. Use it when your formula has this step and the input is a measured value.

**Call:**

```cobol
CALL "rm_uncertain_acos" USING
    BY VALUE X
    BY REFERENCE OUT
    RETURNING RM-STATUS
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `USAGE POINTER` | any | the value | -1 to 1 (outside this range the result is NaN or infinite, with status 0) |
| `out` | `USAGE POINTER` | - | receives the result | not null |

**Result:** A new handle in `out` with the nominal value and the standard deviation of the result. You own it. Angles are in radians.

**Errors:**

- `RM-UNCERTAIN-NULL-POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM-UNCERTAIN-PANIC` (6): the library caught a panic. Nothing was written. This is a fault in the library: report it.

**Method:** It applies inverse cosine to the nominal value. It multiplies the standard deviation by the absolute derivative of the function.

### `rm_uncertain_atan`

**In plain words:** Finds the angle whose tangent is the value. Use it when your formula has this step and the input is a measured value.

**Call:**

```cobol
CALL "rm_uncertain_atan" USING
    BY VALUE X
    BY REFERENCE OUT
    RETURNING RM-STATUS
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `USAGE POINTER` | any | the value | any value |
| `out` | `USAGE POINTER` | - | receives the result | not null |

**Result:** A new handle in `out` with the nominal value and the standard deviation of the result. You own it. Angles are in radians.

**Errors:**

- `RM-UNCERTAIN-NULL-POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM-UNCERTAIN-PANIC` (6): the library caught a panic. Nothing was written. This is a fault in the library: report it.

**Method:** It applies inverse tangent to the nominal value. It multiplies the standard deviation by the absolute derivative of the function.

### `rm_uncertain_sinh`

**In plain words:** Finds the hyperbolic sine of the value. Use it when your formula has this step and the input is a measured value.

**Call:**

```cobol
CALL "rm_uncertain_sinh" USING
    BY VALUE X
    BY REFERENCE OUT
    RETURNING RM-STATUS
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `USAGE POINTER` | any | the value | any value |
| `out` | `USAGE POINTER` | - | receives the result | not null |

**Result:** A new handle in `out` with the nominal value and the standard deviation of the result. You own it. Angles are in radians.

**Errors:**

- `RM-UNCERTAIN-NULL-POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM-UNCERTAIN-PANIC` (6): the library caught a panic. Nothing was written. This is a fault in the library: report it.

**Method:** It applies hyperbolic sine to the nominal value. It multiplies the standard deviation by the absolute derivative of the function.

### `rm_uncertain_cosh`

**In plain words:** Finds the hyperbolic cosine of the value. Use it when your formula has this step and the input is a measured value.

**Call:**

```cobol
CALL "rm_uncertain_cosh" USING
    BY VALUE X
    BY REFERENCE OUT
    RETURNING RM-STATUS
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `USAGE POINTER` | any | the value | any value |
| `out` | `USAGE POINTER` | - | receives the result | not null |

**Result:** A new handle in `out` with the nominal value and the standard deviation of the result. You own it. Angles are in radians.

**Errors:**

- `RM-UNCERTAIN-NULL-POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM-UNCERTAIN-PANIC` (6): the library caught a panic. Nothing was written. This is a fault in the library: report it.

**Method:** It applies hyperbolic cosine to the nominal value. It multiplies the standard deviation by the absolute derivative of the function.

### `rm_uncertain_tanh`

**In plain words:** Finds the hyperbolic tangent of the value. Use it when your formula has this step and the input is a measured value.

**Call:**

```cobol
CALL "rm_uncertain_tanh" USING
    BY VALUE X
    BY REFERENCE OUT
    RETURNING RM-STATUS
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `USAGE POINTER` | any | the value | any value |
| `out` | `USAGE POINTER` | - | receives the result | not null |

**Result:** A new handle in `out` with the nominal value and the standard deviation of the result. You own it. Angles are in radians.

**Errors:**

- `RM-UNCERTAIN-NULL-POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM-UNCERTAIN-PANIC` (6): the library caught a panic. Nothing was written. This is a fault in the library: report it.

**Method:** It applies hyperbolic tangent to the nominal value. It multiplies the standard deviation by the absolute derivative of the function.

### `rm_uncertain_asinh`

**In plain words:** Finds the inverse hyperbolic sine of the value. Use it when your formula has this step and the input is a measured value.

**Call:**

```cobol
CALL "rm_uncertain_asinh" USING
    BY VALUE X
    BY REFERENCE OUT
    RETURNING RM-STATUS
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `USAGE POINTER` | any | the value | any value |
| `out` | `USAGE POINTER` | - | receives the result | not null |

**Result:** A new handle in `out` with the nominal value and the standard deviation of the result. You own it. Angles are in radians.

**Errors:**

- `RM-UNCERTAIN-NULL-POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM-UNCERTAIN-PANIC` (6): the library caught a panic. Nothing was written. This is a fault in the library: report it.

**Method:** It applies inverse hyperbolic sine to the nominal value. It multiplies the standard deviation by the absolute derivative of the function.

### `rm_uncertain_acosh`

**In plain words:** Finds the inverse hyperbolic cosine of the value. Use it when your formula has this step and the input is a measured value.

**Call:**

```cobol
CALL "rm_uncertain_acosh" USING
    BY VALUE X
    BY REFERENCE OUT
    RETURNING RM-STATUS
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `USAGE POINTER` | any | the value | 1 or more (outside this range the result is NaN or infinite, with status 0) |
| `out` | `USAGE POINTER` | - | receives the result | not null |

**Result:** A new handle in `out` with the nominal value and the standard deviation of the result. You own it. Angles are in radians.

**Errors:**

- `RM-UNCERTAIN-NULL-POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM-UNCERTAIN-PANIC` (6): the library caught a panic. Nothing was written. This is a fault in the library: report it.

**Method:** It applies inverse hyperbolic cosine to the nominal value. It multiplies the standard deviation by the absolute derivative of the function.

### `rm_uncertain_atanh`

**In plain words:** Finds the inverse hyperbolic tangent of the value. Use it when your formula has this step and the input is a measured value.

**Call:**

```cobol
CALL "rm_uncertain_atanh" USING
    BY VALUE X
    BY REFERENCE OUT
    RETURNING RM-STATUS
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `USAGE POINTER` | any | the value | more than -1 and less than 1 (outside this range the result is NaN or infinite, with status 0) |
| `out` | `USAGE POINTER` | - | receives the result | not null |

**Result:** A new handle in `out` with the nominal value and the standard deviation of the result. You own it. Angles are in radians.

**Errors:**

- `RM-UNCERTAIN-NULL-POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM-UNCERTAIN-PANIC` (6): the library caught a panic. Nothing was written. This is a fault in the library: report it.

**Method:** It applies inverse hyperbolic tangent to the nominal value. It multiplies the standard deviation by the absolute derivative of the function.

### `rm_uncertain_abs`

**In plain words:** Gives the size of a value and drops its sign. Use it when only the distance from zero matters.

**Call:**

```cobol
CALL "rm_uncertain_abs" USING
    BY VALUE X
    BY REFERENCE OUT
    RETURNING RM-STATUS
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `USAGE POINTER` | any | the value | any value |
| `out` | `USAGE POINTER` | - | receives the result | not null |

**Result:** A new handle in `out` with the nominal value and the standard deviation of the result. You own it. Angles are in radians.

**Errors:**

- `RM-UNCERTAIN-NULL-POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM-UNCERTAIN-PANIC` (6): the library caught a panic. Nothing was written. This is a fault in the library: report it.

**Method:** It applies absolute value to the nominal value. It multiplies the standard deviation by the absolute derivative of the function.

### `rm_uncertain_erf`

**In plain words:** Finds the error function, which gives the chance that a normal measurement falls within a range. Use it when your formula has this step and the input is a measured value.

**Call:**

```cobol
CALL "rm_uncertain_erf" USING
    BY VALUE X
    BY REFERENCE OUT
    RETURNING RM-STATUS
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `USAGE POINTER` | any | the value | any value |
| `out` | `USAGE POINTER` | - | receives the result | not null |

**Result:** A new handle in `out` with the nominal value and the standard deviation of the result. You own it. Angles are in radians.

**Errors:**

- `RM-UNCERTAIN-NULL-POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM-UNCERTAIN-PANIC` (6): the library caught a panic. Nothing was written. This is a fault in the library: report it.

**Method:** It applies error function to the nominal value. It multiplies the standard deviation by the absolute derivative of the function.

### `rm_uncertain_erfc`

**In plain words:** Finds the complementary error function, which is one minus the error function. Use it when your formula has this step and the input is a measured value.

**Call:**

```cobol
CALL "rm_uncertain_erfc" USING
    BY VALUE X
    BY REFERENCE OUT
    RETURNING RM-STATUS
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `USAGE POINTER` | any | the value | any value |
| `out` | `USAGE POINTER` | - | receives the result | not null |

**Result:** A new handle in `out` with the nominal value and the standard deviation of the result. You own it. Angles are in radians.

**Errors:**

- `RM-UNCERTAIN-NULL-POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM-UNCERTAIN-PANIC` (6): the library caught a panic. Nothing was written. This is a fault in the library: report it.

**Method:** It applies complementary error function to the nominal value. It multiplies the standard deviation by the absolute derivative of the function.

### `rm_uncertain_gamma`

**In plain words:** Finds the gamma function, which extends the factorial to real numbers. Use it when your formula has this step and the input is a measured value.

**Call:**

```cobol
CALL "rm_uncertain_gamma" USING
    BY VALUE X
    BY REFERENCE OUT
    RETURNING RM-STATUS
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `USAGE POINTER` | any | the value | not 0 or a negative whole number (outside this range the result is NaN or infinite, with status 0) |
| `out` | `USAGE POINTER` | - | receives the result | not null |

**Result:** A new handle in `out` with the nominal value and the standard deviation of the result. You own it. Angles are in radians.

**Errors:**

- `RM-UNCERTAIN-NULL-POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM-UNCERTAIN-PANIC` (6): the library caught a panic. Nothing was written. This is a fault in the library: report it.

**Method:** It applies gamma function to the nominal value. It multiplies the standard deviation by the absolute derivative of the function.

### `rm_uncertain_add`

**In plain words:** Adds two values. Use it to add two measured values.

**Call:**

```cobol
CALL "rm_uncertain_add" USING
    BY VALUE A
    BY VALUE B
    BY REFERENCE OUT
    RETURNING RM-STATUS
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `USAGE POINTER` | any | the first value | live, not null |
| `b` | `USAGE POINTER` | same as `a` | the second value | any value |
| `out` | `USAGE POINTER` | - | receives the result | not null |

**Result:** A new handle in `out`. You own it. It keeps the correlation of `a` and `b`.

**Errors:**

- `RM-UNCERTAIN-NULL-POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM-UNCERTAIN-PANIC` (6): the library caught a panic. Nothing was written. This is a fault in the library: report it.

**Method:** It adds the nominal values and the derivatives. Shared inputs cancel or add as the derivatives say.

### `rm_uncertain_sub`

**In plain words:** Subtracts b from a. Use it to find a difference of two measured values.

**Call:**

```cobol
CALL "rm_uncertain_sub" USING
    BY VALUE A
    BY VALUE B
    BY REFERENCE OUT
    RETURNING RM-STATUS
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `USAGE POINTER` | any | the first value | live, not null |
| `b` | `USAGE POINTER` | same as `a` | the second value | any value |
| `out` | `USAGE POINTER` | - | receives the result | not null |

**Result:** A new handle in `out`. You own it. It keeps the correlation of `a` and `b`.

**Errors:**

- `RM-UNCERTAIN-NULL-POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM-UNCERTAIN-PANIC` (6): the library caught a panic. Nothing was written. This is a fault in the library: report it.

**Method:** It subtracts the nominal values and the derivatives.

### `rm_uncertain_mul`

**In plain words:** Multiplies two values. Use it for an area or a product of measured values.

**Call:**

```cobol
CALL "rm_uncertain_mul" USING
    BY VALUE A
    BY VALUE B
    BY REFERENCE OUT
    RETURNING RM-STATUS
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `USAGE POINTER` | any | the first value | live, not null |
| `b` | `USAGE POINTER` | same as `a` | the second value | any value |
| `out` | `USAGE POINTER` | - | receives the result | not null |

**Result:** A new handle in `out`. You own it. It keeps the correlation of `a` and `b`.

**Errors:**

- `RM-UNCERTAIN-NULL-POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM-UNCERTAIN-PANIC` (6): the library caught a panic. Nothing was written. This is a fault in the library: report it.

**Method:** It uses the product rule: the derivative is a times the derivative of b plus b times the derivative of a.

### `rm_uncertain_div`

**In plain words:** Divides a by b. Use it for a ratio of measured values.

**Call:**

```cobol
CALL "rm_uncertain_div" USING
    BY VALUE A
    BY VALUE B
    BY REFERENCE OUT
    RETURNING RM-STATUS
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `USAGE POINTER` | any | the first value | live, not null |
| `b` | `USAGE POINTER` | same as `a` | the second value | not zero for a finite result |
| `out` | `USAGE POINTER` | - | receives the result | not null |

**Result:** A new handle in `out`. You own it. It keeps the correlation of `a` and `b`.

**Errors:**

- `RM-UNCERTAIN-NULL-POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM-UNCERTAIN-PANIC` (6): the library caught a panic. Nothing was written. This is a fault in the library: report it.

**Method:** It uses the quotient rule. The nominal value of b should not be zero (the result is then NaN or infinite, with status 0).

### `rm_uncertain_pow`

**In plain words:** Raises one uncertain value to the power of another uncertain value. Use it when the exponent is also measured.

**Call:**

```cobol
CALL "rm_uncertain_pow" USING
    BY VALUE A
    BY VALUE B
    BY REFERENCE OUT
    RETURNING RM-STATUS
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `USAGE POINTER` | any | the first value | live, not null |
| `b` | `USAGE POINTER` | no unit | the second value | uses `a` more than 0 for a real result |
| `out` | `USAGE POINTER` | - | receives the result | not null |

**Result:** A new handle in `out`. You own it. It keeps the correlation of `a` and `b`.

**Errors:**

- `RM-UNCERTAIN-NULL-POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM-UNCERTAIN-PANIC` (6): the library caught a panic. Nothing was written. This is a fault in the library: report it.

**Method:** It uses the derivatives of a to the power b with respect to a and b.

### `rm_uncertain_atan2`

**In plain words:** Finds the angle of a point from its two coordinates. Use it for the direction of a vector with measured parts.

**Call:**

```cobol
CALL "rm_uncertain_atan2" USING
    BY VALUE A
    BY VALUE B
    BY REFERENCE OUT
    RETURNING RM-STATUS
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `USAGE POINTER` | any | the first value | live, not null |
| `b` | `USAGE POINTER` | same as `a` | the second value | not both zero |
| `out` | `USAGE POINTER` | - | receives the result | not null |

**Result:** A new handle in `out`. You own it. It keeps the correlation of `a` and `b`.

**Errors:**

- `RM-UNCERTAIN-NULL-POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM-UNCERTAIN-PANIC` (6): the library caught a panic. Nothing was written. This is a fault in the library: report it.

**Method:** It uses the partial derivatives of the two-argument arc tangent. `a` is the y coordinate and `b` is the x coordinate. The result is in radians.

### `rm_uncertain_hypot`

**In plain words:** Finds the length of the long side of a right triangle from the two short sides. Use it for the distance between two points.

**Call:**

```cobol
CALL "rm_uncertain_hypot" USING
    BY VALUE A
    BY VALUE B
    BY REFERENCE OUT
    RETURNING RM-STATUS
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `USAGE POINTER` | any | the first value | live, not null |
| `b` | `USAGE POINTER` | same as `a` | the second value | any value |
| `out` | `USAGE POINTER` | - | receives the result | not null |

**Result:** A new handle in `out`. You own it. It keeps the correlation of `a` and `b`.

**Errors:**

- `RM-UNCERTAIN-NULL-POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM-UNCERTAIN-PANIC` (6): the library caught a panic. Nothing was written. This is a fault in the library: report it.

**Method:** It uses the partial derivatives of the square root of the sum of squares.

### `rm_uncertain_log`

**In plain words:** Takes the logarithm of a value to a base that you choose. Use it to find how many times you multiply the base to reach the value.

**Call:**

```cobol
CALL "rm_uncertain_log" USING
    BY VALUE X
    BY VALUE BASE
    BY REFERENCE OUT
    RETURNING RM-STATUS
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `USAGE POINTER` | any | the value | live, not null |
| `base` | `COMP-2` | no unit | the base | more than 0 and not 1 (else NaN or infinite, with status 0) |
| `out` | `USAGE POINTER` | - | receives the result | not null |

**Result:** A new handle in `out`. You own it.

**Errors:**

- `RM-UNCERTAIN-NULL-POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM-UNCERTAIN-PANIC` (6): the library caught a panic. Nothing was written. This is a fault in the library: report it.

**Method:** It divides the natural logarithm of the value by the natural logarithm of the base.

### `rm_uncertain_powf`

**In plain words:** Raises a value to a fixed real power. Use it for roots or other powers of a measured value.

**Call:**

```cobol
CALL "rm_uncertain_powf" USING
    BY VALUE X
    BY VALUE EXPONENT
    BY REFERENCE OUT
    RETURNING RM-STATUS
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `USAGE POINTER` | any | the value | live, not null |
| `exponent` | `COMP-2` | no unit | the exponent | any `COMP-2` (a negative value with a non-whole exponent gives NaN) |
| `out` | `USAGE POINTER` | - | receives the result | not null |

**Result:** A new handle in `out`. You own it.

**Errors:**

- `RM-UNCERTAIN-NULL-POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM-UNCERTAIN-PANIC` (6): the library caught a panic. Nothing was written. This is a fault in the library: report it.

**Method:** It uses the derivative n times x to the power n-1.

### `rm_uncertain_powi`

**In plain words:** Raises a value to a whole-number power. Use it for squares and cubes of a measured value.

**Call:**

```cobol
CALL "rm_uncertain_powi" USING
    BY VALUE X
    BY VALUE EXPONENT
    BY REFERENCE OUT
    RETURNING RM-STATUS
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `USAGE POINTER` | any | the value | live, not null |
| `exponent` | `BINARY-LONG` | no unit | the exponent | any `BINARY-LONG` (zero to a negative power gives infinity) |
| `out` | `USAGE POINTER` | - | receives the result | not null |

**Result:** A new handle in `out`. You own it.

**Errors:**

- `RM-UNCERTAIN-NULL-POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM-UNCERTAIN-PANIC` (6): the library caught a panic. Nothing was written. This is a fault in the library: report it.

**Method:** It multiplies the standard deviation by the absolute value of n times x to the power n-1.

### `rm_uncertain_nominal`

**In plain words:** Tells you the best guess of a value. Use it when you want the plain number.

**Call:**

```cobol
CALL "rm_uncertain_nominal" USING
    BY VALUE X
    BY REFERENCE OUT
    RETURNING RM-STATUS
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `USAGE POINTER` | any | the value | live, not null |
| `out` | `COMP-2` | same as the value | nominal value | not null |

**Result:** The nominal value in `out`.

**Errors:**

- `RM-UNCERTAIN-NULL-POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM-UNCERTAIN-PANIC` (6): the library caught a panic. Nothing was written. This is a fault in the library: report it.

**Method:** It reads the stored nominal value.

### `rm_uncertain_std_dev`

**In plain words:** Tells you how uncertain a value is. Use it when you want the size of the spread.

**Call:**

```cobol
CALL "rm_uncertain_std_dev" USING
    BY VALUE X
    BY REFERENCE OUT
    RETURNING RM-STATUS
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `USAGE POINTER` | any | the value | live, not null |
| `out` | `COMP-2` | same as the value | standard deviation | not null |

**Result:** The standard deviation in `out`.

**Errors:**

- `RM-UNCERTAIN-NULL-POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM-UNCERTAIN-PANIC` (6): the library caught a panic. Nothing was written. This is a fault in the library: report it.

**Method:** It takes the square root of the variance.

### `rm_uncertain_variance`

**In plain words:** Tells you the spread of a value as a squared number. Use it when you add or compare spreads.

**Call:**

```cobol
CALL "rm_uncertain_variance" USING
    BY VALUE X
    BY REFERENCE OUT
    RETURNING RM-STATUS
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `USAGE POINTER` | any | the value | live, not null |
| `out` | `COMP-2` | unit of the value, squared | variance | not null |

**Result:** The variance in `out`.

**Errors:**

- `RM-UNCERTAIN-NULL-POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM-UNCERTAIN-PANIC` (6): the library caught a panic. Nothing was written. This is a fault in the library: report it.

**Method:** It sums, over the inputs, the squared derivative times the input variance.

### `rm_uncertain_derivative`

**In plain words:** Tells you which inputs a value depends on, and how strongly. Use it to find which input adds most to the uncertainty.

**Call:**

```cobol
CALL "rm_uncertain_derivative" USING
    BY VALUE VALUE
    BY VALUE INPUT
    BY REFERENCE OUT
    RETURNING RM-STATUS
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `value` | `USAGE POINTER` | any | the result to study | live, not null |
| `input` | `USAGE POINTER` | any | the input to differentiate by | must depend on exactly one independent input |
| `out` | `COMP-2` | unit of `value` per unit of `input` | receives the derivative | not null |

**Result:** The derivative of `value` with respect to `input`, in `out`.

**Errors:**

- `RM-UNCERTAIN-NOT-AN-INPUT` (10): `input` does not depend on exactly one independent input. Pass a handle from `rm_uncertain_new`.
- `RM-UNCERTAIN-NULL-POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM-UNCERTAIN-PANIC` (6): the library caught a panic. Nothing was written. This is a fault in the library: report it.

**Method:** It reads the stored derivative of `value` for the identity of `input`.

### `rm_uncertain_covariance`

**In plain words:** Tells you how much two results move together. Use it when you add or compare results that share an input.

**Call:**

```cobol
CALL "rm_uncertain_covariance" USING
    BY VALUE A
    BY VALUE B
    BY REFERENCE OUT
    RETURNING RM-STATUS
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `USAGE POINTER` | any | the first value | live, not null |
| `b` | `USAGE POINTER` | any | the second value | live, not null |
| `out` | `COMP-2` | unit of `a` times unit of `b` | receives the covariance | not null |

**Result:** The covariance in `out`.

**Errors:**

- `RM-UNCERTAIN-NULL-POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM-UNCERTAIN-PANIC` (6): the library caught a panic. Nothing was written. This is a fault in the library: report it.

**Method:** It sums, over the shared inputs, the two derivatives times the input variance.

### `rm_uncertain_correlation`

**In plain words:** Tells you how strongly two results move together, as a number from -1 to 1. Use it to see if two results are linked.

**Call:**

```cobol
CALL "rm_uncertain_correlation" USING
    BY VALUE A
    BY VALUE B
    BY REFERENCE OUT
    RETURNING RM-STATUS
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `USAGE POINTER` | any | the first value | live, not null |
| `b` | `USAGE POINTER` | any | the second value | live, not null |
| `out` | `COMP-2` | no unit | receives the correlation | not null |

**Result:** The correlation in `out`. It is NaN if either standard deviation is zero.

**Errors:**

- `RM-UNCERTAIN-NULL-POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM-UNCERTAIN-PANIC` (6): the library caught a panic. Nothing was written. This is a fault in the library: report it.

**Method:** It divides the covariance by the product of the two standard deviations.

### `rm_uncertain_covariance_matrix`

**In plain words:** Gives a table of how every pair in a list of results moves together. Use it to keep the full picture of a set of results.

**Call:**

```cobol
CALL "rm_uncertain_covariance_matrix" USING
    BY REFERENCE VALUES
    BY VALUE N
    BY REFERENCE OUT
    RETURNING RM-STATUS
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | table of `USAGE POINTER` | any | array of `n` handles | not null, no null element |
| `n` | `BINARY-C-LONG UNSIGNED` | count | number of handles | any; `n` too large gives status 2 |
| `out` | `COMP-2` | unit of row times unit of column | receives `n * n` numbers, row by row | room for `n * n` doubles, not null |

**Result:** The `n * n` covariance matrix in `out`, row-major.

**Errors:**

- `RM-UNCERTAIN-DIMENSION-MISMATCH` (2): `n * n` is too large. Use a smaller `n`.
- `RM-UNCERTAIN-NULL-POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output. A null element also gives this status.
- `RM-UNCERTAIN-PANIC` (6): the library caught a panic. Nothing was written. This is a fault in the library: report it.

**Method:** It finds the covariance of each pair.

### `rm_uncertain_correlated_values`

**In plain words:** Makes a set of measured values that you know move together. Use it when you have a covariance table from an earlier fit or measurement.

**Call:**

```cobol
CALL "rm_uncertain_correlated_values" USING
    BY REFERENCE NOMINALS
    BY REFERENCE COV
    BY VALUE N
    BY REFERENCE OUT
    RETURNING RM-STATUS
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nominals` | table of `COMP-2` | any | the `n` best guesses | not null |
| `cov` | table of `COMP-2` | unit products | `n * n` covariances, row by row | symmetric, finite, positive semidefinite, not null |
| `n` | `BINARY-C-LONG UNSIGNED` | count | number of values | any |
| `out` | `USAGE POINTER` | - | array of `n` slots for the new handles | not null |

**Result:** `n` new handles in `out[0]` to `out[n-1]`. You own each one and must free each one.

**Errors:**

- `RM-UNCERTAIN-DIMENSION-MISMATCH` (2): the sizes do not fit. Check `n`.
- `RM-UNCERTAIN-NON-FINITE-COVARIANCE` (3): an entry is NaN or infinite. Correct the matrix.
- `RM-UNCERTAIN-NOT-SYMMETRIC` (4): the matrix is not symmetric. Make `cov[i][j]` equal `cov[j][i]`.
- `RM-UNCERTAIN-NOT-POSITIVE-SEMIDEFINITE` (8): the matrix has a negative spread. Correct the matrix.
- `RM-UNCERTAIN-NULL-POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output. This includes `n == 0`.
- `RM-UNCERTAIN-PANIC` (6): the library caught a panic. Nothing was written. This is a fault in the library: report it.

**Method:** It splits the matrix with a Cholesky factorisation and builds each value from shared base inputs.

### `rm_uncertain_monte_carlo`

**You cannot use this function with a formula written in COBOL.** Your formula must give back a `double`, and a GnuCOBOL program can give back only a whole number. You can call it only with a formula written in C.

**In plain words:** Tries many random inputs through your formula. Use it to check that the quick method is good for your formula. The feature `mc` must be on.

**Call:**

```cobol
CALL "rm_uncertain_monte_carlo" USING
    BY REFERENCE INPUTS
    BY VALUE N
    BY VALUE F
    BY VALUE USER-DATA
    BY VALUE SAMPLES
    BY VALUE SEED
    BY REFERENCE OUT
    RETURNING RM-STATUS
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `inputs` | table of `USAGE POINTER` | any | array of `n` handles | not null, no null element |
| `n` | `BINARY-C-LONG UNSIGNED` | count | number of inputs | any |
| `f` | `USAGE PROGRAM-POINTER` | - | your formula: `double f(const double *x, size_t n, void *user_data)` | not null; must not unwind |
| `user_data` | `USAGE POINTER` | - | passed to `f`; the library never reads it | may be null |
| `samples` | `BINARY-C-LONG UNSIGNED` | count | number of calls to `f` | 0 gives NaN fields |
| `seed` | `BINARY-DOUBLE UNSIGNED` | - | start of the random series | any |
| `out` | `RM-UNCERTAIN-MC-RESULT` | - | receives `mean`, `std_dev`, `low`, `high`, `samples` | not null |

**Result:** A `RM-UNCERTAIN-MC-RESULT` in `out`: `mean`, `std_dev`, `low` (2.5 % quantile) and `high` (97.5 % quantile) as `COMP-2`, and `samples` as `BINARY-C-LONG UNSIGNED`.

**Errors:**

- `RM-UNCERTAIN-NULL-POINTER` (5): `inputs`, `f` or `out` is null, or an element is null. Pass valid pointers.
- `RM-UNCERTAIN-DIMENSION-MISMATCH` (2): `n` is too large. Use a smaller `n`.
- `RM-UNCERTAIN-PANIC` (6): the library caught a panic. Nothing was written. This is a fault in the library: report it.
- Zero `samples`, or a covariance that cannot be factored, gives NaN fields and status 0 without calling `f`.

**Method:** It draws `samples` points from the normal distribution of the inputs with a fixed generator, calls `f` for each, and reports the mean, the standard deviation and the 2.5 % and 97.5 % quantiles.

### `rm_uncertain_status_name`

**In plain words:** Turns a status code into a short word.

**Call:**

```cobol
CALL "rm_uncertain_status_name" USING
    BY VALUE STATUS
    RETURNING TEXT-POINTER
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `status` | `BINARY-LONG` | - | a status code | any; an unknown code gives `unknown` |

**Result:** A C text pointer text such as `ok` or `invalid_std_dev`. It is static and ends with NUL. Do not free it.

**Errors:**

- It gives no error.

**Method:** It looks the code up in a fixed table.

### `rm_uncertain_version`

**In plain words:** Tells the version of the library.

**Call:**

```cobol
CALL "rm_uncertain_version"
    RETURNING TEXT-POINTER
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| (none) | - | - | - | - |

**Result:** A C text pointer such as `0.1.1`. It is static and ends with NUL. Do not free it.

**Errors:**

- It gives no error.

**Method:** It returns the version text of the Rust core.

## Not offered yet: text forms and the weighted mean

The COBOL copybooks do not yet bind `rm_uncertain_format`, `rm_uncertain_parse` and the weighted mean functions of the C library. A COBOL call has no way to pass a variable-length UTF-8 buffer and an array of results without a new copybook and a generator run. A later task adds them.

## Errors

| Constant | Value | `rm_uncertain_status_name` | Cause and what to correct |
|---|---:|---|---|
| `RM-UNCERTAIN-OK` | 0 | `ok` | Success |
| `RM-UNCERTAIN-INVALID-STD-DEV` | 1 | `invalid_std_dev` | Negative or NaN standard deviation. Give zero or more. |
| `RM-UNCERTAIN-DIMENSION-MISMATCH` | 2 | `dimension_mismatch` | Covariance dimensions differ or are too large. Fix `n`. |
| `RM-UNCERTAIN-NON-FINITE-COVARIANCE` | 3 | `non_finite_covariance` | Nonfinite covariance entry. Fix the entry. |
| `RM-UNCERTAIN-NOT-SYMMETRIC` | 4 | `not_symmetric` | Asymmetric covariance matrix. Make it symmetric. |
| `RM-UNCERTAIN-NULL-POINTER` | 5 | `null_pointer` | Null input or output pointer. Pass a valid pointer. |
| `RM-UNCERTAIN-PANIC` | 6 | `panic` | A panic was caught. Report it as a fault. |
| `RM-UNCERTAIN-UNKNOWN-ERROR` | 7 | `unknown_error` | Unrecognized core error. Report it. |
| `RM-UNCERTAIN-NOT-POSITIVE-SEMIDEFINITE` | 8 | `not_positive_semidefinite` | Indefinite covariance matrix. Correct it. |
| `RM-UNCERTAIN-VAR-ID-EXHAUSTED` | 9 | `var_id_exhausted` | Independent input identities exhausted. Restart the program. |
| `RM-UNCERTAIN-NOT-AN-INPUT` | 10 | `not an input` | Value does not depend on exactly one independent input. |

`rm_uncertain_free` gives no status. A failed memory allocation stops the process, and no code can catch that.

## Release notes

Newest first. The [full CHANGELOG.md](https://github.com/ricemath/ricemath-uncertain/blob/main/CHANGELOG.md) lists all changes.

- Unreleased: first version of the COBOL copybooks and example.
- The Rust core under it is version 0.1.1 (2026-12-08): first-order propagation with full correlation tracking, and the math functions of one and two values.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-uncertain/issues).

Source folder: https://github.com/ricemath/ricemath-uncertain/tree/main/cobol

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-uncertain/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-uncertain/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

