# Ada library

**Languages:** [Rust](https://github.com/ricemath/ricemath-uncertain/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-uncertain/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-uncertain/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-uncertain/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-uncertain/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-uncertain/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-uncertain/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-uncertain/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-uncertain/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-uncertain/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-uncertain/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-uncertain/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-uncertain/blob/main/cobol/README.md)

## In plain words

Every measurement has a small error. This Ada package lets you write a formula with measured values. It then tells you how big the error of the answer is. Each value has a best guess and an uncertainty. The package carries the uncertainty through each step of your formula. It gives the same results as the Rust library.

## Install

Use Ada 2022 and `gnat` 14 or newer.

```sh
alr with ricemath_uncertain
```

If the registry does not have this version, build it from the source:

1. Make a copy of this repository.
2. In your crate, run `alr with ricemath_uncertain --use=<path of the copy>/ada`. `ricemath_uncertain` is the crate name in `ada/alire.toml`.
3. Or, without Alire, add the project file with `with "<path of the copy>/ada/ricemath_uncertain.gpr";` and build with `gprbuild`.

The package `Ricemath_Uncertain.Numbers` is generic. Instantiate it with a floating-point type:

```ada
package N is new Ricemath_Uncertain.Numbers (Long_Float);
```

`Ricemath_Uncertain.Float_Types` and `Ricemath_Uncertain.Long_Float_Types` are ready instances for `Float` and `Long_Float`. Monte Carlo is the child package `Numbers.MC`, also generic with no parameter.

## Limits and errors

Use one unit for each quantity. Use radians for angles. `New_Input` and `Correlated_Values` return a result record: read `Success` before you read `Value`, and read `Failure` when it is false. `Error_Text` gives the text of an error. Other functions do not raise errors. A bad input gives NaN or infinity in the result, as in Rust. Indices and lengths count from zero, as in Rust.

Not in this language: add_batch, sub_batch, mul_batch, div_batch, covariance_batch, variance_batch, batch_kernel

Rust batch functions and fixed-size values have no Ada counterpart. Loop over scalar values.

The child package `Ricemath_Uncertain.Text` provides `Format` and `Parse` for `Long_Float`. There is no separate `format_f32` form. The C names `sub`, `mul`, `div` and `neg` are the operators `-`, `*`, `/` and unary `-`.

## Example

This program uses the main functions and one error case. The test `Ada page example` checks that the code and the output below equal `ada/examples/doc_example.adb` and its output.

<!-- ada-example-code -->
```ada
with Ada.Characters.Latin_1;
with Ada.Long_Float_Text_IO;
with Ada.Strings;
with Ada.Strings.Fixed;
with Ricemath_Uncertain;
with Ricemath_Uncertain.Numbers;

package body Doc_Example is
   package N is new Ricemath_Uncertain.Numbers (Long_Float);
   use N;

   function Image (Value : Long_Float) return String;
   function Image (Value : Long_Float) return String is
      Buffer : String (1 .. 24);
   begin
      Ada.Long_Float_Text_IO.Put (Buffer, Value, Aft => 2, Exp => 0);
      return Ada.Strings.Fixed.Trim (Buffer, Ada.Strings.Both);
   end Image;

   function Line (Name : String; Value : Uncertain) return String;
   function Line (Name : String; Value : Uncertain) return String is
   begin
      return
        Name
        & ": "
        & Image (Nominal (Value))
        & " +/- "
        & Image (Std_Dev (Value))
        & Ada.Characters.Latin_1.LF;
   end Line;

   function Run return String is
      X   : constant Uncertain := New_Input (3.0, 0.4).Value;
      Y   : constant Uncertain := New_Input (2.0, 0.3).Value;
      Bad : constant Input_Result := New_Input (1.0, -0.1);
   begin
      return
        Line ("sum", X + Y)
        & Line ("product", X * Y)
        & "invalid deviation: "
        & Ricemath_Uncertain.Error_Text (Bad.Failure)
        & Ada.Characters.Latin_1.LF;
   end Run;
end Doc_Example;
```

<!-- ada-example-output -->
```text
sum: 5.00 +/- 0.50
product: 6.00 +/- 1.20
invalid deviation: standard deviation must be nonnegative and not NaN
```

## Text conversion

### Format

**In plain words:** Gives a value with its uncertainty as a `String`.

`Ricemath_Uncertain.Text.Format(Value, Uncertainty, Digits_Count => 2)` returns decimal `+/-` text. The uncertainty has 1, 2 or 3 significant digits, rounded half to even from the exact binary value. The value rounds to the same place. This form uses no common exponent. Inputs must be finite and uncertainty nonnegative; a bad input raises `Constraint_Error`.

### Parse

**In plain words:** Reads a value with its uncertainty from text such as `1.234(56)`, `1.234 +/- 0.056` or `(1.234 ± 0.056) × 10^5`.

`Ricemath_Uncertain.Text.Parse(Text, Implied_Last_Digit => False)` returns a `Parsed_Value` record with `Value` and `Uncertainty`. This finite-number form reads decimal numbers, `+/-` pairs and parenthesis notation with an optional common exponent. The optional flag assigns one last-place unit to a plain number. Bad text raises `Constraint_Error`.

## Functions

### Arithmetic operators

**In plain words:** Adds, subtracts, multiplies and divides uncertain values, or an uncertain value and a plain number. Unary minus is also there.

**Call:** `Z := A + B;` and `-`, `*`, `/`. A plain `Real` can be on either side. Unary `-X`.

**Units:** Follow each operation. `+` and `-` need one unit.

**It fails when:** It does not raise an error. Division by zero gives the IEEE limit, and an undefined slope gives NaN.

**Example:** `Z := X * Y;`

### New_Input (Rust: Uncertain::new)

**In plain words:** Makes a measured value from your best guess and its uncertainty. Use it for each input that you measured.

**Call:** `function New_Input (Value, Sigma : Real) return Input_Result`

**Units:** Value and Sigma use the same unit. Sigma is 0 or more.

**It fails when:** `std_dev` is negative or NaN (error `InvalidStdDev`). It also fails if all input identities are used (`VarIdExhausted`).

**Example:** `R := New_Input (3.0, 0.4);  --  R.Value is the input`

### Exact

**In plain words:** Makes a constant for a fixed-size calculation.

**Call:** `function Exact (Value : Real) return Uncertain`

**Units:** Any unit.

**It fails when:** It does not fail.

**Example:** `C := Exact (2.0);`

### Nominal

**In plain words:** Tells you the best guess of a value. Use it when you want the plain number.

**Call:** `function Nominal (X : Uncertain) return Real`

**Units:** Unit of X.

**It fails when:** It does not fail.

**Example:** `V := Nominal (X);`

### Std_Dev

**In plain words:** Tells you how uncertain a value is. Use it when you want the size of the spread.

**Call:** `function Std_Dev (X : Uncertain) return Real`

**Units:** Unit of X.

**It fails when:** It does not fail.

**Example:** `S := Std_Dev (X);`

### Variance

**In plain words:** Tells you the spread of a value as a squared number. Use it when you add or compare spreads.

**Call:** `function Variance (X : Uncertain) return Real`

**Units:** Square of the unit of X.

**It fails when:** It does not fail.

**Example:** `V := Variance (X);`

### Derivatives

**In plain words:** Tells you which inputs a value depends on, and how strongly. Use it to find which input adds most to the uncertainty.

**Call:** `function Derivatives (X : Uncertain) return Derivative_Array`

**Units:** Output unit per input unit. Each entry has Id and Slope.

**It fails when:** It does not fail.

**Example:** `D := Derivatives (X);`

### Covariance

**In plain words:** Tells you how much two results move together. Use it when you add or compare results that share an input.

**Call:** `function Covariance (A, B : Uncertain) return Real`

**Units:** Unit of A times unit of B.

**It fails when:** It does not fail. A NaN input gives NaN.

**Example:** `C := Covariance (A, B);`

### Correlation

**In plain words:** Tells you how strongly two results move together, as a number from -1 to 1. Use it to see if two results are linked.

**Call:** `function Correlation (A, B : Uncertain) return Real`

**Units:** No unit. The value is from -1 to 1.

**It fails when:** It does not fail. A value with zero uncertainty gives NaN.

**Example:** `R := Correlation (A, B);`

### Powi

**In plain words:** Raises a value to a whole-number power. Use it for squares and cubes of a measured value.

**Call:** `function Powi (X : Uncertain; P : Integer) return Uncertain`

**Units:** P has no unit. The result unit is the unit of X to the power P.

**It fails when:** The value is zero and the exponent is negative, or the result is out of range. The result is then infinite or NaN. No error is returned.

**Example:** `Y := Powi (X, 3);`

### Powf

**In plain words:** Raises a value to a fixed real power. Use it for roots or other powers of a measured value.

**Call:** `function Powf (X : Uncertain; P : Real) return Uncertain`

**Units:** P has no unit. The result unit is the unit of X to the power P.

**It fails when:** The value is negative and the exponent is not a whole number, or the value is zero and the exponent is negative. The result is then NaN or infinite. No error is returned.

**Example:** `Y := Powf (X, 1.5);`

### Pow

**In plain words:** Raises one uncertain value to the power of another uncertain value. Use it when the exponent is also measured.

**Call:** `function Pow (X, P : Uncertain) return Uncertain`

**Units:** Both have no unit.

**It fails when:** The power is undefined, for example a negative base with a fraction as exponent. The result is then NaN or infinite. No error is returned.

**Example:** `Y := Pow (X, P);`

### Log

**In plain words:** Takes the logarithm of a value to a base that you choose. Use it to find how many times you multiply the base to reach the value.

**Call:** `function Log (X : Uncertain; Base : Real) return Uncertain`

**Units:** X has no unit. Base has no unit.

**It fails when:** The value is zero or negative, or the base is not valid. The result is then NaN or infinite. No error is returned.

**Example:** `Y := Log (X, 3.0);`

### Atan2

**In plain words:** Finds the angle of a point from its two coordinates. Use it for the direction of a vector with measured parts.

**Call:** `function Atan2 (Y, X : Uncertain) return Uncertain`

**Units:** Y and X share one unit. The result is in radians.

**It fails when:** Both coordinates are zero. The slope is then NaN. No error is returned.

**Example:** `A := Atan2 (Y, X);`

### Hypot

**In plain words:** Finds the length of the long side of a right triangle from the two short sides. Use it for the distance between two points.

**Call:** `function Hypot (X, Y : Uncertain) return Uncertain`

**Units:** X and Y share one unit. The result has that unit.

**It fails when:** Both sides are zero. The slope is then NaN. No error is returned.

**Example:** `H := Hypot (X, Y);`

### Absolute

**In plain words:** Gives the size of a value and drops its sign. Use it when only the distance from zero matters.

**Call:** `function Absolute (X : Uncertain) return Uncertain`

**Units:** Same unit as the input.

**It fails when:** The value is exactly zero. The slope there is not defined, so the result can be NaN. No error is returned.

**Example:** `Y := Absolute (X);`

### Exp

**In plain words:** Finds e raised to the value. Use it when your formula has this step and the input is a measured value.

**Call:** `function Exp (X : Uncertain) return Uncertain`

**Units:** No unit.

**It fails when:** The value is not any real number. The result is then NaN or infinite. No error is returned.

**Example:** `Y := Exp (X);`

### Exp2

**In plain words:** Finds 2 raised to the value. Use it when your formula has this step and the input is a measured value.

**Call:** `function Exp2 (X : Uncertain) return Uncertain`

**Units:** No unit.

**It fails when:** The value is not any real number. The result is then NaN or infinite. No error is returned.

**Example:** `Y := Exp2 (X);`

### Exp_M1

**In plain words:** Finds e raised to the value, minus 1, exact for small values. Use it when your formula has this step and the input is a measured value.

**Call:** `function Exp_M1 (X : Uncertain) return Uncertain`

**Units:** No unit.

**It fails when:** The value is not any real number. The result is then NaN or infinite. No error is returned.

**Example:** `Y := Exp_M1 (X);`

### Ln

**In plain words:** Finds the natural logarithm of the value. Use it when your formula has this step and the input is a measured value.

**Call:** `function Ln (X : Uncertain) return Uncertain`

**Units:** No unit.

**It fails when:** The value is not greater than zero. The result is then NaN or infinite. No error is returned.

**Example:** `Y := Ln (X);`

### Ln_1p

**In plain words:** Finds the natural logarithm of 1 plus the value, exact for small values. Use it when your formula has this step and the input is a measured value.

**Call:** `function Ln_1p (X : Uncertain) return Uncertain`

**Units:** No unit.

**It fails when:** The value is not greater than -1. The result is then NaN or infinite. No error is returned.

**Example:** `Y := Ln_1p (X);`

### Log10

**In plain words:** Finds the logarithm to base 10 of the value. Use it when your formula has this step and the input is a measured value.

**Call:** `function Log10 (X : Uncertain) return Uncertain`

**Units:** No unit.

**It fails when:** The value is not greater than zero. The result is then NaN or infinite. No error is returned.

**Example:** `Y := Log10 (X);`

### Log2

**In plain words:** Finds the logarithm to base 2 of the value. Use it when your formula has this step and the input is a measured value.

**Call:** `function Log2 (X : Uncertain) return Uncertain`

**Units:** No unit.

**It fails when:** The value is not greater than zero. The result is then NaN or infinite. No error is returned.

**Example:** `Y := Log2 (X);`

### Sqrt

**In plain words:** Finds the square root of the value. Use it when your formula has this step and the input is a measured value.

**Call:** `function Sqrt (X : Uncertain) return Uncertain`

**Units:** Result unit is the square root of the unit of X.

**It fails when:** The value is not zero or more. The result is then NaN or infinite. No error is returned.

**Example:** `Y := Sqrt (X);`

### Cbrt

**In plain words:** Finds the cube root of the value. Use it when your formula has this step and the input is a measured value.

**Call:** `function Cbrt (X : Uncertain) return Uncertain`

**Units:** Result unit is the cube root of the unit of X.

**It fails when:** The value is not any real number. The result is then NaN or infinite. No error is returned.

**Example:** `Y := Cbrt (X);`

### Sin

**In plain words:** Finds the sine of an angle. Use it when your formula has this step and the input is a measured value.

**Call:** `function Sin (X : Uncertain) return Uncertain`

**Units:** X is in radians.

**It fails when:** The value is not any angle in radians. The result is then NaN or infinite. No error is returned.

**Example:** `Y := Sin (X);`

### Cos

**In plain words:** Finds the cosine of an angle. Use it when your formula has this step and the input is a measured value.

**Call:** `function Cos (X : Uncertain) return Uncertain`

**Units:** X is in radians.

**It fails when:** The value is not any angle in radians. The result is then NaN or infinite. No error is returned.

**Example:** `Y := Cos (X);`

### Tan

**In plain words:** Finds the tangent of an angle. Use it when your formula has this step and the input is a measured value.

**Call:** `function Tan (X : Uncertain) return Uncertain`

**Units:** X is in radians.

**It fails when:** The value is not any angle in radians, but not near an odd multiple of pi/2. The result is then NaN or infinite. No error is returned.

**Example:** `Y := Tan (X);`

### Asin

**In plain words:** Finds the angle whose sine is the value. Use it when your formula has this step and the input is a measured value.

**Call:** `function Asin (X : Uncertain) return Uncertain`

**Units:** The result is in radians.

**It fails when:** The value is not -1 to 1. The result is then NaN or infinite. No error is returned.

**Example:** `Y := Asin (X);`

### Acos

**In plain words:** Finds the angle whose cosine is the value. Use it when your formula has this step and the input is a measured value.

**Call:** `function Acos (X : Uncertain) return Uncertain`

**Units:** The result is in radians.

**It fails when:** The value is not -1 to 1. The result is then NaN or infinite. No error is returned.

**Example:** `Y := Acos (X);`

### Atan

**In plain words:** Finds the angle whose tangent is the value. Use it when your formula has this step and the input is a measured value.

**Call:** `function Atan (X : Uncertain) return Uncertain`

**Units:** The result is in radians.

**It fails when:** The value is not any real number. The result is then NaN or infinite. No error is returned.

**Example:** `Y := Atan (X);`

### Sinh

**In plain words:** Finds the hyperbolic sine of the value. Use it when your formula has this step and the input is a measured value.

**Call:** `function Sinh (X : Uncertain) return Uncertain`

**Units:** No unit.

**It fails when:** The value is not any real number. The result is then NaN or infinite. No error is returned.

**Example:** `Y := Sinh (X);`

### Cosh

**In plain words:** Finds the hyperbolic cosine of the value. Use it when your formula has this step and the input is a measured value.

**Call:** `function Cosh (X : Uncertain) return Uncertain`

**Units:** No unit.

**It fails when:** The value is not any real number. The result is then NaN or infinite. No error is returned.

**Example:** `Y := Cosh (X);`

### Tanh

**In plain words:** Finds the hyperbolic tangent of the value. Use it when your formula has this step and the input is a measured value.

**Call:** `function Tanh (X : Uncertain) return Uncertain`

**Units:** No unit.

**It fails when:** The value is not any real number. The result is then NaN or infinite. No error is returned.

**Example:** `Y := Tanh (X);`

### Asinh

**In plain words:** Finds the inverse hyperbolic sine of the value. Use it when your formula has this step and the input is a measured value.

**Call:** `function Asinh (X : Uncertain) return Uncertain`

**Units:** No unit.

**It fails when:** The value is not any real number. The result is then NaN or infinite. No error is returned.

**Example:** `Y := Asinh (X);`

### Acosh

**In plain words:** Finds the inverse hyperbolic cosine of the value. Use it when your formula has this step and the input is a measured value.

**Call:** `function Acosh (X : Uncertain) return Uncertain`

**Units:** No unit.

**It fails when:** The value is not 1 or more. The result is then NaN or infinite. No error is returned.

**Example:** `Y := Acosh (X);`

### Atanh

**In plain words:** Finds the inverse hyperbolic tangent of the value. Use it when your formula has this step and the input is a measured value.

**Call:** `function Atanh (X : Uncertain) return Uncertain`

**Units:** No unit.

**It fails when:** The value is not greater than -1 and less than 1. The result is then NaN or infinite. No error is returned.

**Example:** `Y := Atanh (X);`

### Erf

**In plain words:** Finds the error function, which gives the chance that a normal measurement falls within a range. Use it when your formula has this step and the input is a measured value.

**Call:** `function Erf (X : Uncertain) return Uncertain`

**Units:** No unit.

**It fails when:** The value is not any real number. The result is then NaN or infinite. No error is returned.

**Example:** `Y := Erf (X);`

### Erfc

**In plain words:** Finds the complementary error function, which is one minus the error function. Use it when your formula has this step and the input is a measured value.

**Call:** `function Erfc (X : Uncertain) return Uncertain`

**Units:** No unit.

**It fails when:** The value is not any real number. The result is then NaN or infinite. No error is returned.

**Example:** `Y := Erfc (X);`

### Gamma

**In plain words:** Finds the gamma function, which extends the factorial to real numbers. Use it when your formula has this step and the input is a measured value.

**Call:** `function Gamma (X : Uncertain) return Uncertain`

**Units:** No unit.

**It fails when:** The value is not not zero and not a negative whole number. The result is then NaN or infinite. No error is returned.

**Example:** `Y := Gamma (X);`

### Covariance_Matrix

**In plain words:** Gives a table of how every pair in a list of results moves together. Use it to keep the full picture of a set of results.

**Call:** `function Covariance_Matrix (Values : Value_Vectors.Vector) return Matrix`

**Units:** Entry (I, J) has the unit of value I times the unit of value J.

**It fails when:** It does not fail.

**Example:** `M := Covariance_Matrix (Values);`

### Correlated_Values

**In plain words:** Makes a set of measured values that you know move together. Use it when you have a covariance table from an earlier fit or measurement.

**Call:** `function Correlated_Values (Means : Real_Array; Cov : Matrix) return Values_Result`

**Units:** Nominals and the diagonal of Cov follow the unit of each value.

**It fails when:** The table has the wrong size (`DimensionMismatch`), has an entry that is not finite (`NonFiniteCovariance`), is not symmetric (`NotSymmetric`) or is not positive semidefinite (`NotPositiveSemidefinite`).

**Example:** `R := Correlated_Values (Nominals, Cov);`

### Monte_Carlo

**In plain words:** Tries many random inputs through your formula. Use it to check that the quick method is good for your formula. The feature `mc` must be on.

**Call:** `function Monte_Carlo (Inputs : Value_Vectors.Vector; F : not null access function (X : Real_Array) return Real; Samples : Natural; Seed : Interfaces.Unsigned_64) return Mc_Result`

**Units:** The result has the unit that F returns.

**It fails when:** It gives NaN in all fields but `samples` when `samples` is 0, or when the covariance of the inputs cannot be factored. No error is returned.

**Example:** `R := Monte_Carlo (Inputs, F'Access, 10_000, 42);`

### Agrees_With

**In plain words:** Tells you if the quick method and the Monte Carlo method give the same spread. Use it after `monte_carlo`.

**Call:** `function Agrees_With (Item : Mc_Result; Linear : Uncertain; Rel_Tol : Real) return Boolean`

**Units:** Item and Linear share one unit. Rel_Tol has no unit.

**It fails when:** It returns `false` when a value is NaN or the tolerance is NaN.

**Example:** `Ok := Agrees_With (R, Y, 0.1);`

### Fits of data with uncertainties

These functions are in the generic child package `Ricemath_Uncertain.Numbers.Fit`. A fit returns a `Fit_Result` record. When `Success` is true it holds `Params`, the flat row-major `Cov`, `Chi2`, `Dof` and `Scale`. When `Success` is false it holds `Error`: `Too_Few_Points`, `Dimension_Mismatch`, `Non_Finite`, `Invalid_Uncertainty`, `Singular`, `Not_Positive_Definite`, `No_Degrees_Of_Freedom` or `No_Convergence`. `Scale_By_Reduced_Chi2` is `False` in the plain call.

### Fit_Line_Weighted

**In plain words:** Fits the straight line y = a + b x to data with y uncertainties.

**Call:** `function Fit_Line_Weighted (X, Y, Sy : Real_Array; Scale_By_Reduced_Chi2 : Boolean := False) return Fit_Result`

**Units:** `Params` and `Cov` follow the units of the model. `Chi2` has no unit.

**It fails when:** A `Fit_Result` with `Success` false names the error, for example `Invalid_Uncertainty` for a zero uncertainty.

**Example:** `R := Fit.Fit_Line_Weighted (X, Y, Sy);`

### Fit_Line_York

**In plain words:** Fits a straight line when x and y both have uncertainties. Pass an empty `Rho` for no correlation.

**Call:** `function Fit_Line_York (X, Y, Sx, Sy, Rho : Real_Array; Scale_By_Reduced_Chi2 : Boolean := False) return Fit_Result`

**Units:** `Params` and `Cov` follow the units of the model. `Chi2` has no unit.

**It fails when:** A `Fit_Result` with `Success` false names the error, for example `Invalid_Uncertainty` for a zero uncertainty.

**Example:** `R := Fit.Fit_Line_York (X, Y, Sx, Sy, Rho);`

### Fit_Polynomial

**In plain words:** Fits a polynomial of the degree you choose. `Params` run from the constant term.

**Call:** `function Fit_Polynomial (X, Y, Sy : Real_Array; Degree : Natural; Scale_By_Reduced_Chi2 : Boolean := False) return Fit_Result`

**Units:** `Params` and `Cov` follow the units of the model. `Chi2` has no unit.

**It fails when:** A `Fit_Result` with `Success` false names the error, for example `Invalid_Uncertainty` for a zero uncertainty.

**Example:** `R := Fit.Fit_Polynomial (X, Y, Sy, 2);`

### Fit_Linear_Model

**In plain words:** Fits any model that is linear in its parameters. The design is flat, row-major, with `P` columns.

**Call:** `function Fit_Linear_Model (Design : Real_Array; P : Positive; Y, Sy : Real_Array; Scale_By_Reduced_Chi2 : Boolean := False) return Fit_Result`

**Units:** `Params` and `Cov` follow the units of the model. `Chi2` has no unit.

**It fails when:** A `Fit_Result` with `Success` false names the error, for example `Invalid_Uncertainty` for a zero uncertainty.

**Example:** `R := Fit.Fit_Linear_Model (Design, 2, Y, Sy);`

### Fit_Gls

**In plain words:** Fits a linear model when the y errors are correlated. `Cov_Y` is flat, row-major.

**Call:** `function Fit_Gls (Design : Real_Array; P : Positive; Y, Cov_Y : Real_Array; Scale_By_Reduced_Chi2 : Boolean := False) return Fit_Result`

**Units:** `Params` and `Cov` follow the units of the model. `Chi2` has no unit.

**It fails when:** A `Fit_Result` with `Success` false names the error, for example `Invalid_Uncertainty` for a zero uncertainty.

**Example:** `R := Fit.Fit_Gls (Design, 2, Y, Cov_Y);`

### Line_Predict

**In plain words:** Gives the value and standard deviation of a fitted line at a new x.

**Call:** `function Line_Predict (Params, Cov : Real_Array; X : Real) return Prediction`

**Units:** `Params` and `Cov` follow the units of the model. `Chi2` has no unit.

**It fails when:** A `Fit_Result` with `Success` false names the error, for example `Invalid_Uncertainty` for a zero uncertainty.

**Example:** `P := Fit.Line_Predict (R.Params, R.Cov, 4.0);`

### Fit_Parameters

**In plain words:** Turns a fit result into correlated `Uncertain` values.

**Call:** `function Fit_Parameters (Params, Cov : Real_Array) return Values_Result`

**Units:** `Params` and `Cov` follow the units of the model. `Chi2` has no unit.

**It fails when:** A `Fit_Result` with `Success` false names the error, for example `Invalid_Uncertainty` for a zero uncertainty.

**Example:** `V := Fit.Fit_Parameters (R.Params, R.Cov);`

### Weighted mean and checks

These functions are in the generic child package `Numbers.Combine`, which has no parameter: `package C is new N.Combine;`. The plain forms take the inputs as independent. A result record has a `Success` flag. Read `Stats` when it is true and `Error` when it is false. The function `div` of the C library is the operator `/`.

### Weighted_Mean

**In plain words:** Combines several measurements of one quantity with weights 1/u^2 and checks that they agree.

**Call:** `function Weighted_Mean (Values, U : Real_Array) return Combine_Result`

**Units:** Values and uncertainties in one unit. `Chi2` and `Birge_Ratio` have no unit.

**It fails when:** A result with `Success` false names the error: `Empty` (no input), `Dimension_Mismatch` (lists of different length), `Non_Finite` (a value is NaN or infinite) or `Invalid_Uncertainty` (an uncertainty is not above 0).

**Example:** `R := C.Weighted_Mean ([10.0, 12.0], [1.0, 2.0]);`

### Weighted_Mean_Scaled

**In plain words:** The same, with the uncertainty scaled up when the inputs scatter more than their uncertainties say.

**Call:** `function Weighted_Mean_Scaled (Values, U : Real_Array) return Combine_Result`

**Units:** As `Weighted_Mean`; `U_External` is `U_Internal * max (1, Birge_Ratio)`.

**It fails when:** As `Weighted_Mean`.

**Example:** `R := C.Weighted_Mean_Scaled ([10.0, 12.0], [1.0, 2.0]);`

### Weighted_Mean_Correlated

**In plain words:** Weighted mean when the inputs have a covariance matrix (generalised least squares for a constant).

**Call:** `function Weighted_Mean_Correlated (Values, Cov : Real_Array) return Combine_Result`

**Units:** `Cov` is a flat, row-major n by n matrix in the unit of the values squared.

**It fails when:** A result with `Success` false names the error: `Empty` (no input), `Dimension_Mismatch` (lists of different length), `Non_Finite` (a value is NaN or infinite) or `Invalid_Uncertainty` (an uncertainty is not above 0). `Not_Positive_Definite` means that the matrix is not positive definite, for example full correlation.

**Example:** `R := C.Weighted_Mean_Correlated ([10.0, 12.0], [1.0, 0.0, 0.0, 4.0]);`

### Weights_Of_Mean

**In plain words:** Shows which input dominates: the weights w_i / sum w.

**Call:** `function Weights_Of_Mean (U : Real_Array) return Weights_Result`

**Units:** The weights have no unit and add up to 1.

**It fails when:** `Success` is false with `Empty` or `Invalid_Uncertainty`.

**Example:** `W := C.Weights_Of_Mean ([1.0, 2.0]);`

### Agrees_Within

**In plain words:** Tells whether two measurements agree within k standard deviations of their difference.

**Call:** `function Agrees_Within (A, U_A, B, U_B, Correlation, K : Real) return Agree_Result`

**Units:** `A`, `B`, `U_A` and `U_B` in one unit; `Correlation` and `K` have no unit.

**It fails when:** `Success` is false with `Non_Finite` for a value that is not finite, or `Invalid_Uncertainty` for `U <= 0`, a correlation outside -1 to 1 or `K < 0`.

**Example:** `G := C.Agrees_Within (10.0, 1.0, 12.0, 1.0, 0.0, 2.0);`

### Weighted_Mean_Of

**In plain words:** Weighted mean of values of the crate, keeping shared sources of uncertainty; the mean goes on in a propagation.

**Call:** `function Weighted_Mean_Of (Values : Value_Vectors.Vector) return Mean_Of_Result`

**Units:** `Mean` is a vector with one `Uncertain` (the mean); `Stats` is as for `Weighted_Mean`.

**It fails when:** `Success` is false as for `Weighted_Mean_Correlated`; inputs that are fully correlated or exact give `Not_Positive_Definite`.

**Example:** `M := C.Weighted_Mean_Of (Values);`

### Ratio interval

These functions are in the generic child package `Numbers.Ratio`, which has no parameter: `package R is new N.Ratio;`. They give honest limits (the interval of Fieller) for the ratio a/b of two measured numbers. A result record has a `Success` flag. Read `Value` when it is true and `Error` when it is false.

**Call:** `function Ratio_Interval_Call (A, U_A, B, U_B, Correlation, K : Real) return Ratio_Result`

`Value` is a `Ratio_Interval` record. Read its discriminant `Kind` first: `Bounded`, `Outside`, `At_Most`, `At_Least` or `Unlimited`. A limit that does not exist is absent in Ada: the record has a component only for the limits of its kind, so an absent limit is not a number and a read of it raises `Constraint_Error`. In C the same limit is NaN. `Bounded` has `Lower` and `Upper`. `Outside` has `Outside_At_Most` and `Outside_At_Least` (every ratio at or below the first, or at or above the second). `At_Most` has `Only_At_Most`. `At_Least` has `Only_At_Least`. `Unlimited` has no limit.

**Units:** `A`, `U_A`, `B` and `U_B` in one unit; the limits have the unit of a/b. `Correlation` and `K` have no unit; `K = 1.96` gives about 95 %.

**It fails when:** `Success` is false with `Non_Finite`, `Negative_Std_Dev`, `Invalid_Correlation` (outside -1 to 1), `Invalid_Factor` (`K` not above 0) or `Zero_Denominator` (`B` and `U_B` are both 0).

**Example:** `I := R.Ratio_Interval_Call (10.0, 0.5, 4.0, 0.8, 0.0, 1.96);`

**Call:** `function Ratio_Interval_Of (A, B : Uncertain; K : Real) return Ratio_Result`

The same for two `Uncertain` values. The covariance of their shared inputs gives the correlation. Errors are as for `Ratio_Interval_Call`.

**Example:** `I := R.Ratio_Interval_Of (A, B, 1.96);`

Ada has no standard fraction type, so a fraction is two exact numbers divided: `Exact (1.0) / Exact (3.0)` has no uncertainty.

### Line fits with intrinsic scatter and upper limits

These functions are in the generic child package `Ricemath_Uncertain.Numbers.Line_Scatter`. Make an instance with `package S is new Numbers.Line_Scatter;`. The fits take `X`, `Y`, `Sx`, `Sy` and `Rho` (all `Real_Array`; `Rho` may be empty for no correlation). `Sx` holds the x uncertainties and may hold zeros; `Sy` holds the y uncertainties. A fit returns a `Line_Result` record. When `Success` is true it holds `Params` (a, b), the flat row-major `Cov` and the fields of the function. When `Success` is false it holds `Error`, a `Fit_Error` as in the fits above. `Line_Chi2` and `Line_Ln_Likelihood` return a `Real_Result` with `Value`. Exact numbers stay fractions of integers, as in the Rust code.

**Call:** `function Fit_Line_Scatter (X, Y, Sx, Sy, Rho : Real_Array) return Line_Result`

**In plain words:** Finds the scatter in y that makes the reduced chi squared of the best line equal to 1.

**Result:** `Intrinsic_Sd` (in y units), `Chi2` and `Dof` (n - 2), with `Params` and `Cov`.

**It fails when:** There are fewer than 3 points, the lengths differ, a value is not finite or an uncertainty is not valid.

**Example:** the program below prints the line, the scatter, chi squared and the degrees of freedom.

```ada
R : constant S.Line_Result :=
  S.Fit_Line_Scatter
    ([0.0, 1.0, 2.0, 3.0, 4.0], [0.0, 1.5, 1.5, 3.5, 3.0],
     [0.0, 0.0, 0.0, 0.0, 0.0], [0.1, 0.1, 0.1, 0.1, 0.1], []);
```

```text
0.300 0.800 0.651 3.000 3
```

The values are `Params (1)`, `Params (2)`, `Intrinsic_Sd`, `Chi2` and `Dof`, each with 3 digits.

Other functions of the package, with the same inputs and errors:

- `Fit_Line_Bces (X, Y, Sx, Sy, Rho, Line)`: BCES line (`Y_On_X`, `X_On_Y`, `Bisector`, `Orthogonal`). Result: `Mean_X`, `Mean_Y`, `Intrinsic_Variance`.
- `Line_Chi2 (X, Y, Sx, Sy, Rho, Params, Intrinsic_Sd)`: chi squared of a given line.
- `Line_Ln_Likelihood (X, Y, Sx, Sy, Rho, Params, Intrinsic_Sd)`: natural log of the likelihood.
- `Line_Scatter_At_Chi2 (X, Y, Sx, Sy, Rho, Target_Chi2)`: smallest scatter for a chi squared not above the target.
- `Fit_Line_Scatter_Ml (X, Y, Sx, Sy, Rho)`: line and scatter by maximum likelihood (4 points or more). Result: `Intrinsic_Sd`, `Intrinsic_Variance`, `Variance_Sd` (when `Has_Variance_Sd`), `Ln_Likelihood`.
- `Fit_Line_Bayes (X, Y, Sx, Sy, Rho, Upper_Limit, Options)`: Bayesian line with upper limits in y, by a Gibbs sampler. `Options` has `Components`, `Burn_In`, `Samples`, `Thin` and `Seed`. Result: posterior means in `Params`, `Cov`, `Scatter_Mean`, `Scatter_Sd` and the `Chain`. `Line_Bayes_Work_Len (N, Components)` gives the work length of the Rust code.

## Release notes

- 0.1.1: the first Ada release. It has every public function of the Rust library except the batch and fixed-size ones. Install it with Alire.

## Licence

MIT OR Apache-2.0, at your option.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-uncertain/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-uncertain/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
