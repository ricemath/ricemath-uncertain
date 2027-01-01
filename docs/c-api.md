# ricemath-uncertain, for C

**Languages:** [Rust](https://github.com/ricemath/ricemath-uncertain/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-uncertain/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-uncertain/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-uncertain/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-uncertain/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-uncertain/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-uncertain/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-uncertain/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-uncertain/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-uncertain/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-uncertain/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-uncertain/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-uncertain/blob/main/cobol/README.md)

`ricemath-uncertain` finds how big the error in an answer is, when the inputs are measured values with small errors. Each number has a best guess and an uncertainty. The library follows the uncertainty through each step of your formula. For example, a room is 4.00 m long, with an error of 0.02 m, and 3.00 m wide, with an error of 0.01 m. The floor area is 12.00 square metres, and the area is uncertain by about 0.07 square metres. The library keeps track of inputs that you use twice, so the answer stays correct. The C library is a thin layer over the Rust crate. It has no formula of its own. The header `capi/include/ricemath_uncertain.h` is C99. The header also works in C++.

## Install

Build the C library from a checkout of this repository, with Rust 1.85 or later and a C compiler.

```sh
git clone https://github.com/ricemath/ricemath-uncertain
cd ricemath-uncertain
cargo build --release -p ricemath-uncertain-capi
```

- Output: the static library `target/release/libricemath_uncertain_capi.a` and the shared library `target/release/libricemath_uncertain_capi.so`.
- The shared library names itself `libricemath_uncertain_capi.so` (Linux) or `@rpath/libricemath_uncertain_capi.dylib` (macOS), so a program finds it through an rpath or a standard folder, not through the build folder.
- Platform: the steps here are for Linux. The same library is tested on macOS, Windows and Linux on ARM.
- Language: C99 or C++11 and later.
- Import line: `#include "ricemath_uncertain.h"`, with `-I capi/include`.

Compile and link a program with the static library:

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_uncertain_capi.a -ldl -lpthread -lm -o prog
./prog
```

Or link with the shared library and give the loader its directory at run time:

```sh
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_uncertain_capi -o prog
LD_LIBRARY_PATH=target/release ./prog
```

## Quick start

This program finds the area of a room from two measured sides. It gets a result:

<!-- program -->
```c
#include <stdio.h>
#include "ricemath_uncertain.h"

int main(void) {
    rm_uncertain *length, *width, *area;
    double nominal, std_dev;
    if (rm_uncertain_new(4.00, 0.02, &length) != RM_UNCERTAIN_OK) return 1;
    if (rm_uncertain_new(3.00, 0.01, &width) != RM_UNCERTAIN_OK) return 1;
    if (rm_uncertain_mul(length, width, &area) != RM_UNCERTAIN_OK) return 1;
    rm_uncertain_nominal(area, &nominal);
    rm_uncertain_std_dev(area, &std_dev);
    printf("area: %g +/- %g\n", nominal, std_dev);
    rm_uncertain_free(length);
    rm_uncertain_free(width);
    rm_uncertain_free(area);
    return 0;
}
```

Printed result:

```text
area: 12 +/- 0.072111
```

This program shows an error. A standard deviation cannot be negative:

<!-- program -->
```c
#include <stdio.h>
#include "ricemath_uncertain.h"

int main(void) {
    rm_uncertain *x = NULL;
    int32_t status = rm_uncertain_new(1.0, -0.5, &x);
    if (status != RM_UNCERTAIN_OK) {
        printf("status: %d %s\n", (int)status, rm_uncertain_status_name(status));
        return 0;
    }
    rm_uncertain_free(x);
    return 0;
}
```

Printed result:

```text
status: 1 invalid_std_dev
```

The program `capi/examples/example.c` makes correlated inputs and prints four results and a correlation. Compile it with either command above, and replace `prog.c` with `capi/examples/example.c`. Both forms give this output:

<!-- expected output of capi/examples/example.c -->
```text
x * y: 6 1.47309198626562
x / y: 1.5 0.213600093632938
x - x: 0 0
sin(x): 0.141120008059867 0.395996998640178
correlation: -0.13506960331637
status: 1 invalid_std_dev
```

## Functions

Names follow `rm_uncertain_<name>`, and the header lists every call. This section tells how a handle works. Then it gives one section for each function.

- A handle is an opaque `rm_uncertain *`. It holds a value and its correlation data. The caller owns every handle that a call returns.
- Free each returned handle exactly once with `rm_uncertain_free`. Do not use a freed handle.
- Most calls return an `int32_t` status and write their result through the last argument. Check the status before you use the result.
- A call writes its outputs only on success. An error or a caught panic leaves every output unchanged.
- A null input or output pointer gives status 5. The one exception is `rm_uncertain_free(NULL)`, which does nothing. A non-null pointer must be valid: the library cannot check it.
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
| [`rm_uncertain_ratio_interval`](#rm_uncertain_ratio_interval) | Honest limits of a ratio of two measured numbers. |
| [`rm_uncertain_ratio_interval_of`](#rm_uncertain_ratio_interval_of) | The same for two values that share inputs. |
| [`rm_uncertain_covariance_matrix`](#rm_uncertain_covariance_matrix) |  |
| [`rm_uncertain_correlated_values`](#rm_uncertain_correlated_values) | Writes the row-major n*n covariance matrix of n values to out. |
| [`rm_uncertain_monte_carlo`](#rm_uncertain_monte_carlo) |  |
| [`rm_uncertain_status_name`](#rm_uncertain_status_name) | Status text, or "unknown". |
| [`rm_uncertain_version`](#rm_uncertain_version) | Core version text. |

Not in this language: add_batch, sub_batch, mul_batch, div_batch, covariance_batch, variance_batch, batch_kernel

Use a loop over the single-value calls. A fraction such as 1/3 has no special input in C: divide two exact numbers (`rm_uncertain_exact` for each, then `rm_uncertain_div`). The fixed-size type `UncertainN` and single precision (`f32`) are not in the C library.

### `rm_uncertain_new`

**In plain words:** Makes a measured value from your best guess and its uncertainty. Use it for each input that you measured.

**Call:**

```c
int32_t rm_uncertain_new(double nominal, double std_dev, rm_uncertain **out);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nominal` | `double` | any | the best guess | any finite or non-finite `double` |
| `std_dev` | `double` | same as `nominal` | the standard deviation | zero or more, not NaN |
| `out` | `rm_uncertain **` | - | receives the new handle | not null |

**Result:** A new handle in `*out`. It is independent of all other handles. You own it.

**Errors:**

- `RM_UNCERTAIN_INVALID_STD_DEV` (1): `std_dev` is negative or NaN. Pass zero or a positive number.
- `RM_UNCERTAIN_VAR_ID_EXHAUSTED` (9): the library has no free input identity. Restart the program.
- `RM_UNCERTAIN_NULL_POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM_UNCERTAIN_PANIC` (6): the library caught a Rust panic. Nothing was written. This is a fault in the library: report it.

**Example:**

<!-- example -->
```c
rm_uncertain *y;
rm_uncertain_new(10.0, 0.5, &y);
double v, s;
rm_uncertain_nominal(y, &v);
rm_uncertain_std_dev(y, &s);
printf("%g %g\n", v, s);
rm_uncertain_free(y);
```

Printed result:

```text
10 0.5
```

**Method:** It stores the value and gives it a new identity with derivative 1.

### `rm_uncertain_exact_i64`

**In plain words:** Makes a constant from a whole number. The number goes in exactly, or the call fails; it is never rounded.

**Call:**

```c
int32_t rm_uncertain_exact_i64(int64_t value, rm_uncertain **out);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `value` | `int64_t` | any | the whole number | exact in a `double`: 2^53 is accepted, 2^53 + 1 is refused |
| `out` | `rm_uncertain **` | - | receives the new handle | not null |

**Result:** A new handle in `*out` with standard deviation zero. You own it. `INT64_MIN` (-2^63) is accepted; `INT64_MAX` is refused.

**Errors:**

- `RM_UNCERTAIN_INEXACT_INTEGER` (33): a `double` cannot hold the number exactly. `*out` is unchanged.
- `RM_UNCERTAIN_NULL_POINTER` (5): the output pointer is null. Pass a writable output.
- `RM_UNCERTAIN_PANIC` (6): the library caught a Rust panic. Nothing was written. This is a fault in the library: report it.

### `rm_uncertain_exact`

**In plain words:** Makes a constant for a fixed-size calculation.

**Call:**

```c
int32_t rm_uncertain_exact(double value, rm_uncertain **out);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `value` | `double` | any | the exact value | any `double` |
| `out` | `rm_uncertain **` | - | receives the new handle | not null |

**Result:** A new handle in `*out` with standard deviation zero. You own it.

**Errors:**

- `RM_UNCERTAIN_NULL_POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM_UNCERTAIN_PANIC` (6): the library caught a Rust panic. Nothing was written. This is a fault in the library: report it.

**Example:**

<!-- example -->
```c
rm_uncertain *y;
rm_uncertain_exact(2.5, &y);
double v, s;
rm_uncertain_nominal(y, &v);
rm_uncertain_std_dev(y, &s);
printf("%g %g\n", v, s);
rm_uncertain_free(y);
```

Printed result:

```text
2.5 0
```

**Method:** It stores the value with no input identity, so every derivative is zero.

### `rm_uncertain_free`

**In plain words:** Gives back the memory of one handle.

**Call:**

```c
void rm_uncertain_free(rm_uncertain *x);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `rm_uncertain *` | - | the handle to free | a handle that you own and have not freed, or null |

**Result:** Nothing. The function returns `void`.

**Errors:**

- It gives no status. Null does nothing. A caught panic is ignored. Do not free a handle twice, and do not use it after you free it.

**Example:**

<!-- example -->
```c
rm_uncertain *x;
rm_uncertain_new(1.0, 0.1, &x);
rm_uncertain_free(x);
rm_uncertain_free(NULL);
printf("freed\n");
```

Printed result:

```text
freed
```

**Method:** It drops the owned value, and the memory of its correlation data.

### `rm_uncertain_clone`

**In plain words:** Makes a second handle for the same value.

**Call:**

```c
int32_t rm_uncertain_clone(const rm_uncertain *x, rm_uncertain **out);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const rm_uncertain *` | - | the handle to copy | live, not null |
| `out` | `rm_uncertain **` | - | receives the copy | not null |

**Result:** A new handle in `*out`. You own it. It keeps the correlations of `x`.

**Errors:**

- `RM_UNCERTAIN_NULL_POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM_UNCERTAIN_PANIC` (6): the library caught a Rust panic. Nothing was written. This is a fault in the library: report it.

**Example:**

<!-- example -->
```c
rm_uncertain *x, *y;
double c;
rm_uncertain_new(3.0, 0.2, &x);
rm_uncertain_clone(x, &y);
rm_uncertain_correlation(x, y, &c);
printf("%g\n", c);
rm_uncertain_free(x);
rm_uncertain_free(y);
```

Printed result:

```text
1
```

**Method:** It copies the value and its derivatives with the same input identities.

### `rm_uncertain_neg`

**In plain words:** Changes the sign of a value. Use it for the opposite of a measured value.

**Call:**

```c
int32_t rm_uncertain_neg(const rm_uncertain *x, rm_uncertain **out);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const rm_uncertain *` | any | the value | any value |
| `out` | `rm_uncertain **` | - | receives the result | not null |

**Result:** A new handle in `*out` with the nominal value and the standard deviation of the result. You own it. Angles are in radians.

**Errors:**

- `RM_UNCERTAIN_NULL_POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM_UNCERTAIN_PANIC` (6): the library caught a Rust panic. Nothing was written. This is a fault in the library: report it.

**Example:**

<!-- example -->
```c
rm_uncertain *x, *y;
rm_uncertain_new(3.0, 0.1, &x);
rm_uncertain_neg(x, &y);
double v, s;
rm_uncertain_nominal(y, &v);
rm_uncertain_std_dev(y, &s);
printf("%g %g\n", v, s);
rm_uncertain_free(x);
rm_uncertain_free(y);
```

Printed result:

```text
-3 0.1
```

**Method:** It negates the nominal value and the derivatives, so the standard deviation stays the same.

### `rm_uncertain_exp`

**In plain words:** Finds e raised to the value. Use it when your formula has this step and the input is a measured value.

**Call:**

```c
int32_t rm_uncertain_exp(const rm_uncertain *x, rm_uncertain **out);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const rm_uncertain *` | any | the value | any value |
| `out` | `rm_uncertain **` | - | receives the result | not null |

**Result:** A new handle in `*out` with the nominal value and the standard deviation of the result. You own it. Angles are in radians.

**Errors:**

- `RM_UNCERTAIN_NULL_POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM_UNCERTAIN_PANIC` (6): the library caught a Rust panic. Nothing was written. This is a fault in the library: report it.

**Example:**

<!-- example -->
```c
rm_uncertain *x, *y;
rm_uncertain_new(1.0, 0.1, &x);
rm_uncertain_exp(x, &y);
double v, s;
rm_uncertain_nominal(y, &v);
rm_uncertain_std_dev(y, &s);
printf("%g %g\n", v, s);
rm_uncertain_free(x);
rm_uncertain_free(y);
```

Printed result:

```text
2.71828 0.271828
```

**Method:** It applies natural exponential to the nominal value. It multiplies the standard deviation by the absolute derivative of the function.

### `rm_uncertain_exp2`

**In plain words:** Finds 2 raised to the value. Use it when your formula has this step and the input is a measured value.

**Call:**

```c
int32_t rm_uncertain_exp2(const rm_uncertain *x, rm_uncertain **out);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const rm_uncertain *` | any | the value | any value |
| `out` | `rm_uncertain **` | - | receives the result | not null |

**Result:** A new handle in `*out` with the nominal value and the standard deviation of the result. You own it. Angles are in radians.

**Errors:**

- `RM_UNCERTAIN_NULL_POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM_UNCERTAIN_PANIC` (6): the library caught a Rust panic. Nothing was written. This is a fault in the library: report it.

**Example:**

<!-- example -->
```c
rm_uncertain *x, *y;
rm_uncertain_new(3.0, 0.1, &x);
rm_uncertain_exp2(x, &y);
double v, s;
rm_uncertain_nominal(y, &v);
rm_uncertain_std_dev(y, &s);
printf("%g %g\n", v, s);
rm_uncertain_free(x);
rm_uncertain_free(y);
```

Printed result:

```text
8 0.554518
```

**Method:** It applies base-two exponential to the nominal value. It multiplies the standard deviation by the absolute derivative of the function.

### `rm_uncertain_exp_m1`

**In plain words:** Finds e raised to the value, minus 1, exact for small values. Use it when your formula has this step and the input is a measured value.

**Call:**

```c
int32_t rm_uncertain_exp_m1(const rm_uncertain *x, rm_uncertain **out);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const rm_uncertain *` | any | the value | any value |
| `out` | `rm_uncertain **` | - | receives the result | not null |

**Result:** A new handle in `*out` with the nominal value and the standard deviation of the result. You own it. Angles are in radians.

**Errors:**

- `RM_UNCERTAIN_NULL_POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM_UNCERTAIN_PANIC` (6): the library caught a Rust panic. Nothing was written. This is a fault in the library: report it.

**Example:**

<!-- example -->
```c
rm_uncertain *x, *y;
rm_uncertain_new(0.5, 0.1, &x);
rm_uncertain_exp_m1(x, &y);
double v, s;
rm_uncertain_nominal(y, &v);
rm_uncertain_std_dev(y, &s);
printf("%g %g\n", v, s);
rm_uncertain_free(x);
rm_uncertain_free(y);
```

Printed result:

```text
0.648721 0.164872
```

**Method:** It applies exp(x) minus one to the nominal value. It multiplies the standard deviation by the absolute derivative of the function.

### `rm_uncertain_ln`

**In plain words:** Finds the natural logarithm of the value. Use it when your formula has this step and the input is a measured value.

**Call:**

```c
int32_t rm_uncertain_ln(const rm_uncertain *x, rm_uncertain **out);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const rm_uncertain *` | any | the value | more than 0 (outside this range the result is NaN or infinite, with status 0) |
| `out` | `rm_uncertain **` | - | receives the result | not null |

**Result:** A new handle in `*out` with the nominal value and the standard deviation of the result. You own it. Angles are in radians.

**Errors:**

- `RM_UNCERTAIN_NULL_POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM_UNCERTAIN_PANIC` (6): the library caught a Rust panic. Nothing was written. This is a fault in the library: report it.

**Example:**

<!-- example -->
```c
rm_uncertain *x, *y;
rm_uncertain_new(2.0, 0.1, &x);
rm_uncertain_ln(x, &y);
double v, s;
rm_uncertain_nominal(y, &v);
rm_uncertain_std_dev(y, &s);
printf("%g %g\n", v, s);
rm_uncertain_free(x);
rm_uncertain_free(y);
```

Printed result:

```text
0.693147 0.05
```

**Method:** It applies natural logarithm to the nominal value. It multiplies the standard deviation by the absolute derivative of the function.

### `rm_uncertain_ln_1p`

**In plain words:** Finds the natural logarithm of 1 plus the value, exact for small values. Use it when your formula has this step and the input is a measured value.

**Call:**

```c
int32_t rm_uncertain_ln_1p(const rm_uncertain *x, rm_uncertain **out);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const rm_uncertain *` | any | the value | more than -1 (outside this range the result is NaN or infinite, with status 0) |
| `out` | `rm_uncertain **` | - | receives the result | not null |

**Result:** A new handle in `*out` with the nominal value and the standard deviation of the result. You own it. Angles are in radians.

**Errors:**

- `RM_UNCERTAIN_NULL_POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM_UNCERTAIN_PANIC` (6): the library caught a Rust panic. Nothing was written. This is a fault in the library: report it.

**Example:**

<!-- example -->
```c
rm_uncertain *x, *y;
rm_uncertain_new(0.5, 0.1, &x);
rm_uncertain_ln_1p(x, &y);
double v, s;
rm_uncertain_nominal(y, &v);
rm_uncertain_std_dev(y, &s);
printf("%g %g\n", v, s);
rm_uncertain_free(x);
rm_uncertain_free(y);
```

Printed result:

```text
0.405465 0.0666667
```

**Method:** It applies natural log of one plus x to the nominal value. It multiplies the standard deviation by the absolute derivative of the function.

### `rm_uncertain_log10`

**In plain words:** Finds the logarithm to base 10 of the value. Use it when your formula has this step and the input is a measured value.

**Call:**

```c
int32_t rm_uncertain_log10(const rm_uncertain *x, rm_uncertain **out);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const rm_uncertain *` | any | the value | more than 0 (outside this range the result is NaN or infinite, with status 0) |
| `out` | `rm_uncertain **` | - | receives the result | not null |

**Result:** A new handle in `*out` with the nominal value and the standard deviation of the result. You own it. Angles are in radians.

**Errors:**

- `RM_UNCERTAIN_NULL_POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM_UNCERTAIN_PANIC` (6): the library caught a Rust panic. Nothing was written. This is a fault in the library: report it.

**Example:**

<!-- example -->
```c
rm_uncertain *x, *y;
rm_uncertain_new(100.0, 0.1, &x);
rm_uncertain_log10(x, &y);
double v, s;
rm_uncertain_nominal(y, &v);
rm_uncertain_std_dev(y, &s);
printf("%g %g\n", v, s);
rm_uncertain_free(x);
rm_uncertain_free(y);
```

Printed result:

```text
2 0.000434294
```

**Method:** It applies base-ten logarithm to the nominal value. It multiplies the standard deviation by the absolute derivative of the function.

### `rm_uncertain_log2`

**In plain words:** Finds the logarithm to base 2 of the value. Use it when your formula has this step and the input is a measured value.

**Call:**

```c
int32_t rm_uncertain_log2(const rm_uncertain *x, rm_uncertain **out);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const rm_uncertain *` | any | the value | more than 0 (outside this range the result is NaN or infinite, with status 0) |
| `out` | `rm_uncertain **` | - | receives the result | not null |

**Result:** A new handle in `*out` with the nominal value and the standard deviation of the result. You own it. Angles are in radians.

**Errors:**

- `RM_UNCERTAIN_NULL_POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM_UNCERTAIN_PANIC` (6): the library caught a Rust panic. Nothing was written. This is a fault in the library: report it.

**Example:**

<!-- example -->
```c
rm_uncertain *x, *y;
rm_uncertain_new(8.0, 0.1, &x);
rm_uncertain_log2(x, &y);
double v, s;
rm_uncertain_nominal(y, &v);
rm_uncertain_std_dev(y, &s);
printf("%g %g\n", v, s);
rm_uncertain_free(x);
rm_uncertain_free(y);
```

Printed result:

```text
3 0.0180337
```

**Method:** It applies base-two logarithm to the nominal value. It multiplies the standard deviation by the absolute derivative of the function.

### `rm_uncertain_sqrt`

**In plain words:** Finds the square root of the value. Use it when your formula has this step and the input is a measured value.

**Call:**

```c
int32_t rm_uncertain_sqrt(const rm_uncertain *x, rm_uncertain **out);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const rm_uncertain *` | any | the value | 0 or more (outside this range the result is NaN or infinite, with status 0) |
| `out` | `rm_uncertain **` | - | receives the result | not null |

**Result:** A new handle in `*out` with the nominal value and the standard deviation of the result. You own it. Angles are in radians.

**Errors:**

- `RM_UNCERTAIN_NULL_POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM_UNCERTAIN_PANIC` (6): the library caught a Rust panic. Nothing was written. This is a fault in the library: report it.

**Example:**

<!-- example -->
```c
rm_uncertain *x, *y;
rm_uncertain_new(4.0, 0.1, &x);
rm_uncertain_sqrt(x, &y);
double v, s;
rm_uncertain_nominal(y, &v);
rm_uncertain_std_dev(y, &s);
printf("%g %g\n", v, s);
rm_uncertain_free(x);
rm_uncertain_free(y);
```

Printed result:

```text
2 0.025
```

**Method:** It applies square root to the nominal value. It multiplies the standard deviation by the absolute derivative of the function.

### `rm_uncertain_cbrt`

**In plain words:** Finds the cube root of the value. Use it when your formula has this step and the input is a measured value.

**Call:**

```c
int32_t rm_uncertain_cbrt(const rm_uncertain *x, rm_uncertain **out);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const rm_uncertain *` | any | the value | any value |
| `out` | `rm_uncertain **` | - | receives the result | not null |

**Result:** A new handle in `*out` with the nominal value and the standard deviation of the result. You own it. Angles are in radians.

**Errors:**

- `RM_UNCERTAIN_NULL_POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM_UNCERTAIN_PANIC` (6): the library caught a Rust panic. Nothing was written. This is a fault in the library: report it.

**Example:**

<!-- example -->
```c
rm_uncertain *x, *y;
rm_uncertain_new(27.0, 0.1, &x);
rm_uncertain_cbrt(x, &y);
double v, s;
rm_uncertain_nominal(y, &v);
rm_uncertain_std_dev(y, &s);
printf("%g %g\n", v, s);
rm_uncertain_free(x);
rm_uncertain_free(y);
```

Printed result:

```text
3 0.0037037
```

**Method:** It applies cube root to the nominal value. It multiplies the standard deviation by the absolute derivative of the function.

### `rm_uncertain_sin`

**In plain words:** Finds the sine of an angle. Use it when your formula has this step and the input is a measured value.

**Call:**

```c
int32_t rm_uncertain_sin(const rm_uncertain *x, rm_uncertain **out);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const rm_uncertain *` | radians | the value | any value |
| `out` | `rm_uncertain **` | - | receives the result | not null |

**Result:** A new handle in `*out` with the nominal value and the standard deviation of the result. You own it. Angles are in radians.

**Errors:**

- `RM_UNCERTAIN_NULL_POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM_UNCERTAIN_PANIC` (6): the library caught a Rust panic. Nothing was written. This is a fault in the library: report it.

**Example:**

<!-- example -->
```c
rm_uncertain *x, *y;
rm_uncertain_new(0.5, 0.1, &x);
rm_uncertain_sin(x, &y);
double v, s;
rm_uncertain_nominal(y, &v);
rm_uncertain_std_dev(y, &s);
printf("%g %g\n", v, s);
rm_uncertain_free(x);
rm_uncertain_free(y);
```

Printed result:

```text
0.479426 0.0877583
```

**Method:** It applies sine to the nominal value. It multiplies the standard deviation by the absolute derivative of the function.

### `rm_uncertain_cos`

**In plain words:** Finds the cosine of an angle. Use it when your formula has this step and the input is a measured value.

**Call:**

```c
int32_t rm_uncertain_cos(const rm_uncertain *x, rm_uncertain **out);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const rm_uncertain *` | radians | the value | any value |
| `out` | `rm_uncertain **` | - | receives the result | not null |

**Result:** A new handle in `*out` with the nominal value and the standard deviation of the result. You own it. Angles are in radians.

**Errors:**

- `RM_UNCERTAIN_NULL_POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM_UNCERTAIN_PANIC` (6): the library caught a Rust panic. Nothing was written. This is a fault in the library: report it.

**Example:**

<!-- example -->
```c
rm_uncertain *x, *y;
rm_uncertain_new(0.5, 0.1, &x);
rm_uncertain_cos(x, &y);
double v, s;
rm_uncertain_nominal(y, &v);
rm_uncertain_std_dev(y, &s);
printf("%g %g\n", v, s);
rm_uncertain_free(x);
rm_uncertain_free(y);
```

Printed result:

```text
0.877583 0.0479426
```

**Method:** It applies cosine to the nominal value. It multiplies the standard deviation by the absolute derivative of the function.

### `rm_uncertain_tan`

**In plain words:** Finds the tangent of an angle. Use it when your formula has this step and the input is a measured value.

**Call:**

```c
int32_t rm_uncertain_tan(const rm_uncertain *x, rm_uncertain **out);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const rm_uncertain *` | radians | the value | any value |
| `out` | `rm_uncertain **` | - | receives the result | not null |

**Result:** A new handle in `*out` with the nominal value and the standard deviation of the result. You own it. Angles are in radians.

**Errors:**

- `RM_UNCERTAIN_NULL_POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM_UNCERTAIN_PANIC` (6): the library caught a Rust panic. Nothing was written. This is a fault in the library: report it.

**Example:**

<!-- example -->
```c
rm_uncertain *x, *y;
rm_uncertain_new(0.5, 0.1, &x);
rm_uncertain_tan(x, &y);
double v, s;
rm_uncertain_nominal(y, &v);
rm_uncertain_std_dev(y, &s);
printf("%g %g\n", v, s);
rm_uncertain_free(x);
rm_uncertain_free(y);
```

Printed result:

```text
0.546302 0.129845
```

**Method:** It applies tangent to the nominal value. It multiplies the standard deviation by the absolute derivative of the function.

### `rm_uncertain_asin`

**In plain words:** Finds the angle whose sine is the value. Use it when your formula has this step and the input is a measured value.

**Call:**

```c
int32_t rm_uncertain_asin(const rm_uncertain *x, rm_uncertain **out);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const rm_uncertain *` | any | the value | -1 to 1 (outside this range the result is NaN or infinite, with status 0) |
| `out` | `rm_uncertain **` | - | receives the result | not null |

**Result:** A new handle in `*out` with the nominal value and the standard deviation of the result. You own it. Angles are in radians.

**Errors:**

- `RM_UNCERTAIN_NULL_POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM_UNCERTAIN_PANIC` (6): the library caught a Rust panic. Nothing was written. This is a fault in the library: report it.

**Example:**

<!-- example -->
```c
rm_uncertain *x, *y;
rm_uncertain_new(0.5, 0.1, &x);
rm_uncertain_asin(x, &y);
double v, s;
rm_uncertain_nominal(y, &v);
rm_uncertain_std_dev(y, &s);
printf("%g %g\n", v, s);
rm_uncertain_free(x);
rm_uncertain_free(y);
```

Printed result:

```text
0.523599 0.11547
```

**Method:** It applies inverse sine to the nominal value. It multiplies the standard deviation by the absolute derivative of the function.

### `rm_uncertain_acos`

**In plain words:** Finds the angle whose cosine is the value. Use it when your formula has this step and the input is a measured value.

**Call:**

```c
int32_t rm_uncertain_acos(const rm_uncertain *x, rm_uncertain **out);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const rm_uncertain *` | any | the value | -1 to 1 (outside this range the result is NaN or infinite, with status 0) |
| `out` | `rm_uncertain **` | - | receives the result | not null |

**Result:** A new handle in `*out` with the nominal value and the standard deviation of the result. You own it. Angles are in radians.

**Errors:**

- `RM_UNCERTAIN_NULL_POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM_UNCERTAIN_PANIC` (6): the library caught a Rust panic. Nothing was written. This is a fault in the library: report it.

**Example:**

<!-- example -->
```c
rm_uncertain *x, *y;
rm_uncertain_new(0.5, 0.1, &x);
rm_uncertain_acos(x, &y);
double v, s;
rm_uncertain_nominal(y, &v);
rm_uncertain_std_dev(y, &s);
printf("%g %g\n", v, s);
rm_uncertain_free(x);
rm_uncertain_free(y);
```

Printed result:

```text
1.0472 0.11547
```

**Method:** It applies inverse cosine to the nominal value. It multiplies the standard deviation by the absolute derivative of the function.

### `rm_uncertain_atan`

**In plain words:** Finds the angle whose tangent is the value. Use it when your formula has this step and the input is a measured value.

**Call:**

```c
int32_t rm_uncertain_atan(const rm_uncertain *x, rm_uncertain **out);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const rm_uncertain *` | any | the value | any value |
| `out` | `rm_uncertain **` | - | receives the result | not null |

**Result:** A new handle in `*out` with the nominal value and the standard deviation of the result. You own it. Angles are in radians.

**Errors:**

- `RM_UNCERTAIN_NULL_POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM_UNCERTAIN_PANIC` (6): the library caught a Rust panic. Nothing was written. This is a fault in the library: report it.

**Example:**

<!-- example -->
```c
rm_uncertain *x, *y;
rm_uncertain_new(0.5, 0.1, &x);
rm_uncertain_atan(x, &y);
double v, s;
rm_uncertain_nominal(y, &v);
rm_uncertain_std_dev(y, &s);
printf("%g %g\n", v, s);
rm_uncertain_free(x);
rm_uncertain_free(y);
```

Printed result:

```text
0.463648 0.08
```

**Method:** It applies inverse tangent to the nominal value. It multiplies the standard deviation by the absolute derivative of the function.

### `rm_uncertain_sinh`

**In plain words:** Finds the hyperbolic sine of the value. Use it when your formula has this step and the input is a measured value.

**Call:**

```c
int32_t rm_uncertain_sinh(const rm_uncertain *x, rm_uncertain **out);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const rm_uncertain *` | any | the value | any value |
| `out` | `rm_uncertain **` | - | receives the result | not null |

**Result:** A new handle in `*out` with the nominal value and the standard deviation of the result. You own it. Angles are in radians.

**Errors:**

- `RM_UNCERTAIN_NULL_POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM_UNCERTAIN_PANIC` (6): the library caught a Rust panic. Nothing was written. This is a fault in the library: report it.

**Example:**

<!-- example -->
```c
rm_uncertain *x, *y;
rm_uncertain_new(1.0, 0.1, &x);
rm_uncertain_sinh(x, &y);
double v, s;
rm_uncertain_nominal(y, &v);
rm_uncertain_std_dev(y, &s);
printf("%g %g\n", v, s);
rm_uncertain_free(x);
rm_uncertain_free(y);
```

Printed result:

```text
1.1752 0.154308
```

**Method:** It applies hyperbolic sine to the nominal value. It multiplies the standard deviation by the absolute derivative of the function.

### `rm_uncertain_cosh`

**In plain words:** Finds the hyperbolic cosine of the value. Use it when your formula has this step and the input is a measured value.

**Call:**

```c
int32_t rm_uncertain_cosh(const rm_uncertain *x, rm_uncertain **out);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const rm_uncertain *` | any | the value | any value |
| `out` | `rm_uncertain **` | - | receives the result | not null |

**Result:** A new handle in `*out` with the nominal value and the standard deviation of the result. You own it. Angles are in radians.

**Errors:**

- `RM_UNCERTAIN_NULL_POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM_UNCERTAIN_PANIC` (6): the library caught a Rust panic. Nothing was written. This is a fault in the library: report it.

**Example:**

<!-- example -->
```c
rm_uncertain *x, *y;
rm_uncertain_new(1.0, 0.1, &x);
rm_uncertain_cosh(x, &y);
double v, s;
rm_uncertain_nominal(y, &v);
rm_uncertain_std_dev(y, &s);
printf("%g %g\n", v, s);
rm_uncertain_free(x);
rm_uncertain_free(y);
```

Printed result:

```text
1.54308 0.11752
```

**Method:** It applies hyperbolic cosine to the nominal value. It multiplies the standard deviation by the absolute derivative of the function.

### `rm_uncertain_tanh`

**In plain words:** Finds the hyperbolic tangent of the value. Use it when your formula has this step and the input is a measured value.

**Call:**

```c
int32_t rm_uncertain_tanh(const rm_uncertain *x, rm_uncertain **out);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const rm_uncertain *` | any | the value | any value |
| `out` | `rm_uncertain **` | - | receives the result | not null |

**Result:** A new handle in `*out` with the nominal value and the standard deviation of the result. You own it. Angles are in radians.

**Errors:**

- `RM_UNCERTAIN_NULL_POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM_UNCERTAIN_PANIC` (6): the library caught a Rust panic. Nothing was written. This is a fault in the library: report it.

**Example:**

<!-- example -->
```c
rm_uncertain *x, *y;
rm_uncertain_new(1.0, 0.1, &x);
rm_uncertain_tanh(x, &y);
double v, s;
rm_uncertain_nominal(y, &v);
rm_uncertain_std_dev(y, &s);
printf("%g %g\n", v, s);
rm_uncertain_free(x);
rm_uncertain_free(y);
```

Printed result:

```text
0.761594 0.0419974
```

**Method:** It applies hyperbolic tangent to the nominal value. It multiplies the standard deviation by the absolute derivative of the function.

### `rm_uncertain_asinh`

**In plain words:** Finds the inverse hyperbolic sine of the value. Use it when your formula has this step and the input is a measured value.

**Call:**

```c
int32_t rm_uncertain_asinh(const rm_uncertain *x, rm_uncertain **out);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const rm_uncertain *` | any | the value | any value |
| `out` | `rm_uncertain **` | - | receives the result | not null |

**Result:** A new handle in `*out` with the nominal value and the standard deviation of the result. You own it. Angles are in radians.

**Errors:**

- `RM_UNCERTAIN_NULL_POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM_UNCERTAIN_PANIC` (6): the library caught a Rust panic. Nothing was written. This is a fault in the library: report it.

**Example:**

<!-- example -->
```c
rm_uncertain *x, *y;
rm_uncertain_new(1.0, 0.1, &x);
rm_uncertain_asinh(x, &y);
double v, s;
rm_uncertain_nominal(y, &v);
rm_uncertain_std_dev(y, &s);
printf("%g %g\n", v, s);
rm_uncertain_free(x);
rm_uncertain_free(y);
```

Printed result:

```text
0.881374 0.0707107
```

**Method:** It applies inverse hyperbolic sine to the nominal value. It multiplies the standard deviation by the absolute derivative of the function.

### `rm_uncertain_acosh`

**In plain words:** Finds the inverse hyperbolic cosine of the value. Use it when your formula has this step and the input is a measured value.

**Call:**

```c
int32_t rm_uncertain_acosh(const rm_uncertain *x, rm_uncertain **out);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const rm_uncertain *` | any | the value | 1 or more (outside this range the result is NaN or infinite, with status 0) |
| `out` | `rm_uncertain **` | - | receives the result | not null |

**Result:** A new handle in `*out` with the nominal value and the standard deviation of the result. You own it. Angles are in radians.

**Errors:**

- `RM_UNCERTAIN_NULL_POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM_UNCERTAIN_PANIC` (6): the library caught a Rust panic. Nothing was written. This is a fault in the library: report it.

**Example:**

<!-- example -->
```c
rm_uncertain *x, *y;
rm_uncertain_new(2.0, 0.1, &x);
rm_uncertain_acosh(x, &y);
double v, s;
rm_uncertain_nominal(y, &v);
rm_uncertain_std_dev(y, &s);
printf("%g %g\n", v, s);
rm_uncertain_free(x);
rm_uncertain_free(y);
```

Printed result:

```text
1.31696 0.057735
```

**Method:** It applies inverse hyperbolic cosine to the nominal value. It multiplies the standard deviation by the absolute derivative of the function.

### `rm_uncertain_atanh`

**In plain words:** Finds the inverse hyperbolic tangent of the value. Use it when your formula has this step and the input is a measured value.

**Call:**

```c
int32_t rm_uncertain_atanh(const rm_uncertain *x, rm_uncertain **out);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const rm_uncertain *` | any | the value | more than -1 and less than 1 (outside this range the result is NaN or infinite, with status 0) |
| `out` | `rm_uncertain **` | - | receives the result | not null |

**Result:** A new handle in `*out` with the nominal value and the standard deviation of the result. You own it. Angles are in radians.

**Errors:**

- `RM_UNCERTAIN_NULL_POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM_UNCERTAIN_PANIC` (6): the library caught a Rust panic. Nothing was written. This is a fault in the library: report it.

**Example:**

<!-- example -->
```c
rm_uncertain *x, *y;
rm_uncertain_new(0.5, 0.1, &x);
rm_uncertain_atanh(x, &y);
double v, s;
rm_uncertain_nominal(y, &v);
rm_uncertain_std_dev(y, &s);
printf("%g %g\n", v, s);
rm_uncertain_free(x);
rm_uncertain_free(y);
```

Printed result:

```text
0.549306 0.133333
```

**Method:** It applies inverse hyperbolic tangent to the nominal value. It multiplies the standard deviation by the absolute derivative of the function.

### `rm_uncertain_abs`

**In plain words:** Gives the size of a value and drops its sign. Use it when only the distance from zero matters.

**Call:**

```c
int32_t rm_uncertain_abs(const rm_uncertain *x, rm_uncertain **out);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const rm_uncertain *` | any | the value | any value |
| `out` | `rm_uncertain **` | - | receives the result | not null |

**Result:** A new handle in `*out` with the nominal value and the standard deviation of the result. You own it. Angles are in radians.

**Errors:**

- `RM_UNCERTAIN_NULL_POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM_UNCERTAIN_PANIC` (6): the library caught a Rust panic. Nothing was written. This is a fault in the library: report it.

**Example:**

<!-- example -->
```c
rm_uncertain *x, *y;
rm_uncertain_new(-3.0, 0.1, &x);
rm_uncertain_abs(x, &y);
double v, s;
rm_uncertain_nominal(y, &v);
rm_uncertain_std_dev(y, &s);
printf("%g %g\n", v, s);
rm_uncertain_free(x);
rm_uncertain_free(y);
```

Printed result:

```text
3 0.1
```

**Method:** It applies absolute value to the nominal value. It multiplies the standard deviation by the absolute derivative of the function.

### `rm_uncertain_erf`

**In plain words:** Finds the error function, which gives the chance that a normal measurement falls within a range. Use it when your formula has this step and the input is a measured value.

**Call:**

```c
int32_t rm_uncertain_erf(const rm_uncertain *x, rm_uncertain **out);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const rm_uncertain *` | any | the value | any value |
| `out` | `rm_uncertain **` | - | receives the result | not null |

**Result:** A new handle in `*out` with the nominal value and the standard deviation of the result. You own it. Angles are in radians.

**Errors:**

- `RM_UNCERTAIN_NULL_POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM_UNCERTAIN_PANIC` (6): the library caught a Rust panic. Nothing was written. This is a fault in the library: report it.

**Example:**

<!-- example -->
```c
rm_uncertain *x, *y;
rm_uncertain_new(0.5, 0.1, &x);
rm_uncertain_erf(x, &y);
double v, s;
rm_uncertain_nominal(y, &v);
rm_uncertain_std_dev(y, &s);
printf("%g %g\n", v, s);
rm_uncertain_free(x);
rm_uncertain_free(y);
```

Printed result:

```text
0.5205 0.0878783
```

**Method:** It applies error function to the nominal value. It multiplies the standard deviation by the absolute derivative of the function.

### `rm_uncertain_erfc`

**In plain words:** Finds the complementary error function, which is one minus the error function. Use it when your formula has this step and the input is a measured value.

**Call:**

```c
int32_t rm_uncertain_erfc(const rm_uncertain *x, rm_uncertain **out);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const rm_uncertain *` | any | the value | any value |
| `out` | `rm_uncertain **` | - | receives the result | not null |

**Result:** A new handle in `*out` with the nominal value and the standard deviation of the result. You own it. Angles are in radians.

**Errors:**

- `RM_UNCERTAIN_NULL_POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM_UNCERTAIN_PANIC` (6): the library caught a Rust panic. Nothing was written. This is a fault in the library: report it.

**Example:**

<!-- example -->
```c
rm_uncertain *x, *y;
rm_uncertain_new(0.5, 0.1, &x);
rm_uncertain_erfc(x, &y);
double v, s;
rm_uncertain_nominal(y, &v);
rm_uncertain_std_dev(y, &s);
printf("%g %g\n", v, s);
rm_uncertain_free(x);
rm_uncertain_free(y);
```

Printed result:

```text
0.4795 0.0878783
```

**Method:** It applies complementary error function to the nominal value. It multiplies the standard deviation by the absolute derivative of the function.

### `rm_uncertain_gamma`

**In plain words:** Finds the gamma function, which extends the factorial to real numbers. Use it when your formula has this step and the input is a measured value.

**Call:**

```c
int32_t rm_uncertain_gamma(const rm_uncertain *x, rm_uncertain **out);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const rm_uncertain *` | any | the value | not 0 or a negative whole number (outside this range the result is NaN or infinite, with status 0) |
| `out` | `rm_uncertain **` | - | receives the result | not null |

**Result:** A new handle in `*out` with the nominal value and the standard deviation of the result. You own it. Angles are in radians.

**Errors:**

- `RM_UNCERTAIN_NULL_POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM_UNCERTAIN_PANIC` (6): the library caught a Rust panic. Nothing was written. This is a fault in the library: report it.

**Example:**

<!-- example -->
```c
rm_uncertain *x, *y;
rm_uncertain_new(3.0, 0.1, &x);
rm_uncertain_gamma(x, &y);
double v, s;
rm_uncertain_nominal(y, &v);
rm_uncertain_std_dev(y, &s);
printf("%g %g\n", v, s);
rm_uncertain_free(x);
rm_uncertain_free(y);
```

Printed result:

```text
2 0.184557
```

**Method:** It applies gamma function to the nominal value. It multiplies the standard deviation by the absolute derivative of the function.

### `rm_uncertain_add`

**In plain words:** Adds two values. Use it to add two measured values.

**Call:**

```c
int32_t rm_uncertain_add(const rm_uncertain *a, const rm_uncertain *b, rm_uncertain **out);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `const rm_uncertain *` | any | the first value | live, not null |
| `b` | `const rm_uncertain *` | same as `a` | the second value | any value |
| `out` | `rm_uncertain **` | - | receives the result | not null |

**Result:** A new handle in `*out`. You own it. It keeps the correlation of `a` and `b`.

**Errors:**

- `RM_UNCERTAIN_NULL_POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM_UNCERTAIN_PANIC` (6): the library caught a Rust panic. Nothing was written. This is a fault in the library: report it.

**Example:**

<!-- example -->
```c
rm_uncertain *a, *b, *y;
rm_uncertain_new(4.0, 0.1, &a);
rm_uncertain_new(2.0, 0.2, &b);
rm_uncertain_add(a, b, &y);
double v, s;
rm_uncertain_nominal(y, &v);
rm_uncertain_std_dev(y, &s);
printf("%g %g\n", v, s);
rm_uncertain_free(a);
rm_uncertain_free(b);
rm_uncertain_free(y);
```

Printed result:

```text
6 0.223607
```

**Method:** It adds the nominal values and the derivatives. Shared inputs cancel or add as the derivatives say.

### `rm_uncertain_sub`

**In plain words:** Subtracts b from a. Use it to find a difference of two measured values.

**Call:**

```c
int32_t rm_uncertain_sub(const rm_uncertain *a, const rm_uncertain *b, rm_uncertain **out);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `const rm_uncertain *` | any | the first value | live, not null |
| `b` | `const rm_uncertain *` | same as `a` | the second value | any value |
| `out` | `rm_uncertain **` | - | receives the result | not null |

**Result:** A new handle in `*out`. You own it. It keeps the correlation of `a` and `b`.

**Errors:**

- `RM_UNCERTAIN_NULL_POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM_UNCERTAIN_PANIC` (6): the library caught a Rust panic. Nothing was written. This is a fault in the library: report it.

**Example:**

<!-- example -->
```c
rm_uncertain *a, *b, *y;
rm_uncertain_new(4.0, 0.1, &a);
rm_uncertain_new(2.0, 0.2, &b);
rm_uncertain_sub(a, b, &y);
double v, s;
rm_uncertain_nominal(y, &v);
rm_uncertain_std_dev(y, &s);
printf("%g %g\n", v, s);
rm_uncertain_free(a);
rm_uncertain_free(b);
rm_uncertain_free(y);
```

Printed result:

```text
2 0.223607
```

**Method:** It subtracts the nominal values and the derivatives.

### `rm_uncertain_mul`

**In plain words:** Multiplies two values. Use it for an area or a product of measured values.

**Call:**

```c
int32_t rm_uncertain_mul(const rm_uncertain *a, const rm_uncertain *b, rm_uncertain **out);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `const rm_uncertain *` | any | the first value | live, not null |
| `b` | `const rm_uncertain *` | same as `a` | the second value | any value |
| `out` | `rm_uncertain **` | - | receives the result | not null |

**Result:** A new handle in `*out`. You own it. It keeps the correlation of `a` and `b`.

**Errors:**

- `RM_UNCERTAIN_NULL_POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM_UNCERTAIN_PANIC` (6): the library caught a Rust panic. Nothing was written. This is a fault in the library: report it.

**Example:**

<!-- example -->
```c
rm_uncertain *a, *b, *y;
rm_uncertain_new(4.0, 0.1, &a);
rm_uncertain_new(2.0, 0.2, &b);
rm_uncertain_mul(a, b, &y);
double v, s;
rm_uncertain_nominal(y, &v);
rm_uncertain_std_dev(y, &s);
printf("%g %g\n", v, s);
rm_uncertain_free(a);
rm_uncertain_free(b);
rm_uncertain_free(y);
```

Printed result:

```text
8 0.824621
```

**Method:** It uses the product rule: the derivative is a times the derivative of b plus b times the derivative of a.

### `rm_uncertain_div`

**In plain words:** Divides a by b. Use it for a ratio of measured values.

**Call:**

```c
int32_t rm_uncertain_div(const rm_uncertain *a, const rm_uncertain *b, rm_uncertain **out);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `const rm_uncertain *` | any | the first value | live, not null |
| `b` | `const rm_uncertain *` | same as `a` | the second value | not zero for a finite result |
| `out` | `rm_uncertain **` | - | receives the result | not null |

**Result:** A new handle in `*out`. You own it. It keeps the correlation of `a` and `b`.

**Errors:**

- `RM_UNCERTAIN_NULL_POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM_UNCERTAIN_PANIC` (6): the library caught a Rust panic. Nothing was written. This is a fault in the library: report it.

**Example:**

<!-- example -->
```c
rm_uncertain *a, *b, *y;
rm_uncertain_new(4.0, 0.1, &a);
rm_uncertain_new(2.0, 0.2, &b);
rm_uncertain_div(a, b, &y);
double v, s;
rm_uncertain_nominal(y, &v);
rm_uncertain_std_dev(y, &s);
printf("%g %g\n", v, s);
rm_uncertain_free(a);
rm_uncertain_free(b);
rm_uncertain_free(y);
```

Printed result:

```text
2 0.206155
```

**Method:** It uses the quotient rule. The nominal value of b should not be zero (the result is then NaN or infinite, with status 0).

### `rm_uncertain_pow`

**In plain words:** Raises one uncertain value to the power of another uncertain value. Use it when the exponent is also measured.

**Call:**

```c
int32_t rm_uncertain_pow(const rm_uncertain *a, const rm_uncertain *b, rm_uncertain **out);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `const rm_uncertain *` | any | the first value | live, not null |
| `b` | `const rm_uncertain *` | no unit | the second value | uses `a` more than 0 for a real result |
| `out` | `rm_uncertain **` | - | receives the result | not null |

**Result:** A new handle in `*out`. You own it. It keeps the correlation of `a` and `b`.

**Errors:**

- `RM_UNCERTAIN_NULL_POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM_UNCERTAIN_PANIC` (6): the library caught a Rust panic. Nothing was written. This is a fault in the library: report it.

**Example:**

<!-- example -->
```c
rm_uncertain *a, *b, *y;
rm_uncertain_new(2.0, 0.1, &a);
rm_uncertain_new(3.0, 0.2, &b);
rm_uncertain_pow(a, b, &y);
double v, s;
rm_uncertain_nominal(y, &v);
rm_uncertain_std_dev(y, &s);
printf("%g %g\n", v, s);
rm_uncertain_free(a);
rm_uncertain_free(b);
rm_uncertain_free(y);
```

Printed result:

```text
8 1.634
```

**Method:** It uses the derivatives of a to the power b with respect to a and b.

### `rm_uncertain_atan2`

**In plain words:** Finds the angle of a point from its two coordinates. Use it for the direction of a vector with measured parts.

**Call:**

```c
int32_t rm_uncertain_atan2(const rm_uncertain *a, const rm_uncertain *b, rm_uncertain **out);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `const rm_uncertain *` | any | the first value | live, not null |
| `b` | `const rm_uncertain *` | same as `a` | the second value | not both zero |
| `out` | `rm_uncertain **` | - | receives the result | not null |

**Result:** A new handle in `*out`. You own it. It keeps the correlation of `a` and `b`.

**Errors:**

- `RM_UNCERTAIN_NULL_POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM_UNCERTAIN_PANIC` (6): the library caught a Rust panic. Nothing was written. This is a fault in the library: report it.

**Example:**

<!-- example -->
```c
rm_uncertain *a, *b, *y;
rm_uncertain_new(3.0, 0.1, &a);
rm_uncertain_new(4.0, 0.2, &b);
rm_uncertain_atan2(a, b, &y);
double v, s;
rm_uncertain_nominal(y, &v);
rm_uncertain_std_dev(y, &s);
printf("%g %g\n", v, s);
rm_uncertain_free(a);
rm_uncertain_free(b);
rm_uncertain_free(y);
```

Printed result:

```text
0.643501 0.0288444
```

**Method:** It uses the partial derivatives of the two-argument arc tangent. `a` is the y coordinate and `b` is the x coordinate. The result is in radians.

### `rm_uncertain_hypot`

**In plain words:** Finds the length of the long side of a right triangle from the two short sides. Use it for the distance between two points.

**Call:**

```c
int32_t rm_uncertain_hypot(const rm_uncertain *a, const rm_uncertain *b, rm_uncertain **out);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `const rm_uncertain *` | any | the first value | live, not null |
| `b` | `const rm_uncertain *` | same as `a` | the second value | any value |
| `out` | `rm_uncertain **` | - | receives the result | not null |

**Result:** A new handle in `*out`. You own it. It keeps the correlation of `a` and `b`.

**Errors:**

- `RM_UNCERTAIN_NULL_POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM_UNCERTAIN_PANIC` (6): the library caught a Rust panic. Nothing was written. This is a fault in the library: report it.

**Example:**

<!-- example -->
```c
rm_uncertain *a, *b, *y;
rm_uncertain_new(3.0, 0.1, &a);
rm_uncertain_new(4.0, 0.2, &b);
rm_uncertain_hypot(a, b, &y);
double v, s;
rm_uncertain_nominal(y, &v);
rm_uncertain_std_dev(y, &s);
printf("%g %g\n", v, s);
rm_uncertain_free(a);
rm_uncertain_free(b);
rm_uncertain_free(y);
```

Printed result:

```text
5 0.17088
```

**Method:** It uses the partial derivatives of the square root of the sum of squares.

### `rm_uncertain_log`

**In plain words:** Takes the logarithm of a value to a base that you choose. Use it to find how many times you multiply the base to reach the value.

**Call:**

```c
int32_t rm_uncertain_log(const rm_uncertain *x, double base, rm_uncertain **out);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const rm_uncertain *` | any | the value | live, not null |
| `base` | `double` | no unit | the base | more than 0 and not 1 (else NaN or infinite, with status 0) |
| `out` | `rm_uncertain **` | - | receives the result | not null |

**Result:** A new handle in `*out`. You own it.

**Errors:**

- `RM_UNCERTAIN_NULL_POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM_UNCERTAIN_PANIC` (6): the library caught a Rust panic. Nothing was written. This is a fault in the library: report it.

**Example:**

<!-- example -->
```c
rm_uncertain *x, *y;
rm_uncertain_new(8.0, 0.1, &x);
rm_uncertain_log(x, 2.0, &y);
double v, s;
rm_uncertain_nominal(y, &v);
rm_uncertain_std_dev(y, &s);
printf("%g %g\n", v, s);
rm_uncertain_free(x);
rm_uncertain_free(y);
```

Printed result:

```text
3 0.0180337
```

**Method:** It divides the natural logarithm of the value by the natural logarithm of the base.

### `rm_uncertain_powf`

**In plain words:** Raises a value to a fixed real power. Use it for roots or other powers of a measured value.

**Call:**

```c
int32_t rm_uncertain_powf(const rm_uncertain *x, double exponent, rm_uncertain **out);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const rm_uncertain *` | any | the value | live, not null |
| `exponent` | `double` | no unit | the exponent | any `double` (a negative value with a non-whole exponent gives NaN) |
| `out` | `rm_uncertain **` | - | receives the result | not null |

**Result:** A new handle in `*out`. You own it.

**Errors:**

- `RM_UNCERTAIN_NULL_POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM_UNCERTAIN_PANIC` (6): the library caught a Rust panic. Nothing was written. This is a fault in the library: report it.

**Example:**

<!-- example -->
```c
rm_uncertain *x, *y;
rm_uncertain_new(4.0, 0.1, &x);
rm_uncertain_powf(x, 0.5, &y);
double v, s;
rm_uncertain_nominal(y, &v);
rm_uncertain_std_dev(y, &s);
printf("%g %g\n", v, s);
rm_uncertain_free(x);
rm_uncertain_free(y);
```

Printed result:

```text
2 0.025
```

**Method:** It uses the derivative n times x to the power n-1.

### `rm_uncertain_powi`

**In plain words:** Raises a value to a whole-number power. Use it for squares and cubes of a measured value.

**Call:**

```c
int32_t rm_uncertain_powi(const rm_uncertain *x, int32_t exponent, rm_uncertain **out);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const rm_uncertain *` | any | the value | live, not null |
| `exponent` | `int32_t` | no unit | the exponent | any `int32_t` (zero to a negative power gives infinity) |
| `out` | `rm_uncertain **` | - | receives the result | not null |

**Result:** A new handle in `*out`. You own it.

**Errors:**

- `RM_UNCERTAIN_NULL_POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM_UNCERTAIN_PANIC` (6): the library caught a Rust panic. Nothing was written. This is a fault in the library: report it.

**Example:**

<!-- example -->
```c
rm_uncertain *x, *y;
rm_uncertain_new(2.0, 0.1, &x);
rm_uncertain_powi(x, 3, &y);
double v, s;
rm_uncertain_nominal(y, &v);
rm_uncertain_std_dev(y, &s);
printf("%g %g\n", v, s);
rm_uncertain_free(x);
rm_uncertain_free(y);
```

Printed result:

```text
8 1.2
```

**Method:** It multiplies the standard deviation by the absolute value of n times x to the power n-1.

### `rm_uncertain_nominal`

**In plain words:** Tells you the best guess of a value. Use it when you want the plain number.

**Call:**

```c
int32_t rm_uncertain_nominal(const rm_uncertain *x, double *out);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const rm_uncertain *` | any | the value | live, not null |
| `out` | `double *` | same as the value | nominal value | not null |

**Result:** The nominal value in `*out`.

**Errors:**

- `RM_UNCERTAIN_NULL_POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM_UNCERTAIN_PANIC` (6): the library caught a Rust panic. Nothing was written. This is a fault in the library: report it.

**Example:**

<!-- example -->
```c
rm_uncertain *x;
double r;
rm_uncertain_new(10.0, 0.5, &x);
rm_uncertain_nominal(x, &r);
printf("%g\n", r);
rm_uncertain_free(x);
```

Printed result:

```text
10
```

**Method:** It reads the stored nominal value.

### `rm_uncertain_std_dev`

**In plain words:** Tells you how uncertain a value is. Use it when you want the size of the spread.

**Call:**

```c
int32_t rm_uncertain_std_dev(const rm_uncertain *x, double *out);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const rm_uncertain *` | any | the value | live, not null |
| `out` | `double *` | same as the value | standard deviation | not null |

**Result:** The standard deviation in `*out`.

**Errors:**

- `RM_UNCERTAIN_NULL_POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM_UNCERTAIN_PANIC` (6): the library caught a Rust panic. Nothing was written. This is a fault in the library: report it.

**Example:**

<!-- example -->
```c
rm_uncertain *x;
double r;
rm_uncertain_new(10.0, 0.5, &x);
rm_uncertain_std_dev(x, &r);
printf("%g\n", r);
rm_uncertain_free(x);
```

Printed result:

```text
0.5
```

**Method:** It takes the square root of the variance.

### `rm_uncertain_variance`

**In plain words:** Tells you the spread of a value as a squared number. Use it when you add or compare spreads.

**Call:**

```c
int32_t rm_uncertain_variance(const rm_uncertain *x, double *out);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const rm_uncertain *` | any | the value | live, not null |
| `out` | `double *` | unit of the value, squared | variance | not null |

**Result:** The variance in `*out`.

**Errors:**

- `RM_UNCERTAIN_NULL_POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM_UNCERTAIN_PANIC` (6): the library caught a Rust panic. Nothing was written. This is a fault in the library: report it.

**Example:**

<!-- example -->
```c
rm_uncertain *x;
double r;
rm_uncertain_new(10.0, 0.5, &x);
rm_uncertain_variance(x, &r);
printf("%g\n", r);
rm_uncertain_free(x);
```

Printed result:

```text
0.25
```

**Method:** It sums, over the inputs, the squared derivative times the input variance.

### `rm_uncertain_derivative`

**In plain words:** Tells how fast a result changes when one input changes.

**Call:**

```c
int32_t rm_uncertain_derivative(const rm_uncertain *value, const rm_uncertain *input, double *out);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `value` | `const rm_uncertain *` | any | the result to study | live, not null |
| `input` | `const rm_uncertain *` | any | the input to differentiate by | must depend on exactly one independent input |
| `out` | `double *` | unit of `value` per unit of `input` | receives the derivative | not null |

**Result:** The derivative of `value` with respect to `input`, in `*out`.

**Errors:**

- `RM_UNCERTAIN_NOT_AN_INPUT` (10): `input` does not depend on exactly one independent input. Pass a handle from `rm_uncertain_new`.
- `RM_UNCERTAIN_NULL_POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM_UNCERTAIN_PANIC` (6): the library caught a Rust panic. Nothing was written. This is a fault in the library: report it.

**Example:**

<!-- example -->
```c
rm_uncertain *x, *y;
double d;
rm_uncertain_new(3.0, 0.1, &x);
rm_uncertain_mul(x, x, &y);
rm_uncertain_derivative(y, x, &d);
printf("%g\n", d);
rm_uncertain_free(x);
rm_uncertain_free(y);
```

Printed result:

```text
6
```

**Method:** It reads the stored derivative of `value` for the identity of `input`.

### `rm_uncertain_ratio_interval`

**In plain words:** Gives every ratio of two measured numbers that agrees with the data, and tells when the range is in two parts or has no end.

**Call:**

```c
int32_t rm_uncertain_ratio_interval(double a, double u_a, double b, double u_b, double correlation, double k, rm_uncertain_ratio_result *out);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `double` | any | the numerator | finite |
| `u_a` | `double` | unit of `a` | standard deviation of `a` | 0 or more |
| `b` | `double` | any | the denominator | finite |
| `u_b` | `double` | unit of `b` | standard deviation of `b` | 0 or more; not 0 together with `b` 0 |
| `correlation` | `double` | none | correlation of `a` and `b` | -1 to 1 |
| `k` | `double` | none | coverage factor, for example 1.96 for about 95 % | above 0 |
| `out` | `rm_uncertain_ratio_result *` | none | receives `kind`, `low` and `high` | not null |

**Result:** `out->kind` is one of `RM_UNCERTAIN_RATIO_BOUNDED` (every ratio from `low` to `high`), `RM_UNCERTAIN_RATIO_OUTSIDE` (every ratio up to `low` or from `high`: the two numbers are not a range), `RM_UNCERTAIN_RATIO_AT_MOST` (every ratio up to `high`; `low` is NaN), `RM_UNCERTAIN_RATIO_AT_LEAST` (every ratio from `low`; `high` is NaN) or `RM_UNCERTAIN_RATIO_UNLIMITED` (every ratio; both are NaN). A limit that does not exist is NaN: never use it as a number.

**Errors:**

- `RM_UNCERTAIN_RATIO_NON_FINITE` (28): a value is NaN or infinite.
- `RM_UNCERTAIN_RATIO_NEGATIVE_STD_DEV` (29): `u_a` or `u_b` is negative.
- `RM_UNCERTAIN_RATIO_INVALID_CORRELATION` (30): the correlation is outside [-1, 1].
- `RM_UNCERTAIN_RATIO_INVALID_FACTOR` (31): `k` is not above 0.
- `RM_UNCERTAIN_RATIO_ZERO_DENOMINATOR` (32): `b` and `u_b` are both 0.
- `RM_UNCERTAIN_NULL_POINTER` (5): `out` is null. `RM_UNCERTAIN_PANIC` (6): the library caught a Rust panic.

On an error nothing is written.

**Example:**

<!-- example -->
```c
rm_uncertain_ratio_result r;
rm_uncertain_ratio_interval(10.0, 0.5, 4.0, 2.4, 0.0, 1.96, &r);
printf("%s %.4f %.4f\n", r.kind == RM_UNCERTAIN_RATIO_OUTSIDE ? "outside" : "other", r.low, r.high);
```

Printed result:

```text
outside -14.1943 1.1387
```

**Method:** It calls the ratio interval of the Rust library (the interval of Fieller); C does not compute it again.

### `rm_uncertain_ratio_interval_of`

**In plain words:** The same interval for two values of the crate; the covariance comes from the shared inputs.

**Call:**

```c
int32_t rm_uncertain_ratio_interval_of(const rm_uncertain *a, const rm_uncertain *b, double k, rm_uncertain_ratio_result *out);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `const rm_uncertain *` | any | the numerator | live, not null |
| `b` | `const rm_uncertain *` | any | the denominator | live, not null |
| `k` | `double` | none | coverage factor | above 0 |
| `out` | `rm_uncertain_ratio_result *` | none | receives `kind`, `low` and `high` | not null |

**Result:** As `rm_uncertain_ratio_interval`. A value divided by itself with a mean more than `k` standard deviations from 0 gives both limits 1.

**Errors:** As `rm_uncertain_ratio_interval`; a null handle gives `RM_UNCERTAIN_NULL_POINTER` (5).

**Example:**

<!-- example -->
```c
rm_uncertain *x;
rm_uncertain_ratio_result r;
rm_uncertain_new(10.0, 0.5, &x);
rm_uncertain_ratio_interval_of(x, x, 1.96, &r);
printf("%.1f %.1f\n", r.low, r.high);
rm_uncertain_free(x);
```

Printed result:

```text
1.0 1.0
```

**Method:** It reads the covariance from the shared inputs and calls the ratio interval of the Rust library.

### `rm_uncertain_covariance`

**In plain words:** Tells you how much two results move together. Use it when you add or compare results that share an input.

**Call:**

```c
int32_t rm_uncertain_covariance(const rm_uncertain *a, const rm_uncertain *b, double *out);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `const rm_uncertain *` | any | the first value | live, not null |
| `b` | `const rm_uncertain *` | any | the second value | live, not null |
| `out` | `double *` | unit of `a` times unit of `b` | receives the covariance | not null |

**Result:** The covariance in `*out`.

**Errors:**

- `RM_UNCERTAIN_NULL_POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM_UNCERTAIN_PANIC` (6): the library caught a Rust panic. Nothing was written. This is a fault in the library: report it.

**Example:**

<!-- example -->
```c
rm_uncertain *x, *y;
double r;
rm_uncertain_new(3.0, 0.1, &x);
rm_uncertain_mul(x, x, &y);
rm_uncertain_covariance(x, y, &r);
printf("%g\n", r);
rm_uncertain_free(x);
rm_uncertain_free(y);
```

Printed result:

```text
0.06
```

**Method:** It sums, over the shared inputs, the two derivatives times the input variance.

### `rm_uncertain_correlation`

**In plain words:** Tells you how strongly two results move together, as a number from -1 to 1. Use it to see if two results are linked.

**Call:**

```c
int32_t rm_uncertain_correlation(const rm_uncertain *a, const rm_uncertain *b, double *out);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `const rm_uncertain *` | any | the first value | live, not null |
| `b` | `const rm_uncertain *` | any | the second value | live, not null |
| `out` | `double *` | no unit | receives the correlation | not null |

**Result:** The correlation in `*out`. It is NaN if either standard deviation is zero.

**Errors:**

- `RM_UNCERTAIN_NULL_POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output.
- `RM_UNCERTAIN_PANIC` (6): the library caught a Rust panic. Nothing was written. This is a fault in the library: report it.

**Example:**

<!-- example -->
```c
rm_uncertain *x, *y;
double r;
rm_uncertain_new(3.0, 0.1, &x);
rm_uncertain_mul(x, x, &y);
rm_uncertain_correlation(x, y, &r);
printf("%g\n", r);
rm_uncertain_free(x);
rm_uncertain_free(y);
```

Printed result:

```text
1
```

**Method:** It divides the covariance by the product of the two standard deviations.

### `rm_uncertain_covariance_matrix`

**In plain words:** Gives a table of how every pair in a list of results moves together. Use it to keep the full picture of a set of results.

**Call:**

```c
int32_t rm_uncertain_covariance_matrix(rm_uncertain *const *values, size_t n, double *out);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `rm_uncertain *const *` | any | array of `n` handles | not null, no null element |
| `n` | `size_t` | count | number of handles | any; `n` too large gives status 2 |
| `out` | `double *` | unit of row times unit of column | receives `n * n` numbers, row by row | room for `n * n` doubles, not null |

**Result:** The `n * n` covariance matrix in `out`, row-major.

**Errors:**

- `RM_UNCERTAIN_DIMENSION_MISMATCH` (2): `n * n` is too large. Use a smaller `n`.
- `RM_UNCERTAIN_NULL_POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output. A null element also gives this status.
- `RM_UNCERTAIN_PANIC` (6): the library caught a Rust panic. Nothing was written. This is a fault in the library: report it.

**Example:**

<!-- example -->
```c
rm_uncertain *v[2];
double m[4];
rm_uncertain_new(1.0, 0.1, &v[0]);
rm_uncertain_new(2.0, 0.2, &v[1]);
rm_uncertain_covariance_matrix(v, 2, m);
printf("%g %g\n%g %g\n", m[0], m[1], m[2], m[3]);
rm_uncertain_free(v[0]);
rm_uncertain_free(v[1]);
```

Printed result:

```text
0.01 0
0 0.04
```

**Method:** It finds the covariance of each pair.

### `rm_uncertain_correlated_values`

**In plain words:** Makes a set of measured values that you know move together. Use it when you have a covariance table from an earlier fit or measurement.

**Call:**

```c
int32_t rm_uncertain_correlated_values(const double *nominals, const double *cov, size_t n, rm_uncertain **out);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nominals` | `const double *` | any | the `n` best guesses | not null |
| `cov` | `const double *` | unit products | `n * n` covariances, row by row | symmetric, finite, positive semidefinite, not null |
| `n` | `size_t` | count | number of values | any |
| `out` | `rm_uncertain **` | - | array of `n` slots for the new handles | not null |

**Result:** `n` new handles in `out[0]` to `out[n-1]`. You own each one and must free each one.

**Errors:**

- `RM_UNCERTAIN_DIMENSION_MISMATCH` (2): the sizes do not fit. Check `n`.
- `RM_UNCERTAIN_NON_FINITE_COVARIANCE` (3): an entry is NaN or infinite. Correct the matrix.
- `RM_UNCERTAIN_NOT_SYMMETRIC` (4): the matrix is not symmetric. Make `cov[i][j]` equal `cov[j][i]`.
- `RM_UNCERTAIN_NOT_POSITIVE_SEMIDEFINITE` (8): the matrix has a negative spread. Correct the matrix.
- `RM_UNCERTAIN_NULL_POINTER` (5): an input or output pointer is null. Pass a live handle and a writable output. This includes `n == 0`.
- `RM_UNCERTAIN_PANIC` (6): the library caught a Rust panic. Nothing was written. This is a fault in the library: report it.

**Example:**

<!-- example -->
```c
double nom[2] = {1.0, 2.0};
double cov[4] = {0.04, 0.01, 0.01, 0.09};
rm_uncertain *v[2];
double c;
rm_uncertain_correlated_values(nom, cov, 2, v);
rm_uncertain_correlation(v[0], v[1], &c);
printf("%g\n", c);
rm_uncertain_free(v[0]);
rm_uncertain_free(v[1]);
```

Printed result:

```text
0.166667
```

**Method:** It splits the matrix with a Cholesky factorisation and builds each value from shared base inputs.

### `rm_uncertain_monte_carlo`

**In plain words:** Tries many random inputs through your formula. Use it to check that the quick method is good for your formula. The feature `mc` must be on.

**Call:**

```c
int32_t rm_uncertain_monte_carlo(rm_uncertain *const *inputs, size_t n, rm_uncertain_mc_fn f, void *user_data, size_t samples, uint64_t seed, rm_uncertain_mc_result *out);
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

**Result:** A `rm_uncertain_mc_result` in `*out`: `mean`, `std_dev`, `low` (2.5 % quantile) and `high` (97.5 % quantile) as `double`, and `samples` as `size_t`.

**Errors:**

- `RM_UNCERTAIN_NULL_POINTER` (5): `inputs`, `f` or `out` is null, or an element is null. Pass valid pointers.
- `RM_UNCERTAIN_DIMENSION_MISMATCH` (2): `n` is too large. Use a smaller `n`.
- `RM_UNCERTAIN_PANIC` (6): the library caught a Rust panic. Nothing was written. This is a fault in the library: report it.
- Zero `samples`, or a covariance that cannot be factored, gives NaN fields and status 0 without calling `f`.

**Example:**

<!-- program -->
```c
#include <stdio.h>
#include "ricemath_uncertain.h"

static double sum(const double *x, size_t n, void *user_data) {
    (void)user_data;
    (void)n;
    return x[0] + x[1];
}

int main(void) {
    rm_uncertain *v[2];
    rm_uncertain_mc_result r;
    rm_uncertain_new(1.0, 0.1, &v[0]);
    rm_uncertain_new(2.0, 0.2, &v[1]);
    rm_uncertain_monte_carlo(v, 2, sum, NULL, 1000, 42, &r);
    printf("%.2f %.2f %zu\n", r.mean, r.std_dev, r.samples);
    rm_uncertain_free(v[0]);
    rm_uncertain_free(v[1]);
    return 0;
}
```

Printed result:

```text
3.00 0.23 1000
```

**Method:** It draws `samples` points from the normal distribution of the inputs with a fixed generator, calls `f` for each, and reports the mean, the standard deviation and the 2.5 % and 97.5 % quantiles.

### `rm_uncertain_status_name`

**In plain words:** Turns a status code into a short word.

**Call:**

```c
const char *rm_uncertain_status_name(int32_t status);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `status` | `int32_t` | - | a status code | any; an unknown code gives `unknown` |

**Result:** A `const char *` text such as `ok` or `invalid_std_dev`. It is static and ends with NUL. Do not free it.

**Errors:**

- It gives no error.

**Example:**

<!-- example -->
```c
printf("%s\n%s\n", rm_uncertain_status_name(0), rm_uncertain_status_name(1));
```

Printed result:

```text
ok
invalid_std_dev
```

**Method:** It looks the code up in a fixed table.

### `rm_uncertain_version`

**In plain words:** Tells the version of the library.

**Call:**

```c
const char *rm_uncertain_version(void);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| (none) | - | - | - | - |

**Result:** A `const char *` such as `0.1.2`. It is static and ends with NUL. Do not free it.

**Errors:**

- It gives no error.

**Example:**

<!-- example -->
```c
printf("%s\n", rm_uncertain_version());
```

Printed result:

```text
0.1.2
```

**Method:** It returns the version text of the Rust core.

### Fits of data with uncertainties

These functions fit a model to data points that have uncertainties. They use `double` only: the Rust core has no `float` form. They take no callback. Every function returns a status code; on an error nothing is written. A plain call comes first: pass `scale = 0`. With `scale` not zero, the covariance is multiplied by chi2 / dof (status 17 when dof is 0). Matrices are row by row. `rm_uncertain_fit_stats` holds `chi2`, `dof` and `scale`.

Fit statuses: `RM_UNCERTAIN_FIT_TOO_FEW_POINTS` (11), `RM_UNCERTAIN_FIT_NON_FINITE` (12), `RM_UNCERTAIN_FIT_INVALID_UNCERTAINTY` (13, an uncertainty is not above zero), `RM_UNCERTAIN_FIT_SINGULAR` (14, for example all x equal), `RM_UNCERTAIN_FIT_NOT_POSITIVE_DEFINITE` (15), `RM_UNCERTAIN_FIT_WORK_TOO_SMALL` (16), `RM_UNCERTAIN_FIT_NO_DEGREES_OF_FREEDOM` (17), `RM_UNCERTAIN_FIT_NO_CONVERGENCE` (18). Lengths that do not fit give `RM_UNCERTAIN_DIMENSION_MISMATCH` (2); a null pointer gives `RM_UNCERTAIN_NULL_POINTER` (5).

### `rm_uncertain_fit_line_weighted`

**In plain words:** Fits the line y = a + b x to points where only y has an uncertainty.

**Call:**

```c
int32_t rm_uncertain_fit_line_weighted(const double *x, const double *y, const double *sy, size_t n, int32_t scale, double *params, double *cov, rm_uncertain_fit_stats *stats);
```

**Inputs:** `x`, `y` (any unit), `sy` (unit of y, above zero), each `n` values, `n >= 2`; `scale` 0 or 1; `params` (2 doubles, a then b); `cov` (4 doubles, row by row); `stats`.

**Result:** `params` = `{a, b}`, `cov` = covariance of `a` and `b`, `stats` = chi2, dof, scale.

**Errors:** statuses 2, 5, 11, 12, 13, 14, 17, 6 (see above).

**Example:**

<!-- example -->
```c
double x[4] = {0, 1, 2, 3}, y[4] = {1, 3, 5, 7}, sy[4] = {0.1, 0.1, 0.1, 0.1};
double p[2], c[4];
rm_uncertain_fit_stats st;
rm_uncertain_fit_line_weighted(x, y, sy, 4, 0, p, c, &st);
printf("%.4f %.4f %zu\n", p[0], p[1], st.dof);
```

Printed result:

```text
1.0000 2.0000 2
```

### `rm_uncertain_fit_line_york`

**In plain words:** Fits y = a + b x when x and y both have uncertainties. `rho` holds the correlation of each pair of errors; pass `NULL` for none.

**Call:**

```c
int32_t rm_uncertain_fit_line_york(const double *x, const double *y, const double *sx, const double *sy, const double *rho, size_t n, int32_t scale, double *params, double *cov, rm_uncertain_fit_stats *stats);
```

**Inputs:** as `rm_uncertain_fit_line_weighted`, plus `sx` (unit of x, zero or above) and `rho` (`NULL` or `n` values inside (-1, 1)).

**Result:** as `rm_uncertain_fit_line_weighted`.

**Errors:** as `rm_uncertain_fit_line_weighted`, and 18 when the iteration does not converge.

**Example:**

<!-- example -->
```c
double x[4] = {0, 1, 2, 3}, y[4] = {1, 3, 5, 7};
double sx[4] = {0.1, 0.1, 0.1, 0.1}, sy[4] = {0.2, 0.2, 0.2, 0.2};
double p[2], c[4];
rm_uncertain_fit_stats st;
rm_uncertain_fit_line_york(x, y, sx, sy, NULL, 4, 0, p, c, &st);
printf("%.4f %.4f\n", p[0], p[1]);
```

Printed result:

```text
1.0000 2.0000
```

### `rm_uncertain_fit_polynomial`

**In plain words:** Fits a polynomial of the given degree to points with an uncertainty in y.

**Call:**

```c
int32_t rm_uncertain_fit_polynomial(const double *x, const double *y, const double *sy, size_t n, size_t degree, int32_t scale, double *params, double *cov, double *work, size_t work_len, rm_uncertain_fit_stats *stats);
```

**Inputs:** as `rm_uncertain_fit_line_weighted`, plus `degree`; `params` has `degree + 1` doubles (lowest power first); `cov` has `(degree + 1)^2`; `work` has at least `rm_uncertain_fit_work_len_normal(degree + 1)` doubles. Shift x to its mean when the degree is above 4.

**Result:** coefficients, their covariance and the statistics.

**Errors:** as `rm_uncertain_fit_line_weighted`, and 16 when `work` is too short.

**Example:**

<!-- example -->
```c
double x[4] = {0, 1, 2, 3}, y[4] = {1, 3, 7, 13}, sy[4] = {0.1, 0.1, 0.1, 0.1};
double p[3], c[9], w[9];
rm_uncertain_fit_stats st;
rm_uncertain_fit_polynomial(x, y, sy, 4, 2, 0, p, c, w, 9, &st);
printf("%.4f %.4f %.4f\n", p[0], p[1], p[2]);
```

Printed result:

```text
1.0000 1.0000 1.0000
```

### `rm_uncertain_fit_linear_model`

**In plain words:** Fits any model that is linear in its parameters. You give the design matrix (row `i` holds the basis functions at point `i`).

**Call:**

```c
int32_t rm_uncertain_fit_linear_model(const double *design, size_t p, const double *y, const double *sy, size_t n, int32_t scale, double *params, double *cov, double *work, size_t work_len, rm_uncertain_fit_stats *stats);
```

**Inputs:** `design` (`n` by `p`, row by row), `p` parameters, `y`, `sy`, `n`; `params` (`p`), `cov` (`p * p`), `work` (at least `rm_uncertain_fit_work_len_normal(p)`).

**Result:** parameters, covariance, statistics.

**Errors:** as `rm_uncertain_fit_polynomial`.

**Example:**

<!-- example -->
```c
double d[8] = {1, 0, 1, 1, 1, 2, 1, 3}, y[4] = {1, 3, 5, 7}, sy[4] = {0.1, 0.1, 0.1, 0.1};
double p[2], c[4], w[4];
rm_uncertain_fit_stats st;
rm_uncertain_fit_linear_model(d, 2, y, sy, 4, 0, p, c, w, 4, &st);
printf("%.4f %.4f\n", p[0], p[1]);
```

Printed result:

```text
1.0000 2.0000
```

### `rm_uncertain_fit_gls`

**In plain words:** Fits a linear model when the errors of the data points are correlated. You give the covariance matrix of the data.

**Call:**

```c
int32_t rm_uncertain_fit_gls(const double *design, size_t p, const double *y, const double *cov_y, size_t n, int32_t scale, double *params, double *cov, double *work, size_t work_len, rm_uncertain_fit_stats *stats);
```

**Inputs:** as `rm_uncertain_fit_linear_model`, with `cov_y` (`n` by `n`, symmetric, positive definite) in place of `sy`; `work` has at least `rm_uncertain_fit_work_len_gls(n, p)` doubles.

**Result:** parameters, covariance, statistics.

**Errors:** as `rm_uncertain_fit_polynomial`, and 15 when `cov_y` is not positive definite.

**Example:**

<!-- example -->
```c
double d[8] = {1, 0, 1, 1, 1, 2, 1, 3}, y[4] = {1, 3, 5, 7};
double cy[16] = {0.01, 0, 0, 0, 0, 0.01, 0, 0, 0, 0, 0.01, 0, 0, 0, 0, 0.01};
double p[2], c[4], w[64];
size_t need;
rm_uncertain_fit_stats st;
rm_uncertain_fit_work_len_gls(4, 2, &need);
rm_uncertain_fit_gls(d, 2, y, cy, 4, 0, p, c, w, need, &st);
printf("%zu %.4f %.4f\n", need, p[0], p[1]);
```

Printed result:

```text
32 1.0000 2.0000
```

### `rm_uncertain_fit_work_len_normal`

**In plain words:** Gives the work length (`p * p` doubles) for the polynomial and linear-model fits.

**Call:**

```c
int32_t rm_uncertain_fit_work_len_normal(size_t p, size_t *out);
```

**Inputs:** `p` (count), `out` (not null). **Result:** `*out = p * p`. **Errors:** 5 for a null `out`; 2 when `p * p` is too large.

**Example:**

<!-- example -->
```c
size_t len;
rm_uncertain_fit_work_len_normal(3, &len);
printf("%zu\n", len);
```

Printed result:

```text
9
```

### `rm_uncertain_fit_work_len_gls`

**In plain words:** Gives the work length of `rm_uncertain_fit_gls`: `n*n + n*p + n + p*p` doubles.

**Call:**

```c
int32_t rm_uncertain_fit_work_len_gls(size_t n, size_t p, size_t *out);
```

**Inputs:** `n`, `p` (counts), `out` (not null). **Result:** the length in `*out`. **Errors:** 5 for a null `out`; 2 on overflow.

**Example:**

<!-- example -->
```c
size_t len;
rm_uncertain_fit_work_len_gls(3, 2, &len);
printf("%zu\n", len);
```

Printed result:

```text
22
```

### `rm_uncertain_line_predict`

**In plain words:** Gives the value and standard deviation of a fitted line at a new x, from `params` and `cov` of a line fit.

**Call:**

```c
int32_t rm_uncertain_line_predict(const double *params, const double *cov, double x, double *value, double *std_dev);
```

**Inputs:** `params` (2), `cov` (4), `x`, `value`, `std_dev` (not null). **Result:** `a + b x` and its first-order standard deviation. **Errors:** 5 for a null pointer.

**Example:**

<!-- example -->
```c
double p[2] = {1.0, 2.0}, c[4] = {0.01, 0, 0, 0.04}, v, s;
rm_uncertain_line_predict(p, c, 3.0, &v, &s);
printf("%.4f %.4f\n", v, s);
```

Printed result:

```text
7.0000 0.6083
```

### `rm_uncertain_fit_parameters`

**In plain words:** Turns fitted parameters and their covariance into `p` handles that know how they move together, so later arithmetic keeps the correlation. Free each handle once.

**Call:**

```c
int32_t rm_uncertain_fit_parameters(const double *params, const double *cov, size_t p, rm_uncertain **out);
```

**Inputs:** `params` (`p`), `cov` (`p * p`, symmetric, positive semidefinite), `p`, `out` (`p` slots). **Result:** `p` new handles. **Errors:** 2, 3, 4, 5, 8 as `rm_uncertain_correlated_values`.

**Example:**

<!-- example -->
```c
double p[2] = {1.0, 2.0}, c[4] = {0.01, 0, 0, 0.04};
rm_uncertain *v[2];
double s;
rm_uncertain_fit_parameters(p, c, 2, v);
rm_uncertain_std_dev(v[1], &s);
printf("%.4f\n", s);
rm_uncertain_free(v[0]);
rm_uncertain_free(v[1]);
```

Printed result:

```text
0.2000
```

### `rm_uncertain_fit_line_bces`

**In plain words:** Fits y = a + b x by the BCES method when x and y have errors and the points may scatter more than the errors say. `line` picks the estimator.

**Call:**

```c
int32_t rm_uncertain_fit_line_bces(const double *x, const double *y, const double *sx, const double *sy, const double *rho, size_t n, int32_t line, double *params, double *cov, rm_uncertain_bces_stats *stats);
```

**Inputs:** `x`, `y` (`n` values), `sx`, `sy` (`n` values, zero or above, unit of x and y), `rho` (`NULL` or `n` values inside (-1, 1)), `n`. `params` has 2 and `cov` has 4 numbers; `cov` is row by row. `line` is 0 for y on x, 1 for x on y, 2 for the bisector and 3 for the orthogonal line. `stats` is not null.

**Result:** `params` = [a, b], `cov`, and `stats` with `mean_x`, `mean_y` and `intrinsic_variance` (in y squared; it can be negative).

**Errors:** 2 when the lengths differ, 5 for a null pointer, and the error codes of `rm_uncertain_fit_line_york` for bad uncertainties. On an error nothing is written. Status 2 also for a `line` outside 0 to 3.

**Example:**

<!-- example -->
```c
double x[6] = {0, 1, 2, 3, 4, 5}, y[6] = {1.3, 2.6, 5.4, 6.5, 9.4, 10.5};
double sx[6] = {0.1, 0.1, 0.1, 0.1, 0.1, 0.1}, sy[6] = {0.2, 0.2, 0.2, 0.2, 0.2, 0.2};
double p[2], c[4];
rm_uncertain_bces_stats st;
rm_uncertain_fit_line_bces(x, y, sx, sy, NULL, 6, 0, p, c, &st);
printf("%.4f %.4f %.4f\n", p[0], p[1], st.mean_x);
```

Printed result:

```text
1.1120 1.9352 2.5000
```

### `rm_uncertain_line_chi2`

**In plain words:** Gives chi squared of the line y = a + b x for points with errors in x and y. `intrinsic_sd` adds a scatter in y.

**Call:**

```c
int32_t rm_uncertain_line_chi2(const double *x, const double *y, const double *sx, const double *sy, const double *rho, size_t n, const double *params, double intrinsic_sd, double *out);
```

**Inputs:** `x`, `y` (`n` values), `sx`, `sy` (`n` values, zero or above, unit of x and y), `rho` (`NULL` or `n` values inside (-1, 1)), `n`.  `params` (2 numbers [a, b]), `intrinsic_sd` (zero or above, unit of y), `out` (not null).

**Result:** Chi squared, without a unit.

**Errors:** 2 when the lengths differ, 5 for a null pointer, and the error codes of `rm_uncertain_fit_line_york` for bad uncertainties. On an error nothing is written.

**Example:**

<!-- example -->
```c
double x[6] = {0, 1, 2, 3, 4, 5}, y[6] = {1.3, 2.6, 5.4, 6.5, 9.4, 10.5};
double sx[6] = {0.1, 0.1, 0.1, 0.1, 0.1, 0.1}, sy[6] = {0.2, 0.2, 0.2, 0.2, 0.2, 0.2};
double q[2] = {1.0, 2.0}, v;
rm_uncertain_line_chi2(x, y, sx, sy, NULL, 6, q, 0.0, &v);
printf("%.4f\n", v);
```

Printed result:

```text
13.3750
```

### `rm_uncertain_line_ln_likelihood`

**In plain words:** Gives the natural logarithm of the likelihood of the line y = a + b x with a scatter in y. The true x has a flat distribution.

**Call:**

```c
int32_t rm_uncertain_line_ln_likelihood(const double *x, const double *y, const double *sx, const double *sy, const double *rho, size_t n, const double *params, double intrinsic_sd, double *out);
```

**Inputs:** As `rm_uncertain_line_chi2`.

**Result:** The log likelihood.

**Errors:** 2 when the lengths differ, 5 for a null pointer, and the error codes of `rm_uncertain_fit_line_york` for bad uncertainties. On an error nothing is written.

**Example:**

<!-- example -->
```c
double x[6] = {0, 1, 2, 3, 4, 5}, y[6] = {1.3, 2.6, 5.4, 6.5, 9.4, 10.5};
double sx[6] = {0.1, 0.1, 0.1, 0.1, 0.1, 0.1}, sy[6] = {0.2, 0.2, 0.2, 0.2, 0.2, 0.2};
double q[2] = {1.0, 2.0}, v;
rm_uncertain_line_ln_likelihood(x, y, sx, sy, NULL, 6, q, 0.0, &v);
printf("%.4f\n", v);
```

Printed result:

```text
-4.6239
```

### `rm_uncertain_fit_line_scatter`

**In plain words:** Fits a line and finds the scatter in y that makes chi squared per degree of freedom equal to 1.

**Call:**

```c
int32_t rm_uncertain_fit_line_scatter(const double *x, const double *y, const double *sx, const double *sy, const double *rho, size_t n, double *params, double *cov, rm_uncertain_line_scatter_fit *out);
```

**Inputs:** `x`, `y` (`n` values), `sx`, `sy` (`n` values, zero or above, unit of x and y), `rho` (`NULL` or `n` values inside (-1, 1)), `n`. `params` has 2 and `cov` has 4 numbers; `cov` is row by row. `out` is not null.

**Result:** `params`, `cov`, and `out` with `intrinsic_sd`, `chi2` and `dof` (n - 2).

**Errors:** 2 when the lengths differ, 5 for a null pointer, and the error codes of `rm_uncertain_fit_line_york` for bad uncertainties. On an error nothing is written. Status 2 also for fewer than 3 points.

**Example:**

<!-- example -->
```c
double x[6] = {0, 1, 2, 3, 4, 5}, y[6] = {1.3, 2.6, 5.4, 6.5, 9.4, 10.5};
double sx[6] = {0.1, 0.1, 0.1, 0.1, 0.1, 0.1}, sy[6] = {0.2, 0.2, 0.2, 0.2, 0.2, 0.2};
double p[2], c[4];
rm_uncertain_line_scatter_fit f;
rm_uncertain_fit_line_scatter(x, y, sx, sy, NULL, 6, p, c, &f);
printf("%.4f %.4f %.4f %zu\n", f.intrinsic_sd, p[0], p[1], f.dof);
```

Printed result:

```text
0.4052 1.1175 1.9330 4
```

### `rm_uncertain_line_scatter_at_chi2`

**In plain words:** Fits a line and finds the smallest scatter in y for which chi squared is not above a target.

**Call:**

```c
int32_t rm_uncertain_line_scatter_at_chi2(const double *x, const double *y, const double *sx, const double *sy, const double *rho, size_t n, double target_chi2, double *params, double *cov, rm_uncertain_line_scatter_fit *out);
```

**Inputs:** `x`, `y` (`n` values), `sx`, `sy` (`n` values, zero or above, unit of x and y), `rho` (`NULL` or `n` values inside (-1, 1)), `n`. `params` has 2 and `cov` has 4 numbers; `cov` is row by row. `target_chi2` (above 0), `out` is not null.

**Result:** As `rm_uncertain_fit_line_scatter`.

**Errors:** 2 when the lengths differ, 5 for a null pointer, and the error codes of `rm_uncertain_fit_line_york` for bad uncertainties. On an error nothing is written.

**Example:**

<!-- example -->
```c
double x[6] = {0, 1, 2, 3, 4, 5}, y[6] = {1.3, 2.6, 5.4, 6.5, 9.4, 10.5};
double sx[6] = {0.1, 0.1, 0.1, 0.1, 0.1, 0.1}, sy[6] = {0.2, 0.2, 0.2, 0.2, 0.2, 0.2};
double p[2], c[4];
rm_uncertain_line_scatter_fit f;
rm_uncertain_line_scatter_at_chi2(x, y, sx, sy, NULL, 6, 3.0, p, c, &f);
printf("%.4f %.4f %.4f %zu\n", f.intrinsic_sd, p[0], p[1], f.dof);
```

Printed result:

```text
0.4946 1.1203 1.9319 4
```

### `rm_uncertain_fit_line_scatter_ml`

**In plain words:** Fits the line and the scatter in y together by maximum likelihood.

**Call:**

```c
int32_t rm_uncertain_fit_line_scatter_ml(const double *x, const double *y, const double *sx, const double *sy, const double *rho, size_t n, double *params, double *cov, rm_uncertain_line_scatter_ml_fit *out);
```

**Inputs:** `x`, `y` (`n` values), `sx`, `sy` (`n` values, zero or above, unit of x and y), `rho` (`NULL` or `n` values inside (-1, 1)), `n`. `params` has 2 and `cov` has 4 numbers; `cov` is row by row. `out` is not null.

**Result:** `params`, `cov`, and `out` with `intrinsic_sd`, `intrinsic_variance`, `intrinsic_variance_sd` (NaN when there is none) and `ln_likelihood`.

**Errors:** 2 when the lengths differ, 5 for a null pointer, and the error codes of `rm_uncertain_fit_line_york` for bad uncertainties. On an error nothing is written. Status 2 also for fewer than 4 points; the code for no convergence is the same as in `rm_uncertain_fit_line_york`.

**Example:**

<!-- example -->
```c
double x[6] = {0, 1, 2, 3, 4, 5}, y[6] = {1.3, 2.6, 5.4, 6.5, 9.4, 10.5};
double sx[6] = {0.1, 0.1, 0.1, 0.1, 0.1, 0.1}, sy[6] = {0.2, 0.2, 0.2, 0.2, 0.2, 0.2};
double p[2], c[4];
rm_uncertain_line_scatter_ml_fit f;
rm_uncertain_fit_line_scatter_ml(x, y, sx, sy, NULL, 6, p, c, &f);
printf("%.4f %.4f %.4f\n", f.intrinsic_sd, p[0], p[1]);
```

Printed result:

```text
0.2894 1.1286 1.9286
```

### `rm_uncertain_line_bayes_work_len`

**In plain words:** Gives the number of doubles that the work array of `rm_uncertain_fit_line_bayes` needs.

**Call:**

```c
int32_t rm_uncertain_line_bayes_work_len(size_t n, size_t components, size_t *out);
```

**Inputs:** `n` points, `components` mixture components, `out` (not null).

**Result:** 4 n + 7 components.

**Errors:** 5 for a null pointer.

**Example:**

<!-- example -->
```c
size_t w;
rm_uncertain_line_bayes_work_len(6, 3, &w);
printf("%zu\n", w);
```

Printed result:

```text
45
```

### `rm_uncertain_fit_line_bayes`

**In plain words:** Fits a line y = a + b x by a Bayesian sampler. x and y may have errors, the points may scatter, and y may be only an upper limit.

**Call:**

```c
int32_t rm_uncertain_fit_line_bayes(const double *x, const double *y, const double *sx, const double *sy, const double *rho, const uint8_t *upper_limit, size_t n, const rm_uncertain_line_bayes_options *options, double *work, size_t work_len, double *chain, size_t chain_len, double *params, double *cov, rm_uncertain_line_bayes_fit *out);
```

**Inputs:** As `rm_uncertain_fit_line_scatter`, plus `upper_limit` (`NULL` or one byte per point, not zero for an upper limit; such a point needs `sy` above zero and no correlation), `options` (not null; `components`, `burn_in`, `samples`, `thin`, `seed`; the Rust defaults are 3, 5000, 20000, 1, 0), `work` of `work_len` doubles (see `rm_uncertain_line_bayes_work_len`) and `chain` (`NULL` or `chain_len` of at least 3 times `samples` doubles; it gets a, b and the scatter of each kept sweep).

**Result:** `params` and `cov` are the posterior means and covariance of [a, b]. `out` has `scatter_mean`, `scatter_sd` and `samples`.

**Errors:** 2 when the lengths differ, 5 for a null pointer, and the error codes of `rm_uncertain_fit_line_york` for bad uncertainties. On an error nothing is written. Status 2 also for too few points that are no upper limit, an option out of range, or a work or chain array that is too short.

**Example:**

<!-- example -->
```c
double x[8] = {0, 1, 2, 3, 4, 5, 6, 7}, y[8] = {1.3, 2.6, 5.4, 6.5, 9.4, 10.5, 13.2, 14.1};
double sx[8], sy[8], work[53], p[2], c[4];
uint8_t up[8] = {0, 0, 0, 0, 0, 0, 0, 1};
rm_uncertain_line_bayes_options o = {3, 200, 500, 1, 7};
rm_uncertain_line_bayes_fit f;
int i;
for (i = 0; i < 8; i++) {
    sx[i] = 0.1;
    sy[i] = 0.2;
}
rm_uncertain_fit_line_bayes(x, y, sx, sy, NULL, up, 8, &o, work, 53, NULL, 0, p, c, &f);
printf("%zu %.1f %.1f\n", f.samples, p[0], p[1]);
```

Printed result:

```text
500 1.3 1.9
```

## Prebuilt archives

Prebuilt archives are on the release page: https://github.com/ricemath/ricemath-uncertain/releases

Each normal archive is named `ricemath-uncertain-capi-<version>-<target>.tar.gz`. On Windows, the name ends in `.zip`. An archive for a fixed processor level is named `ricemath-uncertain-capi-<version>-<target>-<level>`, with the same ending.

These archives are on the release page. The normal archive of a target is first and is the recommended one: it is built for the baseline processor and runs on every processor of its target.

| Archive | Target | Level | Use |
|---|---|---|---|
| `ricemath-uncertain-capi-<version>-x86_64-unknown-linux-gnu` | `x86_64-unknown-linux-gnu` | baseline | Recommended |
| `ricemath-uncertain-capi-<version>-aarch64-unknown-linux-gnu` | `aarch64-unknown-linux-gnu` | baseline | Recommended |
| `ricemath-uncertain-capi-<version>-x86_64-apple-darwin` | `x86_64-apple-darwin` | baseline | Recommended |
| `ricemath-uncertain-capi-<version>-aarch64-apple-darwin` | `aarch64-apple-darwin` | baseline | Recommended |
| `ricemath-uncertain-capi-<version>-x86_64-pc-windows-msvc` | `x86_64-pc-windows-msvc` | baseline | Recommended |
| `ricemath-uncertain-capi-<version>-aarch64-pc-windows-msvc` | `aarch64-pc-windows-msvc` | baseline | Recommended |
| `ricemath-uncertain-capi-<version>-x86_64-unknown-linux-gnu-x86-64-v3` | `x86_64-unknown-linux-gnu` | x86-64-v3 | Processors with AVX2 |
| `ricemath-uncertain-capi-<version>-x86_64-unknown-linux-gnu-x86-64-v4` | `x86_64-unknown-linux-gnu` | x86-64-v4 | Processors with AVX-512 |
| `ricemath-uncertain-capi-<version>-x86_64-pc-windows-msvc-x86-64-v3` | `x86_64-pc-windows-msvc` | x86-64-v3 | Processors with AVX2 |
| `ricemath-uncertain-capi-<version>-x86_64-pc-windows-msvc-x86-64-v4` | `x86_64-pc-windows-msvc` | x86-64-v4 | Processors with AVX-512 |

The level archives give the same result bits as the normal archive: they are built without fused multiply-add, and the release replays the stored test results on each one. If a build machine has no AVX-512, the x86-64-v4 archive is built and not run. The release text then says `<target> <level>: built and not run`.

A program stops with an illegal instruction on a processor below the level of its archive. To see the level of a Linux processor, run `/lib64/ld-linux-x86-64.so.2 --help`. The list at its end shows `x86-64-v3 (supported, searched)` and so on for each level that the processor has. If you are not sure, use the normal archive.

Each archive holds the C header, the shared library, the static library, and the licence files.

Download `SHA256SUMS.txt` from the same release. Then run this command in the download folder:

```
sha256sum -c SHA256SUMS.txt
```

## Errors

Most functions return an `int32_t` status. `RM_UNCERTAIN_OK` (0) means success. Read the detail of an error with `rm_uncertain_status_name(status)`. It gives a short text such as `invalid_std_dev`, or `unknown` for a code that it does not know. Do not free that text. `rm_uncertain_version` also gives static text.

| Constant | Value | `rm_uncertain_status_name` | Cause and what to correct |
|---|---:|---|---|
| `RM_UNCERTAIN_OK` | 0 | `ok` | Success |
| `RM_UNCERTAIN_INVALID_STD_DEV` | 1 | `invalid_std_dev` | Negative or NaN standard deviation. Give zero or more. |
| `RM_UNCERTAIN_DIMENSION_MISMATCH` | 2 | `dimension_mismatch` | Covariance dimensions differ or are too large. Fix `n`. |
| `RM_UNCERTAIN_NON_FINITE_COVARIANCE` | 3 | `non_finite_covariance` | Nonfinite covariance entry. Fix the entry. |
| `RM_UNCERTAIN_NOT_SYMMETRIC` | 4 | `not_symmetric` | Asymmetric covariance matrix. Make it symmetric. |
| `RM_UNCERTAIN_NULL_POINTER` | 5 | `null_pointer` | Null input or output pointer. Pass a valid pointer. |
| `RM_UNCERTAIN_PANIC` | 6 | `panic` | A Rust panic was caught. Report it as a fault. |
| `RM_UNCERTAIN_UNKNOWN_ERROR` | 7 | `unknown_error` | Unrecognized core error. Report it. |
| `RM_UNCERTAIN_NOT_POSITIVE_SEMIDEFINITE` | 8 | `not_positive_semidefinite` | Indefinite covariance matrix. Correct it. |
| `RM_UNCERTAIN_VAR_ID_EXHAUSTED` | 9 | `var_id_exhausted` | Independent input identities exhausted. Restart the program. |
| `RM_UNCERTAIN_NOT_AN_INPUT` | 10 | `not an input` | Value does not depend on exactly one independent input. |
| `RM_UNCERTAIN_INEXACT_INTEGER` | 33 | `inexact_integer` | Whole number cannot be held exactly in a `double`. |

`rm_uncertain_free` gives no status. A failed memory allocation stops the process, and no code can catch that.

## Text forms and weighted mean

These functions write a value with its uncertainty as text, read such text, and combine measurements. They take no callback. Every function returns a status code; on an error the outputs stay as they were. The text is UTF-8. The functions of the text part are the same in the Rust core (`ricemath_uncertain::format`); the combination functions are the same as `ricemath_uncertain::combine`. The functions use `double`, except `rm_uncertain_format_f32`, which uses `float`; the sums of the combination lose too much in `float`, so there is no `float` form. Status 27 means that an option code is outside its range.

### `rm_uncertain_format`

**In plain words:** Writes `value ± uncertainty` as UTF-8 text into your buffer, for example `1.234+/-0.056`. The text has no end mark of the C kind in its length; a zero byte follows it when it fits.

**Call:**

```c
int32_t rm_uncertain_format(double value, double uncertainty, const rm_uncertain_format_options *options, uint8_t *buf, size_t cap, size_t *needed);
```

**Inputs:** `options` must not be `NULL` (it gives status 5). The default is `{2, 0, 0, 0}`: two digits, `+/-`, exponent only when the number is very small or large. It points to `digits` (1, 2 or 3), `style` (0 `+/-`, 1 `±`, 2 parenthesis, 3 LaTeX, 4 percent), `exponent` (0 auto, 1 never, 2 always, 3 engineering) and `always_sign` (0 or 1). `buf` has `cap` bytes; it may be `NULL` when `cap` is 0.

**Result:** `*needed` always holds the length of the text without the zero byte. The text and the zero byte are written when `needed < cap`. When the buffer is too small, call again with a buffer of `needed + 1` bytes.

**Errors:** 19 for a negative uncertainty; 20 when the number has too many digits; 27 for a bad option code; 5 for a null `needed`.

**Example:**

<!-- example -->
```c
uint8_t buf[32];
size_t needed;
rm_uncertain_format_options options = {2, 0, 0, 0};
rm_uncertain_format(1.234, 0.056, &options, buf, sizeof buf, &needed);
printf("%s %zu\n", (char *)buf, needed);
```

Printed result:

```text
1.234+/-0.056 13
```

### `rm_uncertain_format_f32`

**In plain words:** The same as `rm_uncertain_format` for `float` inputs.

**Call:**

```c
int32_t rm_uncertain_format_f32(float value, float uncertainty, const rm_uncertain_format_options *options, uint8_t *buf, size_t cap, size_t *needed);
```

**Inputs:** As `rm_uncertain_format`, with `float` value and uncertainty.

**Result:** As `rm_uncertain_format`.

**Errors:** As `rm_uncertain_format`.

### `rm_uncertain_parse`

**In plain words:** Reads text such as `1.234(56)`, `1.234+/-0.056`, `1.234 ± 0.056` or a LaTeX form, and gives the value and the uncertainty.

**Call:**

```c
int32_t rm_uncertain_parse(const uint8_t *text, size_t len, int32_t implied_last_digit, double *value, double *uncertainty, int32_t *err_kind, size_t *err_pos);
```

**Inputs:** `text` has `len` bytes (no zero byte needed). With `implied_last_digit` 1, a plain number such as `1.5` gets an uncertainty of 1 at its last digit; with 0 it gets 0. `err_kind` and `err_pos` may be `NULL`.

**Result:** `*value` and `*uncertainty` are written on success.

**Errors:** 21 when the text is wrong. Then `*err_kind` holds the kind (0 empty, 1 no digits, 2 two decimal points, 3 bad exponent, 4 missing `)`, 5 negative uncertainty, 6 unexpected character, 7 trailing text, 8 too long, 9 invalid uncertainty) and `*err_pos` holds the byte position. Text that is not UTF-8 gives 21 with kind 6.

**Example:**

<!-- example -->
```c
double v, u;
rm_uncertain_parse((const uint8_t *)"1.234(56)", 9, 0, &v, &u, NULL, NULL);
printf("%.3f %.3f\n", v, u);
```

Printed result:

```text
1.234 0.056
```

### `rm_uncertain_weighted_mean`

**In plain words:** Combines measurements of one quantity with their standard deviations. The result holds the mean, the internal uncertainty, `chi2`, the degrees of freedom, the Birge ratio and `u_external = u_internal * birge_ratio`.

**Call:**

```c
int32_t rm_uncertain_weighted_mean(const double *values, const double *u, size_t n, rm_uncertain_combine_result *out);
```

**Inputs:** `values` and `u` have `n` entries; `u` is above zero (same unit as `values`).

**Result:** `*out` is written.

**Errors:** 22 when `n` is 0; 23 for a NaN or infinite input; 24 for an invalid standard deviation; 5 for a null pointer.

**Example:**

<!-- example -->
```c
double x[2] = {10.0, 12.0}, u[2] = {1.0, 2.0};
rm_uncertain_combine_result r;
rm_uncertain_weighted_mean(x, u, 2, &r);
printf("%.4f %.4f\n", r.mean, r.u_external);
```

Printed result:

```text
10.4000 0.8000
```

### `rm_uncertain_weighted_mean_scaled`

**In plain words:** The same as `rm_uncertain_weighted_mean`, but `u_external = u_internal * max(1, birge_ratio)`.

**Call:**

```c
int32_t rm_uncertain_weighted_mean_scaled(const double *values, const double *u, size_t n, rm_uncertain_combine_result *out);
```

**Inputs:** As `rm_uncertain_weighted_mean`.

**Result:** As `rm_uncertain_weighted_mean`.

**Errors:** As `rm_uncertain_weighted_mean`.

**Example:**

<!-- example -->
```c
double x[2] = {10.0, 12.0}, u[2] = {1.0, 2.0};
rm_uncertain_combine_result r;
rm_uncertain_weighted_mean_scaled(x, u, 2, &r);
printf("%.4f\n", r.u_external);
```

Printed result:

```text
0.8944
```

### `rm_uncertain_combine_work_len`

**In plain words:** Gives the length of the work buffer that `rm_uncertain_weighted_mean_correlated` needs: `n*n + 2*n` doubles.

**Call:**

```c
int32_t rm_uncertain_combine_work_len(size_t n, size_t *out);
```

**Inputs:** `n` entries.

**Result:** `*out` holds the number of doubles.

**Errors:** 5 for a null `out`; 24 when the length does not fit.

**Example:**

<!-- example -->
```c
size_t len;
rm_uncertain_combine_work_len(2, &len);
printf("%zu\n", len);
```

Printed result:

```text
8
```

### `rm_uncertain_weighted_mean_correlated`

**In plain words:** The weighted mean of measurements whose errors are correlated.

**Call:**

```c
int32_t rm_uncertain_weighted_mean_correlated(const double *values, const double *cov, size_t n, double *work, size_t work_len, rm_uncertain_combine_result *out);
```

**Inputs:** `values` has `n` entries; `cov` is the covariance matrix, `n` by `n`, row by row, in the square of the unit of `values`; `work` has `work_len` doubles.

**Result:** `*out` is written.

**Errors:** As `rm_uncertain_weighted_mean`, and 26 when `work_len` is too small; 25 when the matrix is not positive definite.

**Example:**

<!-- example -->
```c
double x[2] = {10.0, 12.0}, cov[4] = {1.0, 0.0, 0.0, 4.0}, work[8];
rm_uncertain_combine_result r;
rm_uncertain_weighted_mean_correlated(x, cov, 2, work, 8, &r);
printf("%.4f\n", r.mean);
```

Printed result:

```text
10.4000
```

### `rm_uncertain_weights_of_mean`

**In plain words:** Gives the weight of each measurement in the weighted mean. The weights sum to 1.

**Call:**

```c
int32_t rm_uncertain_weights_of_mean(const double *u, size_t n, double *weights);
```

**Inputs:** `u` has `n` standard deviations above zero.

**Result:** `weights` has `n` entries.

**Errors:** As `rm_uncertain_weighted_mean`.

**Example:**

<!-- example -->
```c
double u[2] = {1.0, 2.0}, w[2];
rm_uncertain_weights_of_mean(u, 2, w);
printf("%.2f %.2f\n", w[0], w[1]);
```

Printed result:

```text
0.80 0.20
```

### `rm_uncertain_agrees_within`

**In plain words:** Tests whether two measurements agree within `k` standard deviations of their difference. `correlation` is the correlation of the two errors, inside [-1, 1].

**Call:**

```c
int32_t rm_uncertain_agrees_within(double a, double u_a, double b, double u_b, double correlation, double k, int32_t *agrees);
```

**Inputs:** Values and standard deviations in one unit; `k` is above zero.

**Result:** `*agrees` is 1 when the difference is within `k` sigma, else 0.

**Errors:** 23 for a NaN or infinite input; 24 for an invalid standard deviation, correlation or `k`; 5 for a null pointer.

**Example:**

<!-- example -->
```c
int32_t ok;
rm_uncertain_agrees_within(10.0, 1.0, 12.0, 2.0, 0.0, 2.0, &ok);
printf("%d\n", (int)ok);
```

Printed result:

```text
1
```

### `rm_uncertain_weighted_mean_of`

**In plain words:** The weighted mean of values of the library. The result is a value that keeps the dependence on its sources, so you can go on with it.

**Call:**

```c
int32_t rm_uncertain_weighted_mean_of(const rm_uncertain *const *values, size_t n, rm_uncertain **out, rm_uncertain_combine_result *stats);
```

**Inputs:** `values` has `n` live handles. `stats` may be `NULL`.

**Result:** `*out` is a new handle; free it with `rm_uncertain_free`. `*stats` is written when it is not `NULL`.

**Errors:** As `rm_uncertain_weighted_mean`.

## Number types

- `double` is an IEEE 754 binary64 number. All values, derivatives and results are `double`.
- `size_t` gives counts and sizes. `uint64_t` gives the Monte Carlo `seed`. `int32_t` gives the exponent of `rm_uncertain_powi` (-2147483648 to 2147483647) and every status.
- `rm_uncertain_mc_result` has `double mean`, `std_dev`, `low`, `high` and `size_t samples`.
- `rm_uncertain_mc_fn` is `double (*)(const double *x, size_t n, void *user_data)`.
- Single precision (`f32`) is not in the C library. Use `double`.
- Results have the same bits on every platform, because all math goes through the `libm` crate.

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/validation-report.json) records test results of the Rust core against two references. The references are `uncertainties` 3.2.4 and mpmath 1.3.0 derivatives at 50 decimal digits. For arithmetic, the largest relative errors are `2.12e-15` and `3.16e-15`, in that order. For math functions, they are `9.53e-11` and `9.42e-14`. These are results for test cases. They are not bounds for each input. The tests of the C library replay every test case through the C functions and compare the bits with the Rust core.

## Release notes

Newest first. The [full CHANGELOG.md](https://github.com/ricemath/ricemath-uncertain/blob/main/CHANGELOG.md) lists all changes.

- Unreleased: `rm_uncertain_monte_carlo` runs a Monte Carlo check with a C callback.
- Unreleased: `rm_uncertain_covariance_matrix` gives the covariance matrix of many handles.
- Unreleased: first version of the C library: a static and a shared library, with the header `capi/include/ricemath_uncertain.h`.
- The Rust core under it is version 0.1.1 (2026-12-08): first-order propagation with full correlation tracking, and the math functions of one and two values.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-uncertain/issues).

## Technical notes

- The C library has no formula of its own. All calculations use the first-order propagation of the Rust crate, with full correlation tracking.
- Core calls catch unwinding Rust panics and return `RM_UNCERTAIN_PANIC` without writing outputs. `rm_uncertain_free` also catches them.
- Input reads finish before output writes. The only global state is the core's atomic input identity counter.
- Monte Carlo: null `inputs`, `f` or `out` gives status 5, even for `n == 0`, before the check that `n` is less than `isize::MAX / sizeof(rm_uncertain *)` (status 2). `f` runs exactly `samples` times, on the calling thread, one call at a time. `x` is valid only during the call. The callback must not unwind and may call other functions of this library. The method, generator and seed rule are in [Monte Carlo mode](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/monte-carlo.md): the same seed gives the same bits on every platform for the same inputs and callback.
- An exact value has zero uncertainty, as described in [derivatives](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/derivatives.md). Correlation is NaN if either standard deviation is zero. The undefined derivative is design point U4 in `PLAN.md`.
- The gate builds the libraries, runs a C99 smoke test under address and undefined-behaviour checks, compiles the header as C++11, and checks that the header declares exactly the functions that the crate exports.
- The C library does not expose the fixed-size type `UncertainN` or a `no_std` build for microcontrollers.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-uncertain/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-uncertain/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

