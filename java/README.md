# uncertain, for Java

**Languages:** [Rust](https://github.com/ricemath/ricemath-uncertain/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-uncertain/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-uncertain/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-uncertain/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-uncertain/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-uncertain/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-uncertain/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-uncertain/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-uncertain/blob/main/cobol/README.md)

Every measurement has a small error. A tape measure may be wrong by a millimetre. A scale may be wrong by a gram. This library lets you write a formula with such numbers. It then tells you how big the error in the answer is.

Each number has a best guess and an uncertainty. The uncertainty tells you how far the true value can be from the guess. The library follows the uncertainty through each step of your formula.

For example, you measure a room that is 4.00 m long, with an error of 0.02 m, and 3.00 m wide, with an error of 0.01 m. You want the floor area. The library gives 12.00 square metres, and tells you the area is uncertain by about 0.07 square metres. You then know how much paint or floor board to buy.

Engineers, scientists, students and makers use it. You use it when your answer depends on measured numbers. This page is for the Java package `com.ricemath.uncertain`.

## Install

You need Java 22 or later.

The package is not on Maven Central yet. These steps work today, from a copy of this repository:

1. Build the C library: `cargo build --release -p ricemath-uncertain-capi`
2. Compile the classes: `javac --release 22 -d build/classes $(find java/src/main/java -name '*.java')`
3. Make the jar: `jar --create --file ricemath-uncertain.jar -C build/classes .`
4. Run your program with the system property `ricemath.uncertain.lib` set to the full path of the C library that step 1 built (in `target/release/`), for example `java --enable-native-access=ALL-UNNAMED -Dricemath.uncertain.lib=<path> -cp ricemath-uncertain.jar:. MyProgram`

When the package is on Maven Central, this command installs it. The Maven jar includes the C library; no separate native installation is needed on these platforms:

| OS | Architectures |
|---|---|
| Linux (glibc) | x86_64, aarch64 |
| macOS | x86_64, aarch64 |
| Windows | x86_64 |

When the package is on Maven Central, this command installs it:

Maven (version 0.1.2):

```xml
<dependency>
  <groupId>com.ricemath</groupId>
  <artifactId>ricemath-uncertain</artifactId>
  <version>0.1.2</version>
</dependency>
```

Gradle:

```groovy
implementation 'com.ricemath:ricemath-uncertain:0.1.2'
```

The package uses the Foreign Function and Memory API and has no Java dependency. Allow native access when running your program:

```sh
java --enable-native-access=ALL-UNNAMED -cp ricemath-uncertain-0.1.2.jar:. MyProgram
```

Use `;` instead of `:` between classpath entries on Windows. The loader reads
`native/<os>-<arch>/<file>` from the jar, extracts to a private temporary directory,
and unloads and removes the copy on normal JVM shutdown. A forced process termination
can leave that directory behind.

Java looks for the library in this order:

1. The file named by the system property `ricemath.uncertain.lib` (or, if absent, `RICEMATH_UNCERTAIN_LIB`).
2. A library packed in the jar.
3. The system library path.

An unsupported platform error names the platform and the `ricemath.uncertain.lib`
property, which can point to your own C library build. For example, use
`-Dricemath.uncertain.lib=/absolute/path/libricemath_uncertain_capi.so` on Linux.

To build a jar from source, stage each native library below
`java/src/main/resources/native/<os>-<arch>/` and run `mvn -f java/pom.xml package`.
The offline gate builds and tests a jar for the current platform without Maven downloads.
The release workflow combines the five native builds into one jar and tests that same
jar on every runner. A manual workflow run builds and tests only. Publishing requires
a `v*` tag matching the crate version and the `maven-central` environment secrets
`MAVEN_CENTRAL_USERNAME`, `MAVEN_CENTRAL_PASSWORD`, `MAVEN_GPG_PRIVATE_KEY`, and
`MAVEN_GPG_PASSPHRASE`. The first two are a Central user token pair. The signing
key's public key must already be available to Central. An existing Central version is skipped.

## Example

This program finds the area of the room above.

```java
import com.ricemath.uncertain.Uncertain;

public class Room {
    public static void main(String[] args) {
        try (Uncertain length = Uncertain.newInput(4.00, 0.02);
                Uncertain width = Uncertain.newInput(3.00, 0.01);
                Uncertain area = length.mul(width)) {
            System.out.printf("%.2f +/- %.3f%n", area.nominal(), area.stdDev());
        }
    }
}
```

The program prints:

```text
12.00 +/- 0.072
```

Each `Uncertain` owns memory of the C library. Close it when you are done. The `try` block above does this. If you forget, the garbage collector frees it later. A value never changes, so threads can share it. Do not close a value while another thread uses it.

## How to read an error

A call that fails throws `UncertainException`. It is an unchecked exception. It has three parts:

- `kind()` is the kind of error, as the enum `ErrorKind`.
- `function()` is the name of the C function that failed.
- `statusName()` is the text of the C library for the error.

The library never gives you a status number.

```java
try {
    Uncertain.newInput(1.0, -0.5);
} catch (UncertainException e) {
    System.out.println(e.kind() + " " + e.function() + " " + e.statusName());
}
```

```text
INVALID_STD_DEV rm_uncertain_new invalid_std_dev
```

The kinds are `INVALID_STD_DEV`, `DIMENSION_MISMATCH`, `NON_FINITE_COVARIANCE`, `NOT_SYMMETRIC`, `NULL_POINTER`, `PANIC`, `UNKNOWN_ERROR`, `NOT_POSITIVE_SEMIDEFINITE`, `VAR_ID_EXHAUSTED`, `NOT_AN_INPUT` and `LIBRARY_NOT_LOADED`. A failed call does not stop the program.

Some maths errors do not throw. A result can be NaN or infinite, for example for `ln` of a negative number.

## Functions

The C library has one function for each name here. The Java method has the same name in lowerCamelCase. The C library works in `double` only, so the package has no `float` form.

Not called from Java: `rm_uncertain_status_name`. The exception gives the text, and a status number never reaches you.

Not in this language: add_batch, sub_batch, mul_batch, div_batch, covariance_batch, variance_batch, batch_kernel

The batch functions are not in the C library, so Java has no method for them. Use a loop.

Every method below belongs to the class `Uncertain` unless it says otherwise. Methods that need a value from you take it as `Uncertain`. All sizes are in the unit of the value.

### Fits of data with uncertainties

These static methods of `Uncertain` fit a model to points that have uncertainties. They return a `FitResult` with `params()`, `cov()` (row by row), `chi2()`, `dof()` and `scale()`. The plain call has `scale` false; true multiplies the covariance by chi2 / dof. There is no `float` form and no callback. An invalid input throws `UncertainException` with a kind that starts with `FIT_` (for example `FIT_INVALID_UNCERTAINTY` when an uncertainty is not above zero), or `DIMENSION_MISMATCH` when the lengths differ.

- `fitLineWeighted(x, y, sy, scale)` fits y = a + b x when only y has an uncertainty. `params()` is `[a, b]`.
- `fitLineYork(x, y, sx, sy, rho, scale)` fits the same line when x and y have uncertainties. `rho` is null for no correlation.
- `fitPolynomial(x, y, sy, degree, scale)` fits a polynomial; the coefficients start with the lowest power.
- `fitLinearModel(design, p, y, sy, scale)` fits a model that is linear in its `p` parameters; `design` is n by p, row by row.
- `fitGls(design, p, y, covY, scale)` does the same when the errors of y are correlated; `covY` is n by n.
- `linePredict(params, cov, x)` gives `[value, standard deviation]` of a fitted line at `x`.
- `fitParameters(params, cov)` returns one `Uncertain` for each parameter, with the correlation kept.
- `fitLineBces(x, y, sx, sy, rho, line)` fits a line by the BCES method when x and y have errors and the points scatter. `line` is 0 for y on x, 1 for x on y, 2 for the bisector, 3 for the orthogonal line. It returns a `BcesResult`.
- `fitLineScatter(x, y, sx, sy, rho)` and `lineScatterAtChi2(x, y, sx, sy, rho, targetChi2)` find the scatter in y that gives chi squared per degree of freedom 1, or a chosen chi squared. They return a `ScatterResult`.
- `fitLineScatterMl(x, y, sx, sy, rho)` fits the line and the scatter by maximum likelihood (`ScatterMlResult`).
- `lineChi2(x, y, sx, sy, rho, params, intrinsicSd)` and `lineLnLikelihood(...)` give chi squared and the log likelihood of a given line.
- `fitLineBayes(x, y, sx, sy, rho, upperLimit, options, keepChain)` fits a line by a Bayesian sampler; points can be upper limits in y. `options` is null for the defaults (`BayesOptions.defaults()`). `lineBayesWorkLen(n, components)` gives the work length; the method allocates the work memory for you.
- `fitWorkLenNormal(p)` and `fitWorkLenGls(n, p)` give the work lengths of the C library; the methods above allocate the work memory for you.

```java
FitResult r = Uncertain.fitLineWeighted(
    new double[] {0, 1, 2, 3}, new double[] {1, 3, 5, 7}, new double[] {0.1, 0.1, 0.1, 0.1}, false);
// r.params() is [1.0, 2.0] (to rounding) and r.dof() is 2
```

All these methods throw `UncertainException` for an invalid input, for example a negative `sy`.

### `newInput`

**In plain words:** Makes a measured value from your best guess and its uncertainty. Use it for each input that you measured.

**Call:** `static Uncertain newInput(double nominal, double stdDev)`

**Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `nominal` | `double` | any unit | The best guess. |
| `stdDev` | `double` | same unit as `nominal` | The uncertainty. Zero or more. |

**Result:** A new independent value.

**Errors:** `INVALID_STD_DEV` if `stdDev` is negative or NaN. `VAR_ID_EXHAUSTED` if all input identities are used.

### `exact`

**In plain words:** Makes a constant for a fixed-size calculation.

**Call:** `static Uncertain exact(double value)`

**Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `value` | `double` | any unit | The number. |

**Result:** A new value with uncertainty zero.

**Errors:** `UncertainException` if the C library reports an error. See the list of kinds above.

### `copy`

**In plain words:** Copies a value. The copy keeps its correlations with other values.

**Call:** `Uncertain copy()`

**Inputs:** None.

**Result:** A new value.

**Errors:** `UncertainException` if the C library reports an error. See the list of kinds above.

### `close`

**In plain words:** Frees the memory of the C library for this value. You can call it more than once.

**Call:** `void close()`

**Inputs:** None.

**Result:** Nothing. Later use of the value throws `IllegalStateException`.

**Errors:** None.

### `nominal`

**In plain words:** Tells you the best guess of a value. Use it when you want the plain number.

**Call:** `double nominal()`

**Inputs:** None.

**Result:** The best guess, in the unit of the value.

**Errors:** `UncertainException` if the C library reports an error. See the list of kinds above.

### `stdDev`

**In plain words:** Tells you how uncertain a value is. Use it when you want the size of the spread.

**Call:** `double stdDev()`

**Inputs:** None.

**Result:** The uncertainty, in the unit of the value.

**Errors:** `UncertainException` if the C library reports an error. See the list of kinds above.

### `variance`

**In plain words:** Tells you the spread of a value as a squared number. Use it when you add or compare spreads.

**Call:** `double variance()`

**Inputs:** None.

**Result:** The variance, in the square of the unit of the value.

**Errors:** `UncertainException` if the C library reports an error. See the list of kinds above.

### `derivative`

**In plain words:** Tells you how strongly a value depends on one input. Use it to find which input adds most to the uncertainty.

**Call:** `double derivative(Uncertain input)`

**Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `input` | `Uncertain` | unit of the input | A value made by `newInput`. |

**Result:** The derivative of this value with respect to `input`, in the unit of this value per unit of `input`.

**Errors:** `NOT_AN_INPUT` if `input` is not exactly one independent input.

### `add`

**In plain words:** Adds two values. Correlations are kept.

**Call:** `Uncertain add(Uncertain b)`

**Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `b` | `Uncertain` | same unit as this value | The other value. |

**Result:** A new value.

**Errors:** `UncertainException` if the C library reports an error. See the list of kinds above.

### `sub`

**In plain words:** Subtracts the other value from this one. Correlations are kept.

**Call:** `Uncertain sub(Uncertain b)`

**Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `b` | `Uncertain` | same unit as this value | The other value. |

**Result:** A new value.

**Errors:** `UncertainException` if the C library reports an error. See the list of kinds above.

### `mul`

**In plain words:** Multiplies two values. Correlations are kept.

**Call:** `Uncertain mul(Uncertain b)`

**Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `b` | `Uncertain` | any unit | The other value. |

**Result:** A new value.

**Errors:** `UncertainException` if the C library reports an error. See the list of kinds above.

### `div`

**In plain words:** Divides this value by the other one. Correlations are kept.

**Call:** `Uncertain div(Uncertain b)`

**Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `b` | `Uncertain` | any unit | The other value. |

**Result:** A new value.

**Errors:** `UncertainException` if the C library reports an error. See the list of kinds above.

### `neg`

**In plain words:** Changes the sign of a value.

**Call:** `Uncertain neg()`

**Inputs:** None.

**Result:** A new value.

**Errors:** `UncertainException` if the C library reports an error. See the list of kinds above.

### `exp`

**In plain words:** Finds e raised to the value. Use it when your formula has this step and the input is a measured value.

**Call:** `Uncertain exp()`

**Inputs:** None.

**Result:** A new value.

**Errors:** `UncertainException` if the C library reports an error. See the list of kinds above.

### `exp2`

**In plain words:** Finds 2 raised to the value. Use it when your formula has this step and the input is a measured value.

**Call:** `Uncertain exp2()`

**Inputs:** None.

**Result:** A new value.

**Errors:** `UncertainException` if the C library reports an error. See the list of kinds above.

### `expM1`

**In plain words:** Finds e raised to the value, minus 1, exact for small values. Use it when your formula has this step and the input is a measured value.

**Call:** `Uncertain expM1()`

**Inputs:** None.

**Result:** A new value.

**Errors:** `UncertainException` if the C library reports an error. See the list of kinds above.

### `ln`

**In plain words:** Finds the natural logarithm of the value. Use it when your formula has this step and the input is a measured value.

**Call:** `Uncertain ln()`

**Inputs:** None.

**Result:** A new value.

**Errors:** `UncertainException` if the C library reports an error. See the list of kinds above.

### `ln1p`

**In plain words:** Finds the natural logarithm of 1 plus the value, exact for small values. Use it when your formula has this step and the input is a measured value.

**Call:** `Uncertain ln1p()`

**Inputs:** None.

**Result:** A new value.

**Errors:** `UncertainException` if the C library reports an error. See the list of kinds above.

### `log10`

**In plain words:** Finds the logarithm to base 10 of the value. Use it when your formula has this step and the input is a measured value.

**Call:** `Uncertain log10()`

**Inputs:** None.

**Result:** A new value.

**Errors:** `UncertainException` if the C library reports an error. See the list of kinds above.

### `log2`

**In plain words:** Finds the logarithm to base 2 of the value. Use it when your formula has this step and the input is a measured value.

**Call:** `Uncertain log2()`

**Inputs:** None.

**Result:** A new value.

**Errors:** `UncertainException` if the C library reports an error. See the list of kinds above.

### `sqrt`

**In plain words:** Finds the square root of the value. Use it when your formula has this step and the input is a measured value.

**Call:** `Uncertain sqrt()`

**Inputs:** None.

**Result:** A new value.

**Errors:** `UncertainException` if the C library reports an error. See the list of kinds above.

### `cbrt`

**In plain words:** Finds the cube root of the value. Use it when your formula has this step and the input is a measured value.

**Call:** `Uncertain cbrt()`

**Inputs:** None.

**Result:** A new value.

**Errors:** `UncertainException` if the C library reports an error. See the list of kinds above.

### `sin`

**In plain words:** Finds the sine of an angle. Use it when your formula has this step and the input is a measured value.

**Call:** `Uncertain sin()`

**Inputs:** None.

**Result:** A new value. The input is in radians.

**Errors:** `UncertainException` if the C library reports an error. See the list of kinds above.

### `cos`

**In plain words:** Finds the cosine of an angle. Use it when your formula has this step and the input is a measured value.

**Call:** `Uncertain cos()`

**Inputs:** None.

**Result:** A new value. The input is in radians.

**Errors:** `UncertainException` if the C library reports an error. See the list of kinds above.

### `tan`

**In plain words:** Finds the tangent of an angle. Use it when your formula has this step and the input is a measured value.

**Call:** `Uncertain tan()`

**Inputs:** None.

**Result:** A new value. The input is in radians.

**Errors:** `UncertainException` if the C library reports an error. See the list of kinds above.

### `asin`

**In plain words:** Finds the angle whose sine is the value. Use it when your formula has this step and the input is a measured value.

**Call:** `Uncertain asin()`

**Inputs:** None.

**Result:** A new value in radians.

**Errors:** `UncertainException` if the C library reports an error. See the list of kinds above.

### `acos`

**In plain words:** Finds the angle whose cosine is the value. Use it when your formula has this step and the input is a measured value.

**Call:** `Uncertain acos()`

**Inputs:** None.

**Result:** A new value in radians.

**Errors:** `UncertainException` if the C library reports an error. See the list of kinds above.

### `atan`

**In plain words:** Finds the angle whose tangent is the value. Use it when your formula has this step and the input is a measured value.

**Call:** `Uncertain atan()`

**Inputs:** None.

**Result:** A new value in radians.

**Errors:** `UncertainException` if the C library reports an error. See the list of kinds above.

### `sinh`

**In plain words:** Finds the hyperbolic sine of the value. Use it when your formula has this step and the input is a measured value.

**Call:** `Uncertain sinh()`

**Inputs:** None.

**Result:** A new value.

**Errors:** `UncertainException` if the C library reports an error. See the list of kinds above.

### `cosh`

**In plain words:** Finds the hyperbolic cosine of the value. Use it when your formula has this step and the input is a measured value.

**Call:** `Uncertain cosh()`

**Inputs:** None.

**Result:** A new value.

**Errors:** `UncertainException` if the C library reports an error. See the list of kinds above.

### `tanh`

**In plain words:** Finds the hyperbolic tangent of the value. Use it when your formula has this step and the input is a measured value.

**Call:** `Uncertain tanh()`

**Inputs:** None.

**Result:** A new value.

**Errors:** `UncertainException` if the C library reports an error. See the list of kinds above.

### `asinh`

**In plain words:** Finds the inverse hyperbolic sine of the value. Use it when your formula has this step and the input is a measured value.

**Call:** `Uncertain asinh()`

**Inputs:** None.

**Result:** A new value.

**Errors:** `UncertainException` if the C library reports an error. See the list of kinds above.

### `acosh`

**In plain words:** Finds the inverse hyperbolic cosine of the value. Use it when your formula has this step and the input is a measured value.

**Call:** `Uncertain acosh()`

**Inputs:** None.

**Result:** A new value.

**Errors:** `UncertainException` if the C library reports an error. See the list of kinds above.

### `atanh`

**In plain words:** Finds the inverse hyperbolic tangent of the value. Use it when your formula has this step and the input is a measured value.

**Call:** `Uncertain atanh()`

**Inputs:** None.

**Result:** A new value.

**Errors:** `UncertainException` if the C library reports an error. See the list of kinds above.

### `abs`

**In plain words:** Gives the size of a value and drops its sign. Use it when only the distance from zero matters.

**Call:** `Uncertain abs()`

**Inputs:** None.

**Result:** A new value.

**Errors:** `UncertainException` if the C library reports an error. See the list of kinds above.

### `erf`

**In plain words:** Finds the error function, which gives the chance that a normal measurement falls within a range. Use it when your formula has this step and the input is a measured value.

**Call:** `Uncertain erf()`

**Inputs:** None.

**Result:** A new value.

**Errors:** `UncertainException` if the C library reports an error. See the list of kinds above.

### `erfc`

**In plain words:** Finds the complementary error function, which is one minus the error function. Use it when your formula has this step and the input is a measured value.

**Call:** `Uncertain erfc()`

**Inputs:** None.

**Result:** A new value.

**Errors:** `UncertainException` if the C library reports an error. See the list of kinds above.

### `gamma`

**In plain words:** Finds the gamma function, which extends the factorial to real numbers. Use it when your formula has this step and the input is a measured value.

**Call:** `Uncertain gamma()`

**Inputs:** None.

**Result:** A new value.

**Errors:** `UncertainException` if the C library reports an error. See the list of kinds above.

### `log`

**In plain words:** Takes the logarithm of a value to a base that you choose. Use it to find how many times you multiply the base to reach the value.

**Call:** `Uncertain log(double base)`

**Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `base` | `double` | no unit | The base of the logarithm. |

**Result:** A new value with no unit.

**Errors:** `UncertainException` if the C library reports an error. See the list of kinds above.

### `powf`

**In plain words:** Raises a value to a fixed real power. Use it for roots or other powers of a measured value.

**Call:** `Uncertain powf(double exponent)`

**Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `exponent` | `double` | no unit | The power. |

**Result:** A new value.

**Errors:** `UncertainException` if the C library reports an error. See the list of kinds above.

### `powi`

**In plain words:** Raises a value to a whole-number power. Use it for squares and cubes of a measured value.

**Call:** `Uncertain powi(int exponent)`

**Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `exponent` | `int` | no unit | The whole-number power. |

**Result:** A new value.

**Errors:** `UncertainException` if the C library reports an error. See the list of kinds above.

### `pow`

**In plain words:** Raises one uncertain value to the power of another uncertain value. Use it when the exponent is also measured.

**Call:** `Uncertain pow(Uncertain b)`

**Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `b` | `Uncertain` | no unit | The exponent. |

**Result:** A new value.

**Errors:** `UncertainException` if the C library reports an error. See the list of kinds above.

### `atan2`

**In plain words:** Finds the angle of a point from its two coordinates. Use it for the direction of a vector with measured parts.

**Call:** `Uncertain atan2(Uncertain b)`

**Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `b` | `Uncertain` | same unit as this value | The second coordinate. |

**Result:** A new value in radians. This value is the first coordinate.

**Errors:** `UncertainException` if the C library reports an error. See the list of kinds above.

### `hypot`

**In plain words:** Finds the length of the long side of a right triangle from the two short sides. Use it for the distance between two points.

**Call:** `Uncertain hypot(Uncertain b)`

**Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `b` | `Uncertain` | same unit as this value | The other short side. |

**Result:** A new value in the unit of the inputs.

**Errors:** `UncertainException` if the C library reports an error. See the list of kinds above.

### `covariance`

**In plain words:** Tells you how much two results move together. Use it when you add or compare results that share an input.

**Call:** `double covariance(Uncertain b)`

**Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `b` | `Uncertain` | any unit | The other value. |

**Result:** The covariance, in the product of the two units.

**Errors:** `UncertainException` if the C library reports an error. See the list of kinds above.

### `correlation`

**In plain words:** Tells you how strongly two results move together, as a number from -1 to 1. Use it to see if two results are linked.

**Call:** `double correlation(Uncertain b)`

**Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `b` | `Uncertain` | any unit | The other value. |

**Result:** The correlation, a number from -1 to 1. It is NaN when one deviation is zero.

**Errors:** `UncertainException` if the C library reports an error. See the list of kinds above.

### `covarianceMatrix`

**In plain words:** Gives a table of how every pair in a list of results moves together. Use it to keep the full picture of a set of results.

**Call:** `static double[][] covarianceMatrix(Uncertain... values)`

**Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `values` | `Uncertain...` | any unit | The values. |

**Result:** A square table with one row for each value.

**Errors:** `UncertainException` if the C library reports an error. See the list of kinds above.

### `correlatedValues`

**In plain words:** Makes a set of measured values that you know move together. Use it when you have a covariance table from an earlier fit or measurement.

**Call:** `static Uncertain[] correlatedValues(double[] nominals, double[][] covariance)`

**Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `nominals` | `double[]` | any unit | The best guesses. |
| `covariance` | `double[][]` | square of the unit | A square table with one row for each nominal. |

**Result:** One value for each nominal.

**Errors:** `DIMENSION_MISMATCH` if the table is not square, `NOT_SYMMETRIC`, `NON_FINITE_COVARIANCE` or `NOT_POSITIVE_SEMIDEFINITE` if it is not a covariance table.

### `monteCarlo`

**In plain words:** Tries many random inputs through your formula. Use it to check that the quick method is good for your formula. The feature `mc` must be on.

**Call:** `static McResult monteCarlo(Uncertain[] inputs, McFunction f, long samples, long seed)`

**Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `inputs` | `Uncertain[]` | any unit | The inputs of the formula. |
| `f` | `McFunction` | any unit | Your formula. It gets one `double[]` with one value for each input, and returns one `double`. |
| `samples` | `long` | no unit | How many random samples to try. |
| `seed` | `long` | no unit | The start of the random numbers. The same seed gives the same result. |

**Result:** A `McResult` with `mean`, `stdDev`, `low`, `high` and `samples`.

**Errors:** If your formula throws, the library makes no more calls to it. Java then throws your exception again after the call returns.

### `version`

**In plain words:** Tells you the version of the C library.

**Call:** `static String version()`

**Inputs:** None.

**Result:** The version text.

**Errors:** None.

## Text forms and the weighted mean

`Uncertain.format(value, uncertainty, options)` writes text such as `0.200+/-0.010`. Pass `null` for the default options. `formatF32` does the same for float inputs. `Uncertain.parse(text, impliedLastDigit)` gives `{value, uncertainty}`. `toString()` of a value uses the default options. A negative uncertainty gives `FORMAT_NEGATIVE_UNCERTAINTY`. Invalid text gives `PARSE_ERROR`, and `position()` is the byte position.

`weightedMean(values, u)` and `weightedMeanScaled(values, u)` give a `CombineResult` (`mean`, `uInternal`, `chi2`, `dof`, `birgeRatio`, `uExternal`). `weightedMeanCorrelated(values, cov)` takes a row-major covariance table. `weightsOfMean(u)` gives the weights, `agreesWithin(a, uA, b, uB, correlation, k)` gives a boolean, and `weightedMeanOf(values...)` gives `{Uncertain, CombineResult}`. A zero standard deviation gives `COMBINE_INVALID_UNCERTAINTY`; inputs of different length give `DIMENSION_MISMATCH`.

```java
System.out.println(Uncertain.format(0.2, 0.01, null));
```

```text
0.200+/-0.010
```

## Ratio interval

`Uncertain.ratioInterval(a, uA, b, uB, correlation, k)` gives the interval of `a / b` at the factor `k` as a `RatioInterval` with a `kind` (`RatioKind.BOUNDED`, `OUTSIDE`, `AT_MOST`, `AT_LEAST` or `UNLIMITED`) and two limits `low` and `high`. A limit that does not exist is an empty `OptionalDouble`. For `OUTSIDE` the two limits are not a range: every ratio at most `low` or at least `high`. `Uncertain.ratioIntervalOf(a, b, k)` is the same call for two values of this package; their shared inputs set the correlation. For an exact fraction, divide two exact numbers: Java has no fraction type here.

```java
RatioInterval i = Uncertain.ratioInterval(10, 0.5, 4, 0.8, 0, 1.96);
System.out.println(i.kind());
```

```text
BOUNDED
```

## Threads

All methods are safe to call from more than one thread. A value never changes. Each call uses its own memory and frees it before the call returns.

## Release notes

- Version 0.1.2: first Java package. It has a method for each function of the C library, the error type `UncertainException`, and the Monte Carlo method with a Java function.

## More

The code and the tests are in [the `java` folder](https://github.com/ricemath/ricemath-uncertain/tree/main/java).


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-uncertain/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-uncertain/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
