# uncertain, for C# and .NET

**Languages:** [Rust](https://github.com/ricemath/ricemath-uncertain/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-uncertain/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-uncertain/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-uncertain/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-uncertain/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-uncertain/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-uncertain/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-uncertain/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-uncertain/blob/main/cobol/README.md)

Every measurement has a small error. A tape measure may be wrong by a millimetre. A scale may be wrong by a gram. This library lets you write a formula with such numbers. It then tells you how big the error of the answer is.

Each number has a best guess and an uncertainty. The uncertainty tells you how far the true value can be from the guess. The library follows the uncertainty through each step of your formula.

For example, you measure a room that is 4.00 m long, with an error of 0.02 m, and 3.00 m wide, with an error of 0.01 m. You want the floor area. The library gives 12.00 square metres, and tells you that the error is about 0.07 square metres.

Engineers, scientists, students and makers use it. You use it when your answer depends on measured numbers. This page is for the .NET assembly `RiceMath.Uncertain`. It works from C#, F# and Visual Basic.

## Install

You need .NET 10 or later.

When the package is on NuGet, this command installs it:

```
dotnet add package RiceMath.Uncertain
```

The package is not on NuGet yet. These steps work today, from a copy of this repository:

1. Build the C library: `cargo build --release -p ricemath-uncertain-capi`
2. Build the assembly: `dotnet build csharp/src/RiceMath.Uncertain.csproj`
3. Add it to your project: `dotnet add reference csharp/src/RiceMath.Uncertain.csproj`
4. Set the environment variable `RICEMATH_UNCERTAIN_LIB` to the full path of the C library that step 1 built (in `target/release/`).

The text below about the package describes the package that NuGet will give you.

The package has no other .NET package. It holds the C library `ricemath_uncertain_capi` for these platforms, in `runtimes/<rid>/native/`: linux-x64, linux-arm64, osx-x64, osx-arm64 and win-x64. You install no C library. The platform win-arm64 is not built yet, so the package has no library for it. On that platform, set `RICEMATH_UNCERTAIN_LIB` to a library that you built yourself.

.NET looks for the C library in this order:

1. The file named by the environment variable `RICEMATH_UNCERTAIN_LIB`.
2. A library in the folder `runtimes/<rid>/native/` next to your program (the package puts it there).
3. The system library path.

When none works, the call throws `UncertainException` with the kind `LibraryNotLoaded`. The message names `RICEMATH_UNCERTAIN_LIB` and the file name that your system expects.

## Example

This program finds the area of the room above.

```csharp
using RiceMath.Uncertain;

using Uncertain length = Uncertain.NewInput(4.00, 0.02);
using Uncertain width = Uncertain.NewInput(3.00, 0.01);
using Uncertain area = length.Mul(width);
Console.WriteLine($"{area.Nominal():F2} +/- {area.StdDev():F3}");
```

The program prints:

```text
12.00 +/- 0.072
```

Each `Uncertain` owns memory of the C library. Dispose it when you are done. The `using` lines above do this. If you forget, the garbage collector frees it later. A value never changes, so threads can share it. Do not dispose a value while another thread uses it.

The same call from F#:

```fsharp
open RiceMath.Uncertain

use length = Uncertain.NewInput(4.00, 0.02)
use width = Uncertain.NewInput(3.00, 0.01)
use area = length.Mul(width)
printfn "%.2f +/- %.3f" (area.Nominal()) (area.StdDev())
```

The same call from Visual Basic:

```vb
Imports RiceMath.Uncertain

Module Room
    Sub Main()
        Using length = Uncertain.NewInput(4.00, 0.02)
            Using width = Uncertain.NewInput(3.00, 0.01)
                Using area = length.Mul(width)
                    Console.WriteLine("{0:F2} +/- {1:F3}", area.Nominal(), area.StdDev())
                End Using
            End Using
        End Using
    End Sub
End Module
```

## How to read an error

A call that fails throws `UncertainException`. It has three parts:

- `Kind` is the kind of error, as the enum `ErrorKind`.
- `Function` is the name of the C function that failed.
- `StatusName` is the text of the C library for the error.

The library never gives you a status number.

```csharp
try
{
    Uncertain.NewInput(1.0, -0.5);
}
catch (UncertainException e)
{
    Console.WriteLine($"{e.Kind} {e.Function} {e.StatusName}");
}
```

```text
InvalidStdDev rm_uncertain_new invalid_std_dev
```

The kinds are `InvalidStdDev`, `DimensionMismatch`, `NonFiniteCovariance`, `NotSymmetric`, `NullPointer`, `Panic`, `UnknownError`, `NotPositiveSemidefinite`, `VarIdExhausted`, `NotAnInput` and `LibraryNotLoaded`. A failed call does not stop the program.

Some maths errors do not throw. A result can be NaN or infinite, for example for `Ln` of a negative number.

## Functions

The C library has one function for each name here. The C# method has the same name in PascalCase. The C library works in `double` only, so the assembly has no `float` form. A slice goes in as `ReadOnlySpan<double>`.

Not called from C#: `rm_uncertain_status_name`. The exception gives the text, and a status number never reaches you.

Not in this language: add_batch, sub_batch, mul_batch, div_batch, covariance_batch, variance_batch, batch_kernel

The batch functions are not in the C library, so C# has no method for them. Use a loop.

Every method below belongs to the class `Uncertain` unless it says otherwise. Methods that need a value from you take it as `Uncertain`. All sizes are in the unit of the value. `rm_uncertain_free` is the method `Dispose`, `rm_uncertain_clone` is `Copy`, and `rm_uncertain_new` is `NewInput`.

### Fits of data with uncertainties

These static methods of `Uncertain` fit a model to points that have uncertainties. They return a `FitResult` with `Parameters`, `Covariance` (row by row), `Chi2`, `Dof` and `Scale`. The plain call has `scale` false; true multiplies the covariance by chi2 / dof. There is no `float` form and no callback. An invalid input throws `UncertainException` with a kind that starts with `Fit` (for example `FitInvalidUncertainty` when an uncertainty is not above zero), or `DimensionMismatch` when the lengths differ.

- `FitLineWeighted(x, y, sy, scale)` fits y = a + b x when only y has an uncertainty. `Parameters` is `[a, b]`.
- `FitLineYork(x, y, sx, sy, rho, scale)` fits the same line when x and y have uncertainties. Leave `rho` empty for no correlation.
- `FitPolynomial(x, y, sy, degree, scale)` fits a polynomial; the coefficients start with the lowest power.
- `FitLinearModel(design, p, y, sy, scale)` fits a model that is linear in its `p` parameters; `design` is n by p, row by row.
- `FitGls(design, p, y, covY, scale)` does the same when the errors of y are correlated; `covY` is n by n.
- `LinePredict(parameters, cov, x)` gives the value and standard deviation of a fitted line at `x`.
- `FitParameters(parameters, cov)` returns one `Uncertain` for each parameter, with the correlation kept.
- `FitLineBces(x, y, sx, sy, rho, line)` fits a line by the BCES method when x and y have errors and the points scatter. `line` is a `BcesLine` (`YOnX` by default). It returns a `BcesResult`.
- `FitLineScatter(x, y, sx, sy, rho)` and `LineScatterAtChi2(x, y, sx, sy, targetChi2, rho)` find the scatter in y that gives chi squared per degree of freedom 1, or a chosen chi squared. They return a `ScatterResult`.
- `FitLineScatterMl(x, y, sx, sy, rho)` fits the line and the scatter by maximum likelihood (`ScatterMlResult`).
- `LineChi2(x, y, sx, sy, parameters, intrinsicSd, rho)` and `LineLnLikelihood(...)` give chi squared and the log likelihood of a given line.
- `FitLineBayes(x, y, sx, sy, rho, upperLimit, options, keepChain)` fits a line by a Bayesian sampler; points can be upper limits in y. The plain call uses the default `BayesOptions`. `LineBayesWorkLen(n, components)` gives the work length; the method allocates the work memory for you.
- `FitWorkLenNormal(p)` and `FitWorkLenGls(n, p)` give the work lengths of the C library; the methods above allocate the work memory for you.

```csharp
var r = Uncertain.FitLineWeighted([0, 1, 2, 3], [1, 3, 5, 7], [0.1, 0.1, 0.1, 0.1]);
// r.Parameters is [1.0, 2.0] (to rounding) and r.Dof is 2
```

All these methods throw `UncertainException` for an invalid input, for example a negative `sy`. The C library has no callback in these functions.

### `NewInput`

**In plain words:** Makes a measured value from your best guess and its uncertainty. Use it for each input that you measured.

**Call:** `static Uncertain NewInput(double nominal, double stdDev)`

**Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `nominal` | `double` | any unit | The best guess. |
| `stdDev` | `double` | same unit as `nominal` | The uncertainty. Zero or more. |

**Result:** A new independent value.

**Errors:** `InvalidStdDev` if `stdDev` is negative or NaN. `VarIdExhausted` if all input identities are used.

### `Exact`

**In plain words:** Makes a constant for a fixed-size calculation.

**Call:** `static Uncertain Exact(double value)`

**Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `value` | `double` | any unit | The number. |

**Result:** A new value with uncertainty zero.

**Errors:** `UncertainException` if the C library reports an error. See the list of kinds above.

### `Copy`

**In plain words:** Copies a value. The copy keeps its correlations with other values.

**Call:** `Uncertain Copy()`

**Inputs:** None.

**Result:** A new value.

**Errors:** `UncertainException` if the C library reports an error. See the list of kinds above.

### `Dispose`

**In plain words:** Frees the memory of the C library for this value. You can call it more than once.

**Call:** `void Dispose()`

**Inputs:** None.

**Result:** Nothing. Later use of the value throws `ObjectDisposedException`.

**Errors:** None.

### `Nominal`

**In plain words:** Tells you the best guess of a value. Use it when you want the plain number.

**Call:** `double Nominal()`

**Inputs:** None.

**Result:** The best guess, in the unit of the value.

**Errors:** `UncertainException` if the C library reports an error. See the list of kinds above.

### `StdDev`

**In plain words:** Tells you how uncertain a value is. Use it when you want the size of the spread.

**Call:** `double StdDev()`

**Inputs:** None.

**Result:** The uncertainty, in the unit of the value.

**Errors:** `UncertainException` if the C library reports an error. See the list of kinds above.

### `Variance`

**In plain words:** Tells you the spread of a value as a squared number. Use it when you add or compare spreads.

**Call:** `double Variance()`

**Inputs:** None.

**Result:** The variance, in the square of the unit of the value.

**Errors:** `UncertainException` if the C library reports an error. See the list of kinds above.

### `Derivative`

**In plain words:** Tells you how strongly a value depends on one input. Use it to find which input adds most to the uncertainty.

**Call:** `double Derivative(Uncertain input)`

**Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `input` | `Uncertain` | unit of the input | A value made by `NewInput`. |

**Result:** The derivative of this value with respect to `input`, in the unit of this value per unit of `input`.

**Errors:** `NotAnInput` if `input` is not exactly one independent input.

### `Add`

**In plain words:** Adds two values. Correlations are kept.

**Call:** `Uncertain Add(Uncertain other)`

**Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `other` | `Uncertain` | same unit as this value | The other value. |

**Result:** A new value.

**Errors:** `UncertainException` if the C library reports an error. See the list of kinds above.

### `Sub`

**In plain words:** Subtracts the other value from this one. Correlations are kept.

**Call:** `Uncertain Sub(Uncertain other)`

**Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `other` | `Uncertain` | same unit as this value | The other value. |

**Result:** A new value.

**Errors:** `UncertainException` if the C library reports an error. See the list of kinds above.

### `Mul`

**In plain words:** Multiplies two values. Correlations are kept.

**Call:** `Uncertain Mul(Uncertain other)`

**Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `other` | `Uncertain` | any unit | The other value. |

**Result:** A new value.

**Errors:** `UncertainException` if the C library reports an error. See the list of kinds above.

### `Div`

**In plain words:** Divides this value by the other one. Correlations are kept.

**Call:** `Uncertain Div(Uncertain other)`

**Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `other` | `Uncertain` | any unit | The other value. |

**Result:** A new value.

**Errors:** `UncertainException` if the C library reports an error. See the list of kinds above.

### `Neg`

**In plain words:** Changes the sign of a value.

**Call:** `Uncertain Neg()`

**Inputs:** None.

**Result:** A new value.

**Errors:** `UncertainException` if the C library reports an error. See the list of kinds above.

### `Exp`

**In plain words:** Finds e raised to the value. Use it when your formula has this step and the input is a measured value.

**Call:** `Uncertain Exp()`

**Inputs:** None.

**Result:** A new value.

**Errors:** `UncertainException` if the C library reports an error. See the list of kinds above.

### `Exp2`

**In plain words:** Finds 2 raised to the value. Use it when your formula has this step and the input is a measured value.

**Call:** `Uncertain Exp2()`

**Inputs:** None.

**Result:** A new value.

**Errors:** `UncertainException` if the C library reports an error. See the list of kinds above.

### `ExpM1`

**In plain words:** Finds e raised to the value, minus 1, exact for small values. Use it when your formula has this step and the input is a measured value.

**Call:** `Uncertain ExpM1()`

**Inputs:** None.

**Result:** A new value.

**Errors:** `UncertainException` if the C library reports an error. See the list of kinds above.

### `Ln`

**In plain words:** Finds the natural logarithm of the value. Use it when your formula has this step and the input is a measured value.

**Call:** `Uncertain Ln()`

**Inputs:** None.

**Result:** A new value.

**Errors:** `UncertainException` if the C library reports an error. See the list of kinds above.

### `Ln1p`

**In plain words:** Finds the natural logarithm of 1 plus the value, exact for small values. Use it when your formula has this step and the input is a measured value.

**Call:** `Uncertain Ln1p()`

**Inputs:** None.

**Result:** A new value.

**Errors:** `UncertainException` if the C library reports an error. See the list of kinds above.

### `Log10`

**In plain words:** Finds the logarithm to base 10 of the value. Use it when your formula has this step and the input is a measured value.

**Call:** `Uncertain Log10()`

**Inputs:** None.

**Result:** A new value.

**Errors:** `UncertainException` if the C library reports an error. See the list of kinds above.

### `Log2`

**In plain words:** Finds the logarithm to base 2 of the value. Use it when your formula has this step and the input is a measured value.

**Call:** `Uncertain Log2()`

**Inputs:** None.

**Result:** A new value.

**Errors:** `UncertainException` if the C library reports an error. See the list of kinds above.

### `Sqrt`

**In plain words:** Finds the square root of the value. Use it when your formula has this step and the input is a measured value.

**Call:** `Uncertain Sqrt()`

**Inputs:** None.

**Result:** A new value.

**Errors:** `UncertainException` if the C library reports an error. See the list of kinds above.

### `Cbrt`

**In plain words:** Finds the cube root of the value. Use it when your formula has this step and the input is a measured value.

**Call:** `Uncertain Cbrt()`

**Inputs:** None.

**Result:** A new value.

**Errors:** `UncertainException` if the C library reports an error. See the list of kinds above.

### `Sin`

**In plain words:** Finds the sine of an angle. Use it when your formula has this step and the input is a measured value.

**Call:** `Uncertain Sin()`

**Inputs:** None.

**Result:** A new value. The input is in radians.

**Errors:** `UncertainException` if the C library reports an error. See the list of kinds above.

### `Cos`

**In plain words:** Finds the cosine of an angle. Use it when your formula has this step and the input is a measured value.

**Call:** `Uncertain Cos()`

**Inputs:** None.

**Result:** A new value. The input is in radians.

**Errors:** `UncertainException` if the C library reports an error. See the list of kinds above.

### `Tan`

**In plain words:** Finds the tangent of an angle. Use it when your formula has this step and the input is a measured value.

**Call:** `Uncertain Tan()`

**Inputs:** None.

**Result:** A new value. The input is in radians.

**Errors:** `UncertainException` if the C library reports an error. See the list of kinds above.

### `Asin`

**In plain words:** Finds the angle whose sine is the value. Use it when your formula has this step and the input is a measured value.

**Call:** `Uncertain Asin()`

**Inputs:** None.

**Result:** A new value in radians.

**Errors:** `UncertainException` if the C library reports an error. See the list of kinds above.

### `Acos`

**In plain words:** Finds the angle whose cosine is the value. Use it when your formula has this step and the input is a measured value.

**Call:** `Uncertain Acos()`

**Inputs:** None.

**Result:** A new value in radians.

**Errors:** `UncertainException` if the C library reports an error. See the list of kinds above.

### `Atan`

**In plain words:** Finds the angle whose tangent is the value. Use it when your formula has this step and the input is a measured value.

**Call:** `Uncertain Atan()`

**Inputs:** None.

**Result:** A new value in radians.

**Errors:** `UncertainException` if the C library reports an error. See the list of kinds above.

### `Sinh`

**In plain words:** Finds the hyperbolic sine of the value. Use it when your formula has this step and the input is a measured value.

**Call:** `Uncertain Sinh()`

**Inputs:** None.

**Result:** A new value.

**Errors:** `UncertainException` if the C library reports an error. See the list of kinds above.

### `Cosh`

**In plain words:** Finds the hyperbolic cosine of the value. Use it when your formula has this step and the input is a measured value.

**Call:** `Uncertain Cosh()`

**Inputs:** None.

**Result:** A new value.

**Errors:** `UncertainException` if the C library reports an error. See the list of kinds above.

### `Tanh`

**In plain words:** Finds the hyperbolic tangent of the value. Use it when your formula has this step and the input is a measured value.

**Call:** `Uncertain Tanh()`

**Inputs:** None.

**Result:** A new value.

**Errors:** `UncertainException` if the C library reports an error. See the list of kinds above.

### `Asinh`

**In plain words:** Finds the inverse hyperbolic sine of the value. Use it when your formula has this step and the input is a measured value.

**Call:** `Uncertain Asinh()`

**Inputs:** None.

**Result:** A new value.

**Errors:** `UncertainException` if the C library reports an error. See the list of kinds above.

### `Acosh`

**In plain words:** Finds the inverse hyperbolic cosine of the value. Use it when your formula has this step and the input is a measured value.

**Call:** `Uncertain Acosh()`

**Inputs:** None.

**Result:** A new value.

**Errors:** `UncertainException` if the C library reports an error. See the list of kinds above.

### `Atanh`

**In plain words:** Finds the inverse hyperbolic tangent of the value. Use it when your formula has this step and the input is a measured value.

**Call:** `Uncertain Atanh()`

**Inputs:** None.

**Result:** A new value.

**Errors:** `UncertainException` if the C library reports an error. See the list of kinds above.

### `Abs`

**In plain words:** Gives the size of a value and drops its sign. Use it when only the distance from zero matters.

**Call:** `Uncertain Abs()`

**Inputs:** None.

**Result:** A new value.

**Errors:** `UncertainException` if the C library reports an error. See the list of kinds above.

### `Erf`

**In plain words:** Finds the error function, which gives the chance that a normal measurement falls within a range. Use it when your formula has this step and the input is a measured value.

**Call:** `Uncertain Erf()`

**Inputs:** None.

**Result:** A new value.

**Errors:** `UncertainException` if the C library reports an error. See the list of kinds above.

### `Erfc`

**In plain words:** Finds the complementary error function, which is one minus the error function. Use it when your formula has this step and the input is a measured value.

**Call:** `Uncertain Erfc()`

**Inputs:** None.

**Result:** A new value.

**Errors:** `UncertainException` if the C library reports an error. See the list of kinds above.

### `Gamma`

**In plain words:** Finds the gamma function, which extends the factorial to real numbers. Use it when your formula has this step and the input is a measured value.

**Call:** `Uncertain Gamma()`

**Inputs:** None.

**Result:** A new value.

**Errors:** `UncertainException` if the C library reports an error. See the list of kinds above.

### `Log`

**In plain words:** Takes the logarithm of a value to a base that you choose. Use it to find how many times you multiply the base to reach the value.

**Call:** `Uncertain Log(double base)`

**Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `base` | `double` | no unit | The base of the logarithm. |

**Result:** A new value with no unit.

**Errors:** `UncertainException` if the C library reports an error. See the list of kinds above.

### `Powf`

**In plain words:** Raises a value to a fixed real power. Use it for roots or other powers of a measured value.

**Call:** `Uncertain Powf(double exponent)`

**Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `exponent` | `double` | no unit | The power. |

**Result:** A new value.

**Errors:** `UncertainException` if the C library reports an error. See the list of kinds above.

### `Powi`

**In plain words:** Raises a value to a whole-number power. Use it for squares and cubes of a measured value.

**Call:** `Uncertain Powi(int exponent)`

**Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `exponent` | `int` | no unit | The whole-number power. |

**Result:** A new value.

**Errors:** `UncertainException` if the C library reports an error. See the list of kinds above.

### `Pow`

**In plain words:** Raises one uncertain value to the power of another uncertain value. Use it when the exponent is also measured.

**Call:** `Uncertain Pow(Uncertain other)`

**Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `other` | `Uncertain` | no unit | The exponent. |

**Result:** A new value.

**Errors:** `UncertainException` if the C library reports an error. See the list of kinds above.

### `Atan2`

**In plain words:** Finds the angle of a point from its two coordinates. Use it for the direction of a vector with measured parts.

**Call:** `Uncertain Atan2(Uncertain other)`

**Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `other` | `Uncertain` | same unit as this value | The second coordinate. |

**Result:** A new value in radians. This value is the first coordinate.

**Errors:** `UncertainException` if the C library reports an error. See the list of kinds above.

### `Hypot`

**In plain words:** Finds the length of the long side of a right triangle from the two short sides. Use it for the distance between two points.

**Call:** `Uncertain Hypot(Uncertain other)`

**Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `other` | `Uncertain` | same unit as this value | The other short side. |

**Result:** A new value in the unit of the inputs.

**Errors:** `UncertainException` if the C library reports an error. See the list of kinds above.

### `Covariance`

**In plain words:** Tells you how much two results move together. Use it when you add or compare results that share an input.

**Call:** `double Covariance(Uncertain other)`

**Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `other` | `Uncertain` | any unit | The other value. |

**Result:** The covariance, in the product of the two units.

**Errors:** `UncertainException` if the C library reports an error. See the list of kinds above.

### `Correlation`

**In plain words:** Tells you how strongly two results move together, as a number from -1 to 1. Use it to see if two results are linked.

**Call:** `double Correlation(Uncertain other)`

**Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `other` | `Uncertain` | any unit | The other value. |

**Result:** The correlation, a number from -1 to 1. It is NaN when one deviation is zero.

**Errors:** `UncertainException` if the C library reports an error. See the list of kinds above.

### `CovarianceMatrix`

**In plain words:** Gives a table of how every pair in a list of results moves together. Use it to keep the full picture of a set of results.

**Call:** `static double[] CovarianceMatrix(ReadOnlySpan<Uncertain> values)`

**Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `values` | `ReadOnlySpan<Uncertain>` | any unit | The values. |

**Result:** The table as one row-major array of `values.Length` squared numbers.

**Errors:** `UncertainException` if the C library reports an error. See the list of kinds above.

### `CorrelatedValues`

**In plain words:** Makes a set of measured values that you know move together. Use it when you have a covariance table from an earlier fit or measurement.

**Call:** `static Uncertain[] CorrelatedValues(ReadOnlySpan<double> nominals, ReadOnlySpan<double> covariance)`

**Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `nominals` | `ReadOnlySpan<double>` | any unit | The best guesses. |
| `covariance` | `ReadOnlySpan<double>` | square of the unit | The table, row by row, with one row for each nominal. |

**Result:** One value for each nominal.

**Errors:** `DimensionMismatch` if the table is not square, `NotSymmetric`, `NonFiniteCovariance` or `NotPositiveSemidefinite` if it is not a covariance table.

### `MonteCarlo`

**In plain words:** Tries many random inputs through your formula. Use it to check that the quick method is good for your formula. The feature `mc` must be on.

**Call:** `static McResult MonteCarlo(ReadOnlySpan<Uncertain> inputs, McFunction f, long samples, ulong seed)`

**Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `inputs` | `ReadOnlySpan<Uncertain>` | any unit | The inputs of the formula. |
| `f` | `McFunction` | any unit | Your formula. It gets one `ReadOnlySpan<double>` with one value for each input, and returns one `double`. |
| `samples` | `long` | no unit | How many random samples to try. |
| `seed` | `ulong` | no unit | The start of the random numbers. The same seed gives the same result. |

**Result:** A `McResult` with `mean`, `stdDev`, `low`, `high` and `samples`.

**Errors:** If your formula throws, the library makes no more calls to it. C# then throws your exception again after the call returns.

### `Version`

**In plain words:** Tells you the version of the C library.

**Call:** `static string Version()`

**Inputs:** None.

**Result:** The version text.

**Errors:** None.

## Threads

All methods are safe to call from more than one thread. A value never changes. Each call uses its own memory and frees it before the call returns.

## Release notes

- Version 0.1.2: first C# package. It has a method for each function of the C library, the error type `UncertainException`, and the Monte Carlo method with a C# function.

## More

The code and the tests are in [the `csharp` folder](https://github.com/ricemath/ricemath-uncertain/tree/main/csharp).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-uncertain/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-uncertain/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
