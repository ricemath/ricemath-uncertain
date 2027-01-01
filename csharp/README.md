# uncertain, for C# and .NET

**Languages:** [Rust](https://github.com/ricemath/ricemath-uncertain/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-uncertain/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-uncertain/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-uncertain/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-uncertain/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-uncertain/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-uncertain/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-uncertain/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-uncertain/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-uncertain/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-uncertain/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-uncertain/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-uncertain/blob/main/cobol/README.md)

Every measurement has a small error. A tape measure may be wrong by a millimetre. A scale may be wrong by a gram. This library lets you write a formula with such numbers. It then tells you how big the error of the answer is.

Each number has a best guess and an uncertainty. The uncertainty tells you how far the true value can be from the guess. The library follows the uncertainty through each step of your formula.

For example, you measure a room that is 4.00 m long, with an error of 0.02 m, and 3.00 m wide, with an error of 0.01 m. You want the floor area. The library gives 12.00 square metres, and tells you that the error is about 0.07 square metres.

Engineers, scientists, students and makers use it. You use it when your answer depends on measured numbers. This page is for the .NET assembly `RiceMath.Uncertain`. It works from C#, F# and Visual Basic.

## Install

You need .NET 10 or later.

```
dotnet add package RiceMath.Uncertain
```

If the registry does not have this version, build it from the source:

1. Build the C library: `cargo build --release -p ricemath-uncertain-capi`
2. Build the assembly: `dotnet build csharp/src/RiceMath.Uncertain.csproj`
3. Add it to your project: `dotnet add reference csharp/src/RiceMath.Uncertain.csproj`
4. Set the environment variable `RICEMATH_UNCERTAIN_LIB` to the full path of the C library that step 1 built (in `target/release/`).

To build the package yourself, build the C library in release mode and run `bash csharp/pack.sh`. It writes `target/csharp/pkg/RiceMath.Uncertain.<version>.nupkg`, checks it, and runs the stored test cases against it.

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

Not in this language: McResult::agrees_with, Uncertain::propagate_numeric, UncertainN::input, UncertainN::exact, UncertainN::correlated, UncertainN::propagate, UncertainN::propagate_many, write_uncertain, write_uncertain_f32, Uncertain::from_fraction, UncertainN::from_fraction, UncertainN::exact_i64

The fixed-size type `UncertainN`, the numeric propagation and the check of a Monte Carlo result are not in the C library, so C# has no method for them. The text is made by `Format` and read by `Parse`; there is no call that writes into a buffer that you own.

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

**In plain words:** Makes a constant that has no uncertainty. Use it for a number that you know exactly, such as a conversion factor.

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

**In plain words:** Tells you which inputs a value depends on, and how strongly. Use it to find which input adds most to the uncertainty.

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

### `FitLineWeighted`

**In plain words:** Fits a straight line through points whose y values have known uncertainties. Use it for the usual calibration line.

**Call:** `static FitResult FitLineWeighted(ReadOnlySpan<double> x, ReadOnlySpan<double> y, ReadOnlySpan<double> sy, bool scale = false)`

**Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `x` | `ReadOnlySpan<double>` | any unit | The x values. |
| `y` | `ReadOnlySpan<double>` | any unit | The y values. |
| `sy` | `ReadOnlySpan<double>` | unit of y | The standard deviation of each y, above 0. |
| `scale` | `bool` | no unit | False for the plain call. True multiplies the covariance by chi squared divided by the degrees of freedom. |

**Result:** A `FitResult` with `Parameters` `[a, b]`, `Covariance`, `Chi2`, `Dof` and `Scale`.

**Errors:** `UncertainException` for an invalid input. See the list of kinds above. For a fit the kind starts with `Fit`; `DimensionMismatch` when the lengths differ.

### `FitLineYork`

**In plain words:** Fits a straight line when both x and y have uncertainties, even when the two errors of a point are linked.

**Call:** `static FitResult FitLineYork(ReadOnlySpan<double> x, ReadOnlySpan<double> y, ReadOnlySpan<double> sx, ReadOnlySpan<double> sy, ReadOnlySpan<double> rho = default, bool scale = false)`

**Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `x` | `ReadOnlySpan<double>` | any unit | The x values. |
| `y` | `ReadOnlySpan<double>` | any unit | The y values. |
| `sx` | `ReadOnlySpan<double>` | unit of x | The standard deviation of each x, above 0. |
| `sy` | `ReadOnlySpan<double>` | unit of y | The standard deviation of each y, above 0. |
| `rho` | `ReadOnlySpan<double>` | no unit | The correlation of x and y for each point, from -1 to 1. Leave it empty for no correlation. |
| `scale` | `bool` | no unit | False for the plain call. True multiplies the covariance by chi squared divided by the degrees of freedom. |

**Result:** A `FitResult` with `Parameters` `[a, b]`, `Covariance`, `Chi2`, `Dof` and `Scale`.

**Errors:** `UncertainException` for an invalid input. See the list of kinds above. For a fit the kind starts with `Fit`; `DimensionMismatch` when the lengths differ.

### `FitPolynomial`

**In plain words:** Fits a polynomial of a degree you choose through points with y uncertainties.

**Call:** `static FitResult FitPolynomial(ReadOnlySpan<double> x, ReadOnlySpan<double> y, ReadOnlySpan<double> sy, int degree, bool scale = false)`

**Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `x` | `ReadOnlySpan<double>` | any unit | The x values. |
| `y` | `ReadOnlySpan<double>` | any unit | The y values. |
| `sy` | `ReadOnlySpan<double>` | unit of y | The standard deviation of each y, above 0. |
| `degree` | `int` | no unit | The degree of the polynomial, 0 or more. |
| `scale` | `bool` | no unit | False for the plain call. True multiplies the covariance by chi squared divided by the degrees of freedom. |

**Result:** A `FitResult`; the coefficients start with the lowest power.

**Errors:** `UncertainException` for an invalid input. See the list of kinds above. For a fit the kind starts with `Fit`; `DimensionMismatch` when the lengths differ.

### `FitLinearModel`

**In plain words:** Fits any model that is a sum of parameters times known basis functions, for example `1`, `x` and `sin(x)`.

**Call:** `static FitResult FitLinearModel(ReadOnlySpan<double> design, int p, ReadOnlySpan<double> y, ReadOnlySpan<double> sy, bool scale = false)`

**Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `design` | `ReadOnlySpan<double>` | any unit | The design table, n by p, row by row. |
| `p` | `int` | no unit | The number of parameters. |
| `y` | `ReadOnlySpan<double>` | any unit | The y values. |
| `sy` | `ReadOnlySpan<double>` | unit of y | The standard deviation of each y, above 0. |
| `scale` | `bool` | no unit | False for the plain call. True multiplies the covariance by chi squared divided by the degrees of freedom. |

**Result:** A `FitResult` with the `p` parameters.

**Errors:** `UncertainException` for an invalid input. See the list of kinds above. For a fit the kind starts with `Fit`; `DimensionMismatch` when the lengths differ.

### `FitGls`

**In plain words:** Fits a linear model when the errors of the y values are linked, with a full covariance table of the data.

**Call:** `static FitResult FitGls(ReadOnlySpan<double> design, int p, ReadOnlySpan<double> y, ReadOnlySpan<double> covY, bool scale = false)`

**Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `design` | `ReadOnlySpan<double>` | any unit | The design table, n by p, row by row. |
| `p` | `int` | no unit | The number of parameters. |
| `y` | `ReadOnlySpan<double>` | any unit | The y values. |
| `covY` | `ReadOnlySpan<double>` | square of the unit of y | The covariance table of y, n by n, row by row. |
| `scale` | `bool` | no unit | False for the plain call. True multiplies the covariance by chi squared divided by the degrees of freedom. |

**Result:** A `FitResult` with the `p` parameters.

**Errors:** `UncertainException` for an invalid input. See the list of kinds above. For a fit the kind starts with `Fit`; `DimensionMismatch` when the lengths differ.

### `LinePredict`

**In plain words:** Gives the value of a fitted line at one x, with its uncertainty.

**Call:** `static (double Value, double StdDev) LinePredict(ReadOnlySpan<double> parameters, ReadOnlySpan<double> cov, double x)`

**Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `parameters` | `ReadOnlySpan<double>` | any unit | The fitted parameters of the line, `[a, b]`. |
| `cov` | `ReadOnlySpan<double>` | square of the unit | The covariance table, row by row. |
| `x` | `double` | any unit | The x values. |

**Result:** The value and the standard deviation of the line at `x`, in the unit of y.

**Errors:** `UncertainException` for an invalid input. See the list of kinds above. For a fit the kind starts with `Fit`; `DimensionMismatch` when the lengths differ.

### `FitParameters`

**In plain words:** Turns fitted parameters and their covariance table into uncertain numbers that stay linked.

**Call:** `static Uncertain[] FitParameters(ReadOnlySpan<double> parameters, ReadOnlySpan<double> cov)`

**Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `parameters` | `ReadOnlySpan<double>` | any unit | The fitted parameters of the line, `[a, b]`. |
| `cov` | `ReadOnlySpan<double>` | square of the unit | The covariance table, row by row. |

**Result:** One `Uncertain` for each parameter. The correlation is kept.

**Errors:** `UncertainException` if the C library reports an error. See the list of kinds above.

### `FitWorkLenNormal`

**In plain words:** Tells how much scratch memory `fit_polynomial` and `fit_linear_model` need.

**Call:** `static long FitWorkLenNormal(int p)`

**Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `p` | `int` | no unit | The number of parameters. |

**Result:** The work length, in numbers.

**Errors:** `UncertainException` for an invalid input. See the list of kinds above. For a fit the kind starts with `Fit`; `DimensionMismatch` when the lengths differ.

### `FitWorkLenGls`

**In plain words:** Tells how much scratch memory `fit_gls` needs.

**Call:** `static long FitWorkLenGls(int n, int p)`

**Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `n` | `int` | no unit | The number of points. |
| `p` | `int` | no unit | The number of parameters. |

**Result:** The work length, in numbers.

**Errors:** `UncertainException` for an invalid input. See the list of kinds above. For a fit the kind starts with `Fit`; `DimensionMismatch` when the lengths differ.

### `FitLineBces`

**In plain words:** Fits a straight line `y = a + b x` when x and y have errors, with one of four BCES estimators (y on x, x on y, bisector, orthogonal). The scatter around the line may be larger than the errors.

**Call:** `static BcesResult FitLineBces(ReadOnlySpan<double> x, ReadOnlySpan<double> y, ReadOnlySpan<double> sx, ReadOnlySpan<double> sy, ReadOnlySpan<double> rho = default, BcesLine line = BcesLine.YOnX)`

**Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `x` | `ReadOnlySpan<double>` | any unit | The x values. |
| `y` | `ReadOnlySpan<double>` | any unit | The y values. |
| `sx` | `ReadOnlySpan<double>` | unit of x | The standard deviation of each x, above 0. |
| `sy` | `ReadOnlySpan<double>` | unit of y | The standard deviation of each y, above 0. |
| `rho` | `ReadOnlySpan<double>` | no unit | The correlation of x and y for each point, from -1 to 1. Leave it empty for no correlation. |
| `line` | `BcesLine` | no unit | The kind of line: `YOnX` (default), `XOnY`, `Bisector` or `Orthogonal`, as in `BcesLine`. |

**Result:** A `BcesResult`.

**Errors:** `UncertainException` for an invalid input. See the list of kinds above. For a fit the kind starts with `Fit`; `DimensionMismatch` when the lengths differ.

### `LineChi2`

**In plain words:** Chi squared of a given line when the points have errors in both variables and the scatter in y is known.

**Call:** `static double LineChi2(ReadOnlySpan<double> x, ReadOnlySpan<double> y, ReadOnlySpan<double> sx, ReadOnlySpan<double> sy, ReadOnlySpan<double> parameters, double intrinsicSd, ReadOnlySpan<double> rho = default)`

**Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `x` | `ReadOnlySpan<double>` | any unit | The x values. |
| `y` | `ReadOnlySpan<double>` | any unit | The y values. |
| `sx` | `ReadOnlySpan<double>` | unit of x | The standard deviation of each x, above 0. |
| `sy` | `ReadOnlySpan<double>` | unit of y | The standard deviation of each y, above 0. |
| `parameters` | `ReadOnlySpan<double>` | any unit | The fitted parameters of the line, `[a, b]`. |
| `intrinsicSd` | `double` | unit of y | The scatter in y, 0 or more. |
| `rho` | `ReadOnlySpan<double>` | no unit | The correlation of x and y for each point, from -1 to 1. Leave it empty for no correlation. |

**Result:** The chi squared of the line, no unit.

**Errors:** `UncertainException` for an invalid input. See the list of kinds above. For a fit the kind starts with `Fit`; `DimensionMismatch` when the lengths differ.

### `LineLnLikelihood`

**In plain words:** Natural logarithm of the likelihood of a line with scatter in y, for a flat distribution of the true x.

**Call:** `static double LineLnLikelihood(ReadOnlySpan<double> x, ReadOnlySpan<double> y, ReadOnlySpan<double> sx, ReadOnlySpan<double> sy, ReadOnlySpan<double> parameters, double intrinsicSd, ReadOnlySpan<double> rho = default)`

**Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `x` | `ReadOnlySpan<double>` | any unit | The x values. |
| `y` | `ReadOnlySpan<double>` | any unit | The y values. |
| `sx` | `ReadOnlySpan<double>` | unit of x | The standard deviation of each x, above 0. |
| `sy` | `ReadOnlySpan<double>` | unit of y | The standard deviation of each y, above 0. |
| `parameters` | `ReadOnlySpan<double>` | any unit | The fitted parameters of the line, `[a, b]`. |
| `intrinsicSd` | `double` | unit of y | The scatter in y, 0 or more. |
| `rho` | `ReadOnlySpan<double>` | no unit | The correlation of x and y for each point, from -1 to 1. Leave it empty for no correlation. |

**Result:** The log likelihood of the line, no unit.

**Errors:** `UncertainException` for an invalid input. See the list of kinds above. For a fit the kind starts with `Fit`; `DimensionMismatch` when the lengths differ.

### `LineScatterAtChi2`

**In plain words:** Finds the smallest scatter in y for which the best line has a chi squared not above a target.

**Call:** `static ScatterResult LineScatterAtChi2(ReadOnlySpan<double> x, ReadOnlySpan<double> y, ReadOnlySpan<double> sx, ReadOnlySpan<double> sy, double targetChi2, ReadOnlySpan<double> rho = default)`

**Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `x` | `ReadOnlySpan<double>` | any unit | The x values. |
| `y` | `ReadOnlySpan<double>` | any unit | The y values. |
| `sx` | `ReadOnlySpan<double>` | unit of x | The standard deviation of each x, above 0. |
| `sy` | `ReadOnlySpan<double>` | unit of y | The standard deviation of each y, above 0. |
| `targetChi2` | `double` | no unit | The chi squared that the scatter must give. |
| `rho` | `ReadOnlySpan<double>` | no unit | The correlation of x and y for each point, from -1 to 1. Leave it empty for no correlation. |

**Result:** A `ScatterResult`.

**Errors:** `UncertainException` for an invalid input. See the list of kinds above. For a fit the kind starts with `Fit`; `DimensionMismatch` when the lengths differ.

### `FitLineScatter`

**In plain words:** Finds the scatter in y that makes the reduced chi squared of the best line equal to 1.

**Call:** `static ScatterResult FitLineScatter(ReadOnlySpan<double> x, ReadOnlySpan<double> y, ReadOnlySpan<double> sx, ReadOnlySpan<double> sy, ReadOnlySpan<double> rho = default)`

**Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `x` | `ReadOnlySpan<double>` | any unit | The x values. |
| `y` | `ReadOnlySpan<double>` | any unit | The y values. |
| `sx` | `ReadOnlySpan<double>` | unit of x | The standard deviation of each x, above 0. |
| `sy` | `ReadOnlySpan<double>` | unit of y | The standard deviation of each y, above 0. |
| `rho` | `ReadOnlySpan<double>` | no unit | The correlation of x and y for each point, from -1 to 1. Leave it empty for no correlation. |

**Result:** A `ScatterResult`.

**Errors:** `UncertainException` for an invalid input. See the list of kinds above. For a fit the kind starts with `Fit`; `DimensionMismatch` when the lengths differ.

### `FitLineScatterMl`

**In plain words:** Fits the line and the scatter in y together by maximum likelihood.

**Call:** `static ScatterMlResult FitLineScatterMl(ReadOnlySpan<double> x, ReadOnlySpan<double> y, ReadOnlySpan<double> sx, ReadOnlySpan<double> sy, ReadOnlySpan<double> rho = default)`

**Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `x` | `ReadOnlySpan<double>` | any unit | The x values. |
| `y` | `ReadOnlySpan<double>` | any unit | The y values. |
| `sx` | `ReadOnlySpan<double>` | unit of x | The standard deviation of each x, above 0. |
| `sy` | `ReadOnlySpan<double>` | unit of y | The standard deviation of each y, above 0. |
| `rho` | `ReadOnlySpan<double>` | no unit | The correlation of x and y for each point, from -1 to 1. Leave it empty for no correlation. |

**Result:** A `ScatterMlResult`.

**Errors:** `UncertainException` for an invalid input. See the list of kinds above. For a fit the kind starts with `Fit`; `DimensionMismatch` when the lengths differ.

### `FitLineBayes`

**In plain words:** Fits a straight line `y = a + b x` by a Bayesian sampler. It allows errors in x and y, scatter around the line, and points where y is only an upper limit.

**Call:** `static BayesResult FitLineBayes(ReadOnlySpan<double> x, ReadOnlySpan<double> y, ReadOnlySpan<double> sx, ReadOnlySpan<double> sy, ReadOnlySpan<double> rho = default, ReadOnlySpan<bool> upperLimit = default, BayesOptions? options = null, bool keepChain = false)`

**Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `x` | `ReadOnlySpan<double>` | any unit | The x values. |
| `y` | `ReadOnlySpan<double>` | any unit | The y values. |
| `sx` | `ReadOnlySpan<double>` | unit of x | The standard deviation of each x, above 0. |
| `sy` | `ReadOnlySpan<double>` | unit of y | The standard deviation of each y, above 0. |
| `rho` | `ReadOnlySpan<double>` | no unit | The correlation of x and y for each point, from -1 to 1. Leave it empty for no correlation. |
| `upperLimit` | `ReadOnlySpan<bool>` | no unit | For each point, true when y is an upper limit. May be empty. |
| `options` | `BayesOptions?` | no unit | The `BayesOptions` of the sampler. Null gives the default. |
| `keepChain` | `bool` | no unit | True keeps the sample chain in the result. |

**Result:** A `BayesResult`.

**Errors:** `UncertainException` for an invalid input. See the list of kinds above. For a fit the kind starts with `Fit`; `DimensionMismatch` when the lengths differ.

### `LineBayesWorkLen`

**In plain words:** Gives the length of the work slice that `fit_line_bayes` needs.

**Call:** `static long LineBayesWorkLen(int n, int components)`

**Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `n` | `int` | no unit | The number of points. |
| `components` | `int` | no unit | The number of mixture components. |

**Result:** The work length, in numbers.

**Errors:** `UncertainException` for an invalid input. See the list of kinds above. For a fit the kind starts with `Fit`; `DimensionMismatch` when the lengths differ.

### `Format`

**In plain words:** Gives a value with its uncertainty as a `String`.

**Call:** `static string Format(double value, double uncertainty, TextOptions? options = null)`

**Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `value` | `double` | any unit | The value. |
| `uncertainty` | `double` | unit of the value | The standard deviation. |
| `options` | `TextOptions?` | no unit | The `BayesOptions` of the sampler. Null gives the default. |

**Result:** The text of the value with its uncertainty.

**Errors:** `UncertainException` if the C library reports an error, or if the text is not valid. See the list of kinds above.

### `FormatF32`

**In plain words:** The `f32` version of `format_uncertain`.

**Call:** `static string FormatF32(float value, float uncertainty, TextOptions? options = null)`

**Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `value` | `float` | any unit | The value. |
| `uncertainty` | `float` | unit of the value | The standard deviation. |
| `options` | `TextOptions?` | no unit | The `BayesOptions` of the sampler. Null gives the default. |

**Result:** The text of the value with its uncertainty, in single precision.

**Errors:** `UncertainException` if the C library reports an error, or if the text is not valid. See the list of kinds above.

### `Parse`

**In plain words:** Reads a value with its uncertainty from text such as `1.234(56)`, `1.234 +/- 0.056` or `(1.234 ± 0.056) × 10^5`.

**Call:** `static (double Value, double Uncertainty) Parse(string text, bool impliedLastDigit = false)`

**Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `text` | `string` | no unit | The text, for example `1.23(4)`. |
| `impliedLastDigit` | `bool` | no unit | True when the last digit of the uncertainty is implied. |

**Result:** The value and the uncertainty, in the unit of the text.

**Errors:** `UncertainException` if the C library reports an error, or if the text is not valid. See the list of kinds above.

Example:

```csharp
string s = Uncertain.Format(1.234, 0.056);
var (value, uncertainty) = Uncertain.Parse(s);
// Parse gives back the value and the uncertainty that Format wrote, to the digits shown
```

### `WeightedMean`

**In plain words:** Combines several measurements of one quantity with weights 1/u^2 and checks that they agree.

**Call:** `static CombineResult WeightedMean(ReadOnlySpan<double> values, ReadOnlySpan<double> u)`

**Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `values` | `ReadOnlySpan<double>` | any unit | The values. |
| `u` | `ReadOnlySpan<double>` | unit of the values | The standard deviations, each above 0, one for each value. |

**Result:** A `CombineResult` with `Mean`, `UInternal`, `Chi2`, `Dof`, `BirgeRatio` and `UExternal`. The mean and the uncertainties are in the unit of the inputs.

**Errors:** `UncertainException` for an invalid input. See the list of kinds above. `DimensionMismatch` when the lengths differ.

### `WeightedMeanScaled`

**In plain words:** The same, with the uncertainty scaled up when the inputs scatter more than their uncertainties say.

**Call:** `static CombineResult WeightedMeanScaled(ReadOnlySpan<double> values, ReadOnlySpan<double> u)`

**Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `values` | `ReadOnlySpan<double>` | any unit | The values. |
| `u` | `ReadOnlySpan<double>` | unit of the values | The standard deviations, each above 0, one for each value. |

**Result:** A `CombineResult`. `UExternal` is `UInternal` times the larger of 1 and `BirgeRatio`.

**Errors:** `UncertainException` for an invalid input. See the list of kinds above. `DimensionMismatch` when the lengths differ.

### `WeightedMeanCorrelated`

**In plain words:** Weighted mean when the inputs have a covariance matrix (generalised least squares for a constant).

**Call:** `static CombineResult WeightedMeanCorrelated(ReadOnlySpan<double> values, ReadOnlySpan<double> cov)`

**Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `values` | `ReadOnlySpan<double>` | any unit | The values. |
| `cov` | `ReadOnlySpan<double>` | square of the unit | The covariance table, row by row. |

**Result:** A `CombineResult`. `UInternal` is 1 divided by the square root of the sum of all entries of the inverse covariance table.

**Errors:** `UncertainException` for an invalid input. See the list of kinds above. `DimensionMismatch` when the lengths differ.

### `CombineWorkLen`

**In plain words:** Length of the work slice of `weighted_mean_correlated`.

**Call:** `static long CombineWorkLen(int n)`

**Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `n` | `int` | no unit | The number of points. |

**Result:** `n*n + 2*n`.

**Errors:** `UncertainException` for an invalid input. See the list of kinds above. `DimensionMismatch` when the lengths differ.

### `WeightsOfMean`

**In plain words:** Shows which input dominates: the weights w_i / sum w.

**Call:** `static double[] WeightsOfMean(ReadOnlySpan<double> u)`

**Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `u` | `ReadOnlySpan<double>` | unit of the values | The standard deviations, each above 0, one for each value. |

**Result:** One weight for each input. The weights add up to 1.

**Errors:** `UncertainException` for an invalid input. See the list of kinds above. `DimensionMismatch` when the lengths differ.

### `AgreesWithin`

**In plain words:** Tells whether two measurements agree within k standard deviations of their difference.

**Call:** `static bool AgreesWithin(double a, double uA, double b, double uB, double correlation, double k)`

**Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `a` | `double` | any unit | The first value. |
| `uA` | `double` | unit of a | Its standard deviation, above 0. |
| `b` | `double` | unit of a | The second value. |
| `uB` | `double` | unit of a | Its standard deviation, above 0. |
| `correlation` | `double` | no unit | Their correlation, from -1 to 1. |
| `k` | `double` | no unit | The factor, 0 or more. |

**Result:** True when `|a - b| <= k * sqrt(uA^2 + uB^2 - 2 * correlation * uA * uB)`.

**Errors:** `UncertainException` for an invalid input. See the list of kinds above. `DimensionMismatch` when the lengths differ.

### `RatioInterval`

**In plain words:** Gives every ratio of two measured numbers that agrees with the data, and tells when the range is in two parts or has no end.

**Call:** `static RatioResult RatioInterval(double a, double uA, double b, double uB, double correlation, double k)`

**Result:** A `RatioResult` with `Kind` (`RatioKind.Bounded`, `Outside`, `AtMost`, `AtLeast` or `Unlimited`), `Low` and `High`. A limit that does not exist is `null`. For `Outside` the limits are not a range: every ratio at most `Low` or at least `High`. For an exact fraction, divide two exact numbers: C# has no fraction type here.

**Errors:** `UncertainException` for an invalid input.

```csharp
RatioResult r = Uncertain.RatioInterval(10.0, 0.5, 4.0, 0.8, 0.0, 1.96);
Console.WriteLine(r.Kind);
```

```text
Bounded
```

### `RatioIntervalOf`

**In plain words:** The same interval for two values of the crate; the covariance comes from the shared inputs.

**Call:** `static RatioResult RatioIntervalOf(Uncertain a, Uncertain b, double k)`

**Result:** As `RatioInterval`.

**Errors:** `UncertainException` for an invalid input.

### `WeightedMeanOf`

**In plain words:** Weighted mean of values of the crate, keeping shared sources of uncertainty; the mean goes on in a propagation.

**Call:** `static (Uncertain Mean, CombineResult Stats) WeightedMeanOf(IReadOnlyList<Uncertain> values)`

**Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `values` | `IReadOnlyList<Uncertain>` | any unit | The values. |

**Result:** A pair: the mean as an `Uncertain`, and a `CombineResult`. The mean keeps the shared sources of uncertainty.

**Errors:** `UncertainException` for an invalid input. See the list of kinds above. `DimensionMismatch` when the lengths differ.

Example for the weighted mean:

```csharp
var r = Uncertain.WeightedMean([10.0, 12.0], [1.0, 2.0]);
// r.Mean is 10.4, r.Chi2 is 0.8 and r.Dof is 1
bool same = Uncertain.AgreesWithin(10.0, 1.0, 12.0, 1.0, 0.0, 2.0);
// same is true: the values differ by 2 and k times the combined deviation is about 2.83
```

### `Version`

**In plain words:** Tells you the version of the C library.

**Call:** `static string Version()`

**Inputs:** None.

**Result:** The version text.

**Errors:** None.

### `ExactI64`

**In plain words:** Makes a constant from a whole number (`i64`). The number goes in exactly, or the call fails. There is no silent rounding. For an `i32`, use `Uncertain::from(n)`, which always works.

**Call:** `static Uncertain ExactI64(long value)` or `Exact(long value)`.

**Inputs:** One signed 64-bit whole number.

**Result:** The same whole number with zero uncertainty. The minimum signed 64-bit value is exact.

**Errors:** `UncertainException` with kind `InexactInteger` and status name `inexact_integer` if rounding would be needed, including 2^53 + 1 and the maximum signed 64-bit value.

## Threads

All methods are safe to call from more than one thread. A value never changes. Each call uses its own memory and frees it before the call returns.

## Release notes

- Version 0.1.2: first C# package. It has a method for each function of the C library, the error type `UncertainException`, and the Monte Carlo method with a C# function.

## More

The code and the tests are in [the `csharp` folder](https://github.com/ricemath/ricemath-uncertain/tree/main/csharp).

Checked whole numbers: `Uncertain.Exact(long)` and `ExactI64(long)` accept 2^53 with zero uncertainty and refuse 2^53 + 1 (`inexact_integer`). The minimum signed 64-bit value is exact; the maximum is refused.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-uncertain/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-uncertain/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
