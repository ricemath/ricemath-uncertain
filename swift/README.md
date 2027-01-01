# uncertain, for Swift

**Languages:** [Rust](https://github.com/ricemath/ricemath-uncertain/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-uncertain/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-uncertain/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-uncertain/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-uncertain/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-uncertain/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-uncertain/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-uncertain/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-uncertain/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-uncertain/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-uncertain/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-uncertain/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-uncertain/blob/main/cobol/README.md)

Every measurement has a small error. A tape measure may be wrong by a millimetre. A scale may be wrong by a gram. This library lets you write a formula with such numbers. It then tells you how big the error in the answer is.

Each number has a best guess and an uncertainty. The uncertainty tells you how far the true value can be from the guess. The library follows the uncertainty through each step of your formula.

For example, you measure a room that is 4.00 m long, with an error of 0.02 m, and 3.00 m wide, with an error of 0.01 m. You want the floor area. The library gives 12.00 square metres, and tells you the area is uncertain by about 0.07 square metres.

This page is for the Swift package `RiceMathUncertain`. It is for Swift 6 on Linux. The parts for iPhone and Mac are not in this release. The package calls the C library of this project and has no Swift dependency.

## Install

The package is not in a Swift package index. These steps work from a copy of this repository:

1. Build the C library: `cargo build --release -p ricemath-uncertain-capi`
2. In your `Package.swift`, add a path dependency on the `swift/` folder: `.package(path: "../ricemath-uncertain/swift")`
3. Add the product `RiceMathUncertain` to the dependencies of your target.
4. Build with the folder of the C library: `swift build -Xlinker -L -Xlinker <repository>/target/release -Xlinker -rpath -Xlinker <repository>/target/release`

## Example

This program finds the area of the room above.

```swift
import Foundation
import RiceMathUncertain

let length = try Uncertain.newInput(4.00, 0.02)
let width = try Uncertain.newInput(3.00, 0.01)
let area = try length.mul(width)
let nominal = try area.nominal()
let stdDev = try area.stdDev()
print(String(format: "%.2f +/- %.3f", nominal, stdDev))
```

The program prints:

```text
12.00 +/- 0.072
```

Each `Uncertain` frees its memory in the C library when the last reference goes away. A value never changes, so threads can share it.

## How to read an error

A call that fails throws `UncertainError`. It has these parts:

- `kind` is the kind of error, as the enum `UncertainErrorKind`.
- `function` is the name of the C function that failed.
- `status` is the status number of the C library.
- `statusName` is the text of the C library for the status.

```swift
do {
    _ = try Uncertain.newInput(1.0, -0.5)
} catch let error as UncertainError {
    print(error.kind, error.function, error.statusName)
}
```

This prints `invalidStdDev rm_uncertain_new invalid_std_dev`. A status that has no case in the enum has the kind `other`; read `statusName`. A failed call does not stop the program. Some maths errors do not throw. A result can be NaN or infinite, for example for `ln` of a negative number.

## How to read a result

`nominal()` is the best guess. `stdDev()` is the standard deviation, the size of the uncertainty. `Uncertain.format(value, uncertainty)` writes both as text, for example `12.000+/-0.072`. The `digits` argument sets the digits of the uncertainty, and `style` sets the form: 0 gives "+/-", 1 gives the plus-minus sign, 2 gives the parenthesis form. `Uncertain.parse` reads such text. Calls that take a number have a `Double` and a `Float` form; the C library works in `Double`.

## Functions

The table has one line for each function of the C library. The names of the Swift calls are in lowerCamelCase. Methods belong to the class `Uncertain`. A call that takes `other` needs a second `Uncertain`. The C library has no `bulk` or `batch` call, so this package has none. Some functions are not in this release; the line says so.

<!-- swift-functions:begin -->
| Swift call | C function | Inputs | Result | Meaning |
|---|---|---|---|---|
| `UncertainError.statusName` | `rm_uncertain_status_name` | see the Swift call | see the Swift call | Status text, or "unknown". |
| `Uncertain.newInput` | `rm_uncertain_new` | see the C header | `Uncertain`: a new value, unit follows the function | Independent input. |
| `Uncertain.exact` | `rm_uncertain_exact` | see the C header | `Uncertain`: a new value, unit follows the function | Value with zero uncertainty. |
| `Uncertain.exactI64` | `rm_uncertain_exact_i64` | see the C header | `Uncertain`: a new value, unit follows the function | Exact whole number; status 33 inexact_integer when an f64 would round it. |
| `automatic (deinit)` | `rm_uncertain_free` | see the Swift call | see the Swift call | Frees one owned handle; null does nothing. |
| `copy` | `rm_uncertain_clone` | `self`: a value in any unit (angles in radians) | `Uncertain`: a new value, unit follows the function | Clone retaining correlations. |
| `neg` | `rm_uncertain_neg` | `self`: a value in any unit (angles in radians) | `Uncertain`: a new value, unit follows the function | Negates a value. |
| `add` | `rm_uncertain_add` | `self` and `other`: values in any unit | `Uncertain`: a new value, unit follows the function | Adds values. |
| `sub` | `rm_uncertain_sub` | `self` and `other`: values in any unit | `Uncertain`: a new value, unit follows the function | Subtracts b from a. |
| `mul` | `rm_uncertain_mul` | `self` and `other`: values in any unit | `Uncertain`: a new value, unit follows the function | Multiplies values. |
| `div` | `rm_uncertain_div` | `self` and `other`: values in any unit | `Uncertain`: a new value, unit follows the function | Divides a by b. |
| `nominal` | `rm_uncertain_nominal` | `self`: a value in any unit (angles in radians) | `Double`: unit of the value, its square for a variance or covariance | Nominal value. |
| `stdDev` | `rm_uncertain_std_dev` | `self`: a value in any unit (angles in radians) | `Double`: unit of the value, its square for a variance or covariance | Standard deviation. |
| `variance` | `rm_uncertain_variance` | `self`: a value in any unit (angles in radians) | `Double`: unit of the value, its square for a variance or covariance | Variance. |
| `derivative` | `rm_uncertain_derivative` | `self` and `other`: values in any unit | `Double`: unit of the value, its square for a variance or covariance | d value / d input; input needs exactly one independent input, else status 10. |
| `covariance` | `rm_uncertain_covariance` | `self` and `other`: values in any unit | `Double`: unit of the value, its square for a variance or covariance | Covariance. |
| `correlation` | `rm_uncertain_correlation` | `self` and `other`: values in any unit | `Double`: unit of the value, its square for a variance or covariance | Correlation; NaN for zero deviation. |
| `exp` | `rm_uncertain_exp` | `self`: a value in any unit (angles in radians) | `Uncertain`: a new value, unit follows the function | Natural exponential. |
| `exp2` | `rm_uncertain_exp2` | `self`: a value in any unit (angles in radians) | `Uncertain`: a new value, unit follows the function | Base-two exponential. |
| `expM1` | `rm_uncertain_exp_m1` | `self`: a value in any unit (angles in radians) | `Uncertain`: a new value, unit follows the function | exp(x) minus one. |
| `ln` | `rm_uncertain_ln` | `self`: a value in any unit (angles in radians) | `Uncertain`: a new value, unit follows the function | Natural logarithm. |
| `ln1p` | `rm_uncertain_ln_1p` | `self`: a value in any unit (angles in radians) | `Uncertain`: a new value, unit follows the function | Natural log of one plus x. |
| `log10` | `rm_uncertain_log10` | `self`: a value in any unit (angles in radians) | `Uncertain`: a new value, unit follows the function | Base-ten logarithm. |
| `log2` | `rm_uncertain_log2` | `self`: a value in any unit (angles in radians) | `Uncertain`: a new value, unit follows the function | Base-two logarithm. |
| `sqrt` | `rm_uncertain_sqrt` | `self`: a value in any unit (angles in radians) | `Uncertain`: a new value, unit follows the function | Square root. |
| `cbrt` | `rm_uncertain_cbrt` | `self`: a value in any unit (angles in radians) | `Uncertain`: a new value, unit follows the function | Cube root. |
| `sin` | `rm_uncertain_sin` | `self`: a value in any unit (angles in radians) | `Uncertain`: a new value, unit follows the function | Sine. |
| `cos` | `rm_uncertain_cos` | `self`: a value in any unit (angles in radians) | `Uncertain`: a new value, unit follows the function | Cosine. |
| `tan` | `rm_uncertain_tan` | `self`: a value in any unit (angles in radians) | `Uncertain`: a new value, unit follows the function | Tangent. |
| `asin` | `rm_uncertain_asin` | `self`: a value in any unit (angles in radians) | `Uncertain`: a new value, unit follows the function | Inverse sine. |
| `acos` | `rm_uncertain_acos` | `self`: a value in any unit (angles in radians) | `Uncertain`: a new value, unit follows the function | Inverse cosine. |
| `atan` | `rm_uncertain_atan` | `self`: a value in any unit (angles in radians) | `Uncertain`: a new value, unit follows the function | Inverse tangent. |
| `sinh` | `rm_uncertain_sinh` | `self`: a value in any unit (angles in radians) | `Uncertain`: a new value, unit follows the function | Hyperbolic sine. |
| `cosh` | `rm_uncertain_cosh` | `self`: a value in any unit (angles in radians) | `Uncertain`: a new value, unit follows the function | Hyperbolic cosine. |
| `tanh` | `rm_uncertain_tanh` | `self`: a value in any unit (angles in radians) | `Uncertain`: a new value, unit follows the function | Hyperbolic tangent. |
| `asinh` | `rm_uncertain_asinh` | `self`: a value in any unit (angles in radians) | `Uncertain`: a new value, unit follows the function | Inverse hyperbolic sine. |
| `acosh` | `rm_uncertain_acosh` | `self`: a value in any unit (angles in radians) | `Uncertain`: a new value, unit follows the function | Inverse hyperbolic cosine. |
| `atanh` | `rm_uncertain_atanh` | `self`: a value in any unit (angles in radians) | `Uncertain`: a new value, unit follows the function | Inverse hyperbolic tangent. |
| `abs` | `rm_uncertain_abs` | `self`: a value in any unit (angles in radians) | `Uncertain`: a new value, unit follows the function | Absolute value. |
| `erf` | `rm_uncertain_erf` | `self`: a value in any unit (angles in radians) | `Uncertain`: a new value, unit follows the function | Error function. |
| `erfc` | `rm_uncertain_erfc` | `self`: a value in any unit (angles in radians) | `Uncertain`: a new value, unit follows the function | Complementary error function. |
| `gamma` | `rm_uncertain_gamma` | `self`: a value in any unit (angles in radians) | `Uncertain`: a new value, unit follows the function | Gamma function. |
| `log` | `rm_uncertain_log` | `self` in any unit; a number with no unit | `Uncertain`: a new value, unit follows the function | Logarithm in base. |
| `powf` | `rm_uncertain_powf` | `self` in any unit; a number with no unit | `Uncertain`: a new value, unit follows the function | Real power. |
| `powi` | `rm_uncertain_powi` | `self` in any unit; a whole number with no unit | `Uncertain`: a new value, unit follows the function | Integer power. |
| `pow` | `rm_uncertain_pow` | `self` and `other`: values in any unit | `Uncertain`: a new value, unit follows the function | Uncertain power. |
| `atan2` | `rm_uncertain_atan2` | `self` and `other`: values in any unit | `Uncertain`: a new value, unit follows the function | atan2(a, b). |
| `hypot` | `rm_uncertain_hypot` | `self` and `other`: values in any unit | `Uncertain`: a new value, unit follows the function | Hypotenuse. |
| `Uncertain.correlatedValues(_:_:)` | `rm_uncertain_correlated_values` | see the Swift call | see the Swift call |  |
| `Uncertain.covarianceMatrix(_:)` | `rm_uncertain_covariance_matrix` | see the Swift call | see the Swift call |  |
| not in this package | `rm_uncertain_monte_carlo` | none | none. Monte Carlo mode needs a C callback; this release has no Swift form |  |
| not in this package | `rm_uncertain_fit_work_len_normal` | none | none. fits are not in this release of the Swift package; use the C library | p*p doubles of work. |
| not in this package | `rm_uncertain_fit_work_len_gls` | none | none. fits are not in this release of the Swift package; use the C library | n*n + n*p + n + p*p doubles. |
| not in this package | `rm_uncertain_fit_line_weighted` | none | none. fits are not in this release of the Swift package; use the C library | params 2, cov 4. |
| not in this package | `rm_uncertain_fit_line_york` | none | none. fits are not in this release of the Swift package; use the C library | rho may be NULL. |
| not in this package | `rm_uncertain_fit_polynomial` | none | none. fits are not in this release of the Swift package; use the C library | params degree+1, cov (degree+1)^2. |
| not in this package | `rm_uncertain_fit_linear_model` | none | none. fits are not in this release of the Swift package; use the C library | design n by p. |
| not in this package | `rm_uncertain_fit_gls` | none | none. fits are not in this release of the Swift package; use the C library | cov_y n by n. |
| not in this package | `rm_uncertain_line_predict` | none | none. fits are not in this release of the Swift package; use the C library | Line value and deviation at x. |
| not in this package | `rm_uncertain_fit_parameters` | none | none. fits are not in this release of the Swift package; use the C library | p correlated handles. |
| `Uncertain.format(_:_:digits:style:exponent:alwaysSign:)` | `rm_uncertain_format` | see the Swift call | see the Swift call | Value with uncertainty as text. |
| `Uncertain.format(_:_:digits:style:exponent:alwaysSign:) with Float` | `rm_uncertain_format_f32` | see the Swift call | see the Swift call | Same for float. |
| `Uncertain.parse(_:impliedLastDigit:)` | `rm_uncertain_parse` | see the Swift call | see the Swift call | Reads text. |
| `Uncertain.weightedMean(_:_:)` | `rm_uncertain_weighted_mean` | see the Swift call | see the Swift call | Quotes u_internal * birge_ratio. |
| `Uncertain.weightedMeanScaled(_:_:)` | `rm_uncertain_weighted_mean_scaled` | see the Swift call | see the Swift call | Quotes u_internal * max(1, birge_ratio). |
| `Uncertain.combineWorkLen(_:)` | `rm_uncertain_combine_work_len` | see the Swift call | see the Swift call | n*n + 2*n doubles. |
| `Uncertain.weightedMeanCorrelated(_:_:)` | `rm_uncertain_weighted_mean_correlated` | see the Swift call | see the Swift call | cov row-major n by n. |
| `Uncertain.weightsOfMean(_:)` | `rm_uncertain_weights_of_mean` | see the Swift call | see the Swift call | Weights sum to 1. |
| `Uncertain.agreesWithin(_:_:_:_:correlation:k:)` | `rm_uncertain_agrees_within` | see the Swift call | see the Swift call | 1 when within k sigma. |
| `Uncertain.weightedMeanOf(_:)` | `rm_uncertain_weighted_mean_of` | see the Swift call | see the Swift call | stats may be NULL. |
| not in this package | `rm_uncertain_fit_line_bces` | none | none. fits are not in this release of the Swift package; use the C library | line: 0 Y on X, 1 X on Y, 2 bisector, 3 orthogonal; else status 2. |
| not in this package | `rm_uncertain_line_chi2` | none | none. fits are not in this release of the Swift package; use the C library | Chi squared of a line. |
| not in this package | `rm_uncertain_line_ln_likelihood` | none | none. fits are not in this release of the Swift package; use the C library | Log likelihood of a line. |
| not in this package | `rm_uncertain_fit_line_scatter` | none | none. fits are not in this release of the Swift package; use the C library | Scatter with chi2 per dof 1. |
| not in this package | `rm_uncertain_line_scatter_at_chi2` | none | none. fits are not in this release of the Swift package; use the C library | Scatter for a chi2 target. |
| not in this package | `rm_uncertain_fit_line_scatter_ml` | none | none. fits are not in this release of the Swift package; use the C library | Maximum likelihood. |
| not in this package | `rm_uncertain_line_bayes_work_len` | none | none. fits are not in this release of the Swift package; use the C library | 4 n + 7 components doubles. |
| not in this package | `rm_uncertain_fit_line_bayes` | none | none. fits are not in this release of the Swift package; use the C library | upper_limit: one byte per point; chain NULL or 3 * samples doubles. |
| `Uncertain.version` | `rm_uncertain_version` | see the Swift call | see the Swift call | Core version text. |
| `Uncertain.ratioInterval(_:_:_:_:correlation:k:)` | `rm_uncertain_ratio_interval` | see the Swift call | see the Swift call |  |
| `Uncertain.ratioInterval(_:_:k:)` | `rm_uncertain_ratio_interval_of` | see the Swift call | see the Swift call | Correlation from shared inputs. |
<!-- swift-functions:end -->

Not in this language: add_batch, sub_batch, mul_batch, div_batch, covariance_batch, variance_batch, batch_kernel, monte_carlo

<!-- swift-sections:begin -->
### correlated_values

**In plain words:** Makes a set of measured values that you know move together. Use it when you have a covariance table from an earlier fit or measurement.

### correlation

**In plain words:** Tells you how strongly two results move together, as a number from -1 to 1. Use it to see if two results are linked.

### covariance

**In plain words:** Tells you how much two results move together. Use it when you add or compare results that share an input.

### covariance_matrix

**In plain words:** Gives a table of how every pair in a list of results moves together. Use it to keep the full picture of a set of results.

### erf

**In plain words:** Finds the error function, which gives the chance that a normal measurement falls within a range. Use it when your formula has this step and the input is a measured value.

### erfc

**In plain words:** Finds the complementary error function, which is one minus the error function. Use it when your formula has this step and the input is a measured value.

### gamma

**In plain words:** Finds the gamma function, which extends the factorial to real numbers. Use it when your formula has this step and the input is a measured value.

<!-- swift-sections:end -->

## Release notes

Version 0.1.2: first Swift package. It wraps the arithmetic, maths functions, text, weighted mean and ratio interval calls. Fits and Monte Carlo are not in this release.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-uncertain/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-uncertain/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
