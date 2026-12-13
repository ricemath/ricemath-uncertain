# ricemath-uncertain, for C

**Languages:** [Rust](https://github.com/ricemath/ricemath-uncertain/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-uncertain/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-uncertain/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-uncertain/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#vb)

Every measurement has a small error. A tape measure may be wrong by a millimetre. A scale may be wrong by a gram. This library lets you write a formula with such numbers. It then tells you how big the error in the answer is.

Each number has a best guess and an uncertainty. The uncertainty tells you how far the true value can be from the guess. The library follows the uncertainty through each step of your formula.

For example, you measure a room that is 4.00 m long, with an error of 0.02 m, and 3.00 m wide, with an error of 0.01 m. You want the floor area. The library gives 12.00 square metres, and tells you the area is uncertain by about 0.07 square metres. You then know how much paint or floor board to buy.

Engineers, scientists, students and makers use it. You use it when your answer depends on measured numbers. This page shows how to use it from C. The header also works in C++.

## Install

The C library is in this repository. It is not in a package registry. Build it from a checkout of the repository.
You need a Rust toolchain (version 1.85 or later) and a C99 compiler. The build works on Linux, macOS and Windows; the commands below are for Linux.

Build the static and shared libraries from the repository root:

```sh
cargo build --release -p ricemath-uncertain-capi
```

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

The import line is:

```c
#include "ricemath_uncertain.h"
```

The header also works in C++ (version C++11 or later). It wraps its declarations in `extern "C"`.

## Quick start

This program gets a result. A room is 4.00 m long (error 0.02 m) and 3.00 m wide (error 0.01 m). It prints the floor area and its uncertainty.

```c
#include "ricemath_uncertain.h"
#include <stdio.h>

int main(void)
{
    rm_uncertain *length = NULL;
    rm_uncertain *width = NULL;
    rm_uncertain *area = NULL;
    double nominal;
    double deviation;
    if (rm_uncertain_new(4.00, 0.02, &length) != RM_UNCERTAIN_OK ||
        rm_uncertain_new(3.00, 0.01, &width) != RM_UNCERTAIN_OK ||
        rm_uncertain_mul(length, width, &area) != RM_UNCERTAIN_OK ||
        rm_uncertain_nominal(area, &nominal) != RM_UNCERTAIN_OK ||
        rm_uncertain_std_dev(area, &deviation) != RM_UNCERTAIN_OK) {
        return 1;
    }
    printf("area: %.4f +/- %.4f\n", nominal, deviation);
    rm_uncertain_free(area);
    rm_uncertain_free(width);
    rm_uncertain_free(length);
    return 0;
}
```

```text
area: 12.0000 +/- 0.0721
```

This program shows an error. A negative standard deviation is not valid, so `rm_uncertain_new` returns status 1.

```c
#include "ricemath_uncertain.h"
#include <stdio.h>

int main(void)
{
    rm_uncertain *x = NULL;
    int32_t status = rm_uncertain_new(1.0, -0.5, &x);
    if (status != RM_UNCERTAIN_OK) {
        printf("status: %d %s\n", (int)status, rm_uncertain_status_name(status));
        return 0;
    }
    rm_uncertain_free(x);
    return 1;
}
```

```text
status: 1 invalid_std_dev
```

## Functions

A **handle** is an opaque `rm_uncertain *`. It holds a value and its uncertainty. You own each handle that the library gives you. Free it once with `rm_uncertain_free`.

Most functions return an `int32_t` status and write the result through the last argument. Check the status before you use the result. On an error, no output changes.

The examples below run inside the program of this block. It creates `x` (4, standard deviation 0.1), `y` (3, standard deviation 0.2) and `u` (0.5, standard deviation 0.01), and frees them at the end. Each example replaces the marked line:

<!-- example setup -->
```c
#include "ricemath_uncertain.h"
#include <stdio.h>

static void show(const char *name, const rm_uncertain *v)
{
    double nominal;
    double deviation;
    if (rm_uncertain_nominal(v, &nominal) != RM_UNCERTAIN_OK ||
        rm_uncertain_std_dev(v, &deviation) != RM_UNCERTAIN_OK) {
        printf("%s: error\n", name);
        return;
    }
    printf("%s: %.6g %.6g\n", name, nominal, deviation);
}

int main(void)
{
    rm_uncertain *x = NULL; /* 4 with standard deviation 0.1 */
    rm_uncertain *y = NULL; /* 3 with standard deviation 0.2 */
    rm_uncertain *u = NULL; /* 0.5 with standard deviation 0.01 */
    rm_uncertain *r = NULL;
    double d = 0.0;
    (void)d;
    (void)show;
    rm_uncertain_new(4.0, 0.1, &x);
    rm_uncertain_new(3.0, 0.2, &y);
    rm_uncertain_new(0.5, 0.01, &u);
    /* the example goes here */
    rm_uncertain_free(r);
    rm_uncertain_free(u);
    rm_uncertain_free(y);
    rm_uncertain_free(x);
    return 0;
}
```

Index of the functions:

- Making and reading uncertain numbers: [`rm_uncertain_new`](#rm_uncertain_new), [`rm_uncertain_exact`](#rm_uncertain_exact), [`rm_uncertain_free`](#rm_uncertain_free), [`rm_uncertain_clone`](#rm_uncertain_clone), [`rm_uncertain_nominal`](#rm_uncertain_nominal), [`rm_uncertain_std_dev`](#rm_uncertain_std_dev), [`rm_uncertain_variance`](#rm_uncertain_variance), [`rm_uncertain_derivative`](#rm_uncertain_derivative)
- Arithmetic: [`rm_uncertain_neg`](#rm_uncertain_neg), [`rm_uncertain_add`](#rm_uncertain_add), [`rm_uncertain_sub`](#rm_uncertain_sub), [`rm_uncertain_mul`](#rm_uncertain_mul), [`rm_uncertain_div`](#rm_uncertain_div), [`rm_uncertain_abs`](#rm_uncertain_abs), [`rm_uncertain_log`](#rm_uncertain_log), [`rm_uncertain_powf`](#rm_uncertain_powf), [`rm_uncertain_powi`](#rm_uncertain_powi), [`rm_uncertain_pow`](#rm_uncertain_pow), [`rm_uncertain_atan2`](#rm_uncertain_atan2), [`rm_uncertain_hypot`](#rm_uncertain_hypot)
- Math functions of one value: [`rm_uncertain_exp`](#rm_uncertain_exp), [`rm_uncertain_exp2`](#rm_uncertain_exp2), [`rm_uncertain_exp_m1`](#rm_uncertain_exp_m1), [`rm_uncertain_ln`](#rm_uncertain_ln), [`rm_uncertain_ln_1p`](#rm_uncertain_ln_1p), [`rm_uncertain_log10`](#rm_uncertain_log10), [`rm_uncertain_log2`](#rm_uncertain_log2), [`rm_uncertain_sqrt`](#rm_uncertain_sqrt), [`rm_uncertain_cbrt`](#rm_uncertain_cbrt), [`rm_uncertain_sin`](#rm_uncertain_sin), [`rm_uncertain_cos`](#rm_uncertain_cos), [`rm_uncertain_tan`](#rm_uncertain_tan), [`rm_uncertain_asin`](#rm_uncertain_asin), [`rm_uncertain_acos`](#rm_uncertain_acos), [`rm_uncertain_atan`](#rm_uncertain_atan), [`rm_uncertain_sinh`](#rm_uncertain_sinh), [`rm_uncertain_cosh`](#rm_uncertain_cosh), [`rm_uncertain_tanh`](#rm_uncertain_tanh), [`rm_uncertain_asinh`](#rm_uncertain_asinh), [`rm_uncertain_acosh`](#rm_uncertain_acosh), [`rm_uncertain_atanh`](#rm_uncertain_atanh)
- Special functions: [`rm_uncertain_erf`](#rm_uncertain_erf), [`rm_uncertain_erfc`](#rm_uncertain_erfc), [`rm_uncertain_gamma`](#rm_uncertain_gamma)
- Shared inputs and covariance: [`rm_uncertain_covariance`](#rm_uncertain_covariance), [`rm_uncertain_correlation`](#rm_uncertain_correlation), [`rm_uncertain_covariance_matrix`](#rm_uncertain_covariance_matrix), [`rm_uncertain_correlated_values`](#rm_uncertain_correlated_values)
- Monte Carlo check: [`rm_uncertain_monte_carlo`](#rm_uncertain_monte_carlo), [`rm_uncertain_status_name`](#rm_uncertain_status_name), [`rm_uncertain_version`](#rm_uncertain_version)

Not in this language: add_batch, sub_batch, mul_batch, div_batch, covariance_batch, variance_batch, batch_kernel

The C library does not have the batch functions or the fixed-size type `UncertainN`.

### `rm_uncertain_new`

**In plain words:** Makes a measured value from your best guess and its uncertainty. Use it for each input that you measured.

- **Call:**

```c
int32_t rm_uncertain_new(double nominal, double std_dev, rm_uncertain **out);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nominal` | `double` | any | The best guess. | Any `double`. |
| `std_dev` | `double` | same as nominal | The uncertainty. | Zero or more, not NaN. |
| `out` | `rm_uncertain **` |  | Receives the new handle. Not null. | Writable pointer. |

- **Result:** Status code (`int32_t`). On success, `*out` holds a new handle that you own. Free it with `rm_uncertain_free`.

- **Errors:**

  - `RM_UNCERTAIN_INVALID_STD_DEV` (1): `std_dev` is negative or NaN. Pass zero or a positive number.
  - `RM_UNCERTAIN_NULL_POINTER` (5): A pointer is null. Pass a writable `out`.
  - `RM_UNCERTAIN_VAR_ID_EXHAUSTED` (9): All input identities are used. Start a new process.
  - `RM_UNCERTAIN_PANIC` (6): The library caught an internal panic. Report it as a fault. The output is unchanged.

- **Example:**

```c
    if (rm_uncertain_new(10.0, 0.5, &r) == RM_UNCERTAIN_OK) {
        show("new", r);
    }
```

```text
new: 10 0.5
```

- **Method:** It stores the value, and gives the value a new identity with derivative 1.

### `rm_uncertain_exact`

**In plain words:** Makes a constant for a fixed-size calculation.

- **Call:**

```c
int32_t rm_uncertain_exact(double value, rm_uncertain **out);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `value` | `double` | any | The number. | Any `double`, also infinity and NaN. |
| `out` | `rm_uncertain **` |  | Receives the new handle. Not null. | Writable pointer. |

- **Result:** Status code (`int32_t`). On success, `*out` holds a new handle that you own. Free it with `rm_uncertain_free`.

- **Errors:**

  - `RM_UNCERTAIN_NULL_POINTER` (5): A pointer is null. Pass a writable `out`.
  - `RM_UNCERTAIN_PANIC` (6): The library caught an internal panic. Report it as a fault. The output is unchanged.

- **Example:**

```c
    if (rm_uncertain_exact(2.5, &r) == RM_UNCERTAIN_OK) {
        show("exact", r);
    }
```

```text
exact: 2.5 0
```

- **Method:** It stores the value with all derivatives zero.

### `rm_uncertain_free`

**In plain words:** Gives back a handle that you own. Call it once for each handle that the library gave you.

- **Call:**

```c
void rm_uncertain_free(rm_uncertain *x);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `rm_uncertain *` |  | The handle to free. | A live handle that you own, or null (then it does nothing). |

- **Result:** Nothing (`void`). It returns no status.

- **Errors:** none. It returns no status.

- **Example:**

```c
    rm_uncertain_exp(x, &r);
    rm_uncertain_free(r);
    r = NULL;
    printf("freed\n");
```

```text
freed
```

- **Method:** It drops the handle and its correlation data. It catches a panic and does nothing else.

### `rm_uncertain_clone`

**In plain words:** Makes a second handle for the same value. The copy keeps the correlations of the original.

- **Call:**

```c
int32_t rm_uncertain_clone(const rm_uncertain *x, rm_uncertain **out);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const rm_uncertain *` | any | The value to copy. Not null. | A live handle. |
| `out` | `rm_uncertain **` | same as the result | Receives the copy. Not null. | Writable pointer. |

- **Result:** Status code (`int32_t`). On success, `*out` holds a new handle that you own. Free it with `rm_uncertain_free`.

- **Errors:**

  - `RM_UNCERTAIN_NULL_POINTER` (5): A pointer is null. Pass a live handle and a writable output.
  - `RM_UNCERTAIN_PANIC` (6): The library caught an internal panic. Report it as a fault. The output is unchanged.

- **Example:**

```c
    if (rm_uncertain_clone(x, &r) == RM_UNCERTAIN_OK) {
        show("clone", r);
    }
```

```text
clone: 4 0.1
```

- **Method:** It copies the value and its input derivatives.

### `rm_uncertain_nominal`

**In plain words:** Tells you the best guess of a value. Use it when you want the plain number.

- **Call:**

```c
int32_t rm_uncertain_nominal(const rm_uncertain *x, double *out);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const rm_uncertain *` |  | The value. Not null. | A live handle. |
| `out` | `double *` | unit of x | Receives the number. Not null. | Writable pointer. |

- **Result:** Status code (`int32_t`). On success, `*out` holds a `double`.

- **Errors:**

  - `RM_UNCERTAIN_NULL_POINTER` (5): A pointer is null. Pass a live handle and a writable output.
  - `RM_UNCERTAIN_PANIC` (6): The library caught an internal panic. Report it as a fault. The output is unchanged.

- **Example:**

```c
    if (rm_uncertain_nominal(y, &d) == RM_UNCERTAIN_OK) {
        printf("nominal(y): %.6g\n", d);
    }
```

```text
nominal(y): 3
```

- **Method:** It returns the stored value.

### `rm_uncertain_std_dev`

**In plain words:** Tells you how uncertain a value is. Use it when you want the size of the spread.

- **Call:**

```c
int32_t rm_uncertain_std_dev(const rm_uncertain *x, double *out);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const rm_uncertain *` |  | The value. Not null. | A live handle. |
| `out` | `double *` | unit of x | Receives the number. Not null. | Writable pointer. |

- **Result:** Status code (`int32_t`). On success, `*out` holds a `double`.

- **Errors:**

  - `RM_UNCERTAIN_NULL_POINTER` (5): A pointer is null. Pass a live handle and a writable output.
  - `RM_UNCERTAIN_PANIC` (6): The library caught an internal panic. Report it as a fault. The output is unchanged.

- **Example:**

```c
    if (rm_uncertain_std_dev(y, &d) == RM_UNCERTAIN_OK) {
        printf("std_dev(y): %.6g\n", d);
    }
```

```text
std_dev(y): 0.2
```

- **Method:** It combines the stored derivatives with the input uncertainties, as a square root of a sum of squares.

### `rm_uncertain_variance`

**In plain words:** Tells you the spread of a value as a squared number. Use it when you add or compare spreads.

- **Call:**

```c
int32_t rm_uncertain_variance(const rm_uncertain *x, double *out);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const rm_uncertain *` |  | The value. Not null. | A live handle. |
| `out` | `double *` | unit of x, squared | Receives the number. Not null. | Writable pointer. |

- **Result:** Status code (`int32_t`). On success, `*out` holds a `double`.

- **Errors:**

  - `RM_UNCERTAIN_NULL_POINTER` (5): A pointer is null. Pass a live handle and a writable output.
  - `RM_UNCERTAIN_PANIC` (6): The library caught an internal panic. Report it as a fault. The output is unchanged.

- **Example:**

```c
    if (rm_uncertain_variance(y, &d) == RM_UNCERTAIN_OK) {
        printf("variance(y): %.6g\n", d);
    }
```

```text
variance(y): 0.04
```

- **Method:** It is the covariance of the value with itself.

### `rm_uncertain_derivative`

**In plain words:** Tells you how fast a value changes when one input changes. The input must be one independent input.

- **Call:**

```c
int32_t rm_uncertain_derivative(const rm_uncertain *value, const rm_uncertain *input, double *out);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `value` | `const rm_uncertain *` | unit of value | The value to differentiate. Not null. | A live handle. |
| `input` | `const rm_uncertain *` | unit of input | The input. Not null. | A handle from `rm_uncertain_new`, or a clone of one. |
| `out` | `double *` | unit of value per unit of input | Receives the slope. Not null. | Writable pointer. |

- **Result:** Status code (`int32_t`). On success, `*out` holds a `double`.

- **Errors:**

  - `RM_UNCERTAIN_NULL_POINTER` (5): A pointer is null. Pass a live handle and a writable output.
  - `RM_UNCERTAIN_NOT_AN_INPUT` (10): `input` does not depend on exactly one independent input. Pass a handle from `rm_uncertain_new`.
  - `RM_UNCERTAIN_PANIC` (6): The library caught an internal panic. Report it as a fault. The output is unchanged.

- **Example:**

```c
    if (rm_uncertain_mul(x, y, &r) == RM_UNCERTAIN_OK &&
        rm_uncertain_derivative(r, x, &d) == RM_UNCERTAIN_OK) {
        printf("d(x * y) / dx: %.6g\n", d);
    }
```

```text
d(x * y) / dx: 3
```

- **Method:** It reads the stored first-order derivative of the value for that input.

### `rm_uncertain_neg`

**In plain words:** Changes the sign of a value. The uncertainty stays the same.

- **Call:**

```c
int32_t rm_uncertain_neg(const rm_uncertain *x, rm_uncertain **out);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const rm_uncertain *` | radians for trig, else any | The value. Not null. | Any `double`. |
| `out` | `rm_uncertain **` |  | Receives the new handle. Not null. | Writable pointer. |

- **Result:** Status code (`int32_t`). On success, `*out` holds a new handle that you own. Free it with `rm_uncertain_free`.

- **Errors:**

  - `RM_UNCERTAIN_NULL_POINTER` (5): A pointer is null. Pass a live handle and a writable output.
  - `RM_UNCERTAIN_PANIC` (6): The library caught an internal panic. Report it as a fault. The output is unchanged.

- **Example:**

```c
    if (rm_uncertain_neg(x, &r) == RM_UNCERTAIN_OK) {
        show("neg(x)", r);
    }
```

```text
neg(x): -4 0.1
```

- **Method:** It negates the value and each derivative.

### `rm_uncertain_add`

**In plain words:** Adds two values. Correlations of the two values are kept.

- **Call:**

```c
int32_t rm_uncertain_add(const rm_uncertain *a, const rm_uncertain *b, rm_uncertain **out);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `const rm_uncertain *` | any | The first value. Not null. | A live handle. |
| `b` | `const rm_uncertain *` | any | The second value. Not null. | A live handle. For `div`, zero gives infinity or NaN with status 0. |
| `out` | `rm_uncertain **` |  | Receives the new handle. Not null. | Writable pointer. |

- **Result:** Status code (`int32_t`). On success, `*out` holds a new handle that you own. Free it with `rm_uncertain_free`.

- **Errors:**

  - `RM_UNCERTAIN_NULL_POINTER` (5): A pointer is null. Pass a live handle and a writable output.
  - `RM_UNCERTAIN_PANIC` (6): The library caught an internal panic. Report it as a fault. The output is unchanged.

- **Example:**

```c
    if (rm_uncertain_add(x, y, &r) == RM_UNCERTAIN_OK) {
        show("x + y", r);
    }
```

```text
x + y: 7 0.223607
```

- **Method:** It adds the values and the derivatives.

### `rm_uncertain_sub`

**In plain words:** Subtracts `b` from `a`. Correlations are kept, so `x - x` has no uncertainty.

- **Call:**

```c
int32_t rm_uncertain_sub(const rm_uncertain *a, const rm_uncertain *b, rm_uncertain **out);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `const rm_uncertain *` | any | The first value. Not null. | A live handle. |
| `b` | `const rm_uncertain *` | any | The second value. Not null. | A live handle. For `div`, zero gives infinity or NaN with status 0. |
| `out` | `rm_uncertain **` |  | Receives the new handle. Not null. | Writable pointer. |

- **Result:** Status code (`int32_t`). On success, `*out` holds a new handle that you own. Free it with `rm_uncertain_free`.

- **Errors:**

  - `RM_UNCERTAIN_NULL_POINTER` (5): A pointer is null. Pass a live handle and a writable output.
  - `RM_UNCERTAIN_PANIC` (6): The library caught an internal panic. Report it as a fault. The output is unchanged.

- **Example:**

```c
    if (rm_uncertain_sub(x, y, &r) == RM_UNCERTAIN_OK) {
        show("x - y", r);
    }
```

```text
x - y: 1 0.223607
```

- **Method:** It subtracts the values and the derivatives.

### `rm_uncertain_mul`

**In plain words:** Multiplies two values.

- **Call:**

```c
int32_t rm_uncertain_mul(const rm_uncertain *a, const rm_uncertain *b, rm_uncertain **out);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `const rm_uncertain *` | any | The first value. Not null. | A live handle. |
| `b` | `const rm_uncertain *` | any | The second value. Not null. | A live handle. For `div`, zero gives infinity or NaN with status 0. |
| `out` | `rm_uncertain **` |  | Receives the new handle. Not null. | Writable pointer. |

- **Result:** Status code (`int32_t`). On success, `*out` holds a new handle that you own. Free it with `rm_uncertain_free`.

- **Errors:**

  - `RM_UNCERTAIN_NULL_POINTER` (5): A pointer is null. Pass a live handle and a writable output.
  - `RM_UNCERTAIN_PANIC` (6): The library caught an internal panic. Report it as a fault. The output is unchanged.

- **Example:**

```c
    if (rm_uncertain_mul(x, y, &r) == RM_UNCERTAIN_OK) {
        show("x * y", r);
    }
```

```text
x * y: 12 0.8544
```

- **Method:** It uses the product rule for the derivatives.

### `rm_uncertain_div`

**In plain words:** Divides `a` by `b`.

- **Call:**

```c
int32_t rm_uncertain_div(const rm_uncertain *a, const rm_uncertain *b, rm_uncertain **out);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `const rm_uncertain *` | any | The first value. Not null. | A live handle. |
| `b` | `const rm_uncertain *` | any | The second value. Not null. | A live handle. For `div`, zero gives infinity or NaN with status 0. |
| `out` | `rm_uncertain **` |  | Receives the new handle. Not null. | Writable pointer. |

- **Result:** Status code (`int32_t`). On success, `*out` holds a new handle that you own. Free it with `rm_uncertain_free`.

- **Errors:**

  - `RM_UNCERTAIN_NULL_POINTER` (5): A pointer is null. Pass a live handle and a writable output.
  - `RM_UNCERTAIN_PANIC` (6): The library caught an internal panic. Report it as a fault. The output is unchanged.

- **Example:**

```c
    if (rm_uncertain_div(x, y, &r) == RM_UNCERTAIN_OK) {
        show("x / y", r);
    }
```

```text
x / y: 1.33333 0.0949334
```

- **Method:** It uses the quotient rule for the derivatives.

### `rm_uncertain_abs`

**In plain words:** Gives the size of a value and drops its sign. Use it when only the distance from zero matters.

- **Call:**

```c
int32_t rm_uncertain_abs(const rm_uncertain *x, rm_uncertain **out);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const rm_uncertain *` | any | The value. Not null. | Any `double`. |
| `out` | `rm_uncertain **` |  | Receives the new handle. Not null. | Writable pointer. |

- **Result:** Status code (`int32_t`). On success, `*out` holds a new handle that you own. Free it with `rm_uncertain_free`.

- **Errors:**

  - `RM_UNCERTAIN_NULL_POINTER` (5): A pointer is null. Pass a live handle and a writable output.
  - `RM_UNCERTAIN_PANIC` (6): The library caught an internal panic. Report it as a fault. The output is unchanged.

- **Example:**

```c
    if (rm_uncertain_abs(x, &r) == RM_UNCERTAIN_OK) {
        show("abs(x)", r);
    }
```

```text
abs(x): 4 0.1
```

- **Method:** It copies the value and changes the sign of the derivatives if the value is negative.

### `rm_uncertain_log`

**In plain words:** Takes the logarithm of a value to a base that you choose. Use it to find how many times you multiply the base to reach the value.

- **Call:**

```c
int32_t rm_uncertain_log(const rm_uncertain *x, double base, rm_uncertain **out);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const rm_uncertain *` | any | The value. Not null. | Positive for a finite result. |
| `base` | `double` | none | The base of the logarithm. | Positive and not 1, for a finite result. |
| `out` | `rm_uncertain **` |  | Receives the new handle. Not null. | Writable pointer. |

- **Result:** Status code (`int32_t`). On success, `*out` holds a new handle that you own. Free it with `rm_uncertain_free`.

- **Errors:**

  - `RM_UNCERTAIN_NULL_POINTER` (5): A pointer is null. Pass a live handle and a writable output.
  - `RM_UNCERTAIN_PANIC` (6): The library caught an internal panic. Report it as a fault. The output is unchanged.

- **Example:**

```c
    if (rm_uncertain_log(x, 2.0, &r) == RM_UNCERTAIN_OK) {
        show("log(x, 2)", r);
    }
```

```text
log(x, 2): 2 0.0360674
```

- **Method:** It divides the natural logarithm of the value by the natural logarithm of the base.

### `rm_uncertain_powf`

**In plain words:** Raises a value to a fixed real power. Use it for roots or other powers of a measured value.

- **Call:**

```c
int32_t rm_uncertain_powf(const rm_uncertain *x, double exponent, rm_uncertain **out);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const rm_uncertain *` | any | The base value. Not null. | A live handle. |
| `exponent` | `double` | none | The power. | Any `double`. |
| `out` | `rm_uncertain **` |  | Receives the new handle. Not null. | Writable pointer. |

- **Result:** Status code (`int32_t`). On success, `*out` holds a new handle that you own. Free it with `rm_uncertain_free`.

- **Errors:**

  - `RM_UNCERTAIN_NULL_POINTER` (5): A pointer is null. Pass a live handle and a writable output.
  - `RM_UNCERTAIN_PANIC` (6): The library caught an internal panic. Report it as a fault. The output is unchanged.

- **Example:**

```c
    if (rm_uncertain_powf(x, 0.5, &r) == RM_UNCERTAIN_OK) {
        show("x ^ 0.5", r);
    }
```

```text
x ^ 0.5: 2 0.025
```

- **Method:** It uses the derivative n times x to the power n-1.

### `rm_uncertain_powi`

**In plain words:** Raises a value to a whole-number power. Use it for squares and cubes of a measured value.

- **Call:**

```c
int32_t rm_uncertain_powi(const rm_uncertain *x, int32_t exponent, rm_uncertain **out);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const rm_uncertain *` | any | The base value. Not null. | A live handle. |
| `exponent` | `int32_t` | none | The whole-number power. | Any `int32_t`. |
| `out` | `rm_uncertain **` |  | Receives the new handle. Not null. | Writable pointer. |

- **Result:** Status code (`int32_t`). On success, `*out` holds a new handle that you own. Free it with `rm_uncertain_free`.

- **Errors:**

  - `RM_UNCERTAIN_NULL_POINTER` (5): A pointer is null. Pass a live handle and a writable output.
  - `RM_UNCERTAIN_PANIC` (6): The library caught an internal panic. Report it as a fault. The output is unchanged.

- **Example:**

```c
    if (rm_uncertain_powi(x, 3, &r) == RM_UNCERTAIN_OK) {
        show("x ^ 3", r);
    }
```

```text
x ^ 3: 64 4.8
```

- **Method:** It multiplies the uncertainty by n times the value to the power n-1.

### `rm_uncertain_pow`

**In plain words:** Raises one uncertain value to the power of another uncertain value. Use it when the exponent is also measured.

- **Call:**

```c
int32_t rm_uncertain_pow(const rm_uncertain *a, const rm_uncertain *b, rm_uncertain **out);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `const rm_uncertain *` | any | The first value. Not null. | A live handle. |
| `b` | `const rm_uncertain *` | any | The second value. Not null. | A live handle. |
| `out` | `rm_uncertain **` |  | Receives the new handle. Not null. | Writable pointer. |

- **Result:** Status code (`int32_t`). On success, `*out` holds a new handle that you own. Free it with `rm_uncertain_free`.

- **Errors:**

  - `RM_UNCERTAIN_NULL_POINTER` (5): A pointer is null. Pass a live handle and a writable output.
  - `RM_UNCERTAIN_PANIC` (6): The library caught an internal panic. Report it as a fault. The output is unchanged.

- **Example:**

```c
    if (rm_uncertain_pow(x, y, &r) == RM_UNCERTAIN_OK) {
        show("x ^ y", r);
    }
```

```text
x ^ y: 64 18.3823
```

- **Method:** It adds the derivative for the base and the derivative for the exponent.

### `rm_uncertain_atan2`

**In plain words:** Finds the angle of a point from its two coordinates. Use it for the direction of a vector with measured parts.

- **Call:**

```c
int32_t rm_uncertain_atan2(const rm_uncertain *a, const rm_uncertain *b, rm_uncertain **out);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `const rm_uncertain *` | any | The first value. Not null. | A live handle. |
| `b` | `const rm_uncertain *` | any | The second value. Not null. | A live handle. |
| `out` | `rm_uncertain **` |  | Receives the new handle. Not null. | Writable pointer. |

- **Result:** Status code (`int32_t`). On success, `*out` holds a new handle that you own. Free it with `rm_uncertain_free`.

- **Errors:**

  - `RM_UNCERTAIN_NULL_POINTER` (5): A pointer is null. Pass a live handle and a writable output.
  - `RM_UNCERTAIN_PANIC` (6): The library caught an internal panic. Report it as a fault. The output is unchanged.

- **Example:**

```c
    if (rm_uncertain_atan2(x, y, &r) == RM_UNCERTAIN_OK) {
        show("atan2(x, y)", r);
    }
```

```text
atan2(x, y): 0.927295 0.034176
```

- **Method:** It uses the partial derivatives of the two-argument arc tangent.

### `rm_uncertain_hypot`

**In plain words:** Finds the length of the long side of a right triangle from the two short sides. Use it for the distance between two points.

- **Call:**

```c
int32_t rm_uncertain_hypot(const rm_uncertain *a, const rm_uncertain *b, rm_uncertain **out);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `const rm_uncertain *` | any | The first value. Not null. | A live handle. |
| `b` | `const rm_uncertain *` | any | The second value. Not null. | A live handle. |
| `out` | `rm_uncertain **` |  | Receives the new handle. Not null. | Writable pointer. |

- **Result:** Status code (`int32_t`). On success, `*out` holds a new handle that you own. Free it with `rm_uncertain_free`.

- **Errors:**

  - `RM_UNCERTAIN_NULL_POINTER` (5): A pointer is null. Pass a live handle and a writable output.
  - `RM_UNCERTAIN_PANIC` (6): The library caught an internal panic. Report it as a fault. The output is unchanged.

- **Example:**

```c
    if (rm_uncertain_hypot(x, y, &r) == RM_UNCERTAIN_OK) {
        show("hypot(x, y)", r);
    }
```

```text
hypot(x, y): 5 0.144222
```

- **Method:** It uses the partial derivatives of the square root of the sum of squares.

### `rm_uncertain_exp`

**In plain words:** Finds e raised to the value. Use it when your formula has this step and the input is a measured value.

- **Call:**

```c
int32_t rm_uncertain_exp(const rm_uncertain *x, rm_uncertain **out);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const rm_uncertain *` | any | The value. Not null. | Any `double`. |
| `out` | `rm_uncertain **` |  | Receives the new handle. Not null. | Writable pointer. |

- **Result:** Status code (`int32_t`). On success, `*out` holds a new handle that you own. Free it with `rm_uncertain_free`.

- **Errors:**

  - `RM_UNCERTAIN_NULL_POINTER` (5): A pointer is null. Pass a live handle and a writable output.
  - `RM_UNCERTAIN_PANIC` (6): The library caught an internal panic. Report it as a fault. The output is unchanged.

- **Example:**

```c
    if (rm_uncertain_exp(x, &r) == RM_UNCERTAIN_OK) {
        show("exp(x)", r);
    }
```

```text
exp(x): 54.5982 5.45982
```

- **Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `rm_uncertain_exp2`

**In plain words:** Finds 2 raised to the value. Use it when your formula has this step and the input is a measured value.

- **Call:**

```c
int32_t rm_uncertain_exp2(const rm_uncertain *x, rm_uncertain **out);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const rm_uncertain *` | any | The value. Not null. | Any `double`. |
| `out` | `rm_uncertain **` |  | Receives the new handle. Not null. | Writable pointer. |

- **Result:** Status code (`int32_t`). On success, `*out` holds a new handle that you own. Free it with `rm_uncertain_free`.

- **Errors:**

  - `RM_UNCERTAIN_NULL_POINTER` (5): A pointer is null. Pass a live handle and a writable output.
  - `RM_UNCERTAIN_PANIC` (6): The library caught an internal panic. Report it as a fault. The output is unchanged.

- **Example:**

```c
    if (rm_uncertain_exp2(x, &r) == RM_UNCERTAIN_OK) {
        show("exp2(x)", r);
    }
```

```text
exp2(x): 16 1.10904
```

- **Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `rm_uncertain_exp_m1`

**In plain words:** Finds e raised to the value, minus 1, exact for small values. Use it when your formula has this step and the input is a measured value.

- **Call:**

```c
int32_t rm_uncertain_exp_m1(const rm_uncertain *x, rm_uncertain **out);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const rm_uncertain *` | any | The value. Not null. | Any `double`. |
| `out` | `rm_uncertain **` |  | Receives the new handle. Not null. | Writable pointer. |

- **Result:** Status code (`int32_t`). On success, `*out` holds a new handle that you own. Free it with `rm_uncertain_free`.

- **Errors:**

  - `RM_UNCERTAIN_NULL_POINTER` (5): A pointer is null. Pass a live handle and a writable output.
  - `RM_UNCERTAIN_PANIC` (6): The library caught an internal panic. Report it as a fault. The output is unchanged.

- **Example:**

```c
    if (rm_uncertain_exp_m1(x, &r) == RM_UNCERTAIN_OK) {
        show("exp_m1(x)", r);
    }
```

```text
exp_m1(x): 53.5982 5.45982
```

- **Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `rm_uncertain_ln`

**In plain words:** Finds the natural logarithm of the value. Use it when your formula has this step and the input is a measured value.

- **Call:**

```c
int32_t rm_uncertain_ln(const rm_uncertain *x, rm_uncertain **out);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const rm_uncertain *` | any | The value. Not null. | Positive for a finite result. |
| `out` | `rm_uncertain **` |  | Receives the new handle. Not null. | Writable pointer. |

- **Result:** Status code (`int32_t`). On success, `*out` holds a new handle that you own. Free it with `rm_uncertain_free`.

- **Errors:**

  - `RM_UNCERTAIN_NULL_POINTER` (5): A pointer is null. Pass a live handle and a writable output.
  - `RM_UNCERTAIN_PANIC` (6): The library caught an internal panic. Report it as a fault. The output is unchanged.

- **Example:**

```c
    if (rm_uncertain_ln(x, &r) == RM_UNCERTAIN_OK) {
        show("ln(x)", r);
    }
```

```text
ln(x): 1.38629 0.025
```

- **Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `rm_uncertain_ln_1p`

**In plain words:** Finds the natural logarithm of 1 plus the value, exact for small values. Use it when your formula has this step and the input is a measured value.

- **Call:**

```c
int32_t rm_uncertain_ln_1p(const rm_uncertain *x, rm_uncertain **out);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const rm_uncertain *` | any | The value. Not null. | Greater than -1 for a finite result. |
| `out` | `rm_uncertain **` |  | Receives the new handle. Not null. | Writable pointer. |

- **Result:** Status code (`int32_t`). On success, `*out` holds a new handle that you own. Free it with `rm_uncertain_free`.

- **Errors:**

  - `RM_UNCERTAIN_NULL_POINTER` (5): A pointer is null. Pass a live handle and a writable output.
  - `RM_UNCERTAIN_PANIC` (6): The library caught an internal panic. Report it as a fault. The output is unchanged.

- **Example:**

```c
    if (rm_uncertain_ln_1p(x, &r) == RM_UNCERTAIN_OK) {
        show("ln_1p(x)", r);
    }
```

```text
ln_1p(x): 1.60944 0.02
```

- **Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `rm_uncertain_log10`

**In plain words:** Finds the logarithm to base 10 of the value. Use it when your formula has this step and the input is a measured value.

- **Call:**

```c
int32_t rm_uncertain_log10(const rm_uncertain *x, rm_uncertain **out);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const rm_uncertain *` | any | The value. Not null. | Positive for a finite result. |
| `out` | `rm_uncertain **` |  | Receives the new handle. Not null. | Writable pointer. |

- **Result:** Status code (`int32_t`). On success, `*out` holds a new handle that you own. Free it with `rm_uncertain_free`.

- **Errors:**

  - `RM_UNCERTAIN_NULL_POINTER` (5): A pointer is null. Pass a live handle and a writable output.
  - `RM_UNCERTAIN_PANIC` (6): The library caught an internal panic. Report it as a fault. The output is unchanged.

- **Example:**

```c
    if (rm_uncertain_log10(x, &r) == RM_UNCERTAIN_OK) {
        show("log10(x)", r);
    }
```

```text
log10(x): 0.60206 0.0108574
```

- **Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `rm_uncertain_log2`

**In plain words:** Finds the logarithm to base 2 of the value. Use it when your formula has this step and the input is a measured value.

- **Call:**

```c
int32_t rm_uncertain_log2(const rm_uncertain *x, rm_uncertain **out);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const rm_uncertain *` | any | The value. Not null. | Positive for a finite result. |
| `out` | `rm_uncertain **` |  | Receives the new handle. Not null. | Writable pointer. |

- **Result:** Status code (`int32_t`). On success, `*out` holds a new handle that you own. Free it with `rm_uncertain_free`.

- **Errors:**

  - `RM_UNCERTAIN_NULL_POINTER` (5): A pointer is null. Pass a live handle and a writable output.
  - `RM_UNCERTAIN_PANIC` (6): The library caught an internal panic. Report it as a fault. The output is unchanged.

- **Example:**

```c
    if (rm_uncertain_log2(x, &r) == RM_UNCERTAIN_OK) {
        show("log2(x)", r);
    }
```

```text
log2(x): 2 0.0360674
```

- **Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `rm_uncertain_sqrt`

**In plain words:** Finds the square root of the value. Use it when your formula has this step and the input is a measured value.

- **Call:**

```c
int32_t rm_uncertain_sqrt(const rm_uncertain *x, rm_uncertain **out);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const rm_uncertain *` | any | The value. Not null. | Zero or more for a finite result. |
| `out` | `rm_uncertain **` |  | Receives the new handle. Not null. | Writable pointer. |

- **Result:** Status code (`int32_t`). On success, `*out` holds a new handle that you own. Free it with `rm_uncertain_free`.

- **Errors:**

  - `RM_UNCERTAIN_NULL_POINTER` (5): A pointer is null. Pass a live handle and a writable output.
  - `RM_UNCERTAIN_PANIC` (6): The library caught an internal panic. Report it as a fault. The output is unchanged.

- **Example:**

```c
    if (rm_uncertain_sqrt(x, &r) == RM_UNCERTAIN_OK) {
        show("sqrt(x)", r);
    }
```

```text
sqrt(x): 2 0.025
```

- **Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `rm_uncertain_cbrt`

**In plain words:** Finds the cube root of the value. Use it when your formula has this step and the input is a measured value.

- **Call:**

```c
int32_t rm_uncertain_cbrt(const rm_uncertain *x, rm_uncertain **out);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const rm_uncertain *` | any | The value. Not null. | Any `double`. |
| `out` | `rm_uncertain **` |  | Receives the new handle. Not null. | Writable pointer. |

- **Result:** Status code (`int32_t`). On success, `*out` holds a new handle that you own. Free it with `rm_uncertain_free`.

- **Errors:**

  - `RM_UNCERTAIN_NULL_POINTER` (5): A pointer is null. Pass a live handle and a writable output.
  - `RM_UNCERTAIN_PANIC` (6): The library caught an internal panic. Report it as a fault. The output is unchanged.

- **Example:**

```c
    if (rm_uncertain_cbrt(x, &r) == RM_UNCERTAIN_OK) {
        show("cbrt(x)", r);
    }
```

```text
cbrt(x): 1.5874 0.0132283
```

- **Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `rm_uncertain_sin`

**In plain words:** Finds the sine of an angle. Use it when your formula has this step and the input is a measured value.

- **Call:**

```c
int32_t rm_uncertain_sin(const rm_uncertain *x, rm_uncertain **out);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const rm_uncertain *` | radians | The value. Not null. | Any `double`. |
| `out` | `rm_uncertain **` |  | Receives the new handle. Not null. | Writable pointer. |

- **Result:** Status code (`int32_t`). On success, `*out` holds a new handle that you own. Free it with `rm_uncertain_free`.

- **Errors:**

  - `RM_UNCERTAIN_NULL_POINTER` (5): A pointer is null. Pass a live handle and a writable output.
  - `RM_UNCERTAIN_PANIC` (6): The library caught an internal panic. Report it as a fault. The output is unchanged.

- **Example:**

```c
    if (rm_uncertain_sin(x, &r) == RM_UNCERTAIN_OK) {
        show("sin(x)", r);
    }
```

```text
sin(x): -0.756802 0.0653644
```

- **Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `rm_uncertain_cos`

**In plain words:** Finds the cosine of an angle. Use it when your formula has this step and the input is a measured value.

- **Call:**

```c
int32_t rm_uncertain_cos(const rm_uncertain *x, rm_uncertain **out);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const rm_uncertain *` | radians | The value. Not null. | Any `double`. |
| `out` | `rm_uncertain **` |  | Receives the new handle. Not null. | Writable pointer. |

- **Result:** Status code (`int32_t`). On success, `*out` holds a new handle that you own. Free it with `rm_uncertain_free`.

- **Errors:**

  - `RM_UNCERTAIN_NULL_POINTER` (5): A pointer is null. Pass a live handle and a writable output.
  - `RM_UNCERTAIN_PANIC` (6): The library caught an internal panic. Report it as a fault. The output is unchanged.

- **Example:**

```c
    if (rm_uncertain_cos(x, &r) == RM_UNCERTAIN_OK) {
        show("cos(x)", r);
    }
```

```text
cos(x): -0.653644 0.0756802
```

- **Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `rm_uncertain_tan`

**In plain words:** Finds the tangent of an angle. Use it when your formula has this step and the input is a measured value.

- **Call:**

```c
int32_t rm_uncertain_tan(const rm_uncertain *x, rm_uncertain **out);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const rm_uncertain *` | radians | The value. Not null. | Any `double`. |
| `out` | `rm_uncertain **` |  | Receives the new handle. Not null. | Writable pointer. |

- **Result:** Status code (`int32_t`). On success, `*out` holds a new handle that you own. Free it with `rm_uncertain_free`.

- **Errors:**

  - `RM_UNCERTAIN_NULL_POINTER` (5): A pointer is null. Pass a live handle and a writable output.
  - `RM_UNCERTAIN_PANIC` (6): The library caught an internal panic. Report it as a fault. The output is unchanged.

- **Example:**

```c
    if (rm_uncertain_tan(x, &r) == RM_UNCERTAIN_OK) {
        show("tan(x)", r);
    }
```

```text
tan(x): 1.15782 0.234055
```

- **Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `rm_uncertain_asin`

**In plain words:** Finds the angle whose sine is the value. Use it when your formula has this step and the input is a measured value.

- **Call:**

```c
int32_t rm_uncertain_asin(const rm_uncertain *x, rm_uncertain **out);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const rm_uncertain *` | any | The value. Not null. | From -1 to 1 for a finite result. |
| `out` | `rm_uncertain **` |  | Receives the new handle. Not null. | Writable pointer. |

- **Result:** Status code (`int32_t`). On success, `*out` holds a new handle that you own. Free it with `rm_uncertain_free`.

- **Errors:**

  - `RM_UNCERTAIN_NULL_POINTER` (5): A pointer is null. Pass a live handle and a writable output.
  - `RM_UNCERTAIN_PANIC` (6): The library caught an internal panic. Report it as a fault. The output is unchanged.

- **Example:**

```c
    if (rm_uncertain_asin(u, &r) == RM_UNCERTAIN_OK) {
        show("asin(u)", r);
    }
```

```text
asin(u): 0.523599 0.011547
```

- **Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `rm_uncertain_acos`

**In plain words:** Finds the angle whose cosine is the value. Use it when your formula has this step and the input is a measured value.

- **Call:**

```c
int32_t rm_uncertain_acos(const rm_uncertain *x, rm_uncertain **out);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const rm_uncertain *` | any | The value. Not null. | From -1 to 1 for a finite result. |
| `out` | `rm_uncertain **` |  | Receives the new handle. Not null. | Writable pointer. |

- **Result:** Status code (`int32_t`). On success, `*out` holds a new handle that you own. Free it with `rm_uncertain_free`.

- **Errors:**

  - `RM_UNCERTAIN_NULL_POINTER` (5): A pointer is null. Pass a live handle and a writable output.
  - `RM_UNCERTAIN_PANIC` (6): The library caught an internal panic. Report it as a fault. The output is unchanged.

- **Example:**

```c
    if (rm_uncertain_acos(u, &r) == RM_UNCERTAIN_OK) {
        show("acos(u)", r);
    }
```

```text
acos(u): 1.0472 0.011547
```

- **Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `rm_uncertain_atan`

**In plain words:** Finds the angle whose tangent is the value. Use it when your formula has this step and the input is a measured value.

- **Call:**

```c
int32_t rm_uncertain_atan(const rm_uncertain *x, rm_uncertain **out);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const rm_uncertain *` | any | The value. Not null. | Any `double`. |
| `out` | `rm_uncertain **` |  | Receives the new handle. Not null. | Writable pointer. |

- **Result:** Status code (`int32_t`). On success, `*out` holds a new handle that you own. Free it with `rm_uncertain_free`.

- **Errors:**

  - `RM_UNCERTAIN_NULL_POINTER` (5): A pointer is null. Pass a live handle and a writable output.
  - `RM_UNCERTAIN_PANIC` (6): The library caught an internal panic. Report it as a fault. The output is unchanged.

- **Example:**

```c
    if (rm_uncertain_atan(x, &r) == RM_UNCERTAIN_OK) {
        show("atan(x)", r);
    }
```

```text
atan(x): 1.32582 0.00588235
```

- **Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `rm_uncertain_sinh`

**In plain words:** Finds the hyperbolic sine of the value. Use it when your formula has this step and the input is a measured value.

- **Call:**

```c
int32_t rm_uncertain_sinh(const rm_uncertain *x, rm_uncertain **out);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const rm_uncertain *` | any | The value. Not null. | Any `double`. |
| `out` | `rm_uncertain **` |  | Receives the new handle. Not null. | Writable pointer. |

- **Result:** Status code (`int32_t`). On success, `*out` holds a new handle that you own. Free it with `rm_uncertain_free`.

- **Errors:**

  - `RM_UNCERTAIN_NULL_POINTER` (5): A pointer is null. Pass a live handle and a writable output.
  - `RM_UNCERTAIN_PANIC` (6): The library caught an internal panic. Report it as a fault. The output is unchanged.

- **Example:**

```c
    if (rm_uncertain_sinh(x, &r) == RM_UNCERTAIN_OK) {
        show("sinh(x)", r);
    }
```

```text
sinh(x): 27.2899 2.73082
```

- **Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `rm_uncertain_cosh`

**In plain words:** Finds the hyperbolic cosine of the value. Use it when your formula has this step and the input is a measured value.

- **Call:**

```c
int32_t rm_uncertain_cosh(const rm_uncertain *x, rm_uncertain **out);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const rm_uncertain *` | any | The value. Not null. | Any `double`. |
| `out` | `rm_uncertain **` |  | Receives the new handle. Not null. | Writable pointer. |

- **Result:** Status code (`int32_t`). On success, `*out` holds a new handle that you own. Free it with `rm_uncertain_free`.

- **Errors:**

  - `RM_UNCERTAIN_NULL_POINTER` (5): A pointer is null. Pass a live handle and a writable output.
  - `RM_UNCERTAIN_PANIC` (6): The library caught an internal panic. Report it as a fault. The output is unchanged.

- **Example:**

```c
    if (rm_uncertain_cosh(x, &r) == RM_UNCERTAIN_OK) {
        show("cosh(x)", r);
    }
```

```text
cosh(x): 27.3082 2.72899
```

- **Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `rm_uncertain_tanh`

**In plain words:** Finds the hyperbolic tangent of the value. Use it when your formula has this step and the input is a measured value.

- **Call:**

```c
int32_t rm_uncertain_tanh(const rm_uncertain *x, rm_uncertain **out);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const rm_uncertain *` | any | The value. Not null. | Any `double`. |
| `out` | `rm_uncertain **` |  | Receives the new handle. Not null. | Writable pointer. |

- **Result:** Status code (`int32_t`). On success, `*out` holds a new handle that you own. Free it with `rm_uncertain_free`.

- **Errors:**

  - `RM_UNCERTAIN_NULL_POINTER` (5): A pointer is null. Pass a live handle and a writable output.
  - `RM_UNCERTAIN_PANIC` (6): The library caught an internal panic. Report it as a fault. The output is unchanged.

- **Example:**

```c
    if (rm_uncertain_tanh(x, &r) == RM_UNCERTAIN_OK) {
        show("tanh(x)", r);
    }
```

```text
tanh(x): 0.999329 0.000134095
```

- **Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `rm_uncertain_asinh`

**In plain words:** Finds the inverse hyperbolic sine of the value. Use it when your formula has this step and the input is a measured value.

- **Call:**

```c
int32_t rm_uncertain_asinh(const rm_uncertain *x, rm_uncertain **out);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const rm_uncertain *` | any | The value. Not null. | Any `double`. |
| `out` | `rm_uncertain **` |  | Receives the new handle. Not null. | Writable pointer. |

- **Result:** Status code (`int32_t`). On success, `*out` holds a new handle that you own. Free it with `rm_uncertain_free`.

- **Errors:**

  - `RM_UNCERTAIN_NULL_POINTER` (5): A pointer is null. Pass a live handle and a writable output.
  - `RM_UNCERTAIN_PANIC` (6): The library caught an internal panic. Report it as a fault. The output is unchanged.

- **Example:**

```c
    if (rm_uncertain_asinh(x, &r) == RM_UNCERTAIN_OK) {
        show("asinh(x)", r);
    }
```

```text
asinh(x): 2.09471 0.0242536
```

- **Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `rm_uncertain_acosh`

**In plain words:** Finds the inverse hyperbolic cosine of the value. Use it when your formula has this step and the input is a measured value.

- **Call:**

```c
int32_t rm_uncertain_acosh(const rm_uncertain *x, rm_uncertain **out);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const rm_uncertain *` | any | The value. Not null. | One or more for a finite result. |
| `out` | `rm_uncertain **` |  | Receives the new handle. Not null. | Writable pointer. |

- **Result:** Status code (`int32_t`). On success, `*out` holds a new handle that you own. Free it with `rm_uncertain_free`.

- **Errors:**

  - `RM_UNCERTAIN_NULL_POINTER` (5): A pointer is null. Pass a live handle and a writable output.
  - `RM_UNCERTAIN_PANIC` (6): The library caught an internal panic. Report it as a fault. The output is unchanged.

- **Example:**

```c
    if (rm_uncertain_acosh(x, &r) == RM_UNCERTAIN_OK) {
        show("acosh(x)", r);
    }
```

```text
acosh(x): 2.06344 0.0258199
```

- **Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `rm_uncertain_atanh`

**In plain words:** Finds the inverse hyperbolic tangent of the value. Use it when your formula has this step and the input is a measured value.

- **Call:**

```c
int32_t rm_uncertain_atanh(const rm_uncertain *x, rm_uncertain **out);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const rm_uncertain *` | any | The value. Not null. | Between -1 and 1 for a finite result. |
| `out` | `rm_uncertain **` |  | Receives the new handle. Not null. | Writable pointer. |

- **Result:** Status code (`int32_t`). On success, `*out` holds a new handle that you own. Free it with `rm_uncertain_free`.

- **Errors:**

  - `RM_UNCERTAIN_NULL_POINTER` (5): A pointer is null. Pass a live handle and a writable output.
  - `RM_UNCERTAIN_PANIC` (6): The library caught an internal panic. Report it as a fault. The output is unchanged.

- **Example:**

```c
    if (rm_uncertain_atanh(u, &r) == RM_UNCERTAIN_OK) {
        show("atanh(u)", r);
    }
```

```text
atanh(u): 0.549306 0.0133333
```

- **Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `rm_uncertain_erf`

**In plain words:** Finds the error function, which gives the chance that a normal measurement falls within a range. Use it when your formula has this step and the input is a measured value.

- **Call:**

```c
int32_t rm_uncertain_erf(const rm_uncertain *x, rm_uncertain **out);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const rm_uncertain *` | any | The value. Not null. | Any `double`. |
| `out` | `rm_uncertain **` |  | Receives the new handle. Not null. | Writable pointer. |

- **Result:** Status code (`int32_t`). On success, `*out` holds a new handle that you own. Free it with `rm_uncertain_free`.

- **Errors:**

  - `RM_UNCERTAIN_NULL_POINTER` (5): A pointer is null. Pass a live handle and a writable output.
  - `RM_UNCERTAIN_PANIC` (6): The library caught an internal panic. Report it as a fault. The output is unchanged.

- **Example:**

```c
    if (rm_uncertain_erf(u, &r) == RM_UNCERTAIN_OK) {
        show("erf(u)", r);
    }
```

```text
erf(u): 0.5205 0.00878783
```

- **Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `rm_uncertain_erfc`

**In plain words:** Finds the complementary error function, which is one minus the error function. Use it when your formula has this step and the input is a measured value.

- **Call:**

```c
int32_t rm_uncertain_erfc(const rm_uncertain *x, rm_uncertain **out);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const rm_uncertain *` | any | The value. Not null. | Any `double`. |
| `out` | `rm_uncertain **` |  | Receives the new handle. Not null. | Writable pointer. |

- **Result:** Status code (`int32_t`). On success, `*out` holds a new handle that you own. Free it with `rm_uncertain_free`.

- **Errors:**

  - `RM_UNCERTAIN_NULL_POINTER` (5): A pointer is null. Pass a live handle and a writable output.
  - `RM_UNCERTAIN_PANIC` (6): The library caught an internal panic. Report it as a fault. The output is unchanged.

- **Example:**

```c
    if (rm_uncertain_erfc(u, &r) == RM_UNCERTAIN_OK) {
        show("erfc(u)", r);
    }
```

```text
erfc(u): 0.4795 0.00878783
```

- **Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `rm_uncertain_gamma`

**In plain words:** Finds the gamma function, which extends the factorial to real numbers. Use it when your formula has this step and the input is a measured value.

- **Call:**

```c
int32_t rm_uncertain_gamma(const rm_uncertain *x, rm_uncertain **out);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const rm_uncertain *` | any | The value. Not null. | Not zero or a negative whole number, for a finite result. |
| `out` | `rm_uncertain **` |  | Receives the new handle. Not null. | Writable pointer. |

- **Result:** Status code (`int32_t`). On success, `*out` holds a new handle that you own. Free it with `rm_uncertain_free`.

- **Errors:**

  - `RM_UNCERTAIN_NULL_POINTER` (5): A pointer is null. Pass a live handle and a writable output.
  - `RM_UNCERTAIN_PANIC` (6): The library caught an internal panic. Report it as a fault. The output is unchanged.

- **Example:**

```c
    if (rm_uncertain_gamma(x, &r) == RM_UNCERTAIN_OK) {
        show("gamma(x)", r);
    }
```

```text
gamma(x): 6 0.753671
```

- **Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `rm_uncertain_covariance`

**In plain words:** Tells you how much two results move together. Use it when you add or compare results that share an input.

- **Call:**

```c
int32_t rm_uncertain_covariance(const rm_uncertain *a, const rm_uncertain *b, double *out);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `const rm_uncertain *` | any | The first value. Not null. | A live handle. |
| `b` | `const rm_uncertain *` | any | The second value. Not null. | A live handle. |
| `out` | `double *` | unit of a times unit of b | Receives the number. Not null. | Writable pointer. |

- **Result:** Status code (`int32_t`). On success, `*out` holds a `double`.

- **Errors:**

  - `RM_UNCERTAIN_NULL_POINTER` (5): A pointer is null. Pass a live handle and a writable output.
  - `RM_UNCERTAIN_PANIC` (6): The library caught an internal panic. Report it as a fault. The output is unchanged.

- **Example:**

```c
    if (rm_uncertain_mul(x, y, &r) == RM_UNCERTAIN_OK &&
        rm_uncertain_covariance(r, x, &d) == RM_UNCERTAIN_OK) {
        printf("covariance(x * y, x): %.6g\n", d);
    }
```

```text
covariance(x * y, x): 0.03
```

- **Method:** It sums, over the shared inputs, the two derivatives times the input variance.

### `rm_uncertain_correlation`

**In plain words:** Tells you how strongly two results move together, as a number from -1 to 1. Use it to see if two results are linked.

- **Call:**

```c
int32_t rm_uncertain_correlation(const rm_uncertain *a, const rm_uncertain *b, double *out);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `const rm_uncertain *` | any | The first value. Not null. | A live handle. |
| `b` | `const rm_uncertain *` | any | The second value. Not null. | A live handle. |
| `out` | `double *` | none | Receives the number. Not null. | Writable pointer. |

- **Result:** Status code (`int32_t`). On success, `*out` holds a `double`.

- **Errors:**

  - `RM_UNCERTAIN_NULL_POINTER` (5): A pointer is null. Pass a live handle and a writable output.
  - `RM_UNCERTAIN_PANIC` (6): The library caught an internal panic. Report it as a fault. The output is unchanged.

- **Example:**

```c
    if (rm_uncertain_mul(x, y, &r) == RM_UNCERTAIN_OK &&
        rm_uncertain_correlation(r, x, &d) == RM_UNCERTAIN_OK) {
        printf("correlation(x * y, x): %.6g\n", d);
    }
```

```text
correlation(x * y, x): 0.351123
```

- **Method:** It divides the covariance by the product of the two standard deviations.

### `rm_uncertain_covariance_matrix`

**In plain words:** Gives a table of how every pair in a list of results moves together. Use it to keep the full picture of a set of results.

- **Call:**

```c
int32_t rm_uncertain_covariance_matrix(rm_uncertain *const *values, size_t n, double *out);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `rm_uncertain *const *` |  | An array of `n` handles. Not null. | No element may be null. |
| `n` | `size_t` |  | The number of handles. | Zero or more. |
| `out` | `double *` | products of units | Receives `n * n` numbers, row by row. Not null. | Room for `n * n` doubles. |

- **Result:** Status code (`int32_t`). On success, `*out` holds the matrix.

- **Errors:**

  - `RM_UNCERTAIN_NULL_POINTER` (5): A pointer is null. Pass a live handle and a writable output.
  - `RM_UNCERTAIN_PANIC` (6): The library caught an internal panic. Report it as a fault. The output is unchanged.

- **Example:**

```c
    rm_uncertain *pair[2];
    double matrix[4];
    pair[0] = x;
    pair[1] = y;
    if (rm_uncertain_covariance_matrix(pair, 2, matrix) == RM_UNCERTAIN_OK) {
        printf("%.6g %.6g\n%.6g %.6g\n", matrix[0], matrix[1], matrix[2], matrix[3]);
    }
```

```text
0.01 0
0 0.04
```

- **Method:** It finds the covariance of each pair.

### `rm_uncertain_correlated_values`

**In plain words:** Makes a set of measured values that you know move together. Use it when you have a covariance table from an earlier fit or measurement.

- **Call:**

```c
int32_t rm_uncertain_correlated_values(const double *nominals, const double *cov, size_t n, rm_uncertain **out);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nominals` | `const double *` | any | `n` best guesses. Not null. | Readable array of `n` doubles. |
| `cov` | `const double *` | unit squared | The covariance table, row by row. Not null. | Symmetric, positive semidefinite, finite, `n * n` doubles. |
| `n` | `size_t` |  | The number of values. | Must match the table. |
| `out` | `rm_uncertain **` |  | Receives `n` handles. Not null. | Room for `n` pointers. Free each handle. |

- **Result:** Status code (`int32_t`). On success, `out[0]` to `out[n - 1]` are new handles that you own. Free each one with `rm_uncertain_free`.

- **Errors:**

  - `RM_UNCERTAIN_DIMENSION_MISMATCH` (2): The table size does not fit `n`, or `n` is too large. Give an `n * n` table.
  - `RM_UNCERTAIN_NON_FINITE_COVARIANCE` (3): A table entry is NaN or infinite. Use finite entries.
  - `RM_UNCERTAIN_NOT_SYMMETRIC` (4): The table is not symmetric. Make `cov[i][j]` equal `cov[j][i]`.
  - `RM_UNCERTAIN_NULL_POINTER` (5): A pointer is null, also when `n` is 0. Pass valid pointers.
  - `RM_UNCERTAIN_NOT_POSITIVE_SEMIDEFINITE` (8): A direction has a negative spread. Fix the table.
  - `RM_UNCERTAIN_VAR_ID_EXHAUSTED` (9): All input identities are used. Start a new process.
  - `RM_UNCERTAIN_PANIC` (6): The library caught an internal panic. Report it as a fault. The output is unchanged.

- **Example:**

```c
    const double nominals[] = {3.0, 2.0};
    const double matrix[] = {0.16, 0.06, 0.06, 0.09};
    rm_uncertain *pair[2] = {NULL, NULL};
    if (rm_uncertain_correlated_values(nominals, matrix, 2, pair) == RM_UNCERTAIN_OK) {
        show("first", pair[0]);
        show("second", pair[1]);
        if (rm_uncertain_correlation(pair[0], pair[1], &d) == RM_UNCERTAIN_OK) {
            printf("correlation: %.6g\n", d);
        }
        rm_uncertain_free(pair[0]);
        rm_uncertain_free(pair[1]);
    }
```

```text
first: 3 0.4
second: 2 0.3
correlation: 0.5
```

- **Method:** It splits the table with a Cholesky factorisation and builds each value from shared base inputs.

### `rm_uncertain_monte_carlo`

**In plain words:** Tries many random inputs through your formula. Use it to check that the quick method is good for your formula. The feature `mc` must be on.

- **Call:**

```c
int32_t rm_uncertain_monte_carlo(rm_uncertain *const *inputs, size_t n, rm_uncertain_mc_fn f, void *user_data, size_t samples, uint64_t seed, rm_uncertain_mc_result *out);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `inputs` | `rm_uncertain *const *` |  | An array of `n` input handles. Not null. | No element may be null. |
| `n` | `size_t` |  | The number of inputs. | At most `isize::MAX / sizeof(rm_uncertain *)`. |
| `f` | `rm_uncertain_mc_fn` |  | Your function: `double f(const double *x, size_t n, void *user_data)`. Not null. | It must not unwind (no C++ exception, no `longjmp`). |
| `user_data` | `void *` |  | Passed to `f` unchanged. The library never reads it. | May be null. |
| `samples` | `size_t` |  | How many random draws. | Zero gives NaN fields with status 0. |
| `seed` | `uint64_t` |  | The random seed. The same seed gives the same result on every platform. | Any value. |
| `out` | `rm_uncertain_mc_result *` |  | Receives the result. Not null. | Writable pointer. |

- **Result:** Status code (`int32_t`). On success, `*out` has the fields `mean`, `std_dev`, `low` (2.5 % quantile), `high` (97.5 % quantile), all `double`, and `samples` (`size_t`).

- **Errors:**

  - `RM_UNCERTAIN_DIMENSION_MISMATCH` (2): `n` is too large. Pass fewer inputs.
  - `RM_UNCERTAIN_NULL_POINTER` (5): `inputs`, `f`, `out` or an element is null, also when `n` is 0. Pass valid pointers.
  - `RM_UNCERTAIN_PANIC` (6): The library caught an internal panic. Report it as a fault. The output is unchanged.

- **Example:**

```c
#include "ricemath_uncertain.h"
#include <stdio.h>

static double total(const double *x, size_t n, void *user_data)
{
    double sum = 0.0;
    (void)user_data;
    for (size_t i = 0; i < n; ++i) {
        sum += x[i];
    }
    return sum;
}

int main(void)
{
    rm_uncertain *inputs[2] = {NULL, NULL};
    rm_uncertain_mc_result result;
    rm_uncertain_new(4.0, 0.1, &inputs[0]);
    rm_uncertain_new(3.0, 0.2, &inputs[1]);
    if (rm_uncertain_monte_carlo(inputs, 2, total, NULL, 10000, 1, &result) == RM_UNCERTAIN_OK) {
        printf("mean %.3g, std_dev %.3g, samples %zu\n", result.mean, result.std_dev, result.samples);
    }
    rm_uncertain_free(inputs[0]);
    rm_uncertain_free(inputs[1]);
    return 0;
}
```

```text
mean 7, std_dev 0.224, samples 10000
```

- **Method:** It draws from a normal distribution with the covariance of the inputs, and summarises the results of your function.

### `rm_uncertain_status_name`

**In plain words:** Gives the short name of a status code, for a log message.

- **Call:**

```c
const char *rm_uncertain_status_name(int32_t status);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `status` | `int32_t` |  | A status code. | Any value. An unknown code gives `unknown`. |

- **Result:** A static, NUL-terminated string. Do not free it.

- **Errors:** none.

- **Example:**

```c
    printf("%s\n", rm_uncertain_status_name(RM_UNCERTAIN_NULL_POINTER));
```

```text
null_pointer
```

- **Method:** It looks the code up in a fixed table.

### `rm_uncertain_version`

**In plain words:** Gives the version text of the library.

- **Call:**

```c
const char *rm_uncertain_version(void);
```

- **Inputs:**

None.

- **Result:** A static, NUL-terminated string. Do not free it.

- **Errors:** none.

- **Example:**

```c
    printf("%s\n", rm_uncertain_version());
```

```text
0.1.1
```

- **Method:** It returns the version text of the core.

## Errors

Most calls return a status code. `RM_UNCERTAIN_OK` (0) means success. Any other value is an error. After an error, the output is unchanged.

To read the error, call `rm_uncertain_status_name(status)`. It gives a short name. It returns `unknown` for a code that it does not know. The returned string is static: do not free it.

| Constant | Value | `rm_uncertain_status_name` | Meaning |
|---|---:|---|---|
| `RM_UNCERTAIN_OK` | 0 | `ok` | Success |
| `RM_UNCERTAIN_INVALID_STD_DEV` | 1 | `invalid_std_dev` | Negative or NaN standard deviation |
| `RM_UNCERTAIN_DIMENSION_MISMATCH` | 2 | `dimension_mismatch` | Covariance dimensions differ or are too large |
| `RM_UNCERTAIN_NON_FINITE_COVARIANCE` | 3 | `non_finite_covariance` | Nonfinite covariance entry |
| `RM_UNCERTAIN_NOT_SYMMETRIC` | 4 | `not_symmetric` | Asymmetric covariance matrix |
| `RM_UNCERTAIN_NULL_POINTER` | 5 | `null_pointer` | Null input or output pointer |
| `RM_UNCERTAIN_PANIC` | 6 | `panic` | A Rust unwinding panic was caught |
| `RM_UNCERTAIN_UNKNOWN_ERROR` | 7 | `unknown_error` | Unrecognized core error |
| `RM_UNCERTAIN_NOT_POSITIVE_SEMIDEFINITE` | 8 | `not_positive_semidefinite` | Indefinite covariance matrix |
| `RM_UNCERTAIN_VAR_ID_EXHAUSTED` | 9 | `var_id_exhausted` | Independent input identities exhausted |
| `RM_UNCERTAIN_NOT_AN_INPUT` | 10 | `not an input` | Value does not depend on exactly one independent input |


A null pointer for an input or output gives status 5. The one exception is `rm_uncertain_free(NULL)`, which does nothing. A non-null pointer must be valid: the library cannot check it.
A domain error, such as `ln` of a negative number, gives NaN or infinity with status 0. An undefined derivative, such as `sqrt` at zero for an uncertain input, gives a NaN standard deviation.

## Number types

- Values, deviations and results are `double` (IEEE 754 binary64).
- Counts and sizes are `size_t`. The integer power is `int32_t`. The seed is `uint64_t`. Status codes are `int32_t`.
- The library has no single-precision (`float`) type in C.
- A handle `rm_uncertain *` is opaque. It is never copied by value: use `rm_uncertain_clone`.
- Calls may run at the same time, also on the same handle for reads. Do not free a handle while another thread uses it. Do not write to shared output storage from two threads.

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/validation-report.json) records test results of the core against two references.
The references are `uncertainties` 3.2.4 and mpmath 1.3.0 derivatives at 50 decimal digits.
For arithmetic, the largest relative errors are `2.12e-15` and `3.16e-15`, in that order.
For math functions, they are `9.53e-11` and `9.42e-14`.
These are results for test cases. They are not bounds for each input.
The C tests compare the C calls with the Rust core bit for bit.

## Release notes

Newest first. Only changes that a C user can see are listed. See the full [CHANGELOG.md](https://github.com/ricemath/ricemath-uncertain/blob/main/CHANGELOG.md).

- **Unreleased:** the C library in `capi/`: a static and a shared library, with the header `capi/include/ricemath_uncertain.h`.
- **Unreleased:** `rm_uncertain_monte_carlo` runs a Monte Carlo check with a C callback.
- **Unreleased:** `rm_uncertain_covariance_matrix` gives the covariance matrix of many handles.
- **0.1.1 and 0.1.0:** the Rust crate is on crates.io. The C library is not yet in a package registry.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-uncertain/issues).

## Technical notes

The sections below are for maintainers.

### Calls and ownership

Names follow `rm_uncertain_<name>`, using the Rust method name for methods.
Arithmetic uses `add`, `sub`, `mul`, `div` and `neg`; the header lists every call.
`new` creates an independent input from a nominal value and standard deviation;
`exact` creates a value with zero uncertainty. `derivative(value, input, out)`
writes the derivative of `value` with respect to a one-input `input` (status 10 otherwise). `correlated_values` takes `n`
nominals and a row-major `n * n` covariance matrix, then writes `n` handles.
`covariance_matrix` takes `n` handles (`rm_uncertain *const *`) and writes the
row-major `n * n` covariance matrix; null `values`, null `out` or a null element
give status 5.

A handle is an opaque `rm_uncertain *`, owned by the caller. Free every returned
handle exactly once with `rm_uncertain_free`. Do not use a freed handle. A clone
is separately owned and keeps the correlations of the original; constructing a
new independent input does not retain them. Each arithmetic or math result is
also a new owned handle.

Most calls return an `int32_t` status and write their result through the last
argument. Check the status before using the result. Outputs are written only on
success; errors and caught panics leave every output unchanged. Input reads
finish before output writes. An output may replace an input pointer variable,
but retain the original handle so that it can still be freed.

### Monte Carlo mode

`rm_uncertain_monte_carlo(inputs, n, f, user_data, samples, seed, out)` runs the
core Monte Carlo method. `rm_uncertain_mc_fn` is a callback returning `double`,
with arguments `const double *x`, `size_t n` and `void *user_data`.
`rm_uncertain_mc_result` contains `double mean`, `std_dev`, `low` (2.5 % quantile),
`high` (97.5 % quantile), then `size_t samples`.

Null `inputs`, `f` or `out` gives status 5, even for `n == 0`, before checking
whether `n` exceeds `isize::MAX / sizeof(rm_uncertain *)` (status 2).
A null input element gives status 5. Errors leave `out` unchanged.
Zero samples or a covariance matrix that cannot be factored gives NaN fields
with status 0, without calling `f`. Otherwise `f` runs exactly `samples` times,
on the calling thread, one call at a time. `x` points to `n` doubles and is valid
only during the call. The callback must not unwind and may call other functions
of this library. The library passes `user_data` unchanged and never reads it.

The method, generator and seed rule are described in [Monte Carlo mode](monte-carlo.md):
the same seed gives the same bits on every platform for the same inputs and callback.

### Pointer, panic and thread rules

Null input or output pointers return `RM_UNCERTAIN_NULL_POINTER`, including for
`correlated_values` with `n == 0`. The exception is `rm_uncertain_free(NULL)`,
which does nothing. A non-null pointer must be valid: input handles must be live,
arrays must be aligned and readable for the stated sizes, and outputs must be
aligned and writable for the result. The library cannot validate arbitrary
non-null pointers.

Core calls catch unwinding Rust panics and return `RM_UNCERTAIN_PANIC` without
writing outputs. `rm_uncertain_free` catches unwinding panics but returns no
status. Failed allocation stops the process; an abort cannot be caught.
Floating-point domain errors can produce NaN or infinity with a success status.
An undefined derivative, such as `sqrt` at zero for an uncertain input, gives a
NaN standard deviation (design point U4 in `PLAN.md`). An exact value has no
input derivatives and therefore zero uncertainty, as described in
`docs/derivatives.md`. Correlation is NaN if either standard deviation is zero.

Calls may run concurrently, including reads of the same handle. The only global
state is the core's atomic input identity counter. Synchronize freeing a handle
with all uses of that handle, and synchronize writes to shared output storage.

### Example program

`capi/examples/example.c` constructs correlated inputs, prints the nominal value
and standard deviation of four results, prints the correlation of the product
and ratio, then demonstrates an invalid standard deviation. It checks successful
calls and frees all handles. Compile it with either command above, replacing
`prog.c` with `capi/examples/example.c`. The gate compiles and runs both forms and
compares their output with this block:

<!-- expected output of capi/examples/example.c -->
```text
x * y: 6 1.47309198626562
x / y: 1.5 0.213600093632938
x - x: 0 0
sin(x): 0.141120008059867 0.395996998640178
correlation: -0.13506960331637
status: 1 invalid_std_dev
```

### Not yet exposed

The C library does not yet expose the fixed-size type `UncertainN` or a `no_std` build for microcontrollers.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-uncertain/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-uncertain/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
