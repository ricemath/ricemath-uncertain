# uncertain, for Kotlin

**Languages:** [Rust](https://github.com/ricemath/ricemath-uncertain/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-uncertain/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-uncertain/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-uncertain/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-uncertain/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-uncertain/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-uncertain/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-uncertain/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-uncertain/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-uncertain/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-uncertain/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-uncertain/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-uncertain/blob/main/cobol/README.md)

Every measurement has a small error. A tape measure may be wrong by a millimetre. A scale may be wrong by a gram. This library lets you write a formula with such numbers. It then tells you how big the error in the answer is.

Each number has a best guess and an uncertainty. The uncertainty tells you how far the true value can be from the guess. The library follows the uncertainty through each step of your formula.

For example, you measure a room that is 4.00 m long, with an error of 0.02 m, and 3.00 m wide, with an error of 0.01 m. You want the floor area. The library gives 12.00 square metres, and tells you the area is uncertain by about 0.07 square metres. You then know how much paint or floor board to buy.

Engineers, scientists, students and makers use it. You use it when your answer depends on measured numbers. This page is for the Kotlin package `com.ricemath.uncertain.kotlin`. It is a thin layer over the Java package: it has named and default arguments, results with field names, and no calculation of its own.

## Install

You need Java 22 or later, on a desktop or a server. The package does not run on Android.

Build the Kotlin classes from the source folder of this repository with `javac` and `kotlinc`:

1. Build the C library: `cargo build --release -p ricemath-uncertain-capi`
2. Compile the Java classes: `javac --release 22 -d build/java $(find java/src/main/java -name '*.java')`
3. Compile the Kotlin classes: `kotlinc -jvm-target 22 -cp build/java -d build/kotlin $(find kotlin/src/main/kotlin -name '*.kt') Room.kt`
4. Run your program. Set the system property `ricemath.uncertain.lib` to the full path of the C library from step 1 (in `target/release/`): `java --enable-native-access=ALL-UNNAMED -Dricemath.uncertain.lib=<path> -cp build/java:build/kotlin:<kotlin-stdlib.jar> RoomKt`

The file `kotlin-stdlib.jar` is in the `lib` folder of your Kotlin compiler.

## Example

This program finds the area of the room above.

```kotlin
import com.ricemath.uncertain.kotlin.Uncertain
import java.util.Locale

fun main() {
    Uncertain.newInput(4.00, 0.02).use { length ->
        Uncertain.newInput(3.00, 0.01).use { width ->
            length.mul(width).use { area ->
                println(String.format(Locale.ROOT, "%.2f +/- %.3f", area.nominal(), area.stdDev()))
            }
        }
    }
}
```

The program prints:

```text
12.00 +/- 0.072
```

Each `Uncertain` owns memory of the C library. Close it when you are done: `use` does this. If you forget, the garbage collector frees it later. A value never changes, so threads can share it.

## How to read an error

A call that fails throws `UncertainException`. It is an unchecked exception. It has three parts:

- `kind()` is the kind of error, as the enum `ErrorKind`.
- `function()` is the name of the C function that failed.
- `statusName()` is the text of the C library for the error.

```kotlin
try {
    Uncertain.newInput(1.0, -0.5)
} catch (e: UncertainException) {
    println("${e.kind()} ${e.function()} ${e.statusName()}")
}
```

```text
INVALID_STD_DEV rm_uncertain_new invalid_std_dev
```

A failed call does not stop the program. Some maths errors do not throw. A result can be NaN or infinite, for example for `ln` of a negative number.

## How to read a result with a standard deviation and its note

`area.nominal()` is the best guess and `area.stdDev()` is the standard deviation. `Uncertain.format(value, uncertainty, TextOptions())` writes both as text, and its note shows how many digits of the uncertainty are kept, for example `0.200+/-0.010`. A result of a fit or of a weighted mean is a data class with field names, for example `CombineResult(mean, uInternal, chi2, dof, birgeRatio, uExternal)`. Read `chi2` and `birgeRatio` as the note on the result: a Birge ratio above 1 tells you that the inputs do not agree within their uncertainties.

## Functions

The package has one function for each function of the Java package. A function that has an array of values takes a `DoubleArray`. The C library works in `double` only, except the text form `formatF32`, which takes `Float`. The `float` form and the uncertain form share one line.

Not called from Kotlin: `rm_uncertain_status_name`. The exception gives the text, and a status number never reaches you.

Not in this language: add_batch, sub_batch, mul_batch, div_batch, covariance_batch, variance_batch, batch_kernel

The batch and bulk calls are not in the C library, so Kotlin has no function for them. Use a loop.

<!-- functions: begin (written by tools/gen_kotlin.py) -->

| Function | Inputs, with units | Result, with unit | Kotlin call |
|---|---|---|---|
| `newInput` | `nominal`, `stdDev`: nominal the best guess, in any unit; stdDev the uncertainty, in the unit of nominal; zero or more | a new value | `newInput(nominal: Double, stdDev: Double)` |
| `exact` | `value`: value the number | a new value | `exact(value: Double)` |
| `exactI64` | `value`: value the whole number | a value with zero uncertainty | `exactI64(value: Long)` |
| `exact` | `value`: value the whole number | a value with zero uncertainty | `exact(value: Long)` |
| `format` | `value`, `uncertainty`, `options`: value the value; uncertainty the standard deviation; zero or above; options the options; null for the default | the text | `format(value: Double, uncertainty: Double, options: TextOptions = TextOptions())` |
| `formatF32` | `value`, `uncertainty`, `options`: value the value; uncertainty the standard deviation; zero or above; options the options; null for the default | the text | `formatF32(value: Float, uncertainty: Float, options: TextOptions = TextOptions())` |
| `parse` | `text`, `impliedLastDigit`: text the text; impliedLastDigit true to give a plain number the uncertainty 1 at its last digit | the value and the uncertainty, in this order | `parse(text: String, impliedLastDigit: Boolean = false)` |
| `weightedMean` | `values`, `u`: values the measured values; u the standard deviations; each above zero | the mean and its statistics | `weightedMean(values: DoubleArray, u: DoubleArray)` |
| `weightedMeanScaled` | `values`, `u`: values the measured values; u the standard deviations; each above zero | the mean and its statistics | `weightedMeanScaled(values: DoubleArray, u: DoubleArray)` |
| `combineWorkLen` | `n`: n the number of values | n*n + 2*n | `combineWorkLen(n: Int)` |
| `weightedMeanCorrelated` | `values`, `cov`: values the measured values; cov the row-major covariance table, n by n | the mean and its statistics | `weightedMeanCorrelated(values: DoubleArray, cov: DoubleArray)` |
| `weightsOfMean` | `u`: u the standard deviations; each above zero | one weight for each input | `weightsOfMean(u: DoubleArray)` |
| `agreesWithin` | `a`, `uA`, `b`, `uB`, `correlation`, `k`: a the first value; uA its standard deviation; b the second value; uB its standard deviation; correlation their correlation, from -1 to 1; k the number of standard deviations | true when the difference is within k standard deviations | `agreesWithin(a: Double, uA: Double, b: Double, uB: Double, correlation: Double, k: Double)` |
| `ratioInterval` | `a`, `uA`, `b`, `uB`, `correlation`, `k`: a the numerator; uA its standard deviation; b the denominator; uB its standard deviation; correlation their correlation, from -1 to 1; k the factor | the kind and the limits; a limit that does not exist is empty | `ratioInterval(a: Double, uA: Double, b: Double, uB: Double, correlation: Double, k: Double)` |
| `ratioIntervalOf` | `a`, `b`, `k`: a the numerator; b the denominator; k the factor | the kind and the limits; a limit that does not exist is empty | `ratioIntervalOf(a: Uncertain, b: Uncertain, k: Double)` |
| `weightedMeanOf` | `values`: values the values to combine | the mean as a value that goes on in a propagation, and the statistics | `weightedMeanOf(vararg values: Uncertain)` |
| `nominal` | none: no input | the best guess | `nominal()` |
| `stdDev` | none: no input | the uncertainty, in the unit of the value | `stdDev()` |
| `variance` | none: no input | the square of the uncertainty | `variance()` |
| `derivative` | `input`: input a value made by newInput(double, double) | the derivative | `derivative(input: Uncertain)` |
| `powf` | `exponent`: exponent the exponent | a new value | `powf(exponent: Double)` |
| `powi` | `exponent`: exponent the exponent | a new value | `powi(exponent: Int)` |
| `log` | `base`: base the base | a new value | `log(base: Double)` |
| `correlatedValues` | `nominals`, `covariance`: nominals the best guesses; covariance a square matrix with one row for each nominal | one value for each nominal | `correlatedValues(nominals: DoubleArray, covariance: Array<DoubleArray>)` |
| `fitWorkLenNormal` | `p`: p the number of parameters | p * p | `fitWorkLenNormal(p: Int)` |
| `fitWorkLenGls` | `n`, `p`: n the number of data points; p the number of parameters | n*n + n*p + n + p*p | `fitWorkLenGls(n: Int, p: Int)` |
| `fitLineWeighted` | `x`, `y`, `sy`, `scale`: x the x values; y the y values; sy the standard deviations of y; each above zero; scale true to multiply the covariance by chi2 / dof; false for the plain call | the parameters [a, b], their covariance, and the statistics | `fitLineWeighted(x: DoubleArray, y: DoubleArray, sy: DoubleArray, scale: Boolean = false)` |
| `fitLineYork` | `x`, `y`, `sx`, `sy`, `rho`, `scale`: x the x values; y the y values; sx the standard deviations of x; zero or above; sy the standard deviations of y; above zero; rho the correlation of the errors of each point, or null for none; scale true to multiply the covariance by chi2 / dof; false for the plain call | the parameters [a, b], their covariance, and the statistics | `fitLineYork(x: DoubleArray, y: DoubleArray, sx: DoubleArray, sy: DoubleArray, rho: DoubleArray? = null, scale: Boolean = false)` |
| `fitLineBces` | `x`, `y`, `sx`, `sy`, `rho`, `line`: x the x values; y the y values; sx the standard deviations of x; zero or above; sy the standard deviations of y; zero or above; rho the correlation of the errors of each point, or null for none; line which line: 0 y on x, 1 x on y, 2 bisector, 3 orthogonal | the parameters, their covariance, the means and the intrinsic variance | `fitLineBces(x: DoubleArray, y: DoubleArray, sx: DoubleArray, sy: DoubleArray, rho: DoubleArray? = null, line: Int = 0)` |
| `lineChi2` | `x`, `y`, `sx`, `sy`, `rho`, `params`, `intrinsicSd`: x the x values; y the y values; sx the standard deviations of x; sy the standard deviations of y; rho the correlation of the errors of each point, or null for none; params the parameters [a, b]; intrinsicSd the intrinsic scatter in y; zero or above | chi squared | `lineChi2(x: DoubleArray, y: DoubleArray, sx: DoubleArray, sy: DoubleArray, rho: DoubleArray? = null, params: DoubleArray, intrinsicSd: Double)` |
| `lineLnLikelihood` | `x`, `y`, `sx`, `sy`, `rho`, `params`, `intrinsicSd`: x the x values; y the y values; sx the standard deviations of x; sy the standard deviations of y; rho the correlation of the errors of each point, or null for none; params the parameters [a, b]; intrinsicSd the intrinsic scatter in y; zero or above | the log likelihood | `lineLnLikelihood(x: DoubleArray, y: DoubleArray, sx: DoubleArray, sy: DoubleArray, rho: DoubleArray? = null, params: DoubleArray, intrinsicSd: Double)` |
| `fitLineScatter` | `x`, `y`, `sx`, `sy`, `rho`: x the x values; y the y values; sx the standard deviations of x; sy the standard deviations of y; rho the correlation of the errors of each point, or null for none | the parameters, their covariance, the scatter, chi squared and the degrees of freedom | `fitLineScatter(x: DoubleArray, y: DoubleArray, sx: DoubleArray, sy: DoubleArray, rho: DoubleArray? = null)` |
| `lineScatterAtChi2` | `x`, `y`, `sx`, `sy`, `rho`, `targetChi2`: x the x values; y the y values; sx the standard deviations of x; sy the standard deviations of y; rho the correlation of the errors of each point, or null for none; targetChi2 the chi squared to reach | the parameters, their covariance, the scatter, chi squared and the degrees of freedom | `lineScatterAtChi2(x: DoubleArray, y: DoubleArray, sx: DoubleArray, sy: DoubleArray, rho: DoubleArray? = null, targetChi2: Double)` |
| `fitLineScatterMl` | `x`, `y`, `sx`, `sy`, `rho`: x the x values; y the y values; sx the standard deviations of x; sy the standard deviations of y; rho the correlation of the errors of each point, or null for none | the parameters, their covariance, the scatter and the log likelihood | `fitLineScatterMl(x: DoubleArray, y: DoubleArray, sx: DoubleArray, sy: DoubleArray, rho: DoubleArray? = null)` |
| `lineBayesWorkLen` | `n`, `components`: n the number of points; components the number of mixture components | 4 n + 7 components | `lineBayesWorkLen(n: Long, components: Long)` |
| `fitLineBayes` | `x`, `y`, `sx`, `sy`, `rho`, `upperLimit`, `options`, `keepChain`: x the x values; y the y values; sx the standard deviations of x; sy the standard deviations of y; above zero for an upper limit; rho the correlation of the errors of each point, or null for none; upperLimit true for a point whose y is an upper limit, or null for none; options the options; null for the defaults; keepChain true to return the kept draws | the posterior means and covariance of [a, b] and the scatter | `fitLineBayes(x: DoubleArray, y: DoubleArray, sx: DoubleArray, sy: DoubleArray, rho: DoubleArray? = null, upperLimit: BooleanArray? = null, options: BayesOptions? = null, keepChain: Boolean = false)` |
| `fitPolynomial` | `x`, `y`, `sy`, `degree`, `scale`: x the x values; y the y values; sy the standard deviations of y; each above zero; degree the degree; the result has degree + 1 parameters, lowest power first; scale true to multiply the covariance by chi2 / dof; false for the plain call | the parameters, their covariance, and the statistics | `fitPolynomial(x: DoubleArray, y: DoubleArray, sy: DoubleArray, degree: Int, scale: Boolean = false)` |
| `fitLinearModel` | `design`, `p`, `y`, `sy`, `scale`: design the design matrix, row by row, n by p; p the number of parameters; y the y values; sy the standard deviations of y; each above zero; scale true to multiply the covariance by chi2 / dof; false for the plain call | the parameters, their covariance, and the statistics | `fitLinearModel(design: DoubleArray, p: Int, y: DoubleArray, sy: DoubleArray, scale: Boolean = false)` |
| `fitGls` | `design`, `p`, `y`, `covY`, `scale`: design the design matrix, row by row, n by p; p the number of parameters; y the y values; covY the covariance matrix of y, row by row, n by n; scale true to multiply the covariance by chi2 / dof; false for the plain call | the parameters, their covariance, and the statistics | `fitGls(design: DoubleArray, p: Int, y: DoubleArray, covY: DoubleArray, scale: Boolean = false)` |
| `linePredict` | `params`, `cov`, `x`: params the parameters [a, b] of a line fit; cov the 2 by 2 covariance of the parameters, row by row; x the new x | [value, standard deviation] | `linePredict(params: DoubleArray, cov: DoubleArray, x: Double)` |
| `fitParameters` | `params`, `cov`: params the fitted parameters; cov the covariance matrix, row by row, p by p | one value for each parameter; later arithmetic keeps the correlation | `fitParameters(params: DoubleArray, cov: DoubleArray)` |
| `covarianceMatrix` | `values`: values the values | a square matrix with one row for each value | `covarianceMatrix(vararg values: Uncertain)` |
| `monteCarlo` | `inputs`, `f`, `samples`, `seed`: inputs the independent inputs or correlated values; f the function of one sample; samples the number of samples; seed the seed of the random numbers | the mean, the deviation and the range of the results | `monteCarlo(inputs: Array<Uncertain>, f: (DoubleArray) -> Double, samples: Long, seed: Long = 0)` |
| `version` | none: no input | the version | `version()` |
| `neg` | none: no input | a new value | `neg()` |
| `exp` | none: no input | a new value | `exp()` |
| `exp2` | none: no input | a new value | `exp2()` |
| `expM1` | none: no input | a new value | `expM1()` |
| `ln` | none: no input | a new value | `ln()` |
| `ln1p` | none: no input | a new value | `ln1p()` |
| `log10` | none: no input | a new value | `log10()` |
| `log2` | none: no input | a new value | `log2()` |
| `sqrt` | none: no input | a new value | `sqrt()` |
| `cbrt` | none: no input | a new value | `cbrt()` |
| `sin` | none: no input | a new value | `sin()` |
| `cos` | none: no input | a new value | `cos()` |
| `tan` | none: no input | a new value | `tan()` |
| `asin` | none: no input | a new value | `asin()` |
| `acos` | none: no input | a new value | `acos()` |
| `atan` | none: no input | a new value | `atan()` |
| `sinh` | none: no input | a new value | `sinh()` |
| `cosh` | none: no input | a new value | `cosh()` |
| `tanh` | none: no input | a new value | `tanh()` |
| `asinh` | none: no input | a new value | `asinh()` |
| `acosh` | none: no input | a new value | `acosh()` |
| `atanh` | none: no input | a new value | `atanh()` |
| `abs` | none: no input | a new value | `abs()` |
| `erf` | none: no input | a new value | `erf()` |
| `erfc` | none: no input | a new value | `erfc()` |
| `gamma` | none: no input | a new value | `gamma()` |
| `copy` | none: no input | a new value | `copy()` |
| `add` | `b`: b the other value | a new value | `add(b: Uncertain)` |
| `sub` | `b`: b the other value | a new value | `sub(b: Uncertain)` |
| `mul` | `b`: b the other value | a new value | `mul(b: Uncertain)` |
| `div` | `b`: b the other value | a new value | `div(b: Uncertain)` |
| `pow` | `b`: b the other value | a new value | `pow(b: Uncertain)` |
| `atan2` | `b`: b the other value | a new value | `atan2(b: Uncertain)` |
| `hypot` | `b`: b the other value | a new value | `hypot(b: Uncertain)` |
| `covariance` | `b`: b the other value | the number | `covariance(b: Uncertain)` |
| `correlation` | `b`: b the other value | the number | `correlation(b: Uncertain)` |

### `newInput`

**In plain words:** Makes a measured value from your best guess and its uncertainty. Use it for each input that you measured.

### `exact`

**In plain words:** Makes a constant for a fixed-size calculation.

### `exactI64`

**In plain words:** Makes an exact whole number, refusing values that a double cannot hold exactly. Long.MIN_VALUE is exact; Long.MAX_VALUE and 2^53 + 1 are refused.

### `exact`

**In plain words:** Makes a constant for a fixed-size calculation.

### `format`

**In plain words:** Writes a value and its uncertainty as text, for example 1.234+/-0.056.

### `formatF32`

**In plain words:** Writes a float value and its uncertainty as text.

### `parse`

**In plain words:** Reads text such as 1.234(56) or 1.234 +/- 0.056.

### `weightedMean`

**In plain words:** Combines measurements by inverse-variance weights; the quoted uncertainty is uInternal times the Birge ratio.

### `weightedMeanScaled`

**In plain words:** As weightedMean, but the quoted uncertainty is uInternal times the larger of 1 and the Birge ratio.

### `combineWorkLen`

**In plain words:** Gives the work length, in doubles, of the correlated weighted mean.

### `weightedMeanCorrelated`

**In plain words:** Combines measurements that have a covariance table.

### `weightsOfMean`

**In plain words:** Gives the weights of the inverse-variance mean; they sum to 1.

### `agreesWithin`

**In plain words:** Tests whether two values agree within k standard deviations of their difference.

### `ratioInterval`

**In plain words:** Gives the ratio interval of a / b at the factor k. Divide two exact numbers for an exact fraction.

### `ratioIntervalOf`

**In plain words:** Gives the ratio interval of a / b for two values of this library; shared inputs set the correlation.

### `weightedMeanOf`

**In plain words:** Combines values of this library by inverse-variance weights, as a new value.

### `nominal`

**In plain words:** Tells you the best guess of a value. Use it when you want the plain number.

### `stdDev`

**In plain words:** Tells you how uncertain a value is. Use it when you want the size of the spread.

### `variance`

**In plain words:** Tells you the spread of a value as a squared number. Use it when you add or compare spreads.

### `derivative`

**In plain words:** Tells you how strongly a value depends on one input. Use it to find which input adds most to the uncertainty.

### `powf`

**In plain words:** Raises a value to a fixed real power. Use it for roots or other powers of a measured value.

### `powi`

**In plain words:** Raises a value to a whole-number power. Use it for squares and cubes of a measured value.

### `log`

**In plain words:** Takes the logarithm of a value to a base that you choose. Use it to find how many times you multiply the base to reach the value.

### `correlatedValues`

**In plain words:** Makes a set of measured values that you know move together. Use it when you have a covariance table from an earlier fit or measurement.

### `fitWorkLenNormal`

**In plain words:** Gives the work length, in doubles, that the polynomial and linear-model fits need.

### `fitWorkLenGls`

**In plain words:** Gives the work length, in doubles, that the generalised least squares fit needs.

### `fitLineWeighted`

**In plain words:** Fits the line y = a + b x to points that have an uncertainty in y only.

### `fitLineYork`

**In plain words:** Fits the line y = a + b x to points that have uncertainty in both coordinates.

### `fitLineBces`

**In plain words:** Fits a line by the BCES method (Akritas and Bershady 1996) with errors in both variables.

### `lineChi2`

**In plain words:** Gives chi squared of the line y = a + b x with an intrinsic scatter added to the errors of y.

### `lineLnLikelihood`

**In plain words:** Gives the log likelihood of the line y = a + b x with an intrinsic scatter.

### `fitLineScatter`

**In plain words:** Fits a line and finds the intrinsic scatter that makes chi squared per degree of freedom 1.

### `lineScatterAtChi2`

**In plain words:** Fits a line and finds the intrinsic scatter that gives a chosen chi squared.

### `fitLineScatterMl`

**In plain words:** Fits a line with an intrinsic scatter by maximum likelihood.

### `lineBayesWorkLen`

**In plain words:** Gives the work length, in doubles, that the Bayesian line fit needs.

### `fitLineBayes`

**In plain words:** Fits a line by a Bayesian sampler (Kelly 2007) with errors in both variables and upper limits in y.

### `fitPolynomial`

**In plain words:** Fits a polynomial to points that have an uncertainty in y.

### `fitLinearModel`

**In plain words:** Fits a model that is linear in its parameters.

### `fitGls`

**In plain words:** Fits a linear model when the errors of the data points are correlated.

### `linePredict`

**In plain words:** Predicts the value of a fitted line and its standard deviation at a new x.

### `fitParameters`

**In plain words:** Turns fitted parameters and their covariance into correlated values.

### `covarianceMatrix`

**In plain words:** Gives a table of how every pair in a list of results moves together. Use it to keep the full picture of a set of results.

### `monteCarlo`

**In plain words:** Tries many random inputs through your formula. Use it to check that the quick method is good for your formula. The feature `mc` must be on.

### `version`

**In plain words:** Tells you the version of the C library.

### `neg`

**In plain words:** Changes the sign of a value.

### `exp`

**In plain words:** Finds e raised to the value. Use it when your formula has this step and the input is a measured value.

### `exp2`

**In plain words:** Finds 2 raised to the value. Use it when your formula has this step and the input is a measured value.

### `expM1`

**In plain words:** Finds e raised to the value, minus 1, exact for small values. Use it when your formula has this step and the input is a measured value.

### `ln`

**In plain words:** Finds the natural logarithm of the value. Use it when your formula has this step and the input is a measured value.

### `ln1p`

**In plain words:** Finds the natural logarithm of 1 plus the value, exact for small values. Use it when your formula has this step and the input is a measured value.

### `log10`

**In plain words:** Finds the logarithm to base 10 of the value. Use it when your formula has this step and the input is a measured value.

### `log2`

**In plain words:** Finds the logarithm to base 2 of the value. Use it when your formula has this step and the input is a measured value.

### `sqrt`

**In plain words:** Finds the square root of the value. Use it when your formula has this step and the input is a measured value.

### `cbrt`

**In plain words:** Finds the cube root of the value. Use it when your formula has this step and the input is a measured value.

### `sin`

**In plain words:** Finds the sine of an angle. Use it when your formula has this step and the input is a measured value.

### `cos`

**In plain words:** Finds the cosine of an angle. Use it when your formula has this step and the input is a measured value.

### `tan`

**In plain words:** Finds the tangent of an angle. Use it when your formula has this step and the input is a measured value.

### `asin`

**In plain words:** Finds the angle whose sine is the value. Use it when your formula has this step and the input is a measured value.

### `acos`

**In plain words:** Finds the angle whose cosine is the value. Use it when your formula has this step and the input is a measured value.

### `atan`

**In plain words:** Finds the angle whose tangent is the value. Use it when your formula has this step and the input is a measured value.

### `sinh`

**In plain words:** Finds the hyperbolic sine of the value. Use it when your formula has this step and the input is a measured value.

### `cosh`

**In plain words:** Finds the hyperbolic cosine of the value. Use it when your formula has this step and the input is a measured value.

### `tanh`

**In plain words:** Finds the hyperbolic tangent of the value. Use it when your formula has this step and the input is a measured value.

### `asinh`

**In plain words:** Finds the inverse hyperbolic sine of the value. Use it when your formula has this step and the input is a measured value.

### `acosh`

**In plain words:** Finds the inverse hyperbolic cosine of the value. Use it when your formula has this step and the input is a measured value.

### `atanh`

**In plain words:** Finds the inverse hyperbolic tangent of the value. Use it when your formula has this step and the input is a measured value.

### `abs`

**In plain words:** Gives the size of a value and drops its sign. Use it when only the distance from zero matters.

### `erf`

**In plain words:** Finds the error function, which gives the chance that a normal measurement falls within a range. Use it when your formula has this step and the input is a measured value.

### `erfc`

**In plain words:** Finds the complementary error function, which is one minus the error function. Use it when your formula has this step and the input is a measured value.

### `gamma`

**In plain words:** Finds the gamma function, which extends the factorial to real numbers. Use it when your formula has this step and the input is a measured value.

### `copy`

**In plain words:** Copies a value. The copy keeps its correlations with other values.

### `add`

**In plain words:** Adds two values. Correlations are kept.

### `sub`

**In plain words:** Subtracts the other value from this one. Correlations are kept.

### `mul`

**In plain words:** Multiplies two values. Correlations are kept.

### `div`

**In plain words:** Divides this value by the other one. Correlations are kept.

### `pow`

**In plain words:** Raises one uncertain value to the power of another uncertain value. Use it when the exponent is also measured.

### `atan2`

**In plain words:** Finds the angle of a point from its two coordinates. Use it for the direction of a vector with measured parts.

### `hypot`

**In plain words:** Finds the length of the long side of a right triangle from the two short sides. Use it for the distance between two points.

### `covariance`

**In plain words:** Tells you how much two results move together. Use it when you add or compare results that share an input.

### `correlation`

**In plain words:** Tells you how strongly two results move together, as a number from -1 to 1. Use it to see if two results are linked.

<!-- functions: end -->

## Release notes

- Version 0.1.2: first Kotlin package. It is a thin layer over the Java package, with named and default arguments, and a method for each function of the Java package.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-uncertain/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-uncertain/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
