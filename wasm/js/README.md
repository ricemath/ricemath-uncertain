# @ricemath/uncertain, for JavaScript and TypeScript

**Languages:** [Rust](https://github.com/ricemath/ricemath-uncertain/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-uncertain/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-uncertain/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-uncertain/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-uncertain/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-uncertain/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-uncertain/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-uncertain/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-uncertain/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-uncertain/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-uncertain/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-uncertain/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-uncertain/blob/main/cobol/README.md)

Every measurement has a small error. A tape measure may be wrong by a millimetre. A scale may be wrong by a gram. This library lets you write a formula with such numbers. It then tells you how big the error in the answer is.

Each number has a best guess (the nominal value) and an uncertainty (the standard deviation, which tells you how far the true value can be from the guess). The library follows the uncertainty through each step of your formula.

For example, you measure a room that is 4.00 m long, with an error of 0.02 m, and 3.00 m wide, with an error of 0.01 m. You want the floor area. The library gives 12.00 square metres, and tells you the area is uncertain by about 0.07 square metres. You then know how much paint or floor board to buy.

Engineers, scientists, students and makers use it. You use it when your answer depends on measured numbers.

This package is the JavaScript and TypeScript way to use the library. It has TypeScript types. Every number comes from a packaged `.wasm` file (WebAssembly, a format that runs fast compiled code in Node and in browsers). The JavaScript code computes nothing itself.

## Install

```sh
npm install @ricemath/uncertain
```

- Package: `@ricemath/uncertain` on npm. The install command above gets the newest release.
- Node: use Node 22 or later.
- Browser: use a browser that runs WebAssembly.
- Platform: the package has no native code. It runs on each platform that has Node 22 or a browser with WebAssembly.
- Module type: the package is an ES module only. Use `import`. Do not use `require`.
- Import line: `import { load, UncertainError, STATUS } from '@ricemath/uncertain';`

## Quick start

Node. This program gets a result. Every result is an owned value: call `free()` on it when you no longer need it.

```js
import { load } from '@ricemath/uncertain';

const api = await load();
const fmt = (v) => String(Number(v.toPrecision(15)));
const [x, y] = api.correlatedValues([3.0, 2.0], [[0.16, 0.06], [0.06, 0.09]]);
const product = x.mul(y);
const ratio = x.div(y);
console.log(fmt(product.nominal()), fmt(product.stdDev()));
console.log(fmt(ratio.nominal()), fmt(ratio.stdDev()));
for (const value of [ratio, product, y, x]) value.free();
```

```text
6 1.47309198626562
1.5 0.213600093632938
```

This program shows an error. A failed call throws `UncertainError`:

```js
import { load, UncertainError } from '@ricemath/uncertain';

const api = await load();
try {
  api.create(1.0, -1.0);
} catch (error) {
  if (!(error instanceof UncertainError)) throw error;
  console.log(error.status, error.statusName);
}
```

```text
1 invalid_std_dev
```

Browser. Call `load()` with no argument. It fetches `ricemath_uncertain_wasm.wasm` from the folder of `uncertain.js`.
A bundler can move the `.wasm` file. In that case, pass the bytes or a compiled module:

```js
import { load } from '@ricemath/uncertain';

const bytes = await (await fetch('/assets/ricemath_uncertain_wasm.wasm')).arrayBuffer();
const api = await load(bytes);
// or: const api = await load(await WebAssembly.compileStreaming(fetch(url)));
```

Each load creates an independent instance. One instance runs one call at a time. The examples in the next section use `api` from `load()` and the `fmt` line of the first program. `fmt` prints a number with 15 digits.

## Functions

The table is the index. Each name links to its section. Words to know: a value is an `Uncertain` object; the nominal value is the best guess; the standard deviation is the usual size of the error; the variance is the standard deviation multiplied by itself; covariance tells you how much two values change together; correlation is the covariance scaled to a number from -1 to 1.

| Function | What it does |
|---|---|
| [`load`](#load) | Loads the module and gives you `api`. |
| [`create`](#create) | Makes a measured value from your best guess and its uncertainty. |
| [`parse`](#parse) | Reads a value and its uncertainty from text. |
| [`exact`](#exact) | Makes a constant for a fixed-size calculation. |
| [`nominal`](#nominal) | Tells you the best guess of a value. |
| [`stdDev`](#stddev) | Tells you how uncertain a value is. |
| [`variance`](#variance) | Tells you the spread of a value as a squared number. |
| [`clone`](#clone) | Makes a copy of a value. |
| [`free`](#free) | Releases a value that you do not need any more. |
| [`neg`](#neg) | Changes the sign of a value. |
| [`add`](#add) | Adds two values. |
| [`sub`](#sub) | Subtracts one value from another. |
| [`mul`](#mul) | Multiplies two values. |
| [`div`](#div) | Divides one value by another. |
| [`pow`](#pow) | Raises one uncertain value to the power of another uncertain value. |
| [`atan2`](#atan2) | Finds the angle of a point from its two coordinates. |
| [`hypot`](#hypot) | Finds the length of the long side of a right triangle from the two short sides. |
| [`log`](#log) | Takes the logarithm of a value to a base that you choose. |
| [`powf`](#powf) | Raises a value to a fixed real power. |
| [`powi`](#powi) | Raises a value to a whole-number power. |
| [`abs`](#abs) | Gives the size of a value and drops its sign. |
| [`exp`](#exp) | Finds e raised to the value. |
| [`exp2`](#exp2) | Finds 2 raised to the value. |
| [`expM1`](#expm1) | Finds e raised to the value, minus 1, exact for small values. |
| [`ln`](#ln) | Finds the natural logarithm of the value. |
| [`ln1p`](#ln1p) | Finds the natural logarithm of 1 plus the value, exact for small values. |
| [`log10`](#log10) | Finds the logarithm to base 10 of the value. |
| [`log2`](#log2) | Finds the logarithm to base 2 of the value. |
| [`sqrt`](#sqrt) | Finds the square root of the value. |
| [`cbrt`](#cbrt) | Finds the cube root of the value. |
| [`sin`](#sin) | Finds the sine of an angle. |
| [`cos`](#cos) | Finds the cosine of an angle. |
| [`tan`](#tan) | Finds the tangent of an angle. |
| [`asin`](#asin) | Finds the angle whose sine is the value. |
| [`acos`](#acos) | Finds the angle whose cosine is the value. |
| [`atan`](#atan) | Finds the angle whose tangent is the value. |
| [`sinh`](#sinh) | Finds the hyperbolic sine of the value. |
| [`cosh`](#cosh) | Finds the hyperbolic cosine of the value. |
| [`tanh`](#tanh) | Finds the hyperbolic tangent of the value. |
| [`asinh`](#asinh) | Finds the inverse hyperbolic sine of the value. |
| [`acosh`](#acosh) | Finds the inverse hyperbolic cosine of the value. |
| [`atanh`](#atanh) | Finds the inverse hyperbolic tangent of the value. |
| [`erf`](#erf) | Finds the error function, which gives the chance that a normal measurement falls within a range. |
| [`erfc`](#erfc) | Finds the complementary error function, which is one minus the error function. |
| [`gamma`](#gamma) | Finds the gamma function, which extends the factorial to real numbers. |
| [`correlatedValues`](#correlatedvalues) | Makes a set of measured values that you know move together. |
| [`covariance`](#covariance) | Tells you how much two results move together. |
| [`correlation`](#correlation) | Tells you how strongly two results move together, as a number from -1 to 1. |
| [`covarianceMatrix`](#covariancematrix) | Gives a table of how every pair in a list of results moves together. |
| [`derivative`](#derivative) | Tells how much a result changes when one input changes. |
| [`weightedMean`](#weightedmean) | Combines several measurements of one quantity with weights 1/u^2 and checks that they agree. |
| [`weightedMeanScaled`](#weightedmeanscaled) | The same, with the uncertainty scaled up when the inputs scatter more than their uncertainties say. |
| [`weightedMeanCorrelated`](#weightedmeancorrelated) | Weighted mean when the inputs have a covariance matrix (generalised least squares for a constant). |
| [`weightsOfMean`](#weightsofmean) | Shows which input dominates: the weights w_i / sum w. |
| [`agreesWithin`](#agreeswithin) | Tells whether two measurements agree within k standard deviations of their difference. |
| [`ratioInterval`](#ratiointerval) | Every ratio a / b that agrees with the data, also when b may be near 0; a limit that does not exist is `null`. |
| [`ratioIntervalOf`](#ratiointervalof) | The same for two values of the crate; the shared inputs set the correlation. |
| [`weightedMeanOf`](#weightedmeanof) | Weighted mean of values of the crate, keeping shared sources of uncertainty; the mean goes on in a propagation. |
| [`monteCarlo`](#montecarlo) | Tries many random inputs through your formula. |
| [`libm`](#libm) | Gives `exp`, `ln`, `sin` and `cos` from the module. |
| [`statusName`](#statusname) | Gives the name of a status code. |
| [`version`](#version) | Gives the version of the library as text. |

Not in this language: add_batch, sub_batch, mul_batch, div_batch, covariance_batch, variance_batch, batch_kernel, derivatives, propagate_numeric, agrees_with, UncertainN.

**Start.** Call `load` once. All other calls use the `api` that it returns.

### `load`

**In plain words:** Loads the module and gives you `api`. Call it once before any other function.

- **Call:** `const api = await load(source?)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `source` | `ArrayBuffer`, `ArrayBufferView` or `WebAssembly.Module` | none | The module bytes. Leave it out to load the file packaged next to `uncertain.js`. | Optional |

- **Result:** A promise of an `UncertainModule` (`api`). Each load makes an independent instance.
- **Errors:** The promise rejects when the bytes are not a valid module, or when the packaged file cannot be fetched. Give valid bytes or serve the `.wasm` file.
- **Example:**

  ```js
  console.log(typeof api.create, typeof api.monteCarlo);
  ```

  ```text
  function function
  ```

- **Method:** It instantiates the WebAssembly module and wraps its exports.

**Make and read values.** Values come from `api`. Free each value when you finish with it.

### `create`

**In plain words:** Makes a measured value from your best guess and its uncertainty. Use it for each input that you measured.

- **Call:** `api.create(nominal, stdDev)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `nominal` | `number` | any unit | The best guess. | any real number |
  | `stdDev` | `number` | the unit of `nominal` | The uncertainty (standard deviation). | 0 or more, not NaN |

- **Result:** An `Uncertain` that is independent of all others.
- **Errors:** `UncertainError` with `INVALID_STD_DEV` when `stdDev` is negative or NaN: give 0 or more. `UncertainError` with `VAR_ID_EXHAUSTED` when all input identities are used: load the module again. `TypeError` when an argument is not a number.
- **Example:**

  ```js
  const x = api.create(4.0, 0.02);
  console.log(fmt(x.nominal()), fmt(x.stdDev()), fmt(x.variance()));
  x.free();
  ```

  ```text
  4 0.02 0.0004
  ```

- **Method:** It stores the value, and gives the value a new identity with derivative 1.

### `parse`

**In plain words:** Reads a value with its uncertainty from text such as `1.234(56)`, `1.234 +/- 0.056` or `(1.234 ± 0.056) × 10^5`.

- **Call:** `api.parse(text, { impliedLastDigit: false })`. The options argument is optional.
- **Inputs:** A string in the same forms as the Rust parser. Set `impliedLastDigit` to `true` to give a plain number uncertainty 1 at its last written digit.
- **Result:** `{ value, uncertainty }`, two JavaScript numbers. No owned value is created.
- **Errors:** `UncertainError` with status 21 (`parse_error`), numeric `kind` (the C API error kind) and `position` (a UTF-8 byte offset). A non-string input or non-boolean option throws `TypeError`.
- **Example:**

  ```js
  const parsed = api.parse('1.234(56)');
  console.log(parsed.value, parsed.uncertainty);
  ```

  ```text
  1.234 0.056
  ```
- **Method:** Calls the C parser in WebAssembly with UTF-8 bytes and releases the temporary memory after success or failure.

### `exact`

**In plain words:** Makes a constant for a fixed-size calculation.

- **Call:** `api.exact(value)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `value` | `number` or `bigint` | any unit | The constant. | any `number`, or a `bigint` that a 64-bit float holds without rounding |

- **Result:** An `Uncertain` with uncertainty 0.
- **Errors:** `UncertainError` with status 33 (`inexact_integer`) when `value` is a `bigint` that cannot be held without rounding, such as `2n ** 53n + 1n` or `2n ** 63n - 1n`. No status error for a `number`.
- **Example:**

  ```js
  const c = api.exact(2.54);
  console.log(fmt(c.nominal()), fmt(c.stdDev()));
  c.free();
  ```

  ```text
  2.54 0
  ```

- **Method:** It stores the value with all derivatives zero.

### `nominal`

**In plain words:** Tells you the best guess of a value. Use it when you want the plain number.

- **Call:** `x.nominal()`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `this` | `Uncertain` | any | The value that you read. | A value that you did not free |

- **Result:** The best guess, a `number`, in the unit of the value.
- **Errors:** No status error.
- **Example:**

  ```js
  const x = api.create(4.0, 0.02);
  console.log(fmt(x.nominal()));
  x.free();
  ```

  ```text
  4
  ```

- **Method:** It returns the stored value.

### `stdDev`

**In plain words:** Tells you how uncertain a value is. Use it when you want the size of the spread.

- **Call:** `x.stdDev()`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `this` | `Uncertain` | any | The value that you read. | A value that you did not free |

- **Result:** The standard deviation, a `number`, in the unit of the value. It is 0 or more.
- **Errors:** No status error.
- **Example:**

  ```js
  const x = api.create(4.0, 0.02);
  console.log(fmt(x.stdDev()));
  x.free();
  ```

  ```text
  0.02
  ```

- **Method:** It combines the stored derivatives with the input uncertainties, as a square root of a sum of squares.

### `variance`

**In plain words:** Tells you the spread of a value as a squared number. Use it when you add or compare spreads.

- **Call:** `x.variance()`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `this` | `Uncertain` | any | The value that you read. | A value that you did not free |

- **Result:** The variance, a `number`, in the square of the unit of the value.
- **Errors:** No status error.
- **Example:**

  ```js
  const x = api.create(4.0, 0.02);
  console.log(fmt(x.variance()));
  x.free();
  ```

  ```text
  0.0004
  ```

- **Method:** It is the covariance of the value with itself.

### `clone`

**In plain words:** Makes a copy of a value. The copy keeps the links of the value to its inputs.

- **Call:** `x.clone()`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `this` | `Uncertain` | any | The value to copy. | A value that you did not free |

- **Result:** A new `Uncertain` with the same numbers. It keeps the correlations of the original. You must free it.
- **Errors:** No status error.
- **Example:**

  ```js
  const x = api.create(4.0, 0.02);
  const c = x.clone();
  const d = x.sub(c);
  console.log(fmt(d.nominal()), fmt(d.stdDev()));
  for (const v of [x, c, d]) v.free();
  ```

  ```text
  0 0
  ```

- **Method:** It copies the handle of the value in the module.

### `free`

**In plain words:** Releases a value that you do not need any more.

- **Call:** `x.free()`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `this` | `Uncertain` | any | The value to release. | Call it once for each value |

- **Result:** Nothing (`undefined`).
- **Errors:** No status error. Do not use a value after you free it.
- **Example:**

  ```js
  const x = api.create(4.0, 0.02);
  x.free();
  console.log('freed');
  ```

  ```text
  freed
  ```

- **Method:** It frees the memory that the module holds for the value.

**Combine values.** These methods take two values, or a value and a number.

### `neg`

**In plain words:** Changes the sign of a value. Use it to turn a gain into a loss.

- **Call:** `x.neg()`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `this` | `Uncertain` | any | The value. | any real number |

- **Result:** An `Uncertain` with the opposite sign.
- **Errors:** No status error. A value outside the limits gives NaN or infinity with a success status. Check the limits.
- **Example:**

  ```js
  const x = api.create(3.0, 0.1);
  const r = x.neg();
  console.log(fmt(r.nominal()), fmt(r.stdDev()));
  x.free();
  r.free();
  ```

  ```text
  -3 0.1
  ```

- **Method:** It negates the best guess and the derivatives.

### `add`

**In plain words:** Adds two values. Use it to find a total of measured parts.

- **Call:** `x.add(y)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `this` | `Uncertain` | any, the same for both | The first value. | any real number |
  | `b` | `Uncertain` | any, the same for both | The second value, from the same `load()` instance. | any real number |

- **Result:** An `Uncertain`: x + y. The unit follows the usual rule of the operation.
- **Errors:** `TypeError` if `b` is not an `Uncertain` of the same `load()` instance: pass a value that this instance made. No status error. A value outside the limits gives NaN or infinity.
- **Example:**

  ```js
  const x = api.create(3.0, 0.1);
  const y = api.create(2.0, 0.2);
  const r = x.add(y);
  console.log(fmt(r.nominal()), fmt(r.stdDev()));
  for (const v of [x, y, r]) v.free();
  ```

  ```text
  5 0.223606797749979
  ```

- **Method:** It adds the best guesses and the derivatives.

### `sub`

**In plain words:** Subtracts one value from another. Use it to find a difference of measured values.

- **Call:** `x.sub(y)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `this` | `Uncertain` | any, the same for both | The first value. | any real number |
  | `b` | `Uncertain` | any, the same for both | The second value, from the same `load()` instance. | any real number |

- **Result:** An `Uncertain`: x - y. The unit follows the usual rule of the operation.
- **Errors:** `TypeError` if `b` is not an `Uncertain` of the same `load()` instance: pass a value that this instance made. No status error. A value outside the limits gives NaN or infinity.
- **Example:**

  ```js
  const x = api.create(3.0, 0.1);
  const y = api.create(2.0, 0.2);
  const r = x.sub(y);
  console.log(fmt(r.nominal()), fmt(r.stdDev()));
  for (const v of [x, y, r]) v.free();
  ```

  ```text
  1 0.223606797749979
  ```

- **Method:** It subtracts the best guesses and the derivatives.

### `mul`

**In plain words:** Multiplies two values. Use it to find an area or a product of measured values.

- **Call:** `x.mul(y)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `this` | `Uncertain` | any | The first value. | any real number |
  | `b` | `Uncertain` | any | The second value, from the same `load()` instance. | any real number |

- **Result:** An `Uncertain`: x * y. The unit follows the usual rule of the operation.
- **Errors:** `TypeError` if `b` is not an `Uncertain` of the same `load()` instance: pass a value that this instance made. No status error. A value outside the limits gives NaN or infinity.
- **Example:**

  ```js
  const x = api.create(3.0, 0.1);
  const y = api.create(2.0, 0.2);
  const r = x.mul(y);
  console.log(fmt(r.nominal()), fmt(r.stdDev()));
  for (const v of [x, y, r]) v.free();
  ```

  ```text
  6 0.632455532033676
  ```

- **Method:** It uses the product rule: each derivative is one value times the slope of the other.

### `div`

**In plain words:** Divides one value by another. Use it to find a ratio of measured values.

- **Call:** `x.div(y)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `this` | `Uncertain` | any | The first value. | `b` is not 0 |
  | `b` | `Uncertain` | any | The second value, from the same `load()` instance. | `b` is not 0 |

- **Result:** An `Uncertain`: x / y. The unit is the unit of x per the unit of y.
- **Errors:** `TypeError` if `b` is not an `Uncertain` of the same `load()` instance: pass a value that this instance made. No status error. A value outside the limits gives NaN or infinity.
- **Example:**

  ```js
  const x = api.create(3.0, 0.1);
  const y = api.create(2.0, 0.2);
  const r = x.div(y);
  console.log(fmt(r.nominal()), fmt(r.stdDev()));
  for (const v of [x, y, r]) v.free();
  ```

  ```text
  1.5 0.158113883008419
  ```

- **Method:** It uses the quotient rule for the derivatives.

### `pow`

**In plain words:** Raises one uncertain value to the power of another uncertain value. Use it when the exponent is also measured.

- **Call:** `x.pow(y)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `this` | `Uncertain` | none | The first value. | `this` greater than 0 when `b` is not a whole number |
  | `b` | `Uncertain` | none | The second value, from the same `load()` instance. | `this` greater than 0 when `b` is not a whole number |

- **Result:** An `Uncertain`: `this` to the power `b`, with the uncertainty of both.
- **Errors:** `TypeError` if `b` is not an `Uncertain` of the same `load()` instance: pass a value that this instance made. No status error. A value outside the limits gives NaN or infinity.
- **Example:**

  ```js
  const x = api.create(3.0, 0.1);
  const y = api.create(2.0, 0.2);
  const r = x.pow(y);
  console.log(fmt(r.nominal()), fmt(r.stdDev()));
  for (const v of [x, y, r]) v.free();
  ```

  ```text
  9 2.06652235241547
  ```

- **Method:** It adds the derivative for the base and the derivative for the exponent.

### `atan2`

**In plain words:** Finds the angle of a point from its two coordinates. Use it for the direction of a vector with measured parts.

- **Call:** `x.atan2(y)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `this` | `Uncertain` | the same unit for both | The first value. | not both 0 |
  | `b` | `Uncertain` | the same unit for both | The second value, from the same `load()` instance. | not both 0 |

- **Result:** An `Uncertain` in radians, from -pi to pi. `this` is the y coordinate and `b` is the x coordinate.
- **Errors:** `TypeError` if `b` is not an `Uncertain` of the same `load()` instance: pass a value that this instance made. No status error. A value outside the limits gives NaN or infinity.
- **Example:**

  ```js
  const x = api.create(1.0, 0.1);
  const y = api.create(2.0, 0.2);
  const r = x.atan2(y);
  console.log(fmt(r.nominal()), fmt(r.stdDev()));
  for (const v of [x, y, r]) v.free();
  ```

  ```text
  0.463647609000806 0.0565685424949238
  ```

- **Method:** It uses the partial derivatives of the two-argument arc tangent.

### `hypot`

**In plain words:** Finds the length of the long side of a right triangle from the two short sides. Use it for the distance between two points.

- **Call:** `x.hypot(y)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `this` | `Uncertain` | the same unit for both | The first value. | any real number |
  | `b` | `Uncertain` | the same unit for both | The second value, from the same `load()` instance. | any real number |

- **Result:** An `Uncertain`: the square root of `this` squared plus `b` squared, in the same unit.
- **Errors:** `TypeError` if `b` is not an `Uncertain` of the same `load()` instance: pass a value that this instance made. No status error. A value outside the limits gives NaN or infinity.
- **Example:**

  ```js
  const x = api.create(3.0, 0.1);
  const y = api.create(4.0, 0.2);
  const r = x.hypot(y);
  console.log(fmt(r.nominal()), fmt(r.stdDev()));
  for (const v of [x, y, r]) v.free();
  ```

  ```text
  5 0.170880074906351
  ```

- **Method:** It uses the partial derivatives of the square root of the sum of squares.

### `log`

**In plain words:** Takes the logarithm of a value to a base that you choose. Use it to find how many times you multiply the base to reach the value.

- **Call:** `x.log(base)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `this` | `Uncertain` | any | The value. | greater than 0 |
  | `base` | `number` | none | The base of the logarithm. | greater than 0 and not 1 |

- **Result:** An `Uncertain`.
- **Errors:** No status error. A value outside the limits gives NaN or infinity with a success status. Check the limits.
- **Example:**

  ```js
  const x = api.create(8.0, 0.1);
  const r = x.log(2);
  console.log(fmt(r.nominal()), fmt(r.stdDev()));
  x.free();
  r.free();
  ```

  ```text
  3 0.018033688011112
  ```

- **Method:** It divides the natural logarithm of the value by the natural logarithm of the base.

### `powf`

**In plain words:** Raises a value to a fixed real power. Use it for roots or other powers of a measured value.

- **Call:** `x.powf(exponent)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `this` | `Uncertain` | any | The value. | greater than 0 when the exponent is not a whole number |
  | `exponent` | `number` | none | The fixed power. | any real number |

- **Result:** An `Uncertain`.
- **Errors:** No status error. A value outside the limits gives NaN or infinity with a success status. Check the limits.
- **Example:**

  ```js
  const x = api.create(9.0, 0.1);
  const r = x.powf(0.5);
  console.log(fmt(r.nominal()), fmt(r.stdDev()));
  x.free();
  r.free();
  ```

  ```text
  3 0.0166666666666667
  ```

- **Method:** It uses the derivative n times x to the power n-1.

### `powi`

**In plain words:** Raises a value to a whole-number power. Use it for squares and cubes of a measured value.

- **Call:** `x.powi(exponent)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `this` | `Uncertain` | any | The value. | not 0 when the exponent is negative |
  | `exponent` | `number` | none | The whole-number power. | a whole number from -2147483648 to 2147483647 |

- **Result:** An `Uncertain`.
- **Errors:** `RangeError` when `exponent` is not a whole number in the `i32` range: give a whole number in range. No status error. A zero value with a negative exponent gives infinity or NaN.
- **Example:**

  ```js
  const x = api.create(3.0, 0.1);
  const r = x.powi(2);
  console.log(fmt(r.nominal()), fmt(r.stdDev()));
  x.free();
  r.free();
  ```

  ```text
  9 0.6
  ```

- **Method:** It multiplies the uncertainty by n times the value to the power n-1.

**Functions of one value.** Call each one on a value. Each takes no other input.

### `abs`

**In plain words:** Gives the size of a value and drops its sign. Use it when only the distance from zero matters.

- **Call:** `x.abs()`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `this` | `Uncertain` | any | The value that you call the method on. | any real number |

- **Result:** An `Uncertain`. Its `nominal()` is the value of the function. Its `stdDev()` is the propagated uncertainty.
- **Errors:** No status error. A value outside the limits gives NaN or infinity with a success status. Check the limits.
- **Example:**

  ```js
  const x = api.create(-2.0, 0.1);
  const r = x.abs();
  console.log(fmt(r.nominal()), fmt(r.stdDev()));
  x.free();
  r.free();
  ```

  ```text
  2 0.1
  ```

- **Method:** It copies the value and changes the sign of the derivatives if the value is negative.

### `exp`

**In plain words:** Finds e raised to the value. Use it when your formula has this step and the input is a measured value.

- **Call:** `x.exp()`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `this` | `Uncertain` | none | The value that you call the method on. | any real number |

- **Result:** An `Uncertain`. Its `nominal()` is the value of the function. Its `stdDev()` is the propagated uncertainty.
- **Errors:** No status error. A value outside the limits gives NaN or infinity with a success status. Check the limits.
- **Example:**

  ```js
  const x = api.create(0.5, 0.1);
  const r = x.exp();
  console.log(fmt(r.nominal()), fmt(r.stdDev()));
  x.free();
  r.free();
  ```

  ```text
  1.64872127070013 0.164872127070013
  ```

- **Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `exp2`

**In plain words:** Finds 2 raised to the value. Use it when your formula has this step and the input is a measured value.

- **Call:** `x.exp2()`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `this` | `Uncertain` | none | The value that you call the method on. | any real number |

- **Result:** An `Uncertain`. Its `nominal()` is the value of the function. Its `stdDev()` is the propagated uncertainty.
- **Errors:** No status error. A value outside the limits gives NaN or infinity with a success status. Check the limits.
- **Example:**

  ```js
  const x = api.create(0.5, 0.1);
  const r = x.exp2();
  console.log(fmt(r.nominal()), fmt(r.stdDev()));
  x.free();
  r.free();
  ```

  ```text
  1.4142135623731 0.0980258143468547
  ```

- **Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `expM1`

**In plain words:** Finds e raised to the value, minus 1, exact for small values. Use it when your formula has this step and the input is a measured value.

- **Call:** `x.expM1()`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `this` | `Uncertain` | none | The value that you call the method on. | any real number |

- **Result:** An `Uncertain`. Its `nominal()` is the value of the function. Its `stdDev()` is the propagated uncertainty.
- **Errors:** No status error. A value outside the limits gives NaN or infinity with a success status. Check the limits.
- **Example:**

  ```js
  const x = api.create(0.5, 0.1);
  const r = x.expM1();
  console.log(fmt(r.nominal()), fmt(r.stdDev()));
  x.free();
  r.free();
  ```

  ```text
  0.648721270700128 0.164872127070013
  ```

- **Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `ln`

**In plain words:** Finds the natural logarithm of the value. Use it when your formula has this step and the input is a measured value.

- **Call:** `x.ln()`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `this` | `Uncertain` | any | The value that you call the method on. | greater than 0 |

- **Result:** An `Uncertain`. Its `nominal()` is the value of the function. Its `stdDev()` is the propagated uncertainty.
- **Errors:** No status error. A value outside the limits gives NaN or infinity with a success status. Check the limits.
- **Example:**

  ```js
  const x = api.create(2.0, 0.1);
  const r = x.ln();
  console.log(fmt(r.nominal()), fmt(r.stdDev()));
  x.free();
  r.free();
  ```

  ```text
  0.693147180559945 0.05
  ```

- **Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `ln1p`

**In plain words:** Finds the natural logarithm of 1 plus the value, exact for small values. Use it when your formula has this step and the input is a measured value.

- **Call:** `x.ln1p()`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `this` | `Uncertain` | any | The value that you call the method on. | greater than -1 |

- **Result:** An `Uncertain`. Its `nominal()` is the value of the function. Its `stdDev()` is the propagated uncertainty.
- **Errors:** No status error. A value outside the limits gives NaN or infinity with a success status. Check the limits.
- **Example:**

  ```js
  const x = api.create(2.0, 0.1);
  const r = x.ln1p();
  console.log(fmt(r.nominal()), fmt(r.stdDev()));
  x.free();
  r.free();
  ```

  ```text
  1.09861228866811 0.0333333333333333
  ```

- **Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `log10`

**In plain words:** Finds the logarithm to base 10 of the value. Use it when your formula has this step and the input is a measured value.

- **Call:** `x.log10()`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `this` | `Uncertain` | any | The value that you call the method on. | greater than 0 |

- **Result:** An `Uncertain`. Its `nominal()` is the value of the function. Its `stdDev()` is the propagated uncertainty.
- **Errors:** No status error. A value outside the limits gives NaN or infinity with a success status. Check the limits.
- **Example:**

  ```js
  const x = api.create(2.0, 0.1);
  const r = x.log10();
  console.log(fmt(r.nominal()), fmt(r.stdDev()));
  x.free();
  r.free();
  ```

  ```text
  0.301029995663981 0.0217147240951626
  ```

- **Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `log2`

**In plain words:** Finds the logarithm to base 2 of the value. Use it when your formula has this step and the input is a measured value.

- **Call:** `x.log2()`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `this` | `Uncertain` | any | The value that you call the method on. | greater than 0 |

- **Result:** An `Uncertain`. Its `nominal()` is the value of the function. Its `stdDev()` is the propagated uncertainty.
- **Errors:** No status error. A value outside the limits gives NaN or infinity with a success status. Check the limits.
- **Example:**

  ```js
  const x = api.create(2.0, 0.1);
  const r = x.log2();
  console.log(fmt(r.nominal()), fmt(r.stdDev()));
  x.free();
  r.free();
  ```

  ```text
  1 0.0721347520444482
  ```

- **Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `sqrt`

**In plain words:** Finds the square root of the value. Use it when your formula has this step and the input is a measured value.

- **Call:** `x.sqrt()`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `this` | `Uncertain` | any | The value that you call the method on. | 0 or more |

- **Result:** An `Uncertain`. Its `nominal()` is the value of the function. Its `stdDev()` is the propagated uncertainty.
- **Errors:** No status error. A value outside the limits gives NaN or infinity with a success status. Check the limits.
- **Example:**

  ```js
  const x = api.create(2.0, 0.1);
  const r = x.sqrt();
  console.log(fmt(r.nominal()), fmt(r.stdDev()));
  x.free();
  r.free();
  ```

  ```text
  1.4142135623731 0.0353553390593274
  ```

- **Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `cbrt`

**In plain words:** Finds the cube root of the value. Use it when your formula has this step and the input is a measured value.

- **Call:** `x.cbrt()`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `this` | `Uncertain` | any | The value that you call the method on. | any real number |

- **Result:** An `Uncertain`. Its `nominal()` is the value of the function. Its `stdDev()` is the propagated uncertainty.
- **Errors:** No status error. A value outside the limits gives NaN or infinity with a success status. Check the limits.
- **Example:**

  ```js
  const x = api.create(2.0, 0.1);
  const r = x.cbrt();
  console.log(fmt(r.nominal()), fmt(r.stdDev()));
  x.free();
  r.free();
  ```

  ```text
  1.25992104989487 0.0209986841649146
  ```

- **Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `sin`

**In plain words:** Finds the sine of an angle. Use it when your formula has this step and the input is a measured value.

- **Call:** `x.sin()`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `this` | `Uncertain` | radians | The value that you call the method on. | any real number |

- **Result:** An `Uncertain`. Its `nominal()` is the value of the function. Its `stdDev()` is the propagated uncertainty.
- **Errors:** No status error. A value outside the limits gives NaN or infinity with a success status. Check the limits.
- **Example:**

  ```js
  const x = api.create(0.5, 0.1);
  const r = x.sin();
  console.log(fmt(r.nominal()), fmt(r.stdDev()));
  x.free();
  r.free();
  ```

  ```text
  0.479425538604203 0.0877582561890373
  ```

- **Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `cos`

**In plain words:** Finds the cosine of an angle. Use it when your formula has this step and the input is a measured value.

- **Call:** `x.cos()`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `this` | `Uncertain` | radians | The value that you call the method on. | any real number |

- **Result:** An `Uncertain`. Its `nominal()` is the value of the function. Its `stdDev()` is the propagated uncertainty.
- **Errors:** No status error. A value outside the limits gives NaN or infinity with a success status. Check the limits.
- **Example:**

  ```js
  const x = api.create(0.5, 0.1);
  const r = x.cos();
  console.log(fmt(r.nominal()), fmt(r.stdDev()));
  x.free();
  r.free();
  ```

  ```text
  0.877582561890373 0.0479425538604203
  ```

- **Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `tan`

**In plain words:** Finds the tangent of an angle. Use it when your formula has this step and the input is a measured value.

- **Call:** `x.tan()`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `this` | `Uncertain` | radians | The value that you call the method on. | not an odd multiple of pi/2 |

- **Result:** An `Uncertain`. Its `nominal()` is the value of the function. Its `stdDev()` is the propagated uncertainty.
- **Errors:** No status error. A value outside the limits gives NaN or infinity with a success status. Check the limits.
- **Example:**

  ```js
  const x = api.create(0.5, 0.1);
  const r = x.tan();
  console.log(fmt(r.nominal()), fmt(r.stdDev()));
  x.free();
  r.free();
  ```

  ```text
  0.54630248984379 0.129844641040952
  ```

- **Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `asin`

**In plain words:** Finds the angle whose sine is the value. Use it when your formula has this step and the input is a measured value.

- **Call:** `x.asin()`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `this` | `Uncertain` | none | The value that you call the method on. | -1 to 1 |

- **Result:** An `Uncertain` in radians.
- **Errors:** No status error. A value outside the limits gives NaN or infinity with a success status. Check the limits.
- **Example:**

  ```js
  const x = api.create(0.5, 0.1);
  const r = x.asin();
  console.log(fmt(r.nominal()), fmt(r.stdDev()));
  x.free();
  r.free();
  ```

  ```text
  0.523598775598299 0.115470053837925
  ```

- **Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `acos`

**In plain words:** Finds the angle whose cosine is the value. Use it when your formula has this step and the input is a measured value.

- **Call:** `x.acos()`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `this` | `Uncertain` | none | The value that you call the method on. | -1 to 1 |

- **Result:** An `Uncertain` in radians.
- **Errors:** No status error. A value outside the limits gives NaN or infinity with a success status. Check the limits.
- **Example:**

  ```js
  const x = api.create(0.5, 0.1);
  const r = x.acos();
  console.log(fmt(r.nominal()), fmt(r.stdDev()));
  x.free();
  r.free();
  ```

  ```text
  1.0471975511966 0.115470053837925
  ```

- **Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `atan`

**In plain words:** Finds the angle whose tangent is the value. Use it when your formula has this step and the input is a measured value.

- **Call:** `x.atan()`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `this` | `Uncertain` | none | The value that you call the method on. | any real number |

- **Result:** An `Uncertain` in radians.
- **Errors:** No status error. A value outside the limits gives NaN or infinity with a success status. Check the limits.
- **Example:**

  ```js
  const x = api.create(0.5, 0.1);
  const r = x.atan();
  console.log(fmt(r.nominal()), fmt(r.stdDev()));
  x.free();
  r.free();
  ```

  ```text
  0.463647609000806 0.08
  ```

- **Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `sinh`

**In plain words:** Finds the hyperbolic sine of the value. Use it when your formula has this step and the input is a measured value.

- **Call:** `x.sinh()`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `this` | `Uncertain` | none | The value that you call the method on. | any real number |

- **Result:** An `Uncertain`. Its `nominal()` is the value of the function. Its `stdDev()` is the propagated uncertainty.
- **Errors:** No status error. A value outside the limits gives NaN or infinity with a success status. Check the limits.
- **Example:**

  ```js
  const x = api.create(0.5, 0.1);
  const r = x.sinh();
  console.log(fmt(r.nominal()), fmt(r.stdDev()));
  x.free();
  r.free();
  ```

  ```text
  0.521095305493747 0.112762596520638
  ```

- **Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `cosh`

**In plain words:** Finds the hyperbolic cosine of the value. Use it when your formula has this step and the input is a measured value.

- **Call:** `x.cosh()`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `this` | `Uncertain` | none | The value that you call the method on. | any real number |

- **Result:** An `Uncertain`. Its `nominal()` is the value of the function. Its `stdDev()` is the propagated uncertainty.
- **Errors:** No status error. A value outside the limits gives NaN or infinity with a success status. Check the limits.
- **Example:**

  ```js
  const x = api.create(0.5, 0.1);
  const r = x.cosh();
  console.log(fmt(r.nominal()), fmt(r.stdDev()));
  x.free();
  r.free();
  ```

  ```text
  1.12762596520638 0.0521095305493747
  ```

- **Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `tanh`

**In plain words:** Finds the hyperbolic tangent of the value. Use it when your formula has this step and the input is a measured value.

- **Call:** `x.tanh()`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `this` | `Uncertain` | none | The value that you call the method on. | any real number |

- **Result:** An `Uncertain`. Its `nominal()` is the value of the function. Its `stdDev()` is the propagated uncertainty.
- **Errors:** No status error. A value outside the limits gives NaN or infinity with a success status. Check the limits.
- **Example:**

  ```js
  const x = api.create(0.5, 0.1);
  const r = x.tanh();
  console.log(fmt(r.nominal()), fmt(r.stdDev()));
  x.free();
  r.free();
  ```

  ```text
  0.46211715726001 0.0786447732965928
  ```

- **Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `asinh`

**In plain words:** Finds the inverse hyperbolic sine of the value. Use it when your formula has this step and the input is a measured value.

- **Call:** `x.asinh()`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `this` | `Uncertain` | none | The value that you call the method on. | any real number |

- **Result:** An `Uncertain`. Its `nominal()` is the value of the function. Its `stdDev()` is the propagated uncertainty.
- **Errors:** No status error. A value outside the limits gives NaN or infinity with a success status. Check the limits.
- **Example:**

  ```js
  const x = api.create(0.5, 0.1);
  const r = x.asinh();
  console.log(fmt(r.nominal()), fmt(r.stdDev()));
  x.free();
  r.free();
  ```

  ```text
  0.481211825059603 0.0894427190999916
  ```

- **Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `acosh`

**In plain words:** Finds the inverse hyperbolic cosine of the value. Use it when your formula has this step and the input is a measured value.

- **Call:** `x.acosh()`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `this` | `Uncertain` | none | The value that you call the method on. | 1 or more |

- **Result:** An `Uncertain`. Its `nominal()` is the value of the function. Its `stdDev()` is the propagated uncertainty.
- **Errors:** No status error. A value outside the limits gives NaN or infinity with a success status. Check the limits.
- **Example:**

  ```js
  const x = api.create(2.0, 0.1);
  const r = x.acosh();
  console.log(fmt(r.nominal()), fmt(r.stdDev()));
  x.free();
  r.free();
  ```

  ```text
  1.31695789692482 0.0577350269189626
  ```

- **Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `atanh`

**In plain words:** Finds the inverse hyperbolic tangent of the value. Use it when your formula has this step and the input is a measured value.

- **Call:** `x.atanh()`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `this` | `Uncertain` | none | The value that you call the method on. | greater than -1 and less than 1 |

- **Result:** An `Uncertain`. Its `nominal()` is the value of the function. Its `stdDev()` is the propagated uncertainty.
- **Errors:** No status error. A value outside the limits gives NaN or infinity with a success status. Check the limits.
- **Example:**

  ```js
  const x = api.create(0.5, 0.1);
  const r = x.atanh();
  console.log(fmt(r.nominal()), fmt(r.stdDev()));
  x.free();
  r.free();
  ```

  ```text
  0.549306144334055 0.133333333333333
  ```

- **Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `erf`

**In plain words:** Finds the error function, which gives the chance that a normal measurement falls within a range. Use it when your formula has this step and the input is a measured value.

- **Call:** `x.erf()`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `this` | `Uncertain` | none | The value that you call the method on. | any real number |

- **Result:** An `Uncertain`. Its `nominal()` is the value of the function. Its `stdDev()` is the propagated uncertainty.
- **Errors:** No status error. A value outside the limits gives NaN or infinity with a success status. Check the limits.
- **Example:**

  ```js
  const x = api.create(0.5, 0.1);
  const r = x.erf();
  console.log(fmt(r.nominal()), fmt(r.stdDev()));
  x.free();
  r.free();
  ```

  ```text
  0.520499877813047 0.0878782578935445
  ```

- **Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `erfc`

**In plain words:** Finds the complementary error function, which is one minus the error function. Use it when your formula has this step and the input is a measured value.

- **Call:** `x.erfc()`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `this` | `Uncertain` | none | The value that you call the method on. | any real number |

- **Result:** An `Uncertain`. Its `nominal()` is the value of the function. Its `stdDev()` is the propagated uncertainty.
- **Errors:** No status error. A value outside the limits gives NaN or infinity with a success status. Check the limits.
- **Example:**

  ```js
  const x = api.create(0.5, 0.1);
  const r = x.erfc();
  console.log(fmt(r.nominal()), fmt(r.stdDev()));
  x.free();
  r.free();
  ```

  ```text
  0.479500122186953 0.0878782578935445
  ```

- **Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `gamma`

**In plain words:** Finds the gamma function, which extends the factorial to real numbers. Use it when your formula has this step and the input is a measured value.

- **Call:** `x.gamma()`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `this` | `Uncertain` | none | The value that you call the method on. | not 0 and not a negative whole number |

- **Result:** An `Uncertain`. Its `nominal()` is the value of the function. Its `stdDev()` is the propagated uncertainty.
- **Errors:** No status error. A value outside the limits gives NaN or infinity with a success status. Check the limits.
- **Example:**

  ```js
  const x = api.create(3.5, 0.1);
  const r = x.gamma();
  console.log(fmt(r.nominal()), fmt(r.stdDev()));
  x.free();
  r.free();
  ```

  ```text
  3.32335097044784 0.366617669224435
  ```

- **Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

**Several values.** These functions are on `api`.

### `correlatedValues`

**In plain words:** Makes a set of measured values that you know move together. Use it when you have a covariance table from an earlier fit or measurement.

- **Call:** `api.correlatedValues(nominals, covariance)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `nominals` | `number[]` | any | The best guesses. | Any numbers |
  | `covariance` | `number[][]` | product of the units | A square table, row by row. | As wide as `nominals`, symmetric, positive semidefinite, all entries finite |

- **Result:** `Uncertain[]`, one for each nominal. Free each one.
- **Errors:** `UncertainError`: `DIMENSION_MISMATCH` (wrong size: make the table as wide as `nominals`), `NON_FINITE_COVARIANCE` (an entry is NaN or infinite: fix the entry), `NOT_SYMMETRIC` (make entry [i][j] equal to [j][i]), `NOT_POSITIVE_SEMIDEFINITE` (the table cannot be a covariance: correct it).
- **Example:**

  ```js
  const [x, y] = api.correlatedValues([3.0, 2.0], [[0.16, 0.06], [0.06, 0.09]]);
  console.log(fmt(x.stdDev()), fmt(y.stdDev()), fmt(api.correlation(x, y)));
  x.free();
  y.free();
  ```

  ```text
  0.4 0.3 0.5
  ```

- **Method:** It splits the table with a Cholesky factorisation and builds each value from shared base inputs.

### `covariance`

**In plain words:** Tells you how much two results move together. Use it when you add or compare results that share an input.

- **Call:** `api.covariance(a, b)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `Uncertain` | any | The first value. | A value of this instance |
  | `b` | `Uncertain` | any | The second value. | A value of this instance |

- **Result:** A `number`: the covariance, in the unit of `a` times the unit of `b`.
- **Errors:** `TypeError` if an argument is not an `Uncertain` of this instance. A NaN input gives NaN.
- **Example:**

  ```js
  const [x, y] = api.correlatedValues([3.0, 2.0], [[0.16, 0.06], [0.06, 0.09]]);
  console.log(fmt(api.covariance(x, y)));
  x.free();
  y.free();
  ```

  ```text
  0.06
  ```

- **Method:** It sums, over the shared inputs, the two derivatives times the input variance.

### `correlation`

**In plain words:** Tells you how strongly two results move together, as a number from -1 to 1. Use it to see if two results are linked.

- **Call:** `api.correlation(a, b)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `Uncertain` | any | The first value. | A value of this instance |
  | `b` | `Uncertain` | any | The second value. | A value of this instance |

- **Result:** A `number` from -1 to 1. It has no unit.
- **Errors:** `TypeError` if an argument is not an `Uncertain` of this instance. A value with zero uncertainty gives NaN.
- **Example:**

  ```js
  const [x, y] = api.correlatedValues([3.0, 2.0], [[0.16, 0.06], [0.06, 0.09]]);
  console.log(fmt(api.correlation(x, y)));
  x.free();
  y.free();
  ```

  ```text
  0.5
  ```

- **Method:** It divides the covariance by the product of the two standard deviations.

### `covarianceMatrix`

**In plain words:** Gives a table of how every pair in a list of results moves together. Use it to keep the full picture of a set of results.

- **Call:** `api.covarianceMatrix(values)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `values` | `Uncertain[]` | any | The values. | Values of this instance. The list can be empty. |

- **Result:** `number[][]`: a square table, one row for each value.
- **Errors:** `TypeError` if an item is not an `Uncertain` of this instance.
- **Example:**

  ```js
  const [x, y] = api.correlatedValues([3.0, 2.0], [[0.16, 0.06], [0.06, 0.09]]);
  console.log(JSON.stringify(api.covarianceMatrix([x, y]).map((row) => row.map(fmt))));
  x.free();
  y.free();
  ```

  ```text
  [["0.16","0.06"],["0.06","0.09"]]
  ```

- **Method:** It finds the covariance of each pair.

### `derivative`

**In plain words:** Tells how much a result changes when one input changes. Use it to see which input moves the result.

- **Call:** `api.derivative(value, input)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `value` | `Uncertain` | any | The result. | Value of this instance |
  | `input` | `Uncertain` | any | One input made with `create`. | Exactly one independent input |

- **Result:** `number`: d value / d input.
- **Errors:** `UncertainError`: `NOT_AN_INPUT` (the second value is not one independent input: pass a value from `create`).
- **Example:**

  ```js
  const x = api.create(3.0, 0.4);
  const y = x.mul(x);
  console.log(fmt(api.derivative(y, x)));
  x.free();
  y.free();
  ```

  ```text
  6
  ```

- **Method:** It reads the coefficient of the input in the linear form of the result.

### `weightedMean`

**In plain words:** Combines several measurements of one quantity with weights 1/u^2 and checks that they agree.

- **Call:** `api.weightedMean(values, u)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `values` | `number[]` | any | The measurements. | At least one, all finite |
  | `u` | `number[]` | as `values` | Their standard deviations. | As many as `values`, each finite and above 0 |

- **Result:** `{ mean, uInternal, chi2, dof, birgeRatio, uExternal }`; `uExternal` is `uInternal * birgeRatio`.
- **Errors:** `UncertainError`: `DIMENSION_MISMATCH` (the lists have different lengths: make them equal), or the status names `combine_empty` (no input: give at least one), `combine_non_finite` (a value is NaN or infinite: fix it) and `combine_invalid_uncertainty` (an uncertainty is 0, negative or not finite: fix it).
- **Example:**

  ```js
  const r = api.weightedMean([10, 12], [1, 2]);
  console.log(fmt(r.mean), fmt(r.uExternal), r.dof);
  ```

  ```text
  10.4 0.8 1
  ```

- **Method:** It uses the weights 1/u^2; the Birge ratio is the square root of chi2 divided by the degrees of freedom.

### `weightedMeanScaled`

**In plain words:** The same, with the uncertainty scaled up when the inputs scatter more than their uncertainties say.

- **Call:** `api.weightedMeanScaled(values, u)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `values` | `number[]` | any | The measurements. | At least one, all finite |
  | `u` | `number[]` | as `values` | Their standard deviations. | As many as `values`, each finite and above 0 |

- **Result:** As `weightedMean`; `uExternal` is `uInternal * max(1, birgeRatio)`.
- **Errors:** `UncertainError`: `DIMENSION_MISMATCH` (the lists have different lengths: make them equal), or the status names `combine_empty` (no input: give at least one), `combine_non_finite` (a value is NaN or infinite: fix it) and `combine_invalid_uncertainty` (an uncertainty is 0, negative or not finite: fix it).
- **Example:**

  ```js
  const r = api.weightedMeanScaled([10, 12], [1, 2]);
  console.log(fmt(r.uExternal));
  ```

  ```text
  0.894427190999916
  ```

- **Method:** The factor is never under 1.

### `weightedMeanCorrelated`

**In plain words:** Weighted mean when the inputs have a covariance matrix (generalised least squares for a constant).

- **Call:** `api.weightedMeanCorrelated(values, covariance)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `values` | `number[]` | any | The measurements. | At least one, all finite |
  | `covariance` | `number[][]` | square of the unit | A square table, row by row. | As wide as `values`, positive definite |

- **Result:** As `weightedMean`; `uExternal` is `uInternal * birgeRatio`.
- **Errors:** `UncertainError`: `combine_not_positive_definite` (the table is not positive definite: for example full correlation), `DIMENSION_MISMATCH` (the lists have different lengths: make them equal), or the status names `combine_empty` (no input: give at least one), `combine_non_finite` (a value is NaN or infinite: fix it) and `combine_invalid_uncertainty` (an uncertainty is 0, negative or not finite: fix it).
- **Example:**

  ```js
  const r = api.weightedMeanCorrelated([10, 12], [[1, 0], [0, 4]]);
  console.log(fmt(r.mean));
  ```

  ```text
  10.4
  ```

- **Method:** It splits the table with a Cholesky factorisation. The module owns the work memory.

### `weightsOfMean`

**In plain words:** Shows which input dominates: the weights w_i / sum w.

- **Call:** `api.weightsOfMean(u)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | `number[]` | any | The standard deviations. | At least one, each finite and above 0 |

- **Result:** `number[]`: one weight for each input; they add up to 1.
- **Errors:** `UncertainError`: `DIMENSION_MISMATCH` (the lists have different lengths: make them equal), or the status names `combine_empty` (no input: give at least one), `combine_non_finite` (a value is NaN or infinite: fix it) and `combine_invalid_uncertainty` (an uncertainty is 0, negative or not finite: fix it).
- **Example:**

  ```js
  console.log(api.weightsOfMean([1, 2]).map(fmt).join(' '));
  ```

  ```text
  0.8 0.2
  ```

- **Method:** It divides each 1/u^2 by their sum.

### `agreesWithin`

**In plain words:** Tells whether two measurements agree within k standard deviations of their difference.

- **Call:** `api.agreesWithin(a, uA, b, uB, correlation, k)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a`, `b` | `number` | any | The two measurements. | Finite |
  | `uA`, `uB` | `number` | as `a` | Their standard deviations. | Finite and above 0 |
  | `correlation` | `number` | none | How the two move together. | From -1 to 1 |
  | `k` | `number` | none | The number of standard deviations. | 0 or more |

- **Result:** `boolean`: `true` when `|a - b| <= k * sqrt(uA^2 + uB^2 - 2 * correlation * uA * uB)`.
- **Errors:** `UncertainError`: `combine_non_finite` (a value is NaN or infinite: fix it) and `combine_invalid_uncertainty` (an uncertainty is not above 0, the correlation is outside -1 to 1, or k is negative: fix it).
- **Example:**

  ```js
  console.log(api.agreesWithin(10, 1, 12, 1, 0, 2), api.agreesWithin(10, 1, 12, 1, 0, 1));
  ```

  ```text
  true false
  ```

- **Method:** It compares the difference with k times the standard deviation of the difference.

### `ratioInterval`

**In plain words:** Every ratio a / b that agrees with the data (the interval of Fieller), also when b may be near 0; a limit that does not exist is `null`.

- **Call:** `api.ratioInterval(a, uA, b, uB, correlation, k)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a`, `b` | `number` | any | Numerator and denominator. | Finite; `b` not 0 when `uB` is 0 |
  | `uA`, `uB` | `number` | as `a`, `b` | Their standard deviations. | 0 or more |
  | `correlation` | `number` | none | How the two move together. | From -1 to 1 |
  | `k` | `number` | none | The number of standard deviations; 1.96 gives about 95 %. | Above 0 |

- **Result:** `{ kind, lower, upper, atMost, atLeast }`. Read `kind` first: `Bounded` (`lower` and `upper`), `Outside` (every ratio up to `atMost` or from `atLeast`), `AtMost`, `AtLeast` or `Unlimited` (no limit). A limit that does not exist for the kind is `null`, not a number. JavaScript has no standard fraction type, so a fraction is the division of two exact numbers.
- **Errors:** `RatioError`: `non_finite`, `negative_std_dev`, `invalid_correlation`, `invalid_factor` or `zero_denominator`: fix the input named.
- **Example:**

  ```js
  const i = api.ratioInterval(10, 0.5, 4, 0.8, 0, 1.96);
  console.log(i.kind, i.lower.toFixed(4), i.upper.toFixed(4), i.atMost);
  ```

  ```text
  Bounded 1.7657 4.1421 null
  ```

- **Method:** The interval of Fieller: the ratios r for which a - r b is within k standard deviations of 0.

### `ratioIntervalOf`

**In plain words:** The ratio interval of two values of the crate; the shared inputs set the correlation.

- **Call:** `api.ratioIntervalOf(a, b, k)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a`, `b` | `Uncertain` | any | Numerator and denominator. | Values of this instance |
  | `k` | `number` | none | The number of standard deviations. | Above 0 |

- **Result:** The same object as `ratioInterval`.
- **Errors:** `RatioError` as `ratioInterval`, and `TypeError` if a value is not an `Uncertain` of this instance.
- **Example:**

  ```js
  const x = api.create(10, 0.5);
  const i = api.ratioIntervalOf(x, x, 1.96);
  console.log(i.kind, i.lower.toFixed(4), i.upper.toFixed(4));
  x.free();
  ```

  ```text
  Bounded 1.0000 1.0000
  ```

- **Method:** As `ratioInterval`, with the correlation of the two values.

### `weightedMeanOf`

**In plain words:** Weighted mean of values of the crate, keeping shared sources of uncertainty; the mean goes on in a propagation.

- **Call:** `api.weightedMeanOf(values)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `values` | `Uncertain[]` | any | The measurements. | At least one, values of this instance |

- **Result:** `{ mean, stats }`: `mean` is an `Uncertain` (free it) and `stats` is as the result of `weightedMean`.
- **Errors:** `UncertainError`: `combine_empty` (no input), `combine_not_positive_definite` (inputs that are fully correlated or exact: remove the copies), `TypeError` if an item is not an `Uncertain` of this instance.
- **Example:**

  ```js
  const a = api.create(10, 1), b = api.create(12, 2);
  const { mean, stats } = api.weightedMeanOf([a, b]);
  console.log(fmt(mean.nominal()), fmt(mean.stdDev()) === fmt(stats.uInternal));
  a.free();
  b.free();
  mean.free();
  ```

  ```text
  10.4 true
  ```

- **Method:** It builds the covariance table of the inputs and calls `weightedMeanCorrelated`; the mean is a linear sum of the inputs.

### `monteCarlo`

**In plain words:** Tries many random inputs through your formula. Use it to check that the quick method is good for your formula. The feature `mc` must be on.

- **Call:** `api.monteCarlo(inputs, f, samples, seed)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `inputs` | `Uncertain[]` | any | The independent inputs. | Can be empty |
  | `f` | `(x: Float64Array) => number` | any | Your function. It gets one number for each input and gives one number. | Synchronous |
  | `samples` | `number` | none | How many tries. | A whole number from 0 to 4294967295. Use 2 or more. |
  | `seed` | `number` or `bigint` | none | The start of the random numbers. The same seed gives the same result. | Reduced to an unsigned 64-bit whole number |

- **Result:** An `McResult`: `{ samples, mean, stdDev, low, high }`, all numbers. `low` and `high` are the 2.5 % and 97.5 % points. It needs no `free()`.
- **Errors:** `RangeError` when `samples` is not a `u32` whole number. `TypeError` when `f` is not a function. If `f` throws, `monteCarlo` throws the same value. `UncertainError` for a status error. With `samples` 0, all fields but `samples` are NaN.
- **Example:**

  ```js
  const [x, y] = api.correlatedValues([3.0, 2.0], [[0.16, 0.06], [0.06, 0.09]]);
  const mc = api.monteCarlo([x, y], (v) => v[0] * v[1], 20000, 20261129);
  console.log(mc.samples, fmt(mc.mean), fmt(mc.stdDev));
  x.free();
  y.free();
  ```

  ```text
  20000 6.05612911944034 1.48435331583371
  ```

- **Method:** It draws from a normal distribution with the covariance of the inputs, and summarises the results of your function.

**Helpers.** These members of `api` support the other functions.

### `fitLineWeighted`

**In plain words:** Fits the straight line y = a + b x to data whose y values have uncertainties. It gives a and b with their covariance.

- **Call:** `api.fitLineWeighted(x, y, sy, options)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `number[]` | any | The x values. | At least 2, all finite |
  | `y` | `number[]` | any | The y values. | Same length as `x` |
  | `sy` | `number[]` | unit of `y` | The standard uncertainty of each y. | Same length, each above 0 |
  | `options` | ``{ scaleByReducedChi2?: boolean }`` | none | Set `scaleByReducedChi2` to `true` to multiply the covariance by chi-squared per degree of freedom. | Optional; default `false` |

- **Result:** `{ params, cov, chi2, dof, scale }`: the best-fit values, their covariance table, chi-squared, the degrees of freedom and the scale applied to `cov`.
- **Errors:** `FitError` with `statusName` `too_few_points`, `dimension_mismatch` (arrays of different length), `non_finite`, `invalid_uncertainty` (an uncertainty is zero, negative or not finite), `singular`, `not_positive_definite`, `no_degrees_of_freedom` (only with `scaleByReducedChi2`: add data points) or `no_convergence`.
- **Example:**

  ```js
  const r = api.fitLineWeighted([0, 1, 2, 3], [1, 3, 5, 7], [0.1, 0.1, 0.1, 0.1]);
  console.log(r.params.map((p) => p.toFixed(4)).join(' '), r.dof);
  ```

  ```text
  1.0000 2.0000 2
  ```

- **Method:** It solves the weighted normal equations about the weighted mean of x.

### `fitLineYork`

**In plain words:** Fits a straight line when both x and y have uncertainties. The x and y errors may be correlated.

- **Call:** `api.fitLineYork(x, y, sx, sy, options)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `number[]` | any | The x values. | At least 2, all finite |
  | `y` | `number[]` | any | The y values. | Same length as `x` |
  | `sx` | `number[]` | unit of `x` | The standard uncertainty of each x. | Same length, each 0 or above |
  | `sy` | `number[]` | unit of `y` | The standard uncertainty of each y. | Same length, each above 0 |
  | `options` | ``{ rho?: number[], scaleByReducedChi2?: boolean }`` | none | `rho` is the correlation of the x and y error of each point. | Optional; each `rho` from -1 to 1 |

- **Result:** `{ params, cov, chi2, dof, scale }`: the best-fit values, their covariance table, chi-squared, the degrees of freedom and the scale applied to `cov`.
- **Errors:** `FitError` with `statusName` `too_few_points`, `dimension_mismatch` (arrays of different length), `non_finite`, `invalid_uncertainty` (an uncertainty is zero, negative or not finite), `singular`, `not_positive_definite`, `no_degrees_of_freedom` (only with `scaleByReducedChi2`: add data points) or `no_convergence`.
- **Example:**

  ```js
  const r = api.fitLineYork([0, 1, 2, 3], [1, 3, 5, 7], [0.1, 0.1, 0.1, 0.1], [0.1, 0.1, 0.1, 0.1]);
  console.log(r.params.map((p) => p.toFixed(4)).join(' '), r.dof);
  ```

  ```text
  1.0000 2.0000 2
  ```

- **Method:** It iterates the effective-variance equations to a relative change of 1e-14.

### `fitPolynomial`

**In plain words:** Fits a polynomial of the degree you choose to data with y uncertainties. `params[k]` is the factor of x to the power k.

- **Call:** `api.fitPolynomial(x, y, sy, degree, options)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `number[]` | any | The x values. | At least 2, all finite |
  | `y` | `number[]` | any | The y values. | Same length as `x` |
  | `sy` | `number[]` | unit of `y` | The standard uncertainty of each y. | Same length, each above 0 |
  | `degree` | `number` | none | The highest power of x. | Whole number, below the number of points |
  | `options` | ``{ scaleByReducedChi2?: boolean }`` | none | Set `scaleByReducedChi2` to `true` to multiply the covariance by chi-squared per degree of freedom. | Optional; default `false` |

- **Result:** `{ params, cov, chi2, dof, scale }`: the best-fit values, their covariance table, chi-squared, the degrees of freedom and the scale applied to `cov`.
- **Errors:** `FitError` with `statusName` `too_few_points`, `dimension_mismatch` (arrays of different length), `non_finite`, `invalid_uncertainty` (an uncertainty is zero, negative or not finite), `singular`, `not_positive_definite`, `no_degrees_of_freedom` (only with `scaleByReducedChi2`: add data points) or `no_convergence`.
- **Example:**

  ```js
  const r = api.fitPolynomial([0, 1, 2, 3, 4], [1, 4, 9, 16, 25], [0.1, 0.1, 0.1, 0.1, 0.1], 2);
  console.log(r.params.map((p) => p.toFixed(4)).join(' '), r.dof);
  ```

  ```text
  1.0000 2.0000 1.0000 2
  ```

- **Method:** It solves the normal equations with a Cholesky factorisation. Shift x to its mean for degree above 4.

### `fitLinearModel`

**In plain words:** Fits any model that is linear in its parameters, with y uncertainties. You give the table of basis values for each point.

- **Call:** `api.fitLinearModel(design, y, sy, options)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `design` | `number[][]` | any | One row for each point, one column for each parameter. | As many rows as `y`, rows of equal length |
  | `y` | `number[]` | any | The y values. | Same length as `x` |
  | `sy` | `number[]` | unit of `y` | The standard uncertainty of each y. | Same length, each above 0 |
  | `options` | ``{ scaleByReducedChi2?: boolean }`` | none | Set `scaleByReducedChi2` to `true` to multiply the covariance by chi-squared per degree of freedom. | Optional; default `false` |

- **Result:** `{ params, cov, chi2, dof, scale }`: the best-fit values, their covariance table, chi-squared, the degrees of freedom and the scale applied to `cov`.
- **Errors:** `FitError` with `statusName` `too_few_points`, `dimension_mismatch` (arrays of different length), `non_finite`, `invalid_uncertainty` (an uncertainty is zero, negative or not finite), `singular`, `not_positive_definite`, `no_degrees_of_freedom` (only with `scaleByReducedChi2`: add data points) or `no_convergence`.
- **Example:**

  ```js
  const r = api.fitLinearModel([[1, 0], [1, 1], [1, 2], [1, 3]], [1, 3, 5, 7], [0.1, 0.1, 0.1, 0.1]);
  console.log(r.params.map((p) => p.toFixed(4)).join(' '), r.dof);
  ```

  ```text
  1.0000 2.0000 2
  ```

- **Method:** It solves the weighted normal equations with a Cholesky factorisation.

### `fitGls`

**In plain words:** Fits a linear model when the errors of the y values are correlated. You give the full covariance table of y.

- **Call:** `api.fitGls(design, y, covY, options)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `design` | `number[][]` | any | One row for each point, one column for each parameter. | As many rows as `y` |
  | `y` | `number[]` | any | The y values. | Same length as `x` |
  | `covY` | `number[][]` | unit of `y` squared | The covariance table of y. | Square, as wide as `y`, symmetric, positive definite |
  | `options` | ``{ scaleByReducedChi2?: boolean }`` | none | Set `scaleByReducedChi2` to `true` to multiply the covariance by chi-squared per degree of freedom. | Optional; default `false` |

- **Result:** `{ params, cov, chi2, dof, scale }`: the best-fit values, their covariance table, chi-squared, the degrees of freedom and the scale applied to `cov`.
- **Errors:** `FitError` with `statusName` `too_few_points`, `dimension_mismatch` (arrays of different length), `non_finite`, `invalid_uncertainty` (an uncertainty is zero, negative or not finite), `singular`, `not_positive_definite`, `no_degrees_of_freedom` (only with `scaleByReducedChi2`: add data points) or `no_convergence`.
- **Example:**

  ```js
  const r = api.fitGls([[1, 0], [1, 1], [1, 2]], [1, 3, 5], [[0.01, 0, 0], [0, 0.01, 0], [0, 0, 0.01]]);
  console.log(r.params.map((p) => p.toFixed(4)).join(' '), r.dof);
  ```

  ```text
  1.0000 2.0000 1
  ```

- **Method:** It whitens y and the design with the Cholesky factor of `covY`, then solves the normal equations.

### `fitLineBces`

**In plain words:** Fits a straight line `y = a + b x` when x and y have errors and the points may scatter more than the errors allow, with one of four BCES estimators.

- **Call:** `api.fitLineBces(x, y, sx, sy, options)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `number[]` | any | The x values. | At least 3 points, all finite |
  | `y` | `number[]` | any | The y values. | Same length as `x` |
  | `sx` | `number[]` | unit of `x` | The standard uncertainty of each x. | Same length, each 0 or above |
  | `sy` | `number[]` | unit of `y` | The standard uncertainty of each y. | Same length, each 0 or above (above 0 except for `fitLineBces`) |
  | `options` | ``{ rho?: number[], line?: 'y_on_x' | 'x_on_y' | 'bisector' | 'orthogonal' }`` | none | `line` picks the estimator; the plain call uses `y_on_x`. | Optional |

- **Result:** `{ params, cov, meanX, meanY, intrinsicVariance }`: `a` and `b`, their covariance table, the means and the estimate of the scatter variance (unit of `y` squared; it can be negative).
- **Errors:** `FitError` with `statusName` `too_few_points`, `dimension_mismatch` (arrays of different length), `non_finite`, `invalid_uncertainty` (a negative uncertainty, or a correlation of -1 or 1 or more), `singular` (the corrected sums of squares are not above 0) or `no_convergence`.
- **Example:**

  ```js
  const r = api.fitLineBces([0, 1, 2, 3, 4], [1, 3.1, 4.9, 7.2, 8.8], [0.1, 0.1, 0.1, 0.1, 0.1], [0.2, 0.2, 0.2, 0.2, 0.2]);
  console.log(r.params.map((p) => p.toFixed(3)).join(' '));
  ```

  ```text
  1.040 1.980
  ```

- **Method:** Moment estimators of Akritas and Bershady (1996); the variances are for large `n`.

### `lineChi2`

**In plain words:** Gives the chi-squared of a given line, with an intrinsic scatter that adds to the y errors.

- **Call:** `api.lineChi2(x, y, sx, sy, params, eps, options)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `number[]` | any | The x values. | At least 2 points, all finite |
  | `y` | `number[]` | any | The y values. | Same length as `x` |
  | `sx` | `number[]` | unit of `x` | The standard uncertainty of each x. | Same length, each 0 or above |
  | `sy` | `number[]` | unit of `y` | The standard uncertainty of each y. | Same length, each 0 or above (above 0 except for `fitLineBces`) |
  | `params` | `number[]` | `[a, b]` | The line `y = a + b x`. | Two finite numbers |
  | `eps` | `number` | unit of `y` | The standard deviation of the scatter. | 0 or above, finite |
  | `options` | ``{ rho?: number[] }`` | none | `rho` is the correlation of the x and y error of each point. | Optional; each `rho` from -1 to 1 (not including them) |

- **Result:** A number: chi-squared, without a unit.
- **Errors:** `FitError` with `statusName` `too_few_points`, `dimension_mismatch` (arrays of different length), `non_finite`, `invalid_uncertainty` (a negative uncertainty, or a correlation of -1 or 1 or more), `singular` or `no_convergence`.
- **Example:**

  ```js
  console.log(api.lineChi2([0, 1, 2], [0, 1, 3], [0, 0, 0], [1, 1, 1], [0, 1], 0).toFixed(3));
  ```

  ```text
  1.000
  ```

- **Method:** It sums the squared residual divided by `sy^2 + b^2 sx^2 - 2 b rho sx sy + eps^2`.

### `lineLnLikelihood`

**In plain words:** Gives the natural logarithm of the likelihood of a given line, with an intrinsic scatter.

- **Call:** `api.lineLnLikelihood(x, y, sx, sy, params, eps, options)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `number[]` | any | The x values. | At least 2 points, all finite |
  | `y` | `number[]` | any | The y values. | Same length as `x` |
  | `sx` | `number[]` | unit of `x` | The standard uncertainty of each x. | Same length, each 0 or above |
  | `sy` | `number[]` | unit of `y` | The standard uncertainty of each y. | Same length, each 0 or above (above 0 except for `fitLineBces`) |
  | `params` | `number[]` | `[a, b]` | The line `y = a + b x`. | Two finite numbers |
  | `eps` | `number` | unit of `y` | The standard deviation of the scatter. | 0 or above, finite |
  | `options` | ``{ rho?: number[] }`` | none | `rho` is the correlation of the x and y error of each point. | Optional; each `rho` from -1 to 1 (not including them) |

- **Result:** A number: the log-likelihood, without a unit.
- **Errors:** `FitError` with `statusName` `too_few_points`, `dimension_mismatch` (arrays of different length), `non_finite`, `invalid_uncertainty` (a negative uncertainty, or a correlation of -1 or 1 or more), `singular` or `no_convergence`.
- **Example:**

  ```js
  console.log(api.lineLnLikelihood([0, 1], [0, 1], [0, 0], [1, 1], [0, 1], 0).toFixed(3));
  ```

  ```text
  -1.838
  ```

- **Method:** It is minus one half of the sum of `ln(2 pi V) + r^2 / V` for the variance `V` of each residual `r`.

### `fitLineScatter`

**In plain words:** Fits a straight line and finds the intrinsic scatter in y for which chi-squared per degree of freedom is 1. With `targetChi2` it finds the scatter for another chi-squared.

- **Call:** `api.fitLineScatter(x, y, sx, sy, options)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `number[]` | any | The x values. | At least 3 points, all finite |
  | `y` | `number[]` | any | The y values. | Same length as `x` |
  | `sx` | `number[]` | unit of `x` | The standard uncertainty of each x. | Same length, each 0 or above |
  | `sy` | `number[]` | unit of `y` | The standard uncertainty of each y. | Same length, each 0 or above (above 0 except for `fitLineBces`) |
  | `options` | ``{ rho?: number[], targetChi2?: number }`` | none | `targetChi2` is the chi-squared to reach; the plain call uses `n - 2`. | Optional; `targetChi2` above 0 |

- **Result:** `{ params, cov, intrinsicSd, chi2, dof }`: `a` and `b`, their covariance table, the scatter (unit of `y`; 0 when the errors explain the data), chi-squared and the degrees of freedom.
- **Errors:** `FitError` with `statusName` `too_few_points`, `dimension_mismatch` (arrays of different length), `non_finite`, `invalid_uncertainty` (a negative uncertainty, or a correlation of -1 or 1 or more), `singular` or `no_convergence`.
- **Example:**

  ```js
  const r = api.fitLineScatter([0, 1, 2, 3, 4], [0, 1.5, 1.5, 3.5, 3], [0, 0, 0, 0, 0], [0.1, 0.1, 0.1, 0.1, 0.1]);
  console.log(r.params.map((p) => p.toFixed(3)).join(' '), r.intrinsicSd.toFixed(3), r.chi2.toFixed(3), r.dof);
  ```

  ```text
  0.300 0.800 0.651 3.000 3
  ```

- **Method:** It bisects the scatter variance, with a York fit at each step (Tremaine et al. 2002, approach (ii)).

### `fitLineScatterMl`

**In plain words:** Fits a straight line and the intrinsic scatter in y together by maximum likelihood.

- **Call:** `api.fitLineScatterMl(x, y, sx, sy, options)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `number[]` | any | The x values. | At least 4 points, all finite |
  | `y` | `number[]` | any | The y values. | Same length as `x` |
  | `sx` | `number[]` | unit of `x` | The standard uncertainty of each x. | Same length, each 0 or above |
  | `sy` | `number[]` | unit of `y` | The standard uncertainty of each y. | Same length, each 0 or above (above 0 except for `fitLineBces`) |
  | `options` | ``{ rho?: number[] }`` | none | `rho` is the correlation of the x and y error of each point. | Optional; each `rho` from -1 to 1 (not including them) |

- **Result:** `{ params, cov, intrinsicSd, intrinsicVariance, intrinsicVarianceSd, lnLikelihood }`; `intrinsicVarianceSd` is `null` when the scatter is 0.
- **Errors:** `FitError` with `statusName` `too_few_points`, `dimension_mismatch` (arrays of different length), `non_finite`, `invalid_uncertainty` (a negative uncertainty, or a correlation of -1 or 1 or more), `singular` or `no_convergence`.
- **Example:**

  ```js
  const r = api.fitLineScatterMl([0, 1, 2, 3, 4, 5], [0.3, 1.4, 1.6, 3.5, 3.4, 5.4], [0, 0, 0, 0, 0, 0], [0.1, 0.1, 0.1, 0.1, 0.1, 0.1]);
  console.log(r.intrinsicSd.toFixed(3), r.params[1].toFixed(3));
  ```

  ```text
  0.413 0.954
  ```

- **Method:** Fisher scoring from the fit at reduced chi-squared 1; the covariance is the inverse information matrix.

### `fitLineBayes`

**In plain words:** Fits a straight line by sampling the posterior, with errors in x and y, intrinsic scatter and upper limits in y.

- **Call:** `api.fitLineBayes(x, y, sx, sy, options)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `number[]` | any | The x values. | At least 5 points, all finite |
  | `y` | `number[]` | any | The y values. | Same length as `x` |
  | `sx` | `number[]` | unit of `x` | The standard uncertainty of each x. | Same length, each 0 or above |
  | `sy` | `number[]` | unit of `y` | The standard uncertainty of each y. | Same length, each 0 or above (above 0 except for `fitLineBces`) |
  | `options` | ``{ rho?, upperLimit?: boolean[], components?, burnIn?, samples?, thin?, seed?, chain? }`` | none | `upperLimit[i]` marks `y[i]` as an upper limit. The plain call uses 3 components, 5000 burn-in sweeps, 20000 samples, thin 1, seed 0. `chain: true` returns every sample. | Optional; `components`, `thin` above 0; `samples` 2 or more |

- **Result:** `{ params, cov, scatterMean, scatterSd, samples, chain }`: the posterior means of `a` and `b`, their covariance, the mean and spread of the scatter, the count of samples and (with `chain: true`) the rows `[a, b, scatter variance]`, else `null`.
- **Errors:** `FitError` with `statusName` `too_few_points`, `dimension_mismatch` (arrays of different length), `non_finite`, `invalid_uncertainty` (a negative uncertainty, or a correlation of -1 or 1 or more), `no_degrees_of_freedom` (an option out of range), `singular` or `no_convergence`.
- **Example:**

  ```js
  const r = api.fitLineBayes([0, 1, 2, 3, 4, 5, 6, 7], [0.1, 1.2, 1.9, 3.2, 3.9, 5.1, 6.2, 6.8],
    Array(8).fill(0.1), Array(8).fill(0.2), { burnIn: 200, samples: 400, seed: 7 });
  console.log(r.params[1].toFixed(1), r.samples, r.scatterMean > 0);
  ```

  ```text
  1.0 400 true
  ```

- **Method:** A Gibbs sampler (Kelly 2007). Compare the results of more than one seed.

### `linePredict`

**In plain words:** Gives the value of a fitted line at a new x, with its uncertainty.

- **Call:** `api.linePredict(params, cov, x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `params` | `number[]` | any | The two line parameters from a line fit. | Length 2 |
  | `cov` | `number[][]` | as the fit | The 2 by 2 covariance table from the fit. | Length 2 by 2 |
  | `x` | `number` | unit of `x` | Where to predict. | Finite |

- **Result:** `{ value, stdDev }`.
- **Errors:** None for valid sizes.
- **Example:**

  ```js
  const r = api.fitLineWeighted([0, 1, 2, 3], [1, 3, 5, 7], [0.1, 0.1, 0.1, 0.1]);
  const p = api.linePredict(r.params, r.cov, 4);
  console.log(p.value.toFixed(4), p.stdDev.toFixed(4));
  ```

  ```text
  9.0000 0.1225
  ```

- **Method:** It applies first-order propagation with the covariance of a and b.

### `fitParameters`

**In plain words:** Turns the result of a fit into correlated `Uncertain` values. You can then use them in later calculations.

- **Call:** `api.fitParameters(params, cov)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `params` | `number[]` | any | The best-fit values. | Finite |
  | `cov` | `number[][]` | as the fit | Their covariance table. | Square, as wide as `params`, symmetric, positive semidefinite |

- **Result:** `Uncertain[]`, one for each parameter. Free each one.
- **Errors:** `UncertainError` as for `correlatedValues`.
- **Example:**

  ```js
  const r = api.fitLineWeighted([0, 1, 2, 3], [1, 3, 5, 7], [0.1, 0.1, 0.1, 0.1]);
  const [a, b] = api.fitParameters(r.params, r.cov);
  console.log(a.nominal().toFixed(4), b.stdDev().toFixed(4));
  a.free();
  b.free();
  ```

  ```text
  1.0000 0.0447
  ```

- **Method:** It calls `correlatedValues` with the fit values and covariance.

### `libm`

**In plain words:** Gives `exp`, `ln`, `sin` and `cos` from the module. Use them in a `monteCarlo` callback when you want the same bits as the Rust core.

- **Call:** `api.libm.exp(x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `number` | none (radians for `sin` and `cos`) | The argument. | any real number; `ln` needs more than 0 |

- **Result:** A `number`.
- **Errors:** No status error. A value outside the limits gives NaN or infinity.
- **Example:**

  ```js
  console.log(fmt(api.libm.exp(1)), fmt(api.libm.ln(10)), fmt(api.libm.sin(0.5)), fmt(api.libm.cos(0.5)));
  ```

  ```text
  2.71828182845905 2.30258509299405 0.479425538604203 0.877582561890373
  ```

- **Method:** It calls the scalar `libm` functions that are compiled into the module.

### `statusName`

**In plain words:** Gives the name of a status code. Use it to show an error to a person.

- **Call:** `api.statusName(status)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `status` | `number` | none | A status code. | A whole number |

- **Result:** A `string`: the name of the code.
- **Errors:** No status error.
- **Example:**

  ```js
  console.log(api.statusName(1));
  console.log(api.statusName(10));
  ```

  ```text
  invalid_std_dev
  not an input
  ```

- **Method:** It asks the module for the name of the code.

### `version`

**In plain words:** Gives the version of the library as text.

- **Call:** `api.version()`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | (none) |  |  |  |  |

- **Result:** A `string`, for example `0.1.2`.
- **Errors:** No status error.
- **Example:**

  ```js
  console.log(api.version());
  ```

  ```text
  0.1.2
  ```

- **Method:** It asks the module for its version string.


## Errors

A failed call throws `UncertainError`. It extends `Error`. It has two members:

- `status`: a number, the code.
- `statusName`: a string, the name of the code.

`STATUS` is a frozen object of the codes:

| Constant | Value | `statusName` | Cause and what to correct |
|---|---:|---|---|
| `OK` | 0 | `ok` | Success. It is not thrown. |
| `INVALID_STD_DEV` | 1 | `invalid_std_dev` | `create` got a negative or NaN `stdDev`. Give 0 or more. |
| `DIMENSION_MISMATCH` | 2 | `dimension_mismatch` | The covariance table has the wrong size. Make it as wide as `nominals`. |
| `NON_FINITE_COVARIANCE` | 3 | `non_finite_covariance` | An entry of the covariance table is NaN or infinite. Fix the entry. |
| `NOT_SYMMETRIC` | 4 | `not_symmetric` | The covariance table is not symmetric. Make entry [i][j] equal to [j][i]. |
| `NULL_POINTER` | 5 | `null_pointer` | The module got a null pointer. Report this as a fault. |
| `PANIC` | 6 | `panic` | Reserved: a panic is a trap, so this code does not return. |
| `UNKNOWN_ERROR` | 7 | `unknown_error` | The core gave an error that the wrapper does not know. Report it. |
| `NOT_POSITIVE_SEMIDEFINITE` | 8 | `not_positive_semidefinite` | The covariance table cannot be a covariance. Correct it. |
| `VAR_ID_EXHAUSTED` | 9 | `var_id_exhausted` | All input identities are used. Load the module again. |
| `NOT_AN_INPUT` | 10 | `not an input` (see `api.statusName(10)`) | A value does not depend on exactly one independent input. |

Argument checks can also throw `TypeError` (a wrong type) or `RangeError` (a number out of range).
A Rust panic is a WebAssembly trap. Load the module again after a trap, and make new values in the new instance.
A floating-point domain error, such as `ln` of a negative value, gives NaN or infinity with a success status. It throws nothing.

## Number types

- All numbers are IEEE 754 binary64 (`number`, 64 bits). TypeScript has the type `number`.
- The `seed` of `monteCarlo` is a `number` or a `bigint`. The library reduces it to an unsigned 64-bit whole number.
- `samples` is a whole number from 0 to 4294967295. The exponent of `powi` is a whole number from -2147483648 to 2147483647.
- Single precision (`f32`) is not in this language. The fixed-size value `UncertainN` is not in this language.
- A callback that uses only `+`, `-`, `*` and `/` gives the same bits in JavaScript and Rust when the operation order matches. For `exp`, `ln`, `sin` and `cos` in a callback, use `api.libm`. JavaScript `Math` functions do not promise the same bits.

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/validation-report.json) records test results of the Rust core against two references.
The references are `uncertainties` 3.2.4 and mpmath 1.3.0 derivatives at 50 decimal digits.
For arithmetic, the largest relative errors are `2.12e-15` and `3.16e-15`, in that order.
For math functions, they are `9.53e-11` and `9.42e-14`.
These are results for test cases. They are not bounds for each input.
The package tests replay every test case under Node and compare the bits with the Rust core.

## Release notes

Newest first. The [full CHANGELOG.md](https://github.com/ricemath/ricemath-uncertain/blob/main/CHANGELOG.md) lists all changes.

- 0.1.1 (2026-12-11): first release of `@ricemath/uncertain` on npm. It has the WebAssembly module, the JavaScript wrapper and the TypeScript declarations. It has the functions of this page: values, arithmetic, math functions, covariance, correlated inputs and the seeded Monte Carlo check.
- The Rust core under it is version 0.1.1 (first-order propagation with full correlation tracking, and the math functions of one and two values).

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-uncertain/issues).

## Technical notes

- The module is the C library compiled for `wasm32-unknown-unknown`, with no formula of its own. It uses a plain C ABI, without wasm-bindgen. All calculations use the Rust core.
- Build from a checkout: `cargo build --release --target wasm32-unknown-unknown -p ricemath-uncertain-wasm`. Then run `wasm/build-npm.sh`. It copies the module as `ricemath_uncertain_wasm.wasm`, with `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`, into `wasm/js/`.
- Names use camelCase after `rm_uncertain_` is removed: `exp_m1` is `expM1`, `ln_1p` is `ln1p`, `std_dev` is `stdDev`, `new` is `create`.
- The module imports one host function, `env.rm_wasm_host_call(callback, x, n)`. The wrapper keeps a table from callback ids to JavaScript functions, copies the doubles into a new `Float64Array` and removes the entry in a `finally` block. If the callback throws, the host keeps the first thrown value, returns NaN and skips later calls. The wrapper then throws the same value.
- Raw exports: `memory`, `rm_wasm_alloc`, `rm_wasm_free`, every `rm_uncertain_*` function of the C header, `rm_wasm_monte_carlo`, and `rm_wasm_libm_exp`, `rm_wasm_libm_ln`, `rm_wasm_libm_sin`, `rm_wasm_libm_cos`.
- `uncertain.d.ts` is written by hand. The gate checks that its names agree with the wrapper. This is a name check, not a TypeScript type check.
- The gate replays the oracle cases under Node and compares hexadecimal f64 bits with the Rust core. It runs the examples of this page and compares their output with the page. It tests Node and does not test a browser.
- The npm release uses the workflow `.github/workflows/npm.yml` on a tag `npm-v*`, with npm trusted publishing.
- Full document: https://github.com/ricemath/ricemath-uncertain/blob/main/docs/wasm.md

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-uncertain/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-uncertain/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
