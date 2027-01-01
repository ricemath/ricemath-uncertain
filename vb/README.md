# uncertain, for Visual Basic

**Languages:** [Rust](https://github.com/ricemath/ricemath-uncertain/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-uncertain/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-uncertain/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-uncertain/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-uncertain/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-uncertain/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-uncertain/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-uncertain/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-uncertain/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-uncertain/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-uncertain/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-uncertain/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-uncertain/blob/main/cobol/README.md)

Every measurement has a small error. A tape measure may be wrong by a millimetre. A scale may be wrong by a gram. This library lets you write a formula with such numbers. It then tells you how big the error of the answer is.

Each number has a best guess and an uncertainty. The uncertainty tells you how far the true value can be from the guess. The library follows the uncertainty through each step of your formula.

For example, you measure a room that is 4.00 m long, with an error of 0.02 m, and 3.00 m wide, with an error of 0.01 m. You want the floor area. The library gives 12.00 square metres, and tells you that the error is about 0.07 square metres.

Engineers, scientists, students and makers use it. You use it when your answer depends on measured numbers. This page is for Visual Basic (VB.NET) on .NET 10 or later. A Visual Basic program calls the .NET assembly `RiceMath.Uncertain`; there is no second package. VBA in Office (Excel macros) is not covered: for Excel, use the page [Excel](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/excel.md).

## Install

You need .NET 10 or later.

```sh
dotnet add package RiceMath.Uncertain
```

If the registry does not have this version, build it from the source:

1. Build the C library: `cargo build --release -p ricemath-uncertain-capi`
2. Add a project reference to the C# assembly in your `.vbproj`:

```xml
<ItemGroup>
  <ProjectReference Include="csharp/src/RiceMath.Uncertain.csproj" />
</ItemGroup>
```

3. Set the environment variable `RICEMATH_UNCERTAIN_LIB` to the full path of the C library that step 1 built (in `target/release/`).

Set `Option Strict On` in your project. The calls here work with it.

## Example

This program finds the area of a room that is 4.00 m long, with an error of 0.02 m, and 3.00 m wide, with an error of 0.01 m.

```vb
Imports RiceMath.Uncertain

Module Room
    Sub Main()
        Using length = Uncertain.NewInput(4.0, 0.02)
            Using width = Uncertain.NewInput(3.0, 0.01)
                Using area = length.Mul(width)
                    Console.WriteLine("{0:F2} +/- {1:F3}", area.Nominal(), area.StdDev())
                End Using
            End Using
        End Using
    End Sub
End Module
```

The program prints:

```text
12.00 +/- 0.072
```

Each `Uncertain` owns memory of the C library. The `Using` lines free it when you are done.

## How to read an error

A call that fails throws `UncertainException`. It has three parts:

- `Kind` is the kind of error, as the enum `ErrorKind`.
- `Function` is the name of the C function that failed.
- `StatusName` is the text of the C library for the error.

```vb
Try
    Uncertain.NewInput(1.0, -0.5)
Catch e As UncertainException
    Console.WriteLine("{0} {1} {2}", e.Kind, e.Function, e.StatusName)
End Try
```

```text
InvalidStdDev rm_uncertain_new invalid_std_dev
```

The list of kinds is on the page [C# and .NET](https://github.com/ricemath/ricemath-uncertain/blob/main/csharp/README.md). Some maths errors do not throw. A result can be NaN or infinite, for example for `Ln` of a negative number.

## How to read a result with a standard deviation

`Nominal()` gives the best guess. `StdDev()` gives the standard deviation, which is the uncertainty. In the example, the area is 12.00 with a standard deviation of 0.072. The true area is probably within a few times 0.072 of 12.00. `Uncertain.Format` writes both numbers as text, for example `0.200+/-0.010`. This library has no separate note on a result.

## Functions

The Visual Basic method has the same name as the C# method, and takes the same arguments. The table has one line for each function. The full sections of the C# methods are on the page [C# and .NET](https://github.com/ricemath/ricemath-uncertain/blob/main/csharp/README.md). Methods that need a value from you take it as `Uncertain`. The C library works in `double`; `FormatF32` is the only call that takes `Single`.

Not in this language: add_batch, sub_batch, mul_batch, div_batch, covariance_batch, variance_batch, batch_kernel

The batch functions are not in the C library, so there is no method for them. Use a loop.

| Function | What it does |
|---|---|
| `NewInput` | Makes a measured value from your best guess and its uncertainty. |
| `Exact` | Makes a constant that has no uncertainty. |
| `Copy` | Copies a value. |
| `Dispose` | Frees the memory of the C library for this value. |
| `Nominal` | Tells you the best guess of a value. |
| `StdDev` | Tells you how uncertain a value is. |
| `Variance` | Tells you the spread of a value as a squared number. |
| `Derivative` | Tells you which inputs a value depends on, and how strongly. |
| `Add` | Adds two values. |
| `Sub` | Subtracts the other value from this one. |
| `Mul` | Multiplies two values. |
| `Div` | Divides this value by the other one. |
| `Neg` | Changes the sign of a value. |
| `Exp` | Finds e raised to the value. |
| `Exp2` | Finds 2 raised to the value. |
| `ExpM1` | Finds e raised to the value, minus 1, exact for small values. |
| `Ln` | Finds the natural logarithm of the value. |
| `Ln1p` | Finds the natural logarithm of 1 plus the value, exact for small values. |
| `Log10` | Finds the logarithm to base 10 of the value. |
| `Log2` | Finds the logarithm to base 2 of the value. |
| `Sqrt` | Finds the square root of the value. |
| `Cbrt` | Finds the cube root of the value. |
| `Sin` | Finds the sine of an angle. |
| `Cos` | Finds the cosine of an angle. |
| `Tan` | Finds the tangent of an angle. |
| `Asin` | Finds the angle whose sine is the value. |
| `Acos` | Finds the angle whose cosine is the value. |
| `Atan` | Finds the angle whose tangent is the value. |
| `Sinh` | Finds the hyperbolic sine of the value. |
| `Cosh` | Finds the hyperbolic cosine of the value. |
| `Tanh` | Finds the hyperbolic tangent of the value. |
| `Asinh` | Finds the inverse hyperbolic sine of the value. |
| `Acosh` | Finds the inverse hyperbolic cosine of the value. |
| `Atanh` | Finds the inverse hyperbolic tangent of the value. |
| `Abs` | Gives the size of a value and drops its sign. |
| `Erf` | Finds the error function, which gives the chance that a normal measurement falls within a range. |
| `Erfc` | Finds the complementary error function, which is one minus the error function. |
| `Gamma` | Finds the gamma function, which extends the factorial to real numbers. |
| `Log` | Takes the logarithm of a value to a base that you choose. |
| `Powf` | Raises a value to a fixed real power. |
| `Powi` | Raises a value to a whole-number power. |
| `Pow` | Raises one uncertain value to the power of another uncertain value. |
| `Atan2` | Finds the angle of a point from its two coordinates. |
| `Hypot` | Finds the length of the long side of a right triangle from the two short sides. |
| `Covariance` | Tells you how much two results move together. |
| `Correlation` | Tells you how strongly two results move together, as a number from -1 to 1. |
| `CovarianceMatrix` | Gives a table of how every pair in a list of results moves together. |
| `CorrelatedValues` | Makes a set of measured values that you know move together. |
| `MonteCarlo` | Tries many random inputs through your formula. |
| `FitLineWeighted` | Fits a straight line through points whose y values have known uncertainties. |
| `FitLineYork` | Fits a straight line when both x and y have uncertainties, even when the two errors of a point are linked. |
| `FitPolynomial` | Fits a polynomial of a degree you choose through points with y uncertainties. |
| `FitLinearModel` | Fits any model that is a sum of parameters times known basis functions, for example `1`, `x` and `sin(x)`. |
| `FitGls` | Fits a linear model when the errors of the y values are linked, with a full covariance table of the data. |
| `LinePredict` | Gives the value of a fitted line at one x, with its uncertainty. |
| `FitParameters` | Turns fitted parameters and their covariance table into uncertain numbers that stay linked. |
| `FitWorkLenNormal` | Tells how much scratch memory `fit_polynomial` and `fit_linear_model` need. |
| `FitWorkLenGls` | Tells how much scratch memory `fit_gls` needs. |
| `FitLineBces` | Fits a straight line `y = a + b x` when x and y have errors, with one of four BCES estimators (y on x, x on y, bisector, orthogonal). |
| `LineChi2` | Chi squared of a given line when the points have errors in both variables and the scatter in y is known. |
| `LineLnLikelihood` | Natural logarithm of the likelihood of a line with scatter in y, for a flat distribution of the true x. |
| `LineScatterAtChi2` | Finds the smallest scatter in y for which the best line has a chi squared not above a target. |
| `FitLineScatter` | Finds the scatter in y that makes the reduced chi squared of the best line equal to 1. |
| `FitLineScatterMl` | Fits the line and the scatter in y together by maximum likelihood. |
| `FitLineBayes` | Fits a straight line `y = a + b x` by a Bayesian sampler. |
| `LineBayesWorkLen` | Gives the length of the work slice that `fit_line_bayes` needs. |
| `Format` | Gives a value with its uncertainty as a `String`. |
| `FormatF32` | The `f32` version of `format_uncertain`. |
| `Parse` | Reads a value with its uncertainty from text such as `1.234(56)`, `1.234 +/- 0.056` or `(1.234 ± 0.056) × 10^5`. |
| `WeightedMean` | Combines several measurements of one quantity with weights 1/u^2 and checks that they agree. |
| `WeightedMeanScaled` | The same, with the uncertainty scaled up when the inputs scatter more than their uncertainties say. |
| `WeightedMeanCorrelated` | Weighted mean when the inputs have a covariance matrix (generalised least squares for a constant). |
| `CombineWorkLen` | Length of the work slice of `weighted_mean_correlated`. |
| `WeightsOfMean` | Shows which input dominates: the weights w_i / sum w. |
| `AgreesWithin` | Tells whether two measurements agree within k standard deviations of their difference. |
| `RatioInterval` | Gives every ratio of two measured numbers that agrees with the data, and tells when the range is in two parts or has no end. |
| `RatioIntervalOf` | The same interval for two values of the crate; the covariance comes from the shared inputs. |
| `WeightedMeanOf` | Weighted mean of values of the crate, keeping shared sources of uncertainty; the mean goes on in a propagation. |
| `Version` | Tells you the version of the C library. |

### `Erf`

**In plain words:** Finds the error function, which gives the chance that a normal measurement falls within a range. Use it when your formula has this step and the input is a measured value.

**Call from C#:** `Uncertain Erf()`

### `Erfc`

**In plain words:** Finds the complementary error function, which is one minus the error function. Use it when your formula has this step and the input is a measured value.

**Call from C#:** `Uncertain Erfc()`

### `Gamma`

**In plain words:** Finds the gamma function, which extends the factorial to real numbers. Use it when your formula has this step and the input is a measured value.

**Call from C#:** `Uncertain Gamma()`

### `MonteCarlo`

**In plain words:** Tries many random inputs through your formula. Use it to check that the quick method is good for your formula. The feature `mc` must be on.

**Call from C#:** `static McResult MonteCarlo(ReadOnlySpan<Uncertain> inputs, McFunction f, long samples, ulong seed)`

### `Covariance`

**In plain words:** Tells you how much two results move together. Use it when you add or compare results that share an input.

**Call from C#:** `double Covariance(Uncertain other)`

### `Correlation`

**In plain words:** Tells you how strongly two results move together, as a number from -1 to 1. Use it to see if two results are linked.

**Call from C#:** `double Correlation(Uncertain other)`

### `CovarianceMatrix`

**In plain words:** Gives a table of how every pair in a list of results moves together. Use it to keep the full picture of a set of results.

**Call from C#:** `static double[] CovarianceMatrix(ReadOnlySpan<Uncertain> values)`

### `CorrelatedValues`

**In plain words:** Makes a set of measured values that you know move together. Use it when you have a covariance table from an earlier fit or measurement.

**Call from C#:** `static Uncertain[] CorrelatedValues(ReadOnlySpan<double> nominals, ReadOnlySpan<double> covariance)`

### `ExactI64`

**In plain words:** Makes a constant from a whole number (`i64`). The number goes in exactly, or the call fails. There is no silent rounding. For an `i32`, use `Uncertain::from(n)`, which always works.

**Call from C#:** `static Uncertain ExactI64(long value)` or `Exact(long value)`

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-uncertain/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-uncertain/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
