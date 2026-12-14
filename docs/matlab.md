# ricemath.uncertain, for MATLAB and Octave

**Languages:** [Rust](https://github.com/ricemath/ricemath-uncertain/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-uncertain/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-uncertain/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-uncertain/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#vb)

Every measurement has a small error. This library lets you write a formula with such numbers. It then tells you how big the error in the answer is.

Each number has a best guess and an uncertainty. The uncertainty tells you how far the true value can be from the guess. The library follows the uncertainty through each step of your formula.

For example, you measure a room that is 4.00 m long, with an error of 0.02 m, and 3.00 m wide, with an error of 0.01 m. You want the floor area. The library gives 12.00 square metres, and tells you the area is uncertain by about 0.07 square metres.

In MATLAB and Octave you call the functions as `ricemath.uncertain.<name>`. The functions call the C library of ricemath-uncertain through one MEX file. A MEX file is a compiled function that MATLAB or Octave can call.

## Install

The package is in no registry. There is no File Exchange upload and no Octave package index entry. You build it from a checkout of the repository.

- **Supported:** Octave on Linux (the gate tests it). MATLAB builds with `mex`. The MATLAB build is not run in the gate.
- **You need:** a checkout, Rust with `cargo`, and a C compiler.

**Octave.** From the repository root, build the C library and the MEX file:

```sh
cargo build --release -p ricemath-uncertain-capi
mkdir -p target/matlab
mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c \
  target/release/libricemath_uncertain_capi.a -ldl -lpthread -lm \
  -o target/matlab/ricemath_uncertain_mex.mex
```

Then add the folders to the path. This is the import line:

```matlab
addpath('matlab/src', 'matlab/generated', 'target/matlab');
```

To install an Octave package instead, run `addpath('matlab/pkg')`, then `tarball = build_pkg(tempname(), 'target/matlab/ricemath_uncertain_mex.mex')` and `pkg install -local <tarball>` followed by `pkg load ricemath-uncertain`. `build_pkg` writes the staging folder and the file `ricemath-uncertain-<version>.tar.gz` under its first argument. It never writes into the repository.

**MATLAB.** Build the C library as above, then run in MATLAB:

```matlab
mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c ...
    target/release/libricemath_uncertain_capi.a -output ricemath_uncertain_mex
```

Then run the same `addpath` line, with the folder that holds the MEX file.

**What differs between MATLAB and Octave:**

- The build command is `mex` in MATLAB and `mkoctfile --mex` in Octave.
- The Octave package route (`build_pkg`, `pkg install`) has no MATLAB equivalent. In MATLAB, use `addpath`.
- The tests run in Octave only. The gate has no MATLAB licence.
- The error text of a wrong call can differ in wording. The identifier is the same in both.

## Quick start

**A program that gets a result.** It also shows one error in the two-output form.

```matlab
% EXAMPLE Typical calls of ricemath.uncertain and one error in the two-output form.
% Copyright (c) 2026 Kevin J. Rice
a = ricemath.uncertain.new(10, 0.3);
b = ricemath.uncertain.new(4, 0.4);
total = ricemath.uncertain.add(a, b);
product = ricemath.uncertain.mul(a, b);
root = ricemath.uncertain.sqrt(a);
handles = [total, product, root];
labels = {'add', 'mul', 'sqrt'};
for k = 1:numel(handles)
    nominal = ricemath.uncertain.nominal(handles(k));
    spread = ricemath.uncertain.std_dev(handles(k));
    fprintf('%s: %.12g +- %.12g\n', labels{k}, nominal, spread);
end
slope = ricemath.uncertain.derivative(product, a);
fprintf('derivative of mul by a: %.12g\n', slope);
[~, err] = ricemath.uncertain.new(1, -1);
fprintf('error: %d %s\n', err.status, err.kind_name);
fprintf('message: %s\n', err.message);
ricemath.uncertain.free([a, b, total, product, root]);
```

Its output:

```text
add: 14 +- 0.5
mul: 40 +- 4.17612260356
sqrt: 3.16227766017 +- 0.0474341649025
derivative of mul by a: 4
error: 1 invalid_std_dev
message: standard deviation must be nonnegative and not NaN (invalid_std_dev)
```

**A program that shows an error.** With one output, the call throws an error that you catch with `try` and `catch`.

```matlab
try
    ricemath.uncertain.new(1, -1);
catch err
    fprintf('%s\n', err.identifier);
    fprintf('%s\n', err.message);
end
```

Its output:

```text
ricemath:uncertain:invalid_std_dev
standard deviation must be nonnegative and not NaN (invalid_std_dev)
```

## Functions

Every function is called as `ricemath.uncertain.<name>`. A value is an opaque handle ID, a real `double` number. Free each handle with `ricemath.uncertain.free`. Operations broadcast their array arguments. Single precision is not in this binding: all numbers are `double`.

| Function | Call |
|---|---|
| [`new`](#new) | `x = ricemath.uncertain.new(nominal, std_dev)` |
| [`exact`](#exact) | `x = ricemath.uncertain.exact(value)` |
| [`nominal`](#nominal) | `v = ricemath.uncertain.nominal(x)` |
| [`std_dev`](#stddev) | `v = ricemath.uncertain.std_dev(x)` |
| [`variance`](#variance) | `v = ricemath.uncertain.variance(x)` |
| [`derivative`](#derivative) | `d = ricemath.uncertain.derivative(value, input)` |
| [`clone`](#clone) | `y = ricemath.uncertain.clone(x)` |
| [`free`](#free) | `ricemath.uncertain.free(x)` |
| [`neg`](#neg) | `y = ricemath.uncertain.neg(x)` |
| [`add`](#add) | `z = ricemath.uncertain.add(a, b)` |
| [`sub`](#sub) | `z = ricemath.uncertain.sub(a, b)` |
| [`mul`](#mul) | `z = ricemath.uncertain.mul(a, b)` |
| [`div`](#div) | `z = ricemath.uncertain.div(a, b)` |
| [`powi`](#powi) | `y = ricemath.uncertain.powi(x, exponent)` |
| [`powf`](#powf) | `y = ricemath.uncertain.powf(x, exponent)` |
| [`pow`](#pow) | `z = ricemath.uncertain.pow(a, b)` |
| [`log`](#log) | `y = ricemath.uncertain.log(x, base)` |
| [`exp`](#exp) | `y = ricemath.uncertain.exp(x)` |
| [`exp2`](#exp2) | `y = ricemath.uncertain.exp2(x)` |
| [`exp_m1`](#expm1) | `y = ricemath.uncertain.exp_m1(x)` |
| [`ln`](#ln) | `y = ricemath.uncertain.ln(x)` |
| [`ln_1p`](#ln1p) | `y = ricemath.uncertain.ln_1p(x)` |
| [`log10`](#log10) | `y = ricemath.uncertain.log10(x)` |
| [`log2`](#log2) | `y = ricemath.uncertain.log2(x)` |
| [`sqrt`](#sqrt) | `y = ricemath.uncertain.sqrt(x)` |
| [`cbrt`](#cbrt) | `y = ricemath.uncertain.cbrt(x)` |
| [`hypot`](#hypot) | `z = ricemath.uncertain.hypot(a, b)` |
| [`sin`](#sin) | `y = ricemath.uncertain.sin(x)` |
| [`cos`](#cos) | `y = ricemath.uncertain.cos(x)` |
| [`tan`](#tan) | `y = ricemath.uncertain.tan(x)` |
| [`asin`](#asin) | `y = ricemath.uncertain.asin(x)` |
| [`acos`](#acos) | `y = ricemath.uncertain.acos(x)` |
| [`atan`](#atan) | `y = ricemath.uncertain.atan(x)` |
| [`atan2`](#atan2) | `z = ricemath.uncertain.atan2(a, b)` |
| [`sinh`](#sinh) | `y = ricemath.uncertain.sinh(x)` |
| [`cosh`](#cosh) | `y = ricemath.uncertain.cosh(x)` |
| [`tanh`](#tanh) | `y = ricemath.uncertain.tanh(x)` |
| [`asinh`](#asinh) | `y = ricemath.uncertain.asinh(x)` |
| [`acosh`](#acosh) | `y = ricemath.uncertain.acosh(x)` |
| [`atanh`](#atanh) | `y = ricemath.uncertain.atanh(x)` |
| [`abs`](#abs) | `y = ricemath.uncertain.abs(x)` |
| [`erf`](#erf) | `y = ricemath.uncertain.erf(x)` |
| [`erfc`](#erfc) | `y = ricemath.uncertain.erfc(x)` |
| [`gamma`](#gamma) | `y = ricemath.uncertain.gamma(x)` |
| [`covariance`](#covariance) | `v = ricemath.uncertain.covariance(a, b)` |
| [`correlation`](#correlation) | `v = ricemath.uncertain.correlation(a, b)` |
| [`covariance_matrix`](#covariancematrix) | `c = ricemath.uncertain.covariance_matrix(values)` |
| [`correlated_values`](#correlatedvalues) | `x = ricemath.uncertain.correlated_values(nominals, cov)` |
| [`monte_carlo`](#montecarlo) | `r = ricemath.uncertain.monte_carlo(inputs, f, samples, seed)` |
| [`status_name`](#statusname) | `s = ricemath.uncertain.status_name(status)` |
| [`version`](#version) | `v = ricemath.uncertain.version()` |

Not in this language: add_batch, sub_batch, mul_batch, div_batch, covariance_batch, variance_batch, batch_kernel. Use array broadcasting instead: every function works on arrays.

### `new`

- **In plain words:** Makes a measured value from your best guess and its uncertainty. Use it for each input that you measured.
- **Call:** `x = ricemath.uncertain.new(nominal, std_dev)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `nominal` | real `double` array | none or as the handle | The best guess. | Any `double` array. |
  | `std_dev` | real `double` array | none or as the handle | The uncertainty (standard deviation). | Zero or more, not NaN. Must broadcast with `nominal`. |

- **Result:** A handle array with the broadcast shape. Each element is a new independent value. Free it with `ricemath.uncertain.free`.
- **Errors:** `ricemath:uncertain:invalid_std_dev`: `std_dev` is negative or NaN. Correct it to zero or more. `ricemath:uncertain:var_id_exhausted`: the library has no more input identities. `ricemath:uncertain:invalid_argument`: wrong count or type of arguments.
- **Example:**

  ```matlab
  x = ricemath.uncertain.new(10, 0.3);
  fprintf('%.6g +- %.6g\n', ricemath.uncertain.nominal(x), ricemath.uncertain.std_dev(x));
  ricemath.uncertain.free(x);
  ```

  ```text
  10 +- 0.3
  ```

- **Method:** It stores the value and gives it a new identity with derivative 1.

### `exact`

- **In plain words:** Makes a constant for a fixed-size calculation.
- **Call:** `x = ricemath.uncertain.exact(value)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `value` | real `double` array | none or as the handle | The constant. | Any `double` array, also Inf and NaN. |

- **Result:** A handle array with the shape of `value`. Each element has uncertainty zero.
- **Errors:** A wrong argument count or type gives `ricemath:uncertain:invalid_argument`.
- **Example:**

  ```matlab
  x = ricemath.uncertain.exact(2.5);
  fprintf('%.6g +- %.6g\n', ricemath.uncertain.nominal(x), ricemath.uncertain.std_dev(x));
  ricemath.uncertain.free(x);
  ```

  ```text
  2.5 +- 0
  ```

- **Method:** It stores the value with no input identity.

### `nominal`

- **In plain words:** Tells you the best guess of a value. Use it when you want the plain number.
- **Call:** `v = ricemath.uncertain.nominal(x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | handle array (`double`) | same as the handle | The uncertain value. | Each element must be a live handle ID. |

- **Result:** A `double` array with the shape of `x`. It holds the best guesses, in the unit of the value.
- **Errors:** None for a valid handle. A wrong argument count or type, a handle ID that is not live gives `ricemath:uncertain:invalid_argument`.
- **Example:**

  ```matlab
  x = ricemath.uncertain.new(10, 0.3);
  fprintf('%.6g\n', ricemath.uncertain.nominal(x));
  ricemath.uncertain.free(x);
  ```

  ```text
  10
  ```

- **Method:** It reads the stored value.

### `std_dev`

- **In plain words:** Tells you how uncertain a value is. Use it when you want the size of the spread.
- **Call:** `v = ricemath.uncertain.std_dev(x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | handle array (`double`) | same as the handle | The uncertain value. | Each element must be a live handle ID. |

- **Result:** A `double` array with the shape of `x`. It holds the uncertainties, in the unit of the value.
- **Errors:** None for a valid handle. A wrong argument count or type, a handle ID that is not live gives `ricemath:uncertain:invalid_argument`.
- **Example:**

  ```matlab
  x = ricemath.uncertain.new(10, 0.3);
  fprintf('%.6g\n', ricemath.uncertain.std_dev(x));
  ricemath.uncertain.free(x);
  ```

  ```text
  0.3
  ```

- **Method:** It is the square root of the variance.

### `variance`

- **In plain words:** Tells you the spread of a value as a squared number. Use it when you add or compare spreads.
- **Call:** `v = ricemath.uncertain.variance(x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | handle array (`double`) | same as the handle | The uncertain value. | Each element must be a live handle ID. |

- **Result:** A `double` array with the shape of `x`. It holds the variances, in the square of the unit of the value.
- **Errors:** None for a valid handle. A wrong argument count or type, a handle ID that is not live gives `ricemath:uncertain:invalid_argument`.
- **Example:**

  ```matlab
  x = ricemath.uncertain.new(10, 0.3);
  fprintf('%.6g\n', ricemath.uncertain.variance(x));
  ricemath.uncertain.free(x);
  ```

  ```text
  0.09
  ```

- **Method:** It sums the squared derivatives times the input variances.

### `derivative`

- **In plain words:** Tells you how fast a result changes when one input changes. Use it to see which input matters most.
- **Call:** `d = ricemath.uncertain.derivative(value, input)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `value` | handle array (`double`) | unit of the result | The result to differentiate. | Live handle IDs. |
  | `input` | handle array (`double`) | unit of the input | An independent value made by `new`. | Live handle IDs. Must broadcast with `value`. |

- **Result:** A `double` array. Unit: unit of `value` per unit of `input`.
- **Errors:** `ricemath:uncertain:not_an_input`: `input` does not depend on exactly one independent input. Pass a handle made by `new`. `ricemath:uncertain:invalid_argument`: wrong argument or handle.
- **Example:**

  ```matlab
  a = ricemath.uncertain.new(10, 0.3);
  b = ricemath.uncertain.new(4, 0.4);
  z = ricemath.uncertain.mul(a, b);
  fprintf('%.6g\n', ricemath.uncertain.derivative(z, a));
  ricemath.uncertain.free([a, b, z]);
  ```

  ```text
  4
  ```

- **Method:** It reads the stored derivative of the result with respect to that input.

### `clone`

- **In plain words:** Makes a second handle for the same uncertain value.
- **Call:** `y = ricemath.uncertain.clone(x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | handle array (`double`) | same as the handle | The uncertain value. | Each element must be a live handle ID. |

- **Result:** A new handle array. Each element has the same value and identity as the input and is freed on its own.
- **Errors:** None for a valid handle. A wrong argument count or type, a handle ID that is not live gives `ricemath:uncertain:invalid_argument`.
- **Example:**

  ```matlab
  x = ricemath.uncertain.new(3, 0.1);
  y = ricemath.uncertain.clone(x);
  fprintf('%.6g\n', ricemath.uncertain.covariance(x, y));
  ricemath.uncertain.free([x, y]);
  ```

  ```text
  0.01
  ```

- **Method:** It copies the value, and keeps the input identities.

### `free`

- **In plain words:** Releases handles that you no longer need.
- **Call:** `ricemath.uncertain.free(x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | handle array (`double`) | same as the handle | The uncertain value. | Each element must be a live handle ID. Free each handle once. |

- **Result:** An empty array. The handles are no longer valid.
- **Errors:** `ricemath:uncertain:invalid_argument`: a handle ID is not live (for example, freed twice).
- **Example:**

  ```matlab
  x = ricemath.uncertain.new(3, 0.1);
  r = ricemath.uncertain.free(x);
  fprintf('%d\n', isempty(r));
  ```

  ```text
  1
  ```

- **Method:** It releases the stored values of the handles.

### `neg`

- **In plain words:** Changes the sign of an uncertain value.
- **Call:** `y = ricemath.uncertain.neg(x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | handle array (`double`) | same as the handle | The uncertain value. | Each element must be a live handle ID. |

- **Result:** A new handle array with the shape of the input. Unit: the unit of the result of the function. Free it with `ricemath.uncertain.free`.
- **Errors:** None for a valid handle. An out-of-domain value gives a NaN result and no error. A wrong argument count or type, or a handle ID that is not live, gives `ricemath:uncertain:invalid_argument`.
- **Example:**

  ```matlab
  x = ricemath.uncertain.new(3, 0.1);
  y = ricemath.uncertain.neg(x);
  fprintf('%.6g +- %.6g\n', ricemath.uncertain.nominal(y), ricemath.uncertain.std_dev(y));
  ricemath.uncertain.free([x, y]);
  ```

  ```text
  -3 +- 0.1
  ```

- **Method:** The nominal value changes sign and the derivative is -1.

### `add`

- **In plain words:** Adds two uncertain values. Use it for a sum of measured values.
- **Call:** `z = ricemath.uncertain.add(a, b)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | handle array (`double`) | same as the handle | The first uncertain value. | Live handle IDs. Must broadcast with `b`. |
  | `b` | handle array (`double`) | same as the handle | The second uncertain value. | Live handle IDs. Must broadcast with `a`. |

- **Result:** A new handle array with the shape of the broadcast arguments. Unit: the unit of the result of the function. Free it with `ricemath.uncertain.free`.
- **Errors:** None for valid handles. A wrong argument count or type, a handle ID that is not live, or array sizes that do not broadcast gives `ricemath:uncertain:invalid_argument`.
- **Example:**

  ```matlab
  a = ricemath.uncertain.new(10, 0.3);
  b = ricemath.uncertain.new(4, 0.4);
  z = ricemath.uncertain.add(a, b);
  fprintf('%.6g +- %.6g\n', ricemath.uncertain.nominal(z), ricemath.uncertain.std_dev(z));
  ricemath.uncertain.free([a, b, z]);
  ```

  ```text
  14 +- 0.5
  ```

- **Method:** The nominal values add, and the derivative of each input is 1.

### `sub`

- **In plain words:** Subtracts one uncertain value from another. Use it for a difference of measured values.
- **Call:** `z = ricemath.uncertain.sub(a, b)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | handle array (`double`) | same as the handle | The first uncertain value. | Live handle IDs. Must broadcast with `b`. |
  | `b` | handle array (`double`) | same as the handle | The second uncertain value. | Live handle IDs. Must broadcast with `a`. |

- **Result:** A new handle array with the shape of the broadcast arguments. Unit: the unit of the result of the function. Free it with `ricemath.uncertain.free`.
- **Errors:** None for valid handles. A wrong argument count or type, a handle ID that is not live, or array sizes that do not broadcast gives `ricemath:uncertain:invalid_argument`.
- **Example:**

  ```matlab
  a = ricemath.uncertain.new(10, 0.3);
  b = ricemath.uncertain.new(4, 0.4);
  z = ricemath.uncertain.sub(a, b);
  fprintf('%.6g +- %.6g\n', ricemath.uncertain.nominal(z), ricemath.uncertain.std_dev(z));
  ricemath.uncertain.free([a, b, z]);
  ```

  ```text
  6 +- 0.5
  ```

- **Method:** The nominal values subtract, and the derivatives are 1 and -1.

### `mul`

- **In plain words:** Multiplies two uncertain values. Use it for products such as length times width.
- **Call:** `z = ricemath.uncertain.mul(a, b)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | handle array (`double`) | same as the handle | The first uncertain value. | Live handle IDs. Must broadcast with `b`. |
  | `b` | handle array (`double`) | same as the handle | The second uncertain value. | Live handle IDs. Must broadcast with `a`. |

- **Result:** A new handle array with the shape of the broadcast arguments. Unit: the unit of the result of the function. Free it with `ricemath.uncertain.free`.
- **Errors:** None for valid handles. A wrong argument count or type, a handle ID that is not live, or array sizes that do not broadcast gives `ricemath:uncertain:invalid_argument`.
- **Example:**

  ```matlab
  a = ricemath.uncertain.new(10, 0.3);
  b = ricemath.uncertain.new(4, 0.4);
  z = ricemath.uncertain.mul(a, b);
  fprintf('%.6g +- %.6g\n', ricemath.uncertain.nominal(z), ricemath.uncertain.std_dev(z));
  ricemath.uncertain.free([a, b, z]);
  ```

  ```text
  40 +- 4.17612
  ```

- **Method:** The product rule: each derivative is the other value.

### `div`

- **In plain words:** Divides one uncertain value by another. Use it for ratios such as distance over time.
- **Call:** `z = ricemath.uncertain.div(a, b)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | handle array (`double`) | same as the handle | The first uncertain value. | Live handle IDs. Must broadcast with `b`. |
  | `b` | handle array (`double`) | same as the handle | The second uncertain value. | Live handle IDs. Must broadcast with `a`. |

- **Result:** A new handle array with the shape of the broadcast arguments. Unit: the unit of the result of the function. Free it with `ricemath.uncertain.free`.
- **Errors:** None for valid handles. A wrong argument count or type, a handle ID that is not live, or array sizes that do not broadcast gives `ricemath:uncertain:invalid_argument`.
- **Example:**

  ```matlab
  a = ricemath.uncertain.new(10, 0.3);
  b = ricemath.uncertain.new(4, 0.4);
  z = ricemath.uncertain.div(a, b);
  fprintf('%.6g +- %.6g\n', ricemath.uncertain.nominal(z), ricemath.uncertain.std_dev(z));
  ricemath.uncertain.free([a, b, z]);
  ```

  ```text
  2.5 +- 0.261008
  ```

- **Method:** The quotient rule: the derivatives are 1/b and -a/b^2.

### `powi`

- **In plain words:** Raises a value to a whole-number power. Use it for squares and cubes of a measured value.
- **Call:** `y = ricemath.uncertain.powi(x, exponent)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | handle array (`double`) | same as the handle | The uncertain value. | Each element must be a live handle ID. |
  | `exponent` | real `double` array | none or as the handle | The whole-number power. | An integral value in the `int32` range. |

- **Result:** A new handle array with the shape of the input. Unit: the unit of the result of the function. Free it with `ricemath.uncertain.free`.
- **Errors:** A fractional or out-of-range `exponent` gives `ricemath:uncertain:invalid_argument`. A zero base with a negative exponent gives infinity or NaN, not an error.
- **Example:**

  ```matlab
  x = ricemath.uncertain.new(3, 0.1);
  y = ricemath.uncertain.powi(x, 2);
  fprintf('%.6g +- %.6g\n', ricemath.uncertain.nominal(y), ricemath.uncertain.std_dev(y));
  ricemath.uncertain.free([x, y]);
  ```

  ```text
  9 +- 0.6
  ```

- **Method:** The derivative is n times x^(n-1).

### `powf`

- **In plain words:** Raises a value to a fixed real power. Use it for roots or other powers of a measured value.
- **Call:** `y = ricemath.uncertain.powf(x, exponent)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | handle array (`double`) | same as the handle | The uncertain value. | Each element must be a live handle ID. |
  | `exponent` | real `double` array | none or as the handle | The real power. | Any `double`. |

- **Result:** A new handle array with the shape of the input. Unit: the unit of the result of the function. Free it with `ricemath.uncertain.free`.
- **Errors:** A wrong argument count or type gives `ricemath:uncertain:invalid_argument`. A negative base with a fractional exponent gives NaN, not an error.
- **Example:**

  ```matlab
  x = ricemath.uncertain.new(4, 0.1);
  y = ricemath.uncertain.powf(x, 0.5);
  fprintf('%.6g +- %.6g\n', ricemath.uncertain.nominal(y), ricemath.uncertain.std_dev(y));
  ricemath.uncertain.free([x, y]);
  ```

  ```text
  2 +- 0.025
  ```

- **Method:** The derivative is p times x^(p-1).

### `pow`

- **In plain words:** Raises one uncertain value to the power of another uncertain value. Use it when the exponent is also measured.
- **Call:** `z = ricemath.uncertain.pow(a, b)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | handle array (`double`) | same as the handle | The first uncertain value. | Live handle IDs. Must broadcast with `b`. |
  | `b` | handle array (`double`) | same as the handle | The second uncertain value. | Live handle IDs. Must broadcast with `a`. |

- **Result:** A new handle array with the shape of the broadcast arguments. Unit: the unit of the result of the function. Free it with `ricemath.uncertain.free`.
- **Errors:** None for valid handles. A wrong argument count or type, a handle ID that is not live, or array sizes that do not broadcast gives `ricemath:uncertain:invalid_argument`.
- **Example:**

  ```matlab
  a = ricemath.uncertain.new(2, 0.1);
  b = ricemath.uncertain.new(3, 0.1);
  z = ricemath.uncertain.pow(a, b);
  fprintf('%.6g +- %.6g\n', ricemath.uncertain.nominal(z), ricemath.uncertain.std_dev(z));
  ricemath.uncertain.free([a, b, z]);
  ```

  ```text
  8 +- 1.32193
  ```

- **Method:** The result is a^b; the derivatives are b a^(b-1) and a^b ln(a).

### `log`

- **In plain words:** Takes the logarithm of a value to a base that you choose. Use it to find how many times you multiply the base to reach the value.
- **Call:** `y = ricemath.uncertain.log(x, base)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | handle array (`double`) | same as the handle | The uncertain value. | Each element must be a live handle ID. |
  | `base` | real `double` array | none or as the handle | The base of the logarithm. | Greater than 0 and not 1 for a real result. |

- **Result:** A new handle array with the shape of the input. Unit: the unit of the result of the function. Free it with `ricemath.uncertain.free`.
- **Errors:** A wrong argument count or type gives `ricemath:uncertain:invalid_argument`. An out-of-domain value gives NaN, not an error.
- **Example:**

  ```matlab
  x = ricemath.uncertain.new(100, 1);
  y = ricemath.uncertain.log(x, 10);
  fprintf('%.6g +- %.6g\n', ricemath.uncertain.nominal(y), ricemath.uncertain.std_dev(y));
  ricemath.uncertain.free([x, y]);
  ```

  ```text
  2 +- 0.00434294
  ```

- **Method:** The result is ln(x)/ln(base); the derivative is 1/(x ln(base)).

### `exp`

- **In plain words:** Finds e raised to the value. Use it when your formula has this step and the input is a measured value.
- **Call:** `y = ricemath.uncertain.exp(x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | handle array (`double`) | same as the handle | The uncertain value. | Each element must be a live handle ID. |

- **Result:** A new handle array with the shape of the input. Unit: the unit of the result of the function. Free it with `ricemath.uncertain.free`.
- **Errors:** None for a valid handle. An out-of-domain value gives a NaN result and no error. A wrong argument count or type, or a handle ID that is not live, gives `ricemath:uncertain:invalid_argument`.
- **Example:**

  ```matlab
  x = ricemath.uncertain.new(0.5, 0.01);
  y = ricemath.uncertain.exp(x);
  fprintf('%.6g +- %.6g\n', ricemath.uncertain.nominal(y), ricemath.uncertain.std_dev(y));
  ricemath.uncertain.free([x, y]);
  ```

  ```text
  1.64872 +- 0.0164872
  ```

- **Method:** The result uses e to the power x; the derivative is exp(x).

### `exp2`

- **In plain words:** Finds 2 raised to the value. Use it when your formula has this step and the input is a measured value.
- **Call:** `y = ricemath.uncertain.exp2(x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | handle array (`double`) | same as the handle | The uncertain value. | Each element must be a live handle ID. |

- **Result:** A new handle array with the shape of the input. Unit: the unit of the result of the function. Free it with `ricemath.uncertain.free`.
- **Errors:** None for a valid handle. An out-of-domain value gives a NaN result and no error. A wrong argument count or type, or a handle ID that is not live, gives `ricemath:uncertain:invalid_argument`.
- **Example:**

  ```matlab
  x = ricemath.uncertain.new(0.5, 0.01);
  y = ricemath.uncertain.exp2(x);
  fprintf('%.6g +- %.6g\n', ricemath.uncertain.nominal(y), ricemath.uncertain.std_dev(y));
  ricemath.uncertain.free([x, y]);
  ```

  ```text
  1.41421 +- 0.00980258
  ```

- **Method:** The result uses 2 to the power x; the derivative is ln(2) times 2^x.

### `exp_m1`

- **In plain words:** Finds e raised to the value, minus 1, exact for small values. Use it when your formula has this step and the input is a measured value.
- **Call:** `y = ricemath.uncertain.exp_m1(x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | handle array (`double`) | same as the handle | The uncertain value. | Each element must be a live handle ID. |

- **Result:** A new handle array with the shape of the input. Unit: the unit of the result of the function. Free it with `ricemath.uncertain.free`.
- **Errors:** None for a valid handle. An out-of-domain value gives a NaN result and no error. A wrong argument count or type, or a handle ID that is not live, gives `ricemath:uncertain:invalid_argument`.
- **Example:**

  ```matlab
  x = ricemath.uncertain.new(0.5, 0.01);
  y = ricemath.uncertain.exp_m1(x);
  fprintf('%.6g +- %.6g\n', ricemath.uncertain.nominal(y), ricemath.uncertain.std_dev(y));
  ricemath.uncertain.free([x, y]);
  ```

  ```text
  0.648721 +- 0.0164872
  ```

- **Method:** The result uses exp(x) minus 1, exact for small x; the derivative is exp(x).

### `ln`

- **In plain words:** Finds the natural logarithm of the value. Use it when your formula has this step and the input is a measured value.
- **Call:** `y = ricemath.uncertain.ln(x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | handle array (`double`) | same as the handle | The uncertain value. | Each nominal value must be: Greater than 0 for a real result. Each element must be a live handle ID. |

- **Result:** A new handle array with the shape of the input. Unit: the unit of the result of the function. Free it with `ricemath.uncertain.free`.
- **Errors:** None for a valid handle. An out-of-domain value gives a NaN result and no error. A wrong argument count or type, or a handle ID that is not live, gives `ricemath:uncertain:invalid_argument`.
- **Example:**

  ```matlab
  x = ricemath.uncertain.new(0.5, 0.01);
  y = ricemath.uncertain.ln(x);
  fprintf('%.6g +- %.6g\n', ricemath.uncertain.nominal(y), ricemath.uncertain.std_dev(y));
  ricemath.uncertain.free([x, y]);
  ```

  ```text
  -0.693147 +- 0.02
  ```

- **Method:** The result uses the natural logarithm; the derivative is 1/x.

### `ln_1p`

- **In plain words:** Finds the natural logarithm of 1 plus the value, exact for small values. Use it when your formula has this step and the input is a measured value.
- **Call:** `y = ricemath.uncertain.ln_1p(x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | handle array (`double`) | same as the handle | The uncertain value. | Each nominal value must be: Greater than -1 for a real result. Each element must be a live handle ID. |

- **Result:** A new handle array with the shape of the input. Unit: the unit of the result of the function. Free it with `ricemath.uncertain.free`.
- **Errors:** None for a valid handle. An out-of-domain value gives a NaN result and no error. A wrong argument count or type, or a handle ID that is not live, gives `ricemath:uncertain:invalid_argument`.
- **Example:**

  ```matlab
  x = ricemath.uncertain.new(0.5, 0.01);
  y = ricemath.uncertain.ln_1p(x);
  fprintf('%.6g +- %.6g\n', ricemath.uncertain.nominal(y), ricemath.uncertain.std_dev(y));
  ricemath.uncertain.free([x, y]);
  ```

  ```text
  0.405465 +- 0.00666667
  ```

- **Method:** The result uses ln(1+x), exact for small x; the derivative is 1/(1+x).

### `log10`

- **In plain words:** Finds the logarithm to base 10 of the value. Use it when your formula has this step and the input is a measured value.
- **Call:** `y = ricemath.uncertain.log10(x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | handle array (`double`) | same as the handle | The uncertain value. | Each nominal value must be: Greater than 0 for a real result. Each element must be a live handle ID. |

- **Result:** A new handle array with the shape of the input. Unit: the unit of the result of the function. Free it with `ricemath.uncertain.free`.
- **Errors:** None for a valid handle. An out-of-domain value gives a NaN result and no error. A wrong argument count or type, or a handle ID that is not live, gives `ricemath:uncertain:invalid_argument`.
- **Example:**

  ```matlab
  x = ricemath.uncertain.new(0.5, 0.01);
  y = ricemath.uncertain.log10(x);
  fprintf('%.6g +- %.6g\n', ricemath.uncertain.nominal(y), ricemath.uncertain.std_dev(y));
  ricemath.uncertain.free([x, y]);
  ```

  ```text
  -0.30103 +- 0.00868589
  ```

- **Method:** The result uses the base-10 logarithm; the derivative is 1/(x ln 10).

### `log2`

- **In plain words:** Finds the logarithm to base 2 of the value. Use it when your formula has this step and the input is a measured value.
- **Call:** `y = ricemath.uncertain.log2(x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | handle array (`double`) | same as the handle | The uncertain value. | Each nominal value must be: Greater than 0 for a real result. Each element must be a live handle ID. |

- **Result:** A new handle array with the shape of the input. Unit: the unit of the result of the function. Free it with `ricemath.uncertain.free`.
- **Errors:** None for a valid handle. An out-of-domain value gives a NaN result and no error. A wrong argument count or type, or a handle ID that is not live, gives `ricemath:uncertain:invalid_argument`.
- **Example:**

  ```matlab
  x = ricemath.uncertain.new(0.5, 0.01);
  y = ricemath.uncertain.log2(x);
  fprintf('%.6g +- %.6g\n', ricemath.uncertain.nominal(y), ricemath.uncertain.std_dev(y));
  ricemath.uncertain.free([x, y]);
  ```

  ```text
  -1 +- 0.0288539
  ```

- **Method:** The result uses the base-2 logarithm; the derivative is 1/(x ln 2).

### `sqrt`

- **In plain words:** Finds the square root of the value. Use it when your formula has this step and the input is a measured value.
- **Call:** `y = ricemath.uncertain.sqrt(x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | handle array (`double`) | same as the handle | The uncertain value. | Each nominal value must be: Zero or more for a real result. At 0 the uncertainty is infinite. Each element must be a live handle ID. |

- **Result:** A new handle array with the shape of the input. Unit: the unit of the result of the function. Free it with `ricemath.uncertain.free`.
- **Errors:** None for a valid handle. An out-of-domain value gives a NaN result and no error. A wrong argument count or type, or a handle ID that is not live, gives `ricemath:uncertain:invalid_argument`.
- **Example:**

  ```matlab
  x = ricemath.uncertain.new(0.5, 0.01);
  y = ricemath.uncertain.sqrt(x);
  fprintf('%.6g +- %.6g\n', ricemath.uncertain.nominal(y), ricemath.uncertain.std_dev(y));
  ricemath.uncertain.free([x, y]);
  ```

  ```text
  0.707107 +- 0.00707107
  ```

- **Method:** The result uses the square root; the derivative is 1/(2 sqrt(x)).

### `cbrt`

- **In plain words:** Finds the cube root of the value. Use it when your formula has this step and the input is a measured value.
- **Call:** `y = ricemath.uncertain.cbrt(x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | handle array (`double`) | same as the handle | The uncertain value. | Each element must be a live handle ID. |

- **Result:** A new handle array with the shape of the input. Unit: the unit of the result of the function. Free it with `ricemath.uncertain.free`.
- **Errors:** None for a valid handle. An out-of-domain value gives a NaN result and no error. A wrong argument count or type, or a handle ID that is not live, gives `ricemath:uncertain:invalid_argument`.
- **Example:**

  ```matlab
  x = ricemath.uncertain.new(0.5, 0.01);
  y = ricemath.uncertain.cbrt(x);
  fprintf('%.6g +- %.6g\n', ricemath.uncertain.nominal(y), ricemath.uncertain.std_dev(y));
  ricemath.uncertain.free([x, y]);
  ```

  ```text
  0.793701 +- 0.00529134
  ```

- **Method:** The result uses the cube root; the derivative is 1/(3 cbrt(x)^2).

### `hypot`

- **In plain words:** Finds the length of the long side of a right triangle from the two short sides. Use it for the distance between two points.
- **Call:** `z = ricemath.uncertain.hypot(a, b)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | handle array (`double`) | same as the handle | The first uncertain value. | Live handle IDs. Must broadcast with `b`. |
  | `b` | handle array (`double`) | same as the handle | The second uncertain value. | Live handle IDs. Must broadcast with `a`. |

- **Result:** A new handle array with the shape of the broadcast arguments. Unit: the unit of the result of the function. Free it with `ricemath.uncertain.free`.
- **Errors:** None for valid handles. A wrong argument count or type, a handle ID that is not live, or array sizes that do not broadcast gives `ricemath:uncertain:invalid_argument`.
- **Example:**

  ```matlab
  a = ricemath.uncertain.new(3, 0.1);
  b = ricemath.uncertain.new(4, 0.1);
  z = ricemath.uncertain.hypot(a, b);
  fprintf('%.6g +- %.6g\n', ricemath.uncertain.nominal(z), ricemath.uncertain.std_dev(z));
  ricemath.uncertain.free([a, b, z]);
  ```

  ```text
  5 +- 0.1
  ```

- **Method:** The result is sqrt(a^2+b^2); the derivatives are a/r and b/r.

### `sin`

- **In plain words:** Finds the sine of an angle. Use it when your formula has this step and the input is a measured value.
- **Call:** `y = ricemath.uncertain.sin(x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | handle array (`double`) | same as the handle | The uncertain value. | Each element must be a live handle ID. |

- **Result:** A new handle array with the shape of the input. Unit: the unit of the result of the function. Free it with `ricemath.uncertain.free`.
- **Errors:** None for a valid handle. An out-of-domain value gives a NaN result and no error. A wrong argument count or type, or a handle ID that is not live, gives `ricemath:uncertain:invalid_argument`.
- **Example:**

  ```matlab
  x = ricemath.uncertain.new(0.5, 0.01);
  y = ricemath.uncertain.sin(x);
  fprintf('%.6g +- %.6g\n', ricemath.uncertain.nominal(y), ricemath.uncertain.std_dev(y));
  ricemath.uncertain.free([x, y]);
  ```

  ```text
  0.479426 +- 0.00877583
  ```

- **Method:** The result uses the sine; the derivative is cos(x).

### `cos`

- **In plain words:** Finds the cosine of an angle. Use it when your formula has this step and the input is a measured value.
- **Call:** `y = ricemath.uncertain.cos(x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | handle array (`double`) | same as the handle | The uncertain value. | Each element must be a live handle ID. |

- **Result:** A new handle array with the shape of the input. Unit: the unit of the result of the function. Free it with `ricemath.uncertain.free`.
- **Errors:** None for a valid handle. An out-of-domain value gives a NaN result and no error. A wrong argument count or type, or a handle ID that is not live, gives `ricemath:uncertain:invalid_argument`.
- **Example:**

  ```matlab
  x = ricemath.uncertain.new(0.5, 0.01);
  y = ricemath.uncertain.cos(x);
  fprintf('%.6g +- %.6g\n', ricemath.uncertain.nominal(y), ricemath.uncertain.std_dev(y));
  ricemath.uncertain.free([x, y]);
  ```

  ```text
  0.877583 +- 0.00479426
  ```

- **Method:** The result uses the cosine; the derivative is -sin(x).

### `tan`

- **In plain words:** Finds the tangent of an angle. Use it when your formula has this step and the input is a measured value.
- **Call:** `y = ricemath.uncertain.tan(x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | handle array (`double`) | same as the handle | The uncertain value. | Each element must be a live handle ID. |

- **Result:** A new handle array with the shape of the input. Unit: the unit of the result of the function. Free it with `ricemath.uncertain.free`.
- **Errors:** None for a valid handle. An out-of-domain value gives a NaN result and no error. A wrong argument count or type, or a handle ID that is not live, gives `ricemath:uncertain:invalid_argument`.
- **Example:**

  ```matlab
  x = ricemath.uncertain.new(0.5, 0.01);
  y = ricemath.uncertain.tan(x);
  fprintf('%.6g +- %.6g\n', ricemath.uncertain.nominal(y), ricemath.uncertain.std_dev(y));
  ricemath.uncertain.free([x, y]);
  ```

  ```text
  0.546302 +- 0.0129845
  ```

- **Method:** The result uses the tangent; the derivative is 1/cos(x)^2.

### `asin`

- **In plain words:** Finds the angle whose sine is the value. Use it when your formula has this step and the input is a measured value.
- **Call:** `y = ricemath.uncertain.asin(x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | handle array (`double`) | same as the handle | The uncertain value. | Each nominal value must be: From -1 to 1. Each element must be a live handle ID. |

- **Result:** A new handle array with the shape of the input. Unit: the unit of the result of the function. Free it with `ricemath.uncertain.free`.
- **Errors:** None for a valid handle. An out-of-domain value gives a NaN result and no error. A wrong argument count or type, or a handle ID that is not live, gives `ricemath:uncertain:invalid_argument`.
- **Example:**

  ```matlab
  x = ricemath.uncertain.new(0.5, 0.01);
  y = ricemath.uncertain.asin(x);
  fprintf('%.6g +- %.6g\n', ricemath.uncertain.nominal(y), ricemath.uncertain.std_dev(y));
  ricemath.uncertain.free([x, y]);
  ```

  ```text
  0.523599 +- 0.011547
  ```

- **Method:** The result uses the inverse sine; the derivative is 1/sqrt(1-x^2).

### `acos`

- **In plain words:** Finds the angle whose cosine is the value. Use it when your formula has this step and the input is a measured value.
- **Call:** `y = ricemath.uncertain.acos(x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | handle array (`double`) | same as the handle | The uncertain value. | Each nominal value must be: From -1 to 1. Each element must be a live handle ID. |

- **Result:** A new handle array with the shape of the input. Unit: the unit of the result of the function. Free it with `ricemath.uncertain.free`.
- **Errors:** None for a valid handle. An out-of-domain value gives a NaN result and no error. A wrong argument count or type, or a handle ID that is not live, gives `ricemath:uncertain:invalid_argument`.
- **Example:**

  ```matlab
  x = ricemath.uncertain.new(0.5, 0.01);
  y = ricemath.uncertain.acos(x);
  fprintf('%.6g +- %.6g\n', ricemath.uncertain.nominal(y), ricemath.uncertain.std_dev(y));
  ricemath.uncertain.free([x, y]);
  ```

  ```text
  1.0472 +- 0.011547
  ```

- **Method:** The result uses the inverse cosine; the derivative is -1/sqrt(1-x^2).

### `atan`

- **In plain words:** Finds the angle whose tangent is the value. Use it when your formula has this step and the input is a measured value.
- **Call:** `y = ricemath.uncertain.atan(x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | handle array (`double`) | same as the handle | The uncertain value. | Each element must be a live handle ID. |

- **Result:** A new handle array with the shape of the input. Unit: the unit of the result of the function. Free it with `ricemath.uncertain.free`.
- **Errors:** None for a valid handle. An out-of-domain value gives a NaN result and no error. A wrong argument count or type, or a handle ID that is not live, gives `ricemath:uncertain:invalid_argument`.
- **Example:**

  ```matlab
  x = ricemath.uncertain.new(0.5, 0.01);
  y = ricemath.uncertain.atan(x);
  fprintf('%.6g +- %.6g\n', ricemath.uncertain.nominal(y), ricemath.uncertain.std_dev(y));
  ricemath.uncertain.free([x, y]);
  ```

  ```text
  0.463648 +- 0.008
  ```

- **Method:** The result uses the inverse tangent; the derivative is 1/(1+x^2).

### `atan2`

- **In plain words:** Finds the angle of a point from its two coordinates. Use it for the direction of a vector with measured parts.
- **Call:** `z = ricemath.uncertain.atan2(a, b)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | handle array (`double`) | same as the handle | The first uncertain value. | Live handle IDs. Must broadcast with `b`. |
  | `b` | handle array (`double`) | same as the handle | The second uncertain value. | Live handle IDs. Must broadcast with `a`. |

- **Result:** A new handle array with the shape of the broadcast arguments. Unit: the unit of the result of the function. Free it with `ricemath.uncertain.free`.
- **Errors:** None for valid handles. A wrong argument count or type, a handle ID that is not live, or array sizes that do not broadcast gives `ricemath:uncertain:invalid_argument`.
- **Example:**

  ```matlab
  a = ricemath.uncertain.new(1, 0.05);
  b = ricemath.uncertain.new(2, 0.05);
  z = ricemath.uncertain.atan2(a, b);
  fprintf('%.6g +- %.6g\n', ricemath.uncertain.nominal(z), ricemath.uncertain.std_dev(z));
  ricemath.uncertain.free([a, b, z]);
  ```

  ```text
  0.463648 +- 0.0223607
  ```

- **Method:** The four-quadrant arctangent of a/b; the derivatives are b/(a^2+b^2) and -a/(a^2+b^2).

### `sinh`

- **In plain words:** Finds the hyperbolic sine of the value. Use it when your formula has this step and the input is a measured value.
- **Call:** `y = ricemath.uncertain.sinh(x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | handle array (`double`) | same as the handle | The uncertain value. | Each element must be a live handle ID. |

- **Result:** A new handle array with the shape of the input. Unit: the unit of the result of the function. Free it with `ricemath.uncertain.free`.
- **Errors:** None for a valid handle. An out-of-domain value gives a NaN result and no error. A wrong argument count or type, or a handle ID that is not live, gives `ricemath:uncertain:invalid_argument`.
- **Example:**

  ```matlab
  x = ricemath.uncertain.new(0.5, 0.01);
  y = ricemath.uncertain.sinh(x);
  fprintf('%.6g +- %.6g\n', ricemath.uncertain.nominal(y), ricemath.uncertain.std_dev(y));
  ricemath.uncertain.free([x, y]);
  ```

  ```text
  0.521095 +- 0.0112763
  ```

- **Method:** The result uses the hyperbolic sine; the derivative is cosh(x).

### `cosh`

- **In plain words:** Finds the hyperbolic cosine of the value. Use it when your formula has this step and the input is a measured value.
- **Call:** `y = ricemath.uncertain.cosh(x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | handle array (`double`) | same as the handle | The uncertain value. | Each element must be a live handle ID. |

- **Result:** A new handle array with the shape of the input. Unit: the unit of the result of the function. Free it with `ricemath.uncertain.free`.
- **Errors:** None for a valid handle. An out-of-domain value gives a NaN result and no error. A wrong argument count or type, or a handle ID that is not live, gives `ricemath:uncertain:invalid_argument`.
- **Example:**

  ```matlab
  x = ricemath.uncertain.new(0.5, 0.01);
  y = ricemath.uncertain.cosh(x);
  fprintf('%.6g +- %.6g\n', ricemath.uncertain.nominal(y), ricemath.uncertain.std_dev(y));
  ricemath.uncertain.free([x, y]);
  ```

  ```text
  1.12763 +- 0.00521095
  ```

- **Method:** The result uses the hyperbolic cosine; the derivative is sinh(x).

### `tanh`

- **In plain words:** Finds the hyperbolic tangent of the value. Use it when your formula has this step and the input is a measured value.
- **Call:** `y = ricemath.uncertain.tanh(x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | handle array (`double`) | same as the handle | The uncertain value. | Each element must be a live handle ID. |

- **Result:** A new handle array with the shape of the input. Unit: the unit of the result of the function. Free it with `ricemath.uncertain.free`.
- **Errors:** None for a valid handle. An out-of-domain value gives a NaN result and no error. A wrong argument count or type, or a handle ID that is not live, gives `ricemath:uncertain:invalid_argument`.
- **Example:**

  ```matlab
  x = ricemath.uncertain.new(0.5, 0.01);
  y = ricemath.uncertain.tanh(x);
  fprintf('%.6g +- %.6g\n', ricemath.uncertain.nominal(y), ricemath.uncertain.std_dev(y));
  ricemath.uncertain.free([x, y]);
  ```

  ```text
  0.462117 +- 0.00786448
  ```

- **Method:** The result uses the hyperbolic tangent; the derivative is 1/cosh(x)^2.

### `asinh`

- **In plain words:** Finds the inverse hyperbolic sine of the value. Use it when your formula has this step and the input is a measured value.
- **Call:** `y = ricemath.uncertain.asinh(x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | handle array (`double`) | same as the handle | The uncertain value. | Each element must be a live handle ID. |

- **Result:** A new handle array with the shape of the input. Unit: the unit of the result of the function. Free it with `ricemath.uncertain.free`.
- **Errors:** None for a valid handle. An out-of-domain value gives a NaN result and no error. A wrong argument count or type, or a handle ID that is not live, gives `ricemath:uncertain:invalid_argument`.
- **Example:**

  ```matlab
  x = ricemath.uncertain.new(0.5, 0.01);
  y = ricemath.uncertain.asinh(x);
  fprintf('%.6g +- %.6g\n', ricemath.uncertain.nominal(y), ricemath.uncertain.std_dev(y));
  ricemath.uncertain.free([x, y]);
  ```

  ```text
  0.481212 +- 0.00894427
  ```

- **Method:** The result uses the inverse hyperbolic sine; the derivative is 1/sqrt(x^2+1).

### `acosh`

- **In plain words:** Finds the inverse hyperbolic cosine of the value. Use it when your formula has this step and the input is a measured value.
- **Call:** `y = ricemath.uncertain.acosh(x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | handle array (`double`) | same as the handle | The uncertain value. | Each nominal value must be: 1 or more. Each element must be a live handle ID. |

- **Result:** A new handle array with the shape of the input. Unit: the unit of the result of the function. Free it with `ricemath.uncertain.free`.
- **Errors:** None for a valid handle. An out-of-domain value gives a NaN result and no error. A wrong argument count or type, or a handle ID that is not live, gives `ricemath:uncertain:invalid_argument`.
- **Example:**

  ```matlab
  x = ricemath.uncertain.new(2, 0.01);
  y = ricemath.uncertain.acosh(x);
  fprintf('%.6g +- %.6g\n', ricemath.uncertain.nominal(y), ricemath.uncertain.std_dev(y));
  ricemath.uncertain.free([x, y]);
  ```

  ```text
  1.31696 +- 0.0057735
  ```

- **Method:** The result uses the inverse hyperbolic cosine; the derivative is 1/sqrt(x^2-1).

### `atanh`

- **In plain words:** Finds the inverse hyperbolic tangent of the value. Use it when your formula has this step and the input is a measured value.
- **Call:** `y = ricemath.uncertain.atanh(x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | handle array (`double`) | same as the handle | The uncertain value. | Each nominal value must be: Greater than -1 and less than 1. Each element must be a live handle ID. |

- **Result:** A new handle array with the shape of the input. Unit: the unit of the result of the function. Free it with `ricemath.uncertain.free`.
- **Errors:** None for a valid handle. An out-of-domain value gives a NaN result and no error. A wrong argument count or type, or a handle ID that is not live, gives `ricemath:uncertain:invalid_argument`.
- **Example:**

  ```matlab
  x = ricemath.uncertain.new(0.5, 0.01);
  y = ricemath.uncertain.atanh(x);
  fprintf('%.6g +- %.6g\n', ricemath.uncertain.nominal(y), ricemath.uncertain.std_dev(y));
  ricemath.uncertain.free([x, y]);
  ```

  ```text
  0.549306 +- 0.0133333
  ```

- **Method:** The result uses the inverse hyperbolic tangent; the derivative is 1/(1-x^2).

### `abs`

- **In plain words:** Gives the size of a value and drops its sign. Use it when only the distance from zero matters.
- **Call:** `y = ricemath.uncertain.abs(x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | handle array (`double`) | same as the handle | The uncertain value. | Each element must be a live handle ID. |

- **Result:** A new handle array with the shape of the input. Unit: the unit of the result of the function. Free it with `ricemath.uncertain.free`.
- **Errors:** None for a valid handle. An out-of-domain value gives a NaN result and no error. A wrong argument count or type, or a handle ID that is not live, gives `ricemath:uncertain:invalid_argument`.
- **Example:**

  ```matlab
  x = ricemath.uncertain.new(0.5, 0.01);
  y = ricemath.uncertain.abs(x);
  fprintf('%.6g +- %.6g\n', ricemath.uncertain.nominal(y), ricemath.uncertain.std_dev(y));
  ricemath.uncertain.free([x, y]);
  ```

  ```text
  0.5 +- 0.01
  ```

- **Method:** The result uses the absolute value; the derivative is the sign of x.

### `erf`

- **In plain words:** Finds the error function, which gives the chance that a normal measurement falls within a range. Use it when your formula has this step and the input is a measured value.
- **Call:** `y = ricemath.uncertain.erf(x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | handle array (`double`) | same as the handle | The uncertain value. | Each element must be a live handle ID. |

- **Result:** A new handle array with the shape of the input. Unit: the unit of the result of the function. Free it with `ricemath.uncertain.free`.
- **Errors:** None for a valid handle. An out-of-domain value gives a NaN result and no error. A wrong argument count or type, or a handle ID that is not live, gives `ricemath:uncertain:invalid_argument`.
- **Example:**

  ```matlab
  x = ricemath.uncertain.new(0.5, 0.01);
  y = ricemath.uncertain.erf(x);
  fprintf('%.6g +- %.6g\n', ricemath.uncertain.nominal(y), ricemath.uncertain.std_dev(y));
  ricemath.uncertain.free([x, y]);
  ```

  ```text
  0.5205 +- 0.00878783
  ```

- **Method:** The result uses the error function; the derivative is 2/sqrt(pi) times exp(-x^2).

### `erfc`

- **In plain words:** Finds the complementary error function, which is one minus the error function. Use it when your formula has this step and the input is a measured value.
- **Call:** `y = ricemath.uncertain.erfc(x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | handle array (`double`) | same as the handle | The uncertain value. | Each element must be a live handle ID. |

- **Result:** A new handle array with the shape of the input. Unit: the unit of the result of the function. Free it with `ricemath.uncertain.free`.
- **Errors:** None for a valid handle. An out-of-domain value gives a NaN result and no error. A wrong argument count or type, or a handle ID that is not live, gives `ricemath:uncertain:invalid_argument`.
- **Example:**

  ```matlab
  x = ricemath.uncertain.new(0.5, 0.01);
  y = ricemath.uncertain.erfc(x);
  fprintf('%.6g +- %.6g\n', ricemath.uncertain.nominal(y), ricemath.uncertain.std_dev(y));
  ricemath.uncertain.free([x, y]);
  ```

  ```text
  0.4795 +- 0.00878783
  ```

- **Method:** The result uses the complementary error function; the derivative is -2/sqrt(pi) times exp(-x^2).

### `gamma`

- **In plain words:** Finds the gamma function, which extends the factorial to real numbers. Use it when your formula has this step and the input is a measured value.
- **Call:** `y = ricemath.uncertain.gamma(x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | handle array (`double`) | same as the handle | The uncertain value. | Each element must be a live handle ID. |

- **Result:** A new handle array with the shape of the input. Unit: the unit of the result of the function. Free it with `ricemath.uncertain.free`.
- **Errors:** None for a valid handle. An out-of-domain value gives a NaN result and no error. A wrong argument count or type, or a handle ID that is not live, gives `ricemath:uncertain:invalid_argument`.
- **Example:**

  ```matlab
  x = ricemath.uncertain.new(0.5, 0.01);
  y = ricemath.uncertain.gamma(x);
  fprintf('%.6g +- %.6g\n', ricemath.uncertain.nominal(y), ricemath.uncertain.std_dev(y));
  ricemath.uncertain.free([x, y]);
  ```

  ```text
  1.77245 +- 0.0348023
  ```

- **Method:** The result uses the gamma function; the derivative is gamma(x) times digamma(x).

### `covariance`

- **In plain words:** Tells you how much two results move together. Use it when you add or compare results that share an input.
- **Call:** `v = ricemath.uncertain.covariance(a, b)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | handle array (`double`) | same as the handle | The first uncertain value. | Live handle IDs. Must broadcast with `b`. |
  | `b` | handle array (`double`) | same as the handle | The second uncertain value. | Live handle IDs. Must broadcast with `a`. |

- **Result:** A `double` array with the broadcast shape. Unit: unit of `a` times unit of `b`.
- **Errors:** None for valid handles. A wrong argument count or type, a handle ID that is not live, or array sizes that do not broadcast gives `ricemath:uncertain:invalid_argument`.
- **Example:**

  ```matlab
  a = ricemath.uncertain.new(10, 0.3);
  z = ricemath.uncertain.add(a, a);
  fprintf('%.6g\n', ricemath.uncertain.covariance(a, z));
  ricemath.uncertain.free([a, z]);
  ```

  ```text
  0.18
  ```

- **Method:** It sums, over the shared inputs, the two derivatives times the input variance.

### `correlation`

- **In plain words:** Tells you how strongly two results move together, as a number from -1 to 1. Use it to see if two results are linked.
- **Call:** `v = ricemath.uncertain.correlation(a, b)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | handle array (`double`) | same as the handle | The first uncertain value. | Live handle IDs. Must broadcast with `b`. |
  | `b` | handle array (`double`) | same as the handle | The second uncertain value. | Live handle IDs. Must broadcast with `a`. |

- **Result:** A `double` array with the broadcast shape. No unit; from -1 to 1. NaN if a standard deviation is zero.
- **Errors:** None for valid handles. A wrong argument count or type, a handle ID that is not live, or array sizes that do not broadcast gives `ricemath:uncertain:invalid_argument`.
- **Example:**

  ```matlab
  a = ricemath.uncertain.new(10, 0.3);
  z = ricemath.uncertain.add(a, a);
  fprintf('%.6g\n', ricemath.uncertain.correlation(a, z));
  ricemath.uncertain.free([a, z]);
  ```

  ```text
  1
  ```

- **Method:** It divides the covariance by the two standard deviations.

### `covariance_matrix`

- **In plain words:** Gives a table of how every pair in a list of results moves together. Use it to keep the full picture of a set of results.
- **Call:** `c = ricemath.uncertain.covariance_matrix(values)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `values` | handle vector | unit of each value | The values. | n live handles. |

- **Result:** A column of n*n covariances in row-major order (not a square matrix). Use `reshape(c, n, n).'` to get a matrix.
- **Errors:** `ricemath:uncertain:dimension_mismatch`: n is too large. `ricemath:uncertain:invalid_argument`: wrong argument or handle.
- **Example:**

  ```matlab
  a = ricemath.uncertain.new(1, 0.2);
  b = ricemath.uncertain.add(a, ricemath.uncertain.new(2, 0.1));
  fprintf('%.6g\n', ricemath.uncertain.covariance_matrix([a, b]));
  ricemath.uncertain.free([a, b]);
  ```

  ```text
  0.04
  0.04
  0.04
  0.05
  ```

- **Method:** It computes the covariance of each pair of values.

### `correlated_values`

- **In plain words:** Makes a set of measured values that you know move together. Use it when you have a covariance table from an earlier fit or measurement.
- **Call:** `x = ricemath.uncertain.correlated_values(nominals, cov)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `nominals` | real vector (`double`), n elements | unit of each value | The best guesses. | Any `double`. |
  | `cov` | real vector (`double`), n*n elements | unit squared | The covariance table in row-major order. | Symmetric, finite, positive semidefinite. |

- **Result:** A column of n new handles. Free them.
- **Errors:** `ricemath:uncertain:dimension_mismatch`: `cov` does not have n*n elements. `ricemath:uncertain:non_finite_covariance`: an entry is Inf or NaN. `ricemath:uncertain:not_symmetric`: the table is not symmetric. `ricemath:uncertain:not_positive_semidefinite`: the table has a negative spread direction. Correct the table.
- **Example:**

  ```matlab
  x = ricemath.uncertain.correlated_values([1; 2], [0.04, 0.01, 0.01, 0.09]);
  fprintf('%.6g\n', ricemath.uncertain.correlation(x(1), x(2)));
  ricemath.uncertain.free(x);
  ```

  ```text
  0.166667
  ```

- **Method:** It splits the covariance table with a Cholesky factorisation and makes values that move together.

### `monte_carlo`

- **In plain words:** Tries many random inputs through your formula. Use it to check that the quick method is good for your formula. The feature `mc` must be on.
- **Call:** `r = ricemath.uncertain.monte_carlo(inputs, f, samples, seed)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `inputs` | handle vector | unit of each input | The uncertain inputs. May be empty. | Live handles. |
  | `f` | function handle | unit of the result | Takes a column of sampled values and returns one real scalar. | An error in `f` passes on with its own identifier. |
  | `samples` | real scalar | none | How many tries. | A nonnegative whole number. |
  | `seed` | real scalar or `uint64` | none | The seed of the random generator. | A nonnegative whole number. The same seed gives the same result. |

- **Result:** A column `[mean; std_dev; low; high; samples]`. `low` and `high` are the 2.5 % and 97.5 % points.
- **Errors:** `ricemath:uncertain:invalid_argument`: `samples` or `seed` is not a whole number. `ricemath:uncertain:not_positive_semidefinite`: the covariance of the inputs cannot be factored. An error from `f` keeps its own identifier.
- **Example:**

  ```matlab
  r = ricemath.uncertain.monte_carlo([], @(v) 7 + numel(v), 2, 0);
  fprintf('%.6g\n', r);
  ```

  ```text
  7
  0
  7
  7
  2
  ```

- **Method:** It draws from a normal distribution with the covariance of the inputs and summarises the results of `f`.

### `status_name`

- **In plain words:** Gives the name of an error code.
- **Call:** `s = ricemath.uncertain.status_name(status)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `status` | real `double` array | none or as the handle | A C status code. | An integral value. |

- **Result:** A character vector, for example `invalid_std_dev`. It is `unknown` for an unknown code.
- **Errors:** `ricemath:uncertain:invalid_argument`: `status` is not a number.
- **Example:**

  ```matlab
  fprintf('%s\n', ricemath.uncertain.status_name(1));
  ```

  ```text
  invalid_std_dev
  ```

- **Method:** It reads the name from the status table of the C library.

### `version`

- **In plain words:** Tells you the version of the library.
- **Call:** `v = ricemath.uncertain.version()`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | (none) | | | | |

- **Result:** A character vector with the library version.
- **Errors:** `ricemath:uncertain:invalid_argument`: you passed an argument.
- **Example:**

  ```matlab
  fprintf('%s\n', ricemath.uncertain.version());
  ```

  ```text
  0.1.1
  ```

- **Method:** It reads the version string of the C library.

## Errors

Each function has two output forms.

- **One output.** A C status throws an error. Its identifier is `ricemath:uncertain:<status name>`. A space in the name becomes `_`. Example: `ricemath:uncertain:invalid_std_dev`. Catch it with `try ... catch err`, and read `err.identifier` and `err.message`.
- **Two outputs.** `[result, err] = ...` gives `result = []` and a struct `err` with the fields `status` (number), `kind_name` and `message`. `err` is `[]` on success.

A wrong argument count or type always throws `ricemath:uncertain:invalid_argument`. So does a handle ID that is not live.

| Identifier | Status | Cause |
|---|---:|---|
| `ricemath:uncertain:invalid_std_dev` | 1 | Negative or NaN standard deviation. |
| `ricemath:uncertain:dimension_mismatch` | 2 | Covariance sizes differ or are too large. |
| `ricemath:uncertain:non_finite_covariance` | 3 | A covariance entry is Inf or NaN. |
| `ricemath:uncertain:not_symmetric` | 4 | The covariance table is not symmetric. |
| `ricemath:uncertain:not_positive_semidefinite` | 8 | The covariance table has a negative spread direction. |
| `ricemath:uncertain:var_id_exhausted` | 9 | No more independent input identities. |
| `ricemath:uncertain:not_an_input` | 10 | The value does not depend on exactly one independent input. |
| `ricemath:uncertain:invalid_argument` | | Wrong argument count or type, or a handle that is not live. |

Codes 5, 6 and 7 (`null_pointer`, `panic`, `unknown_error`) are internal faults. You should not see them.

## Number types

- All numbers and handles are real `double` arrays. Handles are whole-number IDs stored as `double`.
- `powi` needs an integral exponent in the `int32` range.
- `monte_carlo` takes `samples` as a nonnegative whole number. `seed` can also be a scalar `uint64`.
- Results are the binary64 values that the C library gives. The MEX file adds no rounding.
- Single precision (`single`) is not supported.

## Accuracy

The library follows the uncertainty to first order. That means it treats your formula as a straight line near each input. This is good when the uncertainty is small.

The tests replay every reference row of the Rust core through the MEX file. They compare the bits of each result, the status codes and the detail fields. The largest difference is zero bits: the MATLAB and Octave results are the same numbers as the Rust results. For the accuracy of the Rust core against an independent calculation, see the [validation report](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/validation-report.json).

## Release notes

Newest first. Only changes that you can see from MATLAB and Octave are listed. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-uncertain/blob/main/CHANGELOG.md).

- **Unreleased:** `ricemath.uncertain.monte_carlo` and `ricemath.uncertain.covariance_matrix` call the new C functions. The package is in this repository only.
- **0.1.1 (2026-12-08):** the Rust crate `ricemath-uncertain` has this version on crates.io. The MATLAB and Octave functions are not released as a package.
- **0.1.0 (2026-12-08):** first release of the Rust crate. It has the math functions of one and two values and the Monte Carlo check.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-uncertain/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-uncertain/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-uncertain/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Technical notes

These notes are for maintainers.

- The MEX gateway is `matlab/src/mex_core.c`. `tools/matlab/gen_mex.py` writes `matlab/generated/`. Never edit that folder by hand. A change of the C header reruns the generator.
- The gate runs `python3 tools/matlab/gen_mex.py --check`, `mh_style`, `mh_lint` and `mh_metric` of miss_hit on `matlab/`, the C lint of `matlab/src/mex_core.c`, and the Octave tests `matlab/tests/test_*.m` with the MEX build and the replay. A lint exception is written only as `%| pragma Justify(mh_metric, "<metric>", "<reason>");` or `% mh:ignore_style -- <reason>`, always with a reason.
- Running `checkcode` in MATLAB is a step for the owner (decision D54).
- `matlab/tests/test_replay.m` replays every reference row of the Rust core through the gateway. `matlab/tests/test_docs.m` runs each example of this page and compares its output with the block that follows it.
- Handle results have the broadcast argument shape. `clone` keeps input identities. `covariance_matrix(values)` takes a handle vector and gives a column, not a square matrix.
- See [C API status codes](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/c-api.md#status-codes) for every C error.
