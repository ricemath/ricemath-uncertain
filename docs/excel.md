# ricemath-uncertain, for Excel

**Languages:** [Rust](https://github.com/ricemath/ricemath-uncertain/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-uncertain/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-uncertain/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-uncertain/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-uncertain/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-uncertain/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-uncertain/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-uncertain/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-uncertain/blob/main/cobol/README.md)

Every measurement has a small error. A tape measure may be wrong by a millimetre. A scale may be wrong by a gram. This library lets you write a formula with such numbers. It then tells you how big the error in the answer is.

Each number has a best guess and an uncertainty. The uncertainty tells you how far the true value can be from the guess. The library follows the uncertainty through each step of your formula.

For example, you measure a room that is 4.00 m long, with an error of 0.02 m, and 3.00 m wide, with an error of 0.01 m. You want the floor area. The library gives 12.00 square metres, and tells you the area is uncertain by about 0.07 square metres. You then know how much paint or floor board to buy.

Engineers, scientists, students and makers use it. You use it when your answer depends on measured numbers.

This page is for the Excel add-in. It tells you which add-in to choose, how to install it and how to call each function in a cell.

## Install

There are two add-ins. Both use the names `UNCERTAIN.<NAME>`. Load only one of them.

- **Office add-in (Office.js).** Choose it for Excel on the web, Mac or Windows. It needs Excel with CustomFunctionsRuntime 1.1 and SharedRuntime 1.1, and an HTTPS server on `localhost:3000`. Its values are objects that the add-in owns.
- **XLL.** Choose it for 64-bit Excel for Windows desktop. It needs no web server and suits large sheets. Its values are ranges of numbers. It is not signed. See [Excel XLL](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/excel-xll.md) for its install steps and range format.

Neither add-in is in a package registry. Build the Office add-in from a checkout of this repository, with the Rust wasm target and Node installed:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release --target wasm32-unknown-unknown -p ricemath-uncertain-wasm
node excel/tools/addin.mjs build target/excel/dist
```

Then:

1. Serve `target/excel/dist` over HTTPS on `localhost:3000`, with a certificate that Excel trusts.
2. In Excel, use Insert > Add-ins > Upload My Add-in. Select `target/excel/dist/excel/manifest.xml`.
3. The manifest URLs point to `https://localhost:3000/`. Change all of them if you use another host.

There is no import line. After the add-in loads, type the name in a cell. The namespace is `UNCERTAIN`.

Limit today: the add-in has no way to type an uncertain value into a cell. The arguments `a`, `b` and `value` are objects that the add-in owns. The formulas on this page show the call form and the printed result of a Node run. You cannot paste them into a workbook yet.

## Quick start

Run the example program. It makes two correlated inputs, calls each function and prints one line for each cell. Its source is in the [example run](#example-run).

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm32-unknown-unknown/release/ricemath_uncertain_wasm.wasm
```

A call that gets a result:

```text
=UNCERTAIN.ERF(x) | 0.84270079295 +/- 0.0415107497421
```

The first number is the nominal value (the best guess). The second is the standard deviation (the size of the error).

A call that shows an error:

```text
=UNCERTAIN.CORRELATED_VALUES({1},{-1}) | #NUM!: Input/value: not_positive_semidefinite
```

The covariance table has a negative variance. The cell shows `#NUM!`, and the hover message names the cause.

## Functions

All functions use double precision. Each function has its own section below.

| Formula | In short |
|---|---|
| [`UNCERTAIN.COVARIANCE`](#covariance) | How much two values move together. |
| [`UNCERTAIN.CORRELATION`](#correlation) | The same, scaled from -1 to 1. |
| [`UNCERTAIN.COVARIANCE_MATRIX`](#covariance_matrix) | The table for a list of values. |
| [`UNCERTAIN.CORRELATED_VALUES`](#correlated_values) | Make inputs that move together. |
| [`UNCERTAIN.ERF`](#erf) | Error function. |
| [`UNCERTAIN.ERFC`](#erfc) | Complementary error function. |
| [`UNCERTAIN.GAMMA`](#gamma) | Gamma function. |
| [`UNCERTAIN.FIT_LINE_WEIGHTED`](#fit_line_weighted) | Straight line through points with y uncertainties. |
| [`UNCERTAIN.FIT_LINE_YORK`](#fit_line_york) | Straight line when x and y both have uncertainties. |
| [`UNCERTAIN.FIT_POLYNOMIAL`](#fit_polynomial) | Polynomial of a degree you choose. |
| [`UNCERTAIN.FIT_LINEAR_MODEL`](#fit_linear_model) | Sum of parameters times basis functions. |
| [`UNCERTAIN.FIT_GLS`](#fit_gls) | The same, when the errors of y are linked. |
| [`UNCERTAIN.LINE_PREDICT`](#line_predict) | A y value on a fitted line, with its uncertainty. |
| [`UNCERTAIN.FIT_PARAMETERS`](#fit_parameters) | Fit parameters as linked uncertain values. |
| [`UNCERTAIN.FIT_LINE_BCES`](#fit_line_bces) | BCES line fit when x and y have errors and the points scatter. |
| [`UNCERTAIN.LINE_CHI2`](#line_chi2) | Chi squared of a given line with intrinsic scatter. |
| [`UNCERTAIN.LINE_LN_LIKELIHOOD`](#line_ln_likelihood) | Log-likelihood of a given line with intrinsic scatter. |
| [`UNCERTAIN.FIT_LINE_SCATTER`](#fit_line_scatter) | Line and the scatter that gives reduced chi squared 1. |
| [`UNCERTAIN.FIT_LINE_SCATTER_ML`](#fit_line_scatter_ml) | Line and scatter by maximum likelihood. |
| [`UNCERTAIN.FIT_LINE_BAYES`](#fit_line_bayes) | Line from the posterior, with upper limits in y. |
| [`UNCERTAIN.WEIGHTED_MEAN`](#weighted_mean) | Returns the inverse-variance weighted mean of measurements. |
| [`UNCERTAIN.WEIGHTED_MEAN_SCALED`](#weighted_mean_scaled) | Returns the weighted mean with the external uncertainty scaled up only when the Birge ratio is above 1. |
| [`UNCERTAIN.WEIGHTED_MEAN_CORRELATED`](#weighted_mean_correlated) | Returns the weighted mean of measurements that have correlated errors. |
| [`UNCERTAIN.WEIGHTS_OF_MEAN`](#weights_of_mean) | Returns the weight of each value in the plain weighted mean. |
| [`UNCERTAIN.AGREES_WITHIN`](#agrees_within) | Tests whether two measurements agree within k standard deviations of their difference. |
| [`UNCERTAIN.RATIO_INTERVAL`](#ratio_interval) | Returns the interval of every ratio a / b that agrees with the data, also when b may be near 0. |
| [`UNCERTAIN.RATIO_INTERVAL_OF`](#ratio_interval_of) | Returns the ratio interval of two uncertain values; their shared inputs set the correlation. |
| [`UNCERTAIN.WEIGHTED_MEAN_OF`](#weighted_mean_of) | Returns the weighted mean of uncertain values and keeps their shared sources. |
| [`UNCERTAIN.ABS`](#abs) | Returns the absolute value with first-order uncertainty propagation. |
| [`UNCERTAIN.NEG`](#neg) | Returns the negation with first-order uncertainty propagation. |
| [`UNCERTAIN.SQRT`](#sqrt) | Returns the square root with first-order uncertainty propagation. |
| [`UNCERTAIN.CBRT`](#cbrt) | Returns the cube root with first-order uncertainty propagation. |
| [`UNCERTAIN.EXP2`](#exp2) | Returns the base-2 exponential with first-order uncertainty propagation. |
| [`UNCERTAIN.EXP_M1`](#exp_m1) | Returns the exponential minus 1 with first-order uncertainty propagation. |
| [`UNCERTAIN.LN_1P`](#ln_1p) | Returns the natural logarithm of 1 plus the value with first-order uncertainty propagation. |
| [`UNCERTAIN.LOG10`](#log10) | Returns the base-10 logarithm with first-order uncertainty propagation. |
| [`UNCERTAIN.LOG2`](#log2) | Returns the base-2 logarithm with first-order uncertainty propagation. |
| [`UNCERTAIN.COS`](#cos) | Returns the cosine with first-order uncertainty propagation. |
| [`UNCERTAIN.ACOS`](#acos) | Returns the arc cosine with first-order uncertainty propagation. |
| [`UNCERTAIN.ASIN`](#asin) | Returns the arc sine with first-order uncertainty propagation. |
| [`UNCERTAIN.ATAN`](#atan) | Returns the arc tangent with first-order uncertainty propagation. |
| [`UNCERTAIN.SINH`](#sinh) | Returns the hyperbolic sine with first-order uncertainty propagation. |
| [`UNCERTAIN.COSH`](#cosh) | Returns the hyperbolic cosine with first-order uncertainty propagation. |
| [`UNCERTAIN.TANH`](#tanh) | Returns the hyperbolic tangent with first-order uncertainty propagation. |
| [`UNCERTAIN.ASINH`](#asinh) | Returns the inverse hyperbolic sine with first-order uncertainty propagation. |
| [`UNCERTAIN.ACOSH`](#acosh) | Returns the inverse hyperbolic cosine with first-order uncertainty propagation. |
| [`UNCERTAIN.ATANH`](#atanh) | Returns the inverse hyperbolic tangent with first-order uncertainty propagation. |
| [`UNCERTAIN.SUB`](#sub) | Returns the difference (a minus b) with first-order uncertainty propagation. |
| [`UNCERTAIN.DIV`](#div) | Returns the quotient (a divided by b) with first-order uncertainty propagation. |
| [`UNCERTAIN.ATAN2`](#atan2) | Returns the two-argument arc tangent (atan2(a, b)) with first-order uncertainty propagation. |
| [`UNCERTAIN.HYPOT`](#hypot) | Returns the Euclidean norm (sqrt(a^2 + b^2)) with first-order uncertainty propagation. |
| [`UNCERTAIN.POWF`](#powf) | Raises an uncertain value to a power that is a plain number. |
| [`UNCERTAIN.POWI`](#powi) | Raises an uncertain value to an integer power. |
| [`UNCERTAIN.EXP`](#exp) | Returns the exponential with first-order uncertainty propagation. |
| [`UNCERTAIN.LN`](#ln) | Returns the natural logarithm with first-order uncertainty propagation. |
| [`UNCERTAIN.SIN`](#sin) | Returns the sine with first-order uncertainty propagation. |
| [`UNCERTAIN.TAN`](#tan) | Returns the tangent with first-order uncertainty propagation. |
| [`UNCERTAIN.ADD`](#add) | Returns the sum (a plus b) with first-order uncertainty propagation. |
| [`UNCERTAIN.MUL`](#mul) | Returns the product (a times b) with first-order uncertainty propagation. |
| [`UNCERTAIN.POW`](#pow) | Returns the power (a to the power b) with first-order uncertainty propagation. |
| [`UNCERTAIN.LOG`](#log) | Returns the logarithm of an uncertain value to a base that is a plain number. |
| [`UNCERTAIN.NOMINAL`](#nominal) | Returns the nominal value. |
| [`UNCERTAIN.STD_DEV`](#std_dev) | Returns the standard deviation. |
| [`UNCERTAIN.VARIANCE`](#variance) | Returns the variance. |
| [`UNCERTAIN.DERIVATIVE`](#derivative) | Returns the derivative of a value with respect to one independent input. |
| [`UNCERTAIN.VERSION`](#version) | Returns the version of the library. |

In each example, `x` and `y` are the correlated inputs of the [example run](#example-run): nominals 1 and 2, deviations 0.1 and 0.2, covariance 0.01.

### `COVARIANCE`

**In plain words:** Tells you how much two results move together. Use it when you add or compare results that share an input.

- **Call:** `=UNCERTAIN.COVARIANCE(a, b)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | uncertain value | its own unit | First value. | No numeric range limit. |
| `b` | uncertain value | its own unit | Second value. | No numeric range limit. |

- **Result:** A number. Unit: the unit of `a` times the unit of `b`. It tells how much the two values move together.
- **Errors:** This function gives no cell error. A NaN input gives NaN.
- **Example:**

```text
=UNCERTAIN.COVARIANCE(x,y) | 0.01
```

- **Method:** Sum, over the shared inputs, of the two derivatives times the input variance.

### `CORRELATION`

**In plain words:** Tells you how strongly two results move together, as a number from -1 to 1. Use it to see if two results are linked.

- **Call:** `=UNCERTAIN.CORRELATION(a, b)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | uncertain value | its own unit | First value. | No numeric range limit. |
| `b` | uncertain value | its own unit | Second value. It can have a different unit. | No numeric range limit. |

- **Result:** A number from -1 to 1. It has no unit. It is NaN if either standard deviation is zero.
- **Errors:** This function gives no cell error. A value with zero uncertainty gives NaN. The XLL shows this NaN as `#NUM!`.
- **Example:**

```text
=UNCERTAIN.CORRELATION(x,y) | 0.5
```

- **Method:** The covariance divided by the product of the two standard deviations.

### `COVARIANCE_MATRIX`

**In plain words:** Gives a table of how every pair in a list of results moves together. Use it to keep the full picture of a set of results.

- **Call:** `=UNCERTAIN.COVARIANCE_MATRIX(values)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | list of uncertain values | each in its own unit | The values to compare. | The list can be empty. |

- **Result:** A square table of numbers, one row for each value. Entry (i, j) has the unit of value i times the unit of value j. The diagonal holds the variances.
- **Errors:** This function gives no cell error.
- **Example:**

```text
=UNCERTAIN.COVARIANCE_MATRIX({x,y}) | [[0.01,0.01],[0.01,0.04]]
```

- **Method:** The covariance of each pair of values.

### `CORRELATED_VALUES`

**In plain words:** Makes a set of measured values that you know move together. Use it when you have a covariance table from an earlier fit or measurement.

- **Call:** `=UNCERTAIN.CORRELATED_VALUES(nominals, cov)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nominals` | list of numbers | the unit of each input | The best guess of each input. | Any double. |
| `cov` | square table of numbers | product of the units | Covariance of each pair of inputs. | n by n, finite, symmetric and positive semidefinite. A singular table is allowed. |

- **Result:** A list of n uncertain values, one for each nominal, in the unit of that nominal. An empty input gives an empty list.
- **Errors:** `#NUM!` when the table has the wrong size, has an entry that is not finite, is not symmetric or is not positive semidefinite: correct the table. `#VALUE!` for an internal status.
- **Example:**

```text
=UNCERTAIN.CORRELATED_VALUES({1},{-1}) | #NUM!: Input/value: not_positive_semidefinite
```

- **Method:** A Cholesky factorisation of the covariance table, then each value is built from shared base inputs.

### `ERF`

**In plain words:** Finds the error function, which gives the chance that a normal measurement falls within a range. Use it when your formula has this step and the input is a measured value.

- **Call:** `=UNCERTAIN.ERF(value)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `value` | uncertain value | none | The input. | Any finite number; the derivative exists at each of them. |

- **Result:** An uncertain value. It has no unit.
- **Errors:** This function gives no cell error. A NaN or infinite result is shown as a number, not as `#NUM!`.
- **Example:**

```text
=UNCERTAIN.ERF(x) | 0.84270079295 +/- 0.0415107497421
```

- **Method:** The function of the best guess; the input uncertainty times the derivative.

### `ERFC`

**In plain words:** Finds the complementary error function, which is one minus the error function. Use it when your formula has this step and the input is a measured value.

- **Call:** `=UNCERTAIN.ERFC(value)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `value` | uncertain value | none | The input. | Any finite number; the derivative exists at each of them. |

- **Result:** An uncertain value. It has no unit.
- **Errors:** This function gives no cell error. A NaN or infinite result is shown as a number, not as `#NUM!`.
- **Example:**

```text
=UNCERTAIN.ERFC(x) | 0.15729920705 +/- 0.0415107497421
```

- **Method:** The function of the best guess; the input uncertainty times the derivative.

### `GAMMA`

**In plain words:** Finds the gamma function, which extends the factorial to real numbers. Use it when your formula has this step and the input is a measured value.

- **Call:** `=UNCERTAIN.GAMMA(value)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `value` | uncertain value | none | The input. | Not zero and not a negative whole number. Large values can overflow. |

- **Result:** An uncertain value. It has no unit.
- **Errors:** This function gives no cell error. At zero and at a negative whole number the result is NaN. A large input gives infinity.
- **Example:**

```text
=UNCERTAIN.GAMMA(y) | 1 +/- 0.0845568670197
```

- **Method:** The function of the best guess; the input uncertainty times the derivative.

### `FIT_LINE_WEIGHTED`

**In plain words:** Fits a straight line through points whose y values have known uncertainties. Use it for a calibration line.

- **Call:** `=UNCERTAIN.FIT_LINE_WEIGHTED(x, y, sy, [scaleByReducedChi2])`
- **Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| ``x`` | column of numbers | unit of x | The x values, finite. |
| ``y`` | column of numbers | unit of y | The y values, finite, one per x. |
| ``sy`` | column of numbers | unit of y | Uncertainty of each y, above 0. |
| ``scaleByReducedChi2`` | true or false, optional | none | False (default) keeps the covariance. True multiplies it by chi squared over the degrees of freedom. |

- **Result:** Result table: row 1 holds the fitted parameters; the next rows hold the covariance table; the last row holds chi squared, the degrees of freedom and the scale. Cells that a row does not need hold NaN. Parameters are intercept and slope.
- **Errors:** `#NUM!` when the input has the wrong size, a value that is not finite, a bad uncertainty, or a singular table: correct the data. `#VALUE!` for an internal status.
- **Example:**

```text
=UNCERTAIN.FIT_LINE_WEIGHTED(x,y,sy) | [[1.09,1.94,NaN],[0.007,-0.003,NaN],[-0.003,0.002,NaN],[8.2,2,1]]
```

- **Method:** Weighted least squares with weight 1 / sy squared, solved about the weighted mean of x.

### `FIT_LINE_YORK`

**In plain words:** Fits a straight line when both x and y have uncertainties. Pass an empty range for `rho` when the errors of a point are independent.

- **Call:** `=UNCERTAIN.FIT_LINE_YORK(x, y, sx, sy, rho, [scaleByReducedChi2])`
- **Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| ``x`` | column of numbers | unit of x | The x values, finite. |
| ``y`` | column of numbers | unit of y | The y values, finite, one per x. |
| ``sx`` | column of numbers | unit of x | Uncertainty of each x, 0 or more. |
| ``sy`` | column of numbers | unit of y | Uncertainty of each y, above 0. |
| ``rho`` | column of numbers or empty | none | Correlation of the errors of each point, above -1 and below 1. |
| ``scaleByReducedChi2`` | true or false, optional | none | False (default) keeps the covariance. True multiplies it by chi squared over the degrees of freedom. |

- **Result:** Result table: row 1 holds the fitted parameters; the next rows hold the covariance table; the last row holds chi squared, the degrees of freedom and the scale. Cells that a row does not need hold NaN.
- **Errors:** `#NUM!` when the input has the wrong size, a value that is not finite, a bad uncertainty, or a singular table: correct the data. `#VALUE!` for an internal status.
- **Example:**

```text
=UNCERTAIN.FIT_LINE_YORK(x,y,sx,sy,{}) | [[1.07997430042,1.94668379972,NaN],[0.0336013006946,-0.0144182374362,NaN],[-0.0144182374362,0.00961215829082,NaN],[1.71671427108,2,1]]
```

- **Method:** Iterates the slope of the effective-variance fit until it changes by less than 1e-14 relative.

### `FIT_POLYNOMIAL`

**In plain words:** Fits a polynomial of the degree you choose through points with y uncertainties.

- **Call:** `=UNCERTAIN.FIT_POLYNOMIAL(x, y, sy, degree, [scaleByReducedChi2])`
- **Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| ``x`` | column of numbers | unit of x | The x values, finite. |
| ``y`` | column of numbers | unit of y | The y values, finite, one per x. |
| ``sy`` | column of numbers | unit of y | Uncertainty of each y, above 0. |
| ``degree`` | whole number | none | Highest power of x. The data needs more points than this. |
| ``scaleByReducedChi2`` | true or false, optional | none | False (default) keeps the covariance. True multiplies it by chi squared over the degrees of freedom. |

- **Result:** Result table: row 1 holds the fitted parameters; the next rows hold the covariance table; the last row holds chi squared, the degrees of freedom and the scale. Cells that a row does not need hold NaN. The parameters run from the lowest power.
- **Errors:** `#NUM!` when the input has the wrong size, a value that is not finite, a bad uncertainty, or a singular table: correct the data. `#VALUE!` for an internal status.
- **Example:**

```text
=UNCERTAIN.FIT_POLYNOMIAL(x,y,sy,2) | [[1.04,2.09,-0.05],[0.0095,-0.0105,0.0025],[-0.0105,0.0245,-0.0075],[0.0025,-0.0075,0.0025],[7.2,1,1]]
```

- **Method:** Weighted normal equations solved by a Cholesky factorisation.

### `FIT_LINEAR_MODEL`

**In plain words:** Fits any model that is a sum of parameters times known basis functions.

- **Call:** `=UNCERTAIN.FIT_LINEAR_MODEL(design, y, sy, [scaleByReducedChi2])`
- **Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| ``design`` | table of numbers | none | One row per point, one column per parameter: the basis functions at that point. |
| ``y`` | column of numbers | unit of y | The y values, finite, one per x. |
| ``sy`` | column of numbers | unit of y | Uncertainty of each y, above 0. |
| ``scaleByReducedChi2`` | true or false, optional | none | False (default) keeps the covariance. True multiplies it by chi squared over the degrees of freedom. |

- **Result:** Result table: row 1 holds the fitted parameters; the next rows hold the covariance table; the last row holds chi squared, the degrees of freedom and the scale. Cells that a row does not need hold NaN.
- **Errors:** `#NUM!` when the input has the wrong size, a value that is not finite, a bad uncertainty, or a singular table: correct the data. `#VALUE!` for an internal status.
- **Example:**

```text
=UNCERTAIN.FIT_LINEAR_MODEL(design,y,sy) | [[1.09,1.94,NaN],[0.007,-0.003,NaN],[-0.003,0.002,NaN],[8.2,2,1]]
```

- **Method:** Weighted linear least squares by a Cholesky factorisation.

### `FIT_GLS`

**In plain words:** Fits a linear model when the errors of y are linked.

- **Call:** `=UNCERTAIN.FIT_GLS(design, y, covY, [scaleByReducedChi2])`
- **Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| ``design`` | table of numbers | none | One row per point, one column per parameter. |
| ``y`` | column of numbers | unit of y | The y values, finite, one per x. |
| ``covY`` | square table of numbers | unit of y squared | Covariance of y, n by n, symmetric, positive definite. |
| ``scaleByReducedChi2`` | true or false, optional | none | False (default) keeps the covariance. True multiplies it by chi squared over the degrees of freedom. |

- **Result:** Result table: row 1 holds the fitted parameters; the next rows hold the covariance table; the last row holds chi squared, the degrees of freedom and the scale. Cells that a row does not need hold NaN.
- **Errors:** `#NUM!` when the input has the wrong size, a value that is not finite, a bad uncertainty, or a singular table: correct the data. `#VALUE!` for an internal status.
- **Example:**

```text
=UNCERTAIN.FIT_GLS(design,y,covY) | [[1.09,1.94,NaN],[0.007,-0.003,NaN],[-0.003,0.002,NaN],[8.2,2,1]]
```

- **Method:** Generalised least squares: y and the design are whitened with the Cholesky factor of the covariance, then solved.

### `LINE_PREDICT`

**In plain words:** Gives y on a fitted straight line at one x, with its uncertainty.

- **Call:** `=UNCERTAIN.LINE_PREDICT(params, cov, x)`
- **Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| ``params`` | column of 2 numbers | unit of y and y per x | Intercept and slope. |
| ``cov`` | 2 by 2 table | product of those units | Covariance of the two parameters. |
| ``x`` | number | unit of x | Where to predict. |

- **Result:** One row: the predicted y and its standard deviation, in the unit of y.
- **Errors:** `#NUM!` when the input has the wrong size, a value that is not finite, a bad uncertainty, or a singular table: correct the data. `#VALUE!` for an internal status.
- **Example:**

```text
=UNCERTAIN.LINE_PREDICT(params,cov,1.5) | [[4,0.05]]
```

- **Method:** First-order propagation with the full covariance table.

### `FIT_PARAMETERS`

**In plain words:** Turns fit parameters and their covariance table into uncertain values that keep their links.

- **Call:** `=UNCERTAIN.FIT_PARAMETERS(params, cov)`
- **Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| ``params`` | column of numbers | own unit of each | Best-fit values. |
| ``cov`` | square table | product of the units | Covariance of the parameters, symmetric, positive semidefinite. |

- **Result:** A list of uncertain values, one for each parameter.
- **Errors:** `#NUM!` when the input has the wrong size, a value that is not finite, a bad uncertainty, or a singular table: correct the data. `#VALUE!` for an internal status.
- **Example:**

```text
=UNCERTAIN.FIT_PARAMETERS(params,cov) | 0.128387362203
```

- **Method:** A Cholesky factorisation of the covariance table, as in CORRELATED_VALUES. The example prints the sum of the standard deviations.

### `FIT_LINE_BCES`

**In plain words:** Fits a straight line when x and y have errors and the points may scatter more than the errors allow, with a BCES estimator.

- **Call:** `=UNCERTAIN.FIT_LINE_BCES(x, y, sx, sy, rho, [line])`
- **Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| ``x`` | column of numbers | unit of x | The x values, finite. |
| ``y`` | column of numbers | unit of y | The y values, finite, one per x. |
| ``sx`` | column of numbers | unit of x | Uncertainty of each x, 0 or more. |
| ``sy`` | column of numbers | unit of y | Uncertainty of each y, 0 or more. |
| ``rho`` | column of numbers or empty | none | Correlation of the errors of each point, above -1 and below 1. Pass `{}` for none. |
| ``line`` | text, optional | none | `y_on_x` (default), `x_on_y`, `bisector` or `orthogonal`. |

- **Result:** Result table: row 1 holds intercept and slope; the next two rows hold the covariance table; the last row is described below. Cells that a row does not need hold NaN. The last row is the mean of x, the mean of y and the estimate of the scatter variance (unit of y squared; it can be negative). At least 3 points.
- **Errors:** `#NUM!` when the input has the wrong size, a value that is not finite, a bad uncertainty or correlation, or too few points: correct the data. `#VALUE!` for an internal status.
- **Example:**

```text
=UNCERTAIN.FIT_LINE_BCES(x,y,sx,sy,{}) | [[0.206077981651,0.957568807339,NaN],[0.034599328654,-0.0100821975489,NaN],[-0.0100821975489,0.00734594189306,NaN],[2.5,2.6,0.161433486239]]
```

- **Method:** Moment estimators of Akritas and Bershady (1996); the variances are for many points.

### `LINE_CHI2`

**In plain words:** Gives the chi squared of a line you name, when the points scatter around it by `eps`.

- **Call:** `=UNCERTAIN.LINE_CHI2(x, y, sx, sy, rho, params, eps)`
- **Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| ``x`` | column of numbers | unit of x | The x values, finite. |
| ``y`` | column of numbers | unit of y | The y values, finite, one per x. |
| ``sx`` | column of numbers | unit of x | Uncertainty of each x, 0 or more. |
| ``sy`` | column of numbers | unit of y | Uncertainty of each y, above 0. |
| ``rho`` | column of numbers or empty | none | Correlation of the errors of each point, above -1 and below 1. Pass `{}` for none. |
| ``params`` | column of two numbers | intercept, slope | The line to test. |
| ``eps`` | number | unit of y | The intrinsic scatter, 0 or more. |

- **Result:** A number: chi squared, without a unit.
- **Errors:** `#NUM!` when the input has the wrong size, a value that is not finite, a bad uncertainty or correlation, or too few points: correct the data. `#VALUE!` for an internal status.
- **Example:**

```text
=UNCERTAIN.LINE_CHI2(x,y,sx,sy,{},params,0.3) | 11.8
```

- **Method:** Sums the squared residual divided by the variance of the residual, which adds `eps` squared to the y variance.

### `LINE_LN_LIKELIHOOD`

**In plain words:** Gives the natural logarithm of the likelihood of a line you name, when the points scatter around it by `eps`.

- **Call:** `=UNCERTAIN.LINE_LN_LIKELIHOOD(x, y, sx, sy, rho, params, eps)`
- **Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| ``x`` | column of numbers | unit of x | The x values, finite. |
| ``y`` | column of numbers | unit of y | The y values, finite, one per x. |
| ``sx`` | column of numbers | unit of x | Uncertainty of each x, 0 or more. |
| ``sy`` | column of numbers | unit of y | Uncertainty of each y, above 0. |
| ``rho`` | column of numbers or empty | none | Correlation of the errors of each point, above -1 and below 1. Pass `{}` for none. |
| ``params`` | column of two numbers | intercept, slope | The line to test. |
| ``eps`` | number | unit of y | The intrinsic scatter, 0 or more. |

- **Result:** A number: the log-likelihood, without a unit.
- **Errors:** `#NUM!` when the input has the wrong size, a value that is not finite, a bad uncertainty or correlation, or too few points: correct the data. `#VALUE!` for an internal status.
- **Example:**

```text
=UNCERTAIN.LINE_LN_LIKELIHOOD(x,y,sx,sy,{},params,0.3) | -4.50587592025
```

- **Method:** Minus one half of the sum of ln(2 pi V) plus residual squared over V.

### `FIT_LINE_SCATTER`

**In plain words:** Fits a straight line and finds the intrinsic scatter in y that gives a chi squared per degree of freedom of 1.

- **Call:** `=UNCERTAIN.FIT_LINE_SCATTER(x, y, sx, sy, rho, [targetChi2])`
- **Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| ``x`` | column of numbers | unit of x | The x values, finite. |
| ``y`` | column of numbers | unit of y | The y values, finite, one per x. |
| ``sx`` | column of numbers | unit of x | Uncertainty of each x, 0 or more. |
| ``sy`` | column of numbers | unit of y | Uncertainty of each y, above 0. |
| ``rho`` | column of numbers or empty | none | Correlation of the errors of each point, above -1 and below 1. Pass `{}` for none. |
| ``targetChi2`` | number, optional | none | The chi squared to reach, above 0. The default is the number of points minus 2. |

- **Result:** Result table: row 1 holds intercept and slope; the next two rows hold the covariance table; the last row is described below. Cells that a row does not need hold NaN. The last row is the scatter (unit of y; 0 when the errors explain the data), chi squared and the degrees of freedom. At least 3 points.
- **Errors:** `#NUM!` when the input has the wrong size, a value that is not finite, a bad uncertainty or correlation, or too few points: correct the data. `#VALUE!` for an internal status.
- **Example:**

```text
=UNCERTAIN.FIT_LINE_SCATTER(x,y,sx,sy,{}) | [[0.214285714286,0.954285714286,NaN],[0.14187755102,-0.038693877551,NaN],[-0.038693877551,0.0154775510204,NaN],[0.510741757503,4,4]]
```

- **Method:** Bisects the scatter variance with a York fit at each step (Tremaine et al. 2002).

### `FIT_LINE_SCATTER_ML`

**In plain words:** Fits a straight line and the intrinsic scatter in y together by maximum likelihood.

- **Call:** `=UNCERTAIN.FIT_LINE_SCATTER_ML(x, y, sx, sy, rho)`
- **Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| ``x`` | column of numbers | unit of x | The x values, finite. |
| ``y`` | column of numbers | unit of y | The y values, finite, one per x. |
| ``sx`` | column of numbers | unit of x | Uncertainty of each x, 0 or more. |
| ``sy`` | column of numbers | unit of y | Uncertainty of each y, above 0. |
| ``rho`` | column of numbers or empty | none | Correlation of the errors of each point, above -1 and below 1. Pass `{}` for none. |

- **Result:** Result table: row 1 holds intercept and slope; the next two rows hold the covariance table; the last row is described below. Cells that a row does not need hold NaN. The last row is the scatter, the scatter variance, the standard deviation of that variance (NaN when the scatter is 0) and the log-likelihood. At least 4 points.
- **Errors:** `#NUM!` when the input has the wrong size, a value that is not finite, a bad uncertainty or correlation, or too few points: correct the data. `#VALUE!` for an internal status.
- **Example:**

```text
=UNCERTAIN.FIT_LINE_SCATTER_ML(x,y,sx,sy,{}) | [[0.214285714286,0.954285714286,NaN,NaN],[0.0945850340136,-0.0257959183673,NaN,NaN],[-0.0257959183673,0.0103183673469,NaN,NaN],[0.413002940149,0.170571428571,0.104252962894,-3.37874463924]]
```

- **Method:** Fisher scoring from the fit at reduced chi squared 1; the covariance is the inverse information matrix.

### `FIT_LINE_BAYES`

**In plain words:** Fits a straight line from the posterior, with errors in x and y, intrinsic scatter and upper limits in y.

- **Call:** `=UNCERTAIN.FIT_LINE_BAYES(x, y, sx, sy, rho, upperLimit, [samples], [seed])`
- **Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| ``x`` | column of numbers | unit of x | The x values, finite. |
| ``y`` | column of numbers | unit of y | The y values, finite, one per x. |
| ``sx`` | column of numbers | unit of x | Uncertainty of each x, 0 or more. |
| ``sy`` | column of numbers | unit of y | Uncertainty of each y, 0 or more. |
| ``rho`` | column of numbers or empty | none | Correlation of the errors of each point, above -1 and below 1. Pass `{}` for none. |
| ``upperLimit`` | column of numbers or empty | none | 1 or TRUE marks the y of a point as an upper limit. Pass `{}` for none. |
| ``samples`` | whole number, optional | none | Samples to keep, 2 or more. The default is 20000. |
| ``seed`` | whole number, optional | none | Starts the random generator. The default is 0. |

- **Result:** Result table: row 1 holds intercept and slope; the next two rows hold the covariance table; the last row is described below. Cells that a row does not need hold NaN. Row 1 holds the mean intercept and slope. The last row is the mean and the standard deviation of the scatter and the number of samples. At least 5 points without an upper limit.
- **Errors:** `#NUM!` when the input has the wrong size, a value that is not finite, a bad uncertainty or correlation, or too few points: correct the data. `#VALUE!` for an internal status.
- **Example:**

```text
=UNCERTAIN.FIT_LINE_BAYES(x,y,sx,sy,{},{},400,7) | [[0.360044272436,0.913144081315,NaN],[1.35835128715,-0.430056851493,NaN],[-0.430056851493,0.203394511696,NaN],[1.3638003981,1.23280060289,400]]
```

- **Method:** A Gibbs sampler (Kelly 2007). Compare the results of more than one seed.

## Errors

The add-in maps each `UncertainError` to a cell error. The hover message says `Input/value: <status name>`.

| Status | Excel cell | Cause and what to correct |
|---|---|---|
| `INVALID_STD_DEV` (1) | `#NUM!` | A standard deviation is negative or NaN. Use zero or more. |
| `DIMENSION_MISMATCH` (2) | `#NUM!` | The covariance table and the list of nominals differ in size. Make the table n by n. |
| `NON_FINITE_COVARIANCE` (3) | `#NUM!` | A covariance entry is not finite. Replace it with a finite number. |
| `NOT_SYMMETRIC` (4) | `#NUM!` | The covariance table is not symmetric. Make entry (i, j) equal entry (j, i). |
| `NULL_POINTER` (5) | `#NUM!` | A null boundary pointer or a failed allocation. Reload the add-in. |
| `NOT_POSITIVE_SEMIDEFINITE` (8) | `#NUM!` | The covariance table is indefinite. Use a valid covariance table. |
| `NOT_AN_INPUT` (10) | `#NUM!` | The operation needs an original input. |
| Other statuses, such as `UNKNOWN_ERROR` (7) and `VAR_ID_EXHAUSTED` (9) | `#VALUE!` | Internal or unclassified status. |

No status gives `#N/A`. `OK` (0) returns normally. A Rust panic traps instead of returning `PANIC` (6). Reload the add-in after a trap. Other JavaScript exceptions pass through unchanged. A good result can be NaN or infinity. It is not changed to `#NUM!`.

The XLL maps errors in its own way. See [Excel XLL](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/excel-xll.md#errors).

## Number types

- Double precision (`f64`) only. There is no single precision form in Excel.
- The Office add-in uses objects that it owns. Free every input and every result, including each correlated input.
- The XLL uses ranges of numbers (affine ranges). See [Excel XLL](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/excel-xll.md#functions).
- The callback function `monteCarlo`, the host callback and the `libm` helpers of the wrapper have no Excel form.

Not in this language: add_batch, batch_kernel, covariance_batch, div_batch, monte_carlo, mul_batch, sub_batch, variance_batch

## Accuracy

The library was compared with two independent references. The test covers the double precision `Uncertain` value, which the add-in calls:

- the Python package `uncertainties` 3.2.4, and
- the Python package mpmath 1.3.0, with derivatives at 50 decimal digits.

Each reference has 2,048 arithmetic cases and 2,494 math cases. The largest relative error against `uncertainties` is `2.12e-15` (arithmetic) and `9.53e-11` (math). Against mpmath it is `3.16e-15` and `9.42e-14`. These are test results. They are not bounds for each input. See the [validation report](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/validation-report.json).

The Excel tests also replay the native results through the add-in code and compare each bit.

## Release notes

Newest first. Only changes that an Excel user can see are listed.

- **Unreleased:** The WebAssembly module and the JavaScript wrapper that the Office add-in uses were added. The add-in is in this repository only.
- **0.1.1 (2026-12-08):** The Rust crate `ricemath-uncertain` is on crates.io.
- **0.1.0 (2026-12-08):** The first release of the Rust crate. It has the covariance, correlation and special functions that the add-in uses.

The Excel add-in has no release of its own. See the full [CHANGELOG](https://github.com/ricemath/ricemath-uncertain/blob/main/CHANGELOG.md).

## Help

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-uncertain/issues).

## Technical notes

For maintainers. The [XLL page](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/excel-xll.md) holds the notes of the native add-in.

### Status

Nothing is in a package registry: this Office.js add-in is private; the native XLL chain follows. Tests use wasm without Excel.

### How it works

`excel/manifest.xml` declares the namespace, resources and long-lived shared runtime page `excel/src/functions.html`.
The page loads Office.js from Microsoft's CDN and `register.js`. After `Office.onReady`, registration fetches the
adjacent wasm, calls `setEngine`, installs the Office error factory and associates all seven ids.

`node excel/tools/addin.mjs functions-json` generates `functions.json` from the `@customfunction` JSDoc and TypeScript
signatures in `excel/src/`; `functions-json --check` detects stale metadata. Do not edit generated metadata by hand.
Dispatch uses `wasm/js/uncertain.js` and the C ABI in `wasm/` and `capi/` to call Rust; transcendental math uses `libm`.
The Excel layer adds no formulas or runtime dependency package. The build emits JavaScript, metadata, manifest,
wrapper and, when available, wasm in the manifest's directory layout.

### Build and sideload

Owner steps; these are not run by the gate as a sideload. With the Rust wasm target and host tools installed:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release --target wasm32-unknown-unknown -p ricemath-uncertain-wasm
node excel/tools/addin.mjs build target/excel/dist
```

The build searches `target/wasm/`, then release and debug target directories. Before sideload, verify the intended
binary exists at `target/excel/dist/excel/src/ricemath_uncertain_wasm.wasm`; missing binaries produce a skip message.

1. Serve `target/excel/dist` over HTTPS on `localhost:3000`, with a certificate trusted by Excel.
2. Manifest URLs are placeholders at `https://localhost:3000/`; preserve their paths and update all URLs for another host.
3. In Excel, use Insert > Add-ins > Upload My Add-in; select `target/excel/dist/excel/manifest.xml`.
   The host needs CustomFunctionsRuntime 1.1 and SharedRuntime 1.1. Check runtime resources over HTTPS first.
4. The online `office-addin-manifest validate target/excel/dist/excel/manifest.xml` is an owner check, never a gate step.

### Lint and tests

Install development tools in the host prefix:

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
export PATH="$HOME/.local/share/ricemath-js-tools/node_modules/.bin:$PATH"
```

`RICEMATH_JS_TOOLS` selects another tools prefix. The gate never runs `npm install`.
Run `nice -n 10 tools/gate.sh` from the repository root.

The Excel steps are:

1. `functions-json --check`: committed metadata equals the JSDoc.
2. `tsc --strict --noEmit`: source and, with Node types installed, test types.
3. `eslint` with typescript-eslint strict rules and zero warnings, then `prettier --check excel`.
   Suppressions are checked even without optional tools; use only `// eslint-disable-next-line <rule> -- <reason>`.
4. `check-manifest`: local XML, GUID, version, namespace and resource paths; separate from online validation.
5. All `excel/tests/*.test.ts` under Node over wasm: dispatch, errors, oracle replay, metadata, manifest, build and docs.
   `RICEMATH_UNCERTAIN_WASM` names the binary; `RICEMATH_UNCERTAIN_RESULTS` names native replay results.
6. `node excel/tools/addin.mjs build target/excel/dist`.

Inspect optional-tool `SKIPPED` messages for coverage. Success exits zero and ends with `GATE GREEN`.
Run just the document tests after building wasm:

```sh
RICEMATH_UNCERTAIN_WASM="$PWD/target/wasm32-unknown-unknown/release/ricemath_uncertain_wasm.wasm" node --experimental-strip-types --test excel/tests/docs.test.ts
```

### `WEIGHTED_MEAN`

**In plain words:** Returns the inverse-variance weighted mean of measurements.

- **Call:** `=UNCERTAIN.WEIGHTED_MEAN(values, u)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | number range | see meaning | Measured values, finite numbers in one unit. | see meaning |
| `u` | number range | see meaning | Standard uncertainty of each value, above 0, in the unit of the values. Same count as values. | see meaning |

- **Errors:** An input that the function cannot use gives `#NUM!`. The hover message names the cause.
- **Method:** The function of the best guess; the input uncertainty times the derivative. The C function has the same name with the prefix `rm_uncertain_`.

### `WEIGHTED_MEAN_SCALED`

**In plain words:** Returns the weighted mean with the external uncertainty scaled up only when the Birge ratio is above 1.

- **Call:** `=UNCERTAIN.WEIGHTED_MEAN_SCALED(values, u)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | number range | see meaning | Measured values, finite numbers in one unit. | see meaning |
| `u` | number range | see meaning | Standard uncertainty of each value, above 0, in the unit of the values. Same count as values. | see meaning |

- **Errors:** An input that the function cannot use gives `#NUM!`. The hover message names the cause.
- **Method:** The function of the best guess; the input uncertainty times the derivative. The C function has the same name with the prefix `rm_uncertain_`.

### `WEIGHTED_MEAN_CORRELATED`

**In plain words:** Returns the weighted mean of measurements that have correlated errors.

- **Call:** `=UNCERTAIN.WEIGHTED_MEAN_CORRELATED(values, covariance)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | number range | see meaning | Measured values, finite numbers in one unit. | see meaning |
| `covariance` | number range | see meaning | Square covariance matrix of the values, symmetric, in the square of the unit of the values. | see meaning |

- **Errors:** An input that the function cannot use gives `#NUM!`. The hover message names the cause.
- **Method:** The function of the best guess; the input uncertainty times the derivative. The C function has the same name with the prefix `rm_uncertain_`.

### `WEIGHTS_OF_MEAN`

**In plain words:** Returns the weight of each value in the plain weighted mean.

- **Call:** `=UNCERTAIN.WEIGHTS_OF_MEAN(u)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | number range | see meaning | Standard uncertainty of each value, above 0. | see meaning |

- **Errors:** An input that the function cannot use gives `#NUM!`. The hover message names the cause.
- **Method:** The function of the best guess; the input uncertainty times the derivative. The C function has the same name with the prefix `rm_uncertain_`.

### `AGREES_WITHIN`

**In plain words:** Tests whether two measurements agree within k standard deviations of their difference.

- **Call:** `=UNCERTAIN.AGREES_WITHIN(a, uA, b, uB, correlation, k)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | number | see meaning | First value, a finite number. | see meaning |
| `uA` | number | see meaning | Standard uncertainty of a, 0 or more. | see meaning |
| `b` | number | see meaning | Second value, a finite number in the unit of a. | see meaning |
| `uB` | number | see meaning | Standard uncertainty of b, 0 or more. | see meaning |
| `correlation` | number | see meaning | Correlation of the errors of a and b, from -1 to 1. | see meaning |
| `k` | number | see meaning | Number of standard deviations, 0 or more. | see meaning |

- **Errors:** An input that the function cannot use gives `#NUM!`. The hover message names the cause.
- **Method:** The function of the best guess; the input uncertainty times the derivative. The C function has the same name with the prefix `rm_uncertain_`.

### `RATIO_INTERVAL`

**In plain words:** Returns the interval of every ratio a / b that agrees with the data, also when b may be near 0.

- **Call:** `=UNCERTAIN.RATIO_INTERVAL(a, uA, b, uB, correlation, k)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | number | see meaning | Numerator, a finite number. | see meaning |
| `uA` | number | see meaning | Standard uncertainty of a, 0 or more. | see meaning |
| `b` | number | see meaning | Denominator, a finite number. It must not be 0 when uB is 0. | see meaning |
| `uB` | number | see meaning | Standard uncertainty of b, 0 or more. | see meaning |
| `correlation` | number | see meaning | Correlation of the errors of a and b, from -1 to 1. | see meaning |
| `k` | number | see meaning | Number of standard deviations, above 0. Use 1.96 for about 95 percent. | see meaning |

- **Result:** One row of five cells: the kind (`Bounded`, `Outside`, `AtMost`, `AtLeast` or `Unlimited`), lower, upper, at most, at least. Read the kind first. A limit that does not exist for the kind is empty text in Excel (the C library gives NaN); it is not a number. `Bounded` fills lower and upper. `Outside` fills at most and at least (every ratio up to at most or from at least), so it never looks like a bounded range. `Unlimited` fills no limit.
- **Errors:** An input that the function cannot use gives `#NUM!`. The hover message names the cause, for example `zero_denominator`.
- **Method:** The interval of Fieller; the same call as `ratio_interval` of the C library and Rust.
- **Fractions:** Excel has no standard fraction type, so a fraction is the division of two exact numbers.

### `RATIO_INTERVAL_OF`

**In plain words:** Returns the ratio interval of two uncertain values; their shared inputs set the correlation.

- **Call:** `=UNCERTAIN.RATIO_INTERVAL_OF(a, b, k)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | uncertain value | see meaning | Numerator as an uncertain value. | see meaning |
| `b` | uncertain value | see meaning | Denominator as an uncertain value in any unit. | see meaning |
| `k` | number | see meaning | Number of standard deviations, above 0. Use 1.96 for about 95 percent. | see meaning |

- **Result:** The same row as `RATIO_INTERVAL`.
- **Errors:** An input that the function cannot use gives `#NUM!`.
- **Method:** As `RATIO_INTERVAL`, with the correlation from the shared inputs of `a` and `b`.

### `WEIGHTED_MEAN_OF`

**In plain words:** Returns the weighted mean of uncertain values and keeps their shared sources.

- **Call:** `=UNCERTAIN.WEIGHTED_MEAN_OF(values)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | uncertain value range | see meaning | Uncertain values in one unit. The list must not be empty. | see meaning |

- **Errors:** An input that the function cannot use gives `#NUM!`. The hover message names the cause.
- **Method:** The function of the best guess; the input uncertainty times the derivative. The C function has the same name with the prefix `rm_uncertain_`.

### `ABS`

**In plain words:** Returns the absolute value with first-order uncertainty propagation.

- **Call:** `=UNCERTAIN.ABS(value)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `value` | uncertain value | see meaning | Any finite value. The derivative at 0 is 0 by the C rule. | see meaning |

- **Errors:** An input that the function cannot use gives `#NUM!`. The hover message names the cause.
- **Method:** The function of the best guess; the input uncertainty times the derivative. The C function has the same name with the prefix `rm_uncertain_`.

### `NEG`

**In plain words:** Returns the negation with first-order uncertainty propagation.

- **Call:** `=UNCERTAIN.NEG(value)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `value` | uncertain value | see meaning | Any uncertain value, in its unit. | see meaning |

- **Errors:** An input that the function cannot use gives `#NUM!`. The hover message names the cause.
- **Method:** The function of the best guess; the input uncertainty times the derivative. The C function has the same name with the prefix `rm_uncertain_`.

### `SQRT`

**In plain words:** Returns the square root with first-order uncertainty propagation.

- **Call:** `=UNCERTAIN.SQRT(value)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `value` | uncertain value | see meaning | Uncertain value, 0 or more. Below 0 the result is NaN. | see meaning |

- **Errors:** An input that the function cannot use gives `#NUM!`. The hover message names the cause.
- **Method:** The function of the best guess; the input uncertainty times the derivative. The C function has the same name with the prefix `rm_uncertain_`.

### `CBRT`

**In plain words:** Returns the cube root with first-order uncertainty propagation.

- **Call:** `=UNCERTAIN.CBRT(value)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `value` | uncertain value | see meaning | Uncertain value, any sign. | see meaning |

- **Errors:** An input that the function cannot use gives `#NUM!`. The hover message names the cause.
- **Method:** The function of the best guess; the input uncertainty times the derivative. The C function has the same name with the prefix `rm_uncertain_`.

### `EXP2`

**In plain words:** Returns the base-2 exponential with first-order uncertainty propagation.

- **Call:** `=UNCERTAIN.EXP2(value)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `value` | uncertain value | see meaning | Dimensionless uncertain value. | see meaning |

- **Errors:** An input that the function cannot use gives `#NUM!`. The hover message names the cause.
- **Method:** The function of the best guess; the input uncertainty times the derivative. The C function has the same name with the prefix `rm_uncertain_`.

### `EXP_M1`

**In plain words:** Returns the exponential minus 1 with first-order uncertainty propagation.

- **Call:** `=UNCERTAIN.EXP_M1(value)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `value` | uncertain value | see meaning | Dimensionless uncertain value. | see meaning |

- **Errors:** An input that the function cannot use gives `#NUM!`. The hover message names the cause.
- **Method:** The function of the best guess; the input uncertainty times the derivative. The C function has the same name with the prefix `rm_uncertain_`.

### `LN_1P`

**In plain words:** Returns the natural logarithm of 1 plus the value with first-order uncertainty propagation.

- **Call:** `=UNCERTAIN.LN_1P(value)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `value` | uncertain value | see meaning | Dimensionless uncertain value above -1. | see meaning |

- **Errors:** An input that the function cannot use gives `#NUM!`. The hover message names the cause.
- **Method:** The function of the best guess; the input uncertainty times the derivative. The C function has the same name with the prefix `rm_uncertain_`.

### `LOG10`

**In plain words:** Returns the base-10 logarithm with first-order uncertainty propagation.

- **Call:** `=UNCERTAIN.LOG10(value)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `value` | uncertain value | see meaning | Dimensionless uncertain value above 0. | see meaning |

- **Errors:** An input that the function cannot use gives `#NUM!`. The hover message names the cause.
- **Method:** The function of the best guess; the input uncertainty times the derivative. The C function has the same name with the prefix `rm_uncertain_`.

### `LOG2`

**In plain words:** Returns the base-2 logarithm with first-order uncertainty propagation.

- **Call:** `=UNCERTAIN.LOG2(value)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `value` | uncertain value | see meaning | Dimensionless uncertain value above 0. | see meaning |

- **Errors:** An input that the function cannot use gives `#NUM!`. The hover message names the cause.
- **Method:** The function of the best guess; the input uncertainty times the derivative. The C function has the same name with the prefix `rm_uncertain_`.

### `COS`

**In plain words:** Returns the cosine with first-order uncertainty propagation.

- **Call:** `=UNCERTAIN.COS(value)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `value` | uncertain value | see meaning | Angle in radians, as an uncertain value. | see meaning |

- **Errors:** An input that the function cannot use gives `#NUM!`. The hover message names the cause.
- **Method:** The function of the best guess; the input uncertainty times the derivative. The C function has the same name with the prefix `rm_uncertain_`.

### `ACOS`

**In plain words:** Returns the arc cosine with first-order uncertainty propagation.

- **Call:** `=UNCERTAIN.ACOS(value)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `value` | uncertain value | see meaning | Dimensionless uncertain value from -1 to 1. | see meaning |

- **Errors:** An input that the function cannot use gives `#NUM!`. The hover message names the cause.
- **Method:** The function of the best guess; the input uncertainty times the derivative. The C function has the same name with the prefix `rm_uncertain_`.

### `ASIN`

**In plain words:** Returns the arc sine with first-order uncertainty propagation.

- **Call:** `=UNCERTAIN.ASIN(value)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `value` | uncertain value | see meaning | Dimensionless uncertain value from -1 to 1. | see meaning |

- **Errors:** An input that the function cannot use gives `#NUM!`. The hover message names the cause.
- **Method:** The function of the best guess; the input uncertainty times the derivative. The C function has the same name with the prefix `rm_uncertain_`.

### `ATAN`

**In plain words:** Returns the arc tangent with first-order uncertainty propagation.

- **Call:** `=UNCERTAIN.ATAN(value)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `value` | uncertain value | see meaning | Dimensionless uncertain value, any finite number. | see meaning |

- **Errors:** An input that the function cannot use gives `#NUM!`. The hover message names the cause.
- **Method:** The function of the best guess; the input uncertainty times the derivative. The C function has the same name with the prefix `rm_uncertain_`.

### `SINH`

**In plain words:** Returns the hyperbolic sine with first-order uncertainty propagation.

- **Call:** `=UNCERTAIN.SINH(value)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `value` | uncertain value | see meaning | Dimensionless uncertain value. | see meaning |

- **Errors:** An input that the function cannot use gives `#NUM!`. The hover message names the cause.
- **Method:** The function of the best guess; the input uncertainty times the derivative. The C function has the same name with the prefix `rm_uncertain_`.

### `COSH`

**In plain words:** Returns the hyperbolic cosine with first-order uncertainty propagation.

- **Call:** `=UNCERTAIN.COSH(value)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `value` | uncertain value | see meaning | Dimensionless uncertain value. | see meaning |

- **Errors:** An input that the function cannot use gives `#NUM!`. The hover message names the cause.
- **Method:** The function of the best guess; the input uncertainty times the derivative. The C function has the same name with the prefix `rm_uncertain_`.

### `TANH`

**In plain words:** Returns the hyperbolic tangent with first-order uncertainty propagation.

- **Call:** `=UNCERTAIN.TANH(value)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `value` | uncertain value | see meaning | Dimensionless uncertain value. | see meaning |

- **Errors:** An input that the function cannot use gives `#NUM!`. The hover message names the cause.
- **Method:** The function of the best guess; the input uncertainty times the derivative. The C function has the same name with the prefix `rm_uncertain_`.

### `ASINH`

**In plain words:** Returns the inverse hyperbolic sine with first-order uncertainty propagation.

- **Call:** `=UNCERTAIN.ASINH(value)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `value` | uncertain value | see meaning | Dimensionless uncertain value. | see meaning |

- **Errors:** An input that the function cannot use gives `#NUM!`. The hover message names the cause.
- **Method:** The function of the best guess; the input uncertainty times the derivative. The C function has the same name with the prefix `rm_uncertain_`.

### `ACOSH`

**In plain words:** Returns the inverse hyperbolic cosine with first-order uncertainty propagation.

- **Call:** `=UNCERTAIN.ACOSH(value)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `value` | uncertain value | see meaning | Dimensionless uncertain value, 1 or more. | see meaning |

- **Errors:** An input that the function cannot use gives `#NUM!`. The hover message names the cause.
- **Method:** The function of the best guess; the input uncertainty times the derivative. The C function has the same name with the prefix `rm_uncertain_`.

### `ATANH`

**In plain words:** Returns the inverse hyperbolic tangent with first-order uncertainty propagation.

- **Call:** `=UNCERTAIN.ATANH(value)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `value` | uncertain value | see meaning | Dimensionless uncertain value above -1 and below 1. | see meaning |

- **Errors:** An input that the function cannot use gives `#NUM!`. The hover message names the cause.
- **Method:** The function of the best guess; the input uncertainty times the derivative. The C function has the same name with the prefix `rm_uncertain_`.

### `SUB`

**In plain words:** Returns the difference (a minus b) with first-order uncertainty propagation.

- **Call:** `=UNCERTAIN.SUB(a, b)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | uncertain value | see meaning | First uncertain value. | see meaning |
| `b` | uncertain value | see meaning | Second uncertain value, in the same unit as a. | see meaning |

- **Errors:** An input that the function cannot use gives `#NUM!`. The hover message names the cause.
- **Method:** The function of the best guess; the input uncertainty times the derivative. The C function has the same name with the prefix `rm_uncertain_`.

### `DIV`

**In plain words:** Returns the quotient (a divided by b) with first-order uncertainty propagation.

- **Call:** `=UNCERTAIN.DIV(a, b)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | uncertain value | see meaning | Numerator, an uncertain value. | see meaning |
| `b` | uncertain value | see meaning | Denominator, an uncertain value. Zero gives an infinite or NaN result. | see meaning |

- **Errors:** An input that the function cannot use gives `#NUM!`. The hover message names the cause.
- **Method:** The function of the best guess; the input uncertainty times the derivative. The C function has the same name with the prefix `rm_uncertain_`.

### `ATAN2`

**In plain words:** Returns the two-argument arc tangent (atan2(a, b)) with first-order uncertainty propagation.

- **Call:** `=UNCERTAIN.ATAN2(a, b)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | uncertain value | see meaning | Y coordinate, an uncertain value. | see meaning |
| `b` | uncertain value | see meaning | X coordinate, an uncertain value, in the same unit as a. | see meaning |

- **Errors:** An input that the function cannot use gives `#NUM!`. The hover message names the cause.
- **Method:** The function of the best guess; the input uncertainty times the derivative. The C function has the same name with the prefix `rm_uncertain_`.

### `HYPOT`

**In plain words:** Returns the Euclidean norm (sqrt(a^2 + b^2)) with first-order uncertainty propagation.

- **Call:** `=UNCERTAIN.HYPOT(a, b)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | uncertain value | see meaning | First uncertain value. | see meaning |
| `b` | uncertain value | see meaning | Second uncertain value, in the same unit as a. | see meaning |

- **Errors:** An input that the function cannot use gives `#NUM!`. The hover message names the cause.
- **Method:** The function of the best guess; the input uncertainty times the derivative. The C function has the same name with the prefix `rm_uncertain_`.

### `POWF`

**In plain words:** Raises an uncertain value to a power that is a plain number.

- **Call:** `=UNCERTAIN.POWF(value, exponent)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `value` | uncertain value | see meaning | Uncertain base. A negative base needs an integer exponent, else the result is NaN. | see meaning |
| `exponent` | number | see meaning | Exponent, a finite number without uncertainty. | see meaning |

- **Errors:** An input that the function cannot use gives `#NUM!`. The hover message names the cause.
- **Method:** The function of the best guess; the input uncertainty times the derivative. The C function has the same name with the prefix `rm_uncertain_`.

### `POWI`

**In plain words:** Raises an uncertain value to an integer power.

- **Call:** `=UNCERTAIN.POWI(value, exponent)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `value` | uncertain value | see meaning | Uncertain base, any finite value. | see meaning |
| `exponent` | number | see meaning | Whole number from -2147483648 to 2147483647. Other numbers give an error. | see meaning |

- **Errors:** An input that the function cannot use gives `#NUM!`. The hover message names the cause.
- **Method:** The function of the best guess; the input uncertainty times the derivative. The C function has the same name with the prefix `rm_uncertain_`.

### `EXP`

**In plain words:** Returns the exponential with first-order uncertainty propagation.

- **Call:** `=UNCERTAIN.EXP(value)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `value` | uncertain value | see meaning | Dimensionless uncertain value. | see meaning |

- **Errors:** An input that the function cannot use gives `#NUM!`. The hover message names the cause.
- **Method:** The function of the best guess; the input uncertainty times the derivative. The C function has the same name with the prefix `rm_uncertain_`.

### `LN`

**In plain words:** Returns the natural logarithm with first-order uncertainty propagation.

- **Call:** `=UNCERTAIN.LN(value)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `value` | uncertain value | see meaning | Dimensionless uncertain value above 0. | see meaning |

- **Errors:** An input that the function cannot use gives `#NUM!`. The hover message names the cause.
- **Method:** The function of the best guess; the input uncertainty times the derivative. The C function has the same name with the prefix `rm_uncertain_`.

### `SIN`

**In plain words:** Returns the sine with first-order uncertainty propagation.

- **Call:** `=UNCERTAIN.SIN(value)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `value` | uncertain value | see meaning | Angle in radians, as an uncertain value. | see meaning |

- **Errors:** An input that the function cannot use gives `#NUM!`. The hover message names the cause.
- **Method:** The function of the best guess; the input uncertainty times the derivative. The C function has the same name with the prefix `rm_uncertain_`.

### `TAN`

**In plain words:** Returns the tangent with first-order uncertainty propagation.

- **Call:** `=UNCERTAIN.TAN(value)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `value` | uncertain value | see meaning | Angle in radians, as an uncertain value. | see meaning |

- **Errors:** An input that the function cannot use gives `#NUM!`. The hover message names the cause.
- **Method:** The function of the best guess; the input uncertainty times the derivative. The C function has the same name with the prefix `rm_uncertain_`.

### `ADD`

**In plain words:** Returns the sum (a plus b) with first-order uncertainty propagation.

- **Call:** `=UNCERTAIN.ADD(a, b)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | uncertain value | see meaning | First uncertain value. | see meaning |
| `b` | uncertain value | see meaning | Second uncertain value, in the same unit as a. | see meaning |

- **Errors:** An input that the function cannot use gives `#NUM!`. The hover message names the cause.
- **Method:** The function of the best guess; the input uncertainty times the derivative. The C function has the same name with the prefix `rm_uncertain_`.

### `MUL`

**In plain words:** Returns the product (a times b) with first-order uncertainty propagation.

- **Call:** `=UNCERTAIN.MUL(a, b)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | uncertain value | see meaning | First uncertain value. | see meaning |
| `b` | uncertain value | see meaning | Second uncertain value. | see meaning |

- **Errors:** An input that the function cannot use gives `#NUM!`. The hover message names the cause.
- **Method:** The function of the best guess; the input uncertainty times the derivative. The C function has the same name with the prefix `rm_uncertain_`.

### `POW`

**In plain words:** Returns the power (a to the power b) with first-order uncertainty propagation.

- **Call:** `=UNCERTAIN.POW(a, b)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | uncertain value | see meaning | Uncertain base. | see meaning |
| `b` | uncertain value | see meaning | Uncertain exponent, dimensionless. | see meaning |

- **Errors:** An input that the function cannot use gives `#NUM!`. The hover message names the cause.
- **Method:** The function of the best guess; the input uncertainty times the derivative. The C function has the same name with the prefix `rm_uncertain_`.

### `LOG`

**In plain words:** Returns the logarithm of an uncertain value to a base that is a plain number.

- **Call:** `=UNCERTAIN.LOG(value, base)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `value` | uncertain value | see meaning | Uncertain value above 0. | see meaning |
| `base` | number | see meaning | Base of the logarithm, a number above 0 and not equal to 1. | see meaning |

- **Errors:** An input that the function cannot use gives `#NUM!`. The hover message names the cause.
- **Method:** The function of the best guess; the input uncertainty times the derivative. The C function has the same name with the prefix `rm_uncertain_`.

### `NOMINAL`

**In plain words:** Returns the nominal value.

- **Call:** `=UNCERTAIN.NOMINAL(value)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `value` | uncertain value | see meaning | Uncertain value. | see meaning |

- **Errors:** An input that the function cannot use gives `#NUM!`. The hover message names the cause.
- **Method:** The function of the best guess; the input uncertainty times the derivative. The C function has the same name with the prefix `rm_uncertain_`.

### `STD_DEV`

**In plain words:** Returns the standard deviation.

- **Call:** `=UNCERTAIN.STD_DEV(value)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `value` | uncertain value | see meaning | Uncertain value. | see meaning |

- **Errors:** An input that the function cannot use gives `#NUM!`. The hover message names the cause.
- **Method:** The function of the best guess; the input uncertainty times the derivative. The C function has the same name with the prefix `rm_uncertain_`.

### `VARIANCE`

**In plain words:** Returns the variance.

- **Call:** `=UNCERTAIN.VARIANCE(value)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `value` | uncertain value | see meaning | Uncertain value. | see meaning |

- **Errors:** An input that the function cannot use gives `#NUM!`. The hover message names the cause.
- **Method:** The function of the best guess; the input uncertainty times the derivative. The C function has the same name with the prefix `rm_uncertain_`.

### `DERIVATIVE`

**In plain words:** Returns the derivative of a value with respect to one independent input.

- **Call:** `=UNCERTAIN.DERIVATIVE(value, input)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `value` | uncertain value | see meaning | Uncertain value. | see meaning |
| `input` | uncertain value | see meaning | One independent input, made by CORRELATED_VALUES. A value that depends on more inputs gives an error. | see meaning |

- **Errors:** An input that the function cannot use gives `#NUM!`. The hover message names the cause.
- **Method:** The function of the best guess; the input uncertainty times the derivative. The C function has the same name with the prefix `rm_uncertain_`.

### `VERSION`

**In plain words:** Returns the version of the library.

- **Call:** `=UNCERTAIN.VERSION()`
- **Inputs:** none.
- **Errors:** An input that the function cannot use gives `#NUM!`. The hover message names the cause.
- **Method:** The function of the best guess; the input uncertainty times the derivative. The C function has the same name with the prefix `rm_uncertain_`.

### Functions that Excel does not offer

The table of the C header has more names than the add-in has custom functions. These names have no custom function, each for a reason:

- `new`, `exact`, `free`, `clone`: use `CORRELATED_VALUES` to make a value. A plain number is a value without uncertainty. The add-in owns the memory of each value.
- `status_name`: the Excel error message carries the status name.
- `monte_carlo`: it takes a callback, and a custom function cannot take one.
- `fit_work_len_normal`, `fit_work_len_gls`, `combine_work_len`, `line_bayes_work_len`: the add-in owns the work memory.
- `line_scatter_at_chi2`: use the option `targetChi2` of `FIT_LINE_SCATTER`.
- `format`, `format_f32`, `parse`: the JavaScript package has no text functions; Excel formats and reads numbers itself.

### Example run

The example loads its first argument and calls `setEngine`. Dimensionless correlated inputs `x` and `y` have
nominals 1 and 2, deviations 0.1 and 0.2, and covariance 0.01. Five formulas exercise covariance/correlation and
special functions. Uncertain results show nominal +/- deviation, rendered by Node rather than an Excel serializer.
Numbers use `String(Number(value.toPrecision(12)))`: up to twelve significant digits, without padding zeros.
The last rows show error cells and hover messages: a negative covariance diagonal produces `#NUM!`;
injecting `UNKNOWN_ERROR` through the mapper demonstrates `#VALUE!`, without a registered worksheet formula.

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm32-unknown-unknown/release/ricemath_uncertain_wasm.wasm
```

`excel/tests/docs.test.ts` checks output with document line diagnostics and verifies the source block below.

<!-- expected output of excel/examples/example.ts -->

```text
Formula | Value (nominal +/- standard deviation for uncertain results)
=UNCERTAIN.COVARIANCE(x,y) | 0.01
=UNCERTAIN.CORRELATION(x,y) | 0.5
=UNCERTAIN.ERF(x) | 0.84270079295 +/- 0.0415107497421
=UNCERTAIN.ERFC(x) | 0.15729920705 +/- 0.0415107497421
=UNCERTAIN.GAMMA(y) | 1 +/- 0.0845568670197
=UNCERTAIN.COVARIANCE_MATRIX({x,y}) | [[0.01,0.01],[0.01,0.04]]
=UNCERTAIN.CORRELATED_VALUES({1},{-1}) | #NUM!: Input/value: not_positive_semidefinite
=UNCERTAIN.FIT_LINE_WEIGHTED(x,y,sy) | [[1.09,1.94,NaN],[0.007,-0.003,NaN],[-0.003,0.002,NaN],[8.2,2,1]]
=UNCERTAIN.FIT_LINE_YORK(x,y,sx,sy,{}) | [[1.07997430042,1.94668379972,NaN],[0.0336013006946,-0.0144182374362,NaN],[-0.0144182374362,0.00961215829082,NaN],[1.71671427108,2,1]]
=UNCERTAIN.FIT_POLYNOMIAL(x,y,sy,2) | [[1.04,2.09,-0.05],[0.0095,-0.0105,0.0025],[-0.0105,0.0245,-0.0075],[0.0025,-0.0075,0.0025],[7.2,1,1]]
=UNCERTAIN.FIT_LINEAR_MODEL(design,y,sy) | [[1.09,1.94,NaN],[0.007,-0.003,NaN],[-0.003,0.002,NaN],[8.2,2,1]]
=UNCERTAIN.FIT_GLS(design,y,covY) | [[1.09,1.94,NaN],[0.007,-0.003,NaN],[-0.003,0.002,NaN],[8.2,2,1]]
=UNCERTAIN.LINE_PREDICT(params,cov,1.5) | [[4,0.05]]
=UNCERTAIN.FIT_PARAMETERS(params,cov) | 0.128387362203
=UNCERTAIN.FIT_LINE_BCES(x,y,sx,sy,{}) | [[0.206077981651,0.957568807339,NaN],[0.034599328654,-0.0100821975489,NaN],[-0.0100821975489,0.00734594189306,NaN],[2.5,2.6,0.161433486239]]
=UNCERTAIN.LINE_CHI2(x,y,sx,sy,{},params,0.3) | 11.8
=UNCERTAIN.LINE_LN_LIKELIHOOD(x,y,sx,sy,{},params,0.3) | -4.50587592025
=UNCERTAIN.FIT_LINE_SCATTER(x,y,sx,sy,{}) | [[0.214285714286,0.954285714286,NaN],[0.14187755102,-0.038693877551,NaN],[-0.038693877551,0.0154775510204,NaN],[0.510741757503,4,4]]
=UNCERTAIN.FIT_LINE_SCATTER_ML(x,y,sx,sy,{}) | [[0.214285714286,0.954285714286,NaN,NaN],[0.0945850340136,-0.0257959183673,NaN,NaN],[-0.0257959183673,0.0103183673469,NaN,NaN],[0.413002940149,0.170571428571,0.104252962894,-3.37874463924]]
=UNCERTAIN.FIT_LINE_BAYES(x,y,sx,sy,{},{},400,7) | [[0.360044272436,0.913144081315,NaN],[1.35835128715,-0.430056851493,NaN],[-0.430056851493,0.203394511696,NaN],[1.3638003981,1.23280060289,400]]
=UNCERTAIN.FIT_LINE_WEIGHTED(x,y,sy with a 0) | #NUM!: Input/value: invalid_uncertainty
Internal status demonstration | #VALUE!: Input/value: unknown_error
```

```ts
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { load, STATUS, UncertainError } from "../../wasm/js/uncertain.js";
import type { Uncertain } from "../../wasm/js/uncertain.js";
import { call, setEngine } from "../src/engine.ts";
import {
  correlatedValues,
  correlation,
  covariance,
  covarianceMatrix,
  erf,
  erfc,
  gamma,
} from "../src/functions.ts";
import {
  fitGls,
  fitLineWeighted,
  fitLineYork,
  fitLinearModel,
  fitParameters,
  fitPolynomial,
  linePredict,
} from "../src/fits.ts";
import {
  fitLineBayes,
  fitLineBces,
  fitLineScatter,
  fitLineScatterMl,
  lineChi2,
  lineLnLikelihood,
} from "../src/linefits.ts";

export function formatNumber(value: number): string {
  return String(Number(value.toPrecision(12)));
}

function cell(formula: string, evaluate: () => number | number[][] | Uncertain): void {
  try {
    const value = evaluate();
    if (Array.isArray(value)) {
      const rows = value.map((row) => `[${row.map(formatNumber).join(",")}]`);
      console.log(`${formula} | [${rows.join(",")}]`);
    } else if (typeof value === "number") {
      console.log(`${formula} | ${formatNumber(value)}`);
    } else {
      try {
        console.log(
          `${formula} | ${formatNumber(value.nominal())} +/- ${formatNumber(value.stdDev())}`,
        );
      } finally {
        value.free();
      }
    }
  } catch (error: unknown) {
    if (!(error instanceof Error)) throw error;
    console.log(`${formula} | ${error.message}`);
  }
}

async function main(): Promise<void> {
  const path = process.argv[2];
  if (!path) throw new Error("Usage: node excel/examples/example.ts <module.wasm>");
  setEngine(await load(readFileSync(path)));
  const inputs = correlatedValues(
    [1, 2],
    [
      [0.01, 0.01],
      [0.01, 0.04],
    ],
  );
  const [x, y] = inputs;
  try {
    if (x === undefined || y === undefined) throw new Error("Expected two inputs");
    console.log("Formula | Value (nominal +/- standard deviation for uncertain results)");
    cell("=UNCERTAIN.COVARIANCE(x,y)", (): number => covariance(x, y));
    cell("=UNCERTAIN.CORRELATION(x,y)", (): number => correlation(x, y));
    cell("=UNCERTAIN.ERF(x)", (): Uncertain => erf(x));
    cell("=UNCERTAIN.ERFC(x)", (): Uncertain => erfc(x));
    cell("=UNCERTAIN.GAMMA(y)", (): Uncertain => gamma(y));
    cell("=UNCERTAIN.COVARIANCE_MATRIX({x,y})", (): number[][] => covarianceMatrix([x, y]));
    cell("=UNCERTAIN.CORRELATED_VALUES({1},{-1})", (): number => {
      const invalid = correlatedValues([1], [[-1]]);
      for (const value of invalid) value.free();
      throw new Error("Expected invalid covariance to fail");
    });
    const px = [[0], [1], [2], [3]];
    const py = [[1.1], [2.9], [5.2], [6.8]];
    const ps = [[0.1], [0.1], [0.1], [0.1]];
    const line = fitLineWeighted(px, py, ps);
    const [a = 0, b = 0] = line[0] ?? [];
    const lineParams = [[a], [b]];
    const lineCov = line.slice(1, 3).map((row) => row.slice(0, 2));
    cell("=UNCERTAIN.FIT_LINE_WEIGHTED(x,y,sy)", (): number[][] => line);
    cell("=UNCERTAIN.FIT_LINE_YORK(x,y,sx,sy,{})", (): number[][] =>
      fitLineYork(px, py, ps, ps, []),
    );
    cell("=UNCERTAIN.FIT_POLYNOMIAL(x,y,sy,2)", (): number[][] => fitPolynomial(px, py, ps, 2));
    const design = [
      [1, 0],
      [1, 1],
      [1, 2],
      [1, 3],
    ];
    cell("=UNCERTAIN.FIT_LINEAR_MODEL(design,y,sy)", (): number[][] =>
      fitLinearModel(design, py, ps),
    );
    const covY = [
      [0.01, 0, 0, 0],
      [0, 0.01, 0, 0],
      [0, 0, 0.01, 0],
      [0, 0, 0, 0.01],
    ];
    cell("=UNCERTAIN.FIT_GLS(design,y,covY)", (): number[][] => fitGls(design, py, covY));
    cell("=UNCERTAIN.LINE_PREDICT(params,cov,1.5)", (): number[][] =>
      linePredict(lineParams, lineCov, 1.5),
    );
    cell("=UNCERTAIN.FIT_PARAMETERS(params,cov)", (): number => {
      const values = fitParameters(lineParams, lineCov);
      try {
        return values.reduce((sum, value) => sum + value.stdDev(), 0);
      } finally {
        for (const value of values) value.free();
      }
    });
    const sx0 = [[0], [0], [0], [0], [0], [0]];
    const lx = [[0], [1], [2], [3], [4], [5]];
    const ly = [[0.3], [1.4], [1.6], [3.5], [3.4], [5.4]];
    const ls = [[0.1], [0.1], [0.1], [0.1], [0.1], [0.1]];
    cell("=UNCERTAIN.FIT_LINE_BCES(x,y,sx,sy,{})", (): number[][] =>
      fitLineBces(lx, ly, ls, ls, []),
    );
    cell("=UNCERTAIN.LINE_CHI2(x,y,sx,sy,{},params,0.3)", (): number =>
      lineChi2(lx, ly, sx0, ls, [], [[0], [1]], 0.3),
    );
    cell("=UNCERTAIN.LINE_LN_LIKELIHOOD(x,y,sx,sy,{},params,0.3)", (): number =>
      lineLnLikelihood(lx, ly, sx0, ls, [], [[0], [1]], 0.3),
    );
    cell("=UNCERTAIN.FIT_LINE_SCATTER(x,y,sx,sy,{})", (): number[][] =>
      fitLineScatter(lx, ly, sx0, ls, []),
    );
    cell("=UNCERTAIN.FIT_LINE_SCATTER_ML(x,y,sx,sy,{})", (): number[][] =>
      fitLineScatterMl(lx, ly, sx0, ls, []),
    );
    cell("=UNCERTAIN.FIT_LINE_BAYES(x,y,sx,sy,{},{},400,7)", (): number[][] =>
      fitLineBayes(lx, ly, ls, ls, [], [], 400, 7),
    );
    cell("=UNCERTAIN.FIT_LINE_WEIGHTED(x,y,sy with a 0)", (): number[][] =>
      fitLineWeighted(px, py, [[0], [0.1], [0.1], [0.1]]),
    );
    cell("Internal status demonstration", (): never =>
      call((): never => {
        throw new UncertainError(STATUS.UNKNOWN_ERROR, "unknown_error");
      }),
    );
  } finally {
    for (const input of inputs) input.free();
  }
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) await main();
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-uncertain/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-uncertain/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
