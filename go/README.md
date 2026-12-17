# uncertain, for Go

**Languages:** [Rust](https://github.com/ricemath/ricemath-uncertain/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-uncertain/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-uncertain/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-uncertain/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#java) | [Ada](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-uncertain/blob/main/cobol/README.md)

Every measurement has a small error. A tape measure may be wrong by a millimetre. A scale may be wrong by a gram. This library lets you write a formula with such numbers. It then tells you how big the error in the answer is.

Each number has a best guess and an uncertainty. The uncertainty tells you how far the true value can be from the guess. The library follows the uncertainty through each step of your formula.

For example, you measure a room that is 4.00 m long, with an error of 0.02 m, and 3.00 m wide, with an error of 0.01 m. You want the floor area. The library gives 12.00 square metres, and tells you the area is uncertain by about 0.07 square metres. You then know how much paint or floor board to buy.

Engineers, scientists, students and makers use it. You use it when your answer depends on measured numbers. This page is for the Go module.

## Install

The Go module `ricemath.com/uncertain` is not released yet. The command `go get` does not work today. Build it from a checkout of the repository:

```sh
git clone https://github.com/ricemath/ricemath-uncertain.git
cd ricemath-uncertain/go
go test ./...
```

To use the module in your own program, put your program in a Go workspace with the checkout:

```sh
mkdir myapp && cd myapp
go mod init example.com/myapp
go work init . ../ricemath-uncertain/go
```

Then add this import line to your program:

```go
import uncertain "ricemath.com/uncertain"
```

Supported versions and platforms:

- Go 1.24 or newer. The `go` line of [go.mod](https://github.com/ricemath/ricemath-uncertain/blob/main/go/go.mod) names the version.
- Any platform that Go supports. The module is pure Go. It needs no cgo, no C compiler and no other module.

## Quick start

This program makes two measured values, adds them and multiplies them. It prints the result and its uncertainty:

```go
package main

import (
	"fmt"

	uncertain "ricemath.com/uncertain"
)

func main() {
	x, err := uncertain.New(3, 0.4)
	if err != nil {
		panic(err)
	}
	y, err := uncertain.New(2, 0.3)
	if err != nil {
		panic(err)
	}
	sum, product := x.Add(y), x.Mul(y)
	fmt.Printf("sum: %.3g +/- %.3g\n", sum.Nominal(), sum.StdDev())
	fmt.Printf("product: %.3g +/- %.3g\n", product.Nominal(), product.StdDev())
}
```

```text
sum: 5 +/- 0.5
product: 6 +/- 1.2
```

This program shows the errors. `New` gives an error for a negative uncertainty. The batch functions give an error for slices of different length:

```go
package main

import (
	"errors"
	"fmt"

	uncertain "ricemath.com/uncertain"
)

func main() {
	_, err := uncertain.New(1, -0.1)
	fmt.Println("error:", err)
	fmt.Println("invalid deviation:", errors.Is(err, uncertain.ErrInvalidStdDev))
	var length *uncertain.LengthMismatchError
	err = uncertain.AddBatch(make([]uncertain.Fixed[float64], 2), make([]uncertain.Fixed[float64], 1), make([]uncertain.Fixed[float64], 2))
	fmt.Println("length mismatch:", errors.As(err, &length), length.A, length.B, length.Out)
}
```

```text
error: standard deviation must be nonnegative and not NaN
invalid deviation: true
length mismatch: true 2 1 2
```

## Functions

Each function has its own section below. The table is the index. In the Go module most functions are methods of the type `Uncertain`: you call them on a value, as in `x.Sqrt()`. A few are free functions, as in `uncertain.Covariance(a, b)`. The examples skip the error check when they call `New`, to stay short. A real program must check it.

| Name | Use |
|---|---|
| [`New`](#new) | Makes a measured value from your best guess and its uncertainty. |
| [`Exact`](#exact) | Makes a constant for a fixed-size calculation. |
| [`Nominal`](#nominal) | Tells you the best guess of a value. |
| [`StdDev`](#stddev) | Tells you how uncertain a value is. |
| [`Variance`](#variance) | Tells you the spread of a value as a squared number. |
| [`Derivatives`](#derivatives) | Tells you which inputs a value depends on, and how strongly. |
| [`Add`](#add) | Gives a sum of two values. |
| [`Sub`](#sub) | Gives a difference of two values. |
| [`Mul`](#mul) | Gives a product of two values. |
| [`Div`](#div) | Gives a quotient of two values. |
| [`Neg`](#neg) | Changes the sign of a value. |
| [`AddFloat`](#addfloat) | Same as `Add`, but the second number is an exact `float64` with no uncertainty. |
| [`SubFloat`](#subfloat) | Same as `Sub`, but the second number is an exact `float64` with no uncertainty. |
| [`MulFloat`](#mulfloat) | Same as `Mul`, but the second number is an exact `float64` with no uncertainty. |
| [`DivFloat`](#divfloat) | Same as `Div`, but the second number is an exact `float64` with no uncertainty. |
| [`Exp`](#exp) | Finds e raised to the value. |
| [`Exp2`](#exp2) | Finds 2 raised to the value. |
| [`ExpM1`](#expm1) | Finds e raised to the value, minus 1, exact for small values. |
| [`Ln`](#ln) | Finds the natural logarithm of the value. |
| [`Ln1p`](#ln1p) | Finds the natural logarithm of 1 plus the value, exact for small values. |
| [`Log10`](#log10) | Finds the logarithm to base 10 of the value. |
| [`Log2`](#log2) | Finds the logarithm to base 2 of the value. |
| [`Sqrt`](#sqrt) | Finds the square root of the value. |
| [`Cbrt`](#cbrt) | Finds the cube root of the value. |
| [`Sin`](#sin) | Finds the sine of an angle. |
| [`Cos`](#cos) | Finds the cosine of an angle. |
| [`Tan`](#tan) | Finds the tangent of an angle. |
| [`Asin`](#asin) | Finds the angle whose sine is the value. |
| [`Acos`](#acos) | Finds the angle whose cosine is the value. |
| [`Atan`](#atan) | Finds the angle whose tangent is the value. |
| [`Sinh`](#sinh) | Finds the hyperbolic sine of the value. |
| [`Cosh`](#cosh) | Finds the hyperbolic cosine of the value. |
| [`Tanh`](#tanh) | Finds the hyperbolic tangent of the value. |
| [`Asinh`](#asinh) | Finds the inverse hyperbolic sine of the value. |
| [`Acosh`](#acosh) | Finds the inverse hyperbolic cosine of the value. |
| [`Atanh`](#atanh) | Finds the inverse hyperbolic tangent of the value. |
| [`Abs`](#abs) | Gives the size of a value and drops its sign. |
| [`Erf`](#erf) | Finds the error function, which gives the chance that a normal measurement falls within a range. |
| [`Erfc`](#erfc) | Finds the complementary error function, which is one minus the error function. |
| [`Gamma`](#gamma) | Finds the gamma function, which extends the factorial to real numbers. |
| [`Log`](#log) | Takes the logarithm of a value to a base that you choose. |
| [`Powi`](#powi) | Raises a value to a whole-number power. |
| [`Powf`](#powf) | Raises a value to a fixed real power. |
| [`Pow`](#pow) | Raises one uncertain value to the power of another uncertain value. |
| [`Atan2`](#atan2) | Finds the angle of a point from its two coordinates. |
| [`Hypot`](#hypot) | Finds the length of the long side of a right triangle from the two short sides. |
| [`Covariance`](#covariance) | Tells you how much two results move together. |
| [`Correlation`](#correlation) | Tells you how strongly two results move together, as a number from -1 to 1. |
| [`CovarianceMatrix`](#covariancematrix) | Gives a table of how every pair in a list of results moves together. |
| [`CorrelatedValues`](#correlatedvalues) | Makes a set of measured values that you know move together. |
| [`InputN`](#inputn) | Makes a measured value for a fixed-size calculation. |
| [`ExactN`](#exactn) | Makes a constant for a fixed-size calculation. |
| [`CorrelatedN`](#correlatedn) | Makes a set of fixed-size values that move together, from a covariance table. |
| [`AddBatch`](#addbatch) | Adds two lists of values, item by item. |
| [`SubBatch`](#subbatch) | Subtracts two lists of values, item by item. |
| [`MulBatch`](#mulbatch) | Multiplies two lists of values, item by item. |
| [`DivBatch`](#divbatch) | Divides two lists of values, item by item. |
| [`CovarianceBatch`](#covariancebatch) | Finds how pairs of items move together, item by item. |
| [`VarianceBatch`](#variancebatch) | Finds the spread of each item in a list. |
| [`MonteCarlo`](#montecarlo) | Tries many random inputs through your formula. |
| [`AgreesWith`](#agreeswith) | Tells you if the quick method and the Monte Carlo method give the same spread and the same mean. |

Not in this language: batch_kernel, propagate_numeric, propagate, propagate_many

### `New`

**In plain words:** Makes a measured value from your best guess and its uncertainty. Use it for each input that you measured.

**Call:** `func New(nominal, stdDev float64) (Uncertain, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nominal` | `float64` | any unit | The best guess. | Any `float64`. |
| `stdDev` | `float64` | same unit as `nominal` | The uncertainty (standard deviation). | Zero or more. Not NaN. |

**Result:** `Uncertain`: an independent value with derivative 1. The function also returns an `error`.

**Errors:** `ErrInvalidStdDev`: `stdDev` is negative or NaN. Give a `stdDev` of zero or more. `ErrVarIDExhausted`: all input identities are used. Make fewer independent inputs.

**Single precision:** Use `InputN` to make an input of type `Fixed[float32]` or `Fixed[float64]`.

**Example:**

```go
x, err := uncertain.New(3, 0.4)
if err != nil {
	panic(err)
}
fmt.Printf("%.3g +/- %.3g\n", x.Nominal(), x.StdDev())
```

```text
3 +/- 0.4
```

**Method:** It stores the value, and gives the value a new identity with derivative 1.

### `Exact`

**In plain words:** Makes a constant for a fixed-size calculation.

**Call:** `func Exact(v float64) Uncertain`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v` | `float64` | any unit | The number. | Any `float64`, also infinity and NaN. |

**Result:** `Uncertain` with uncertainty zero.

**Errors:** None. The function does not fail.

**Single precision:** Use `ExactN` to make a constant of type `Fixed[float32]` or `Fixed[float64]`.

**Example:**

```go
c := uncertain.Exact(2.5)
fmt.Printf("%.3g +/- %.3g\n", c.Nominal(), c.StdDev())
```

```text
2.5 +/- 0
```

**Method:** It stores the value with all derivatives zero.

### `Nominal`

**In plain words:** Tells you the best guess of a value. Use it when you want the plain number.

**Call:** `func (u Uncertain) Nominal() float64`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `Uncertain` | any unit | The value that you call the method on. | None. |

**Result:** `float64`, in the unit of the value. The best guess.

**Errors:** None. The method returns no error.

**Single precision:** `Fixed[float32]` has the method `Nominal` with the same meaning. It works in single precision.

**Example:**

```go
x, _ := uncertain.New(3, 0.4)
fmt.Println(x.Nominal())
```

```text
3
```

**Method:** It returns the stored value.

### `StdDev`

**In plain words:** Tells you how uncertain a value is. Use it when you want the size of the spread.

**Call:** `func (u Uncertain) StdDev() float64`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `Uncertain` | any unit | The value that you call the method on. | None. |

**Result:** `float64`, in the unit of the value. The standard deviation.

**Errors:** None. The method returns no error.

**Single precision:** `Fixed[float32]` has the method `StdDev` with the same meaning. It works in single precision.

**Example:**

```go
x, _ := uncertain.New(3, 0.4)
fmt.Printf("%.3g\n", x.StdDev())
```

```text
0.4
```

**Method:** It combines the stored derivatives with the input uncertainties, as a square root of a sum of squares.

### `Variance`

**In plain words:** Tells you the spread of a value as a squared number. Use it when you add or compare spreads.

**Call:** `func (u Uncertain) Variance() float64`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `Uncertain` | any unit | The value that you call the method on. | None. |

**Result:** `float64`, in the unit of the value squared. The standard deviation multiplied by itself.

**Errors:** None. The method returns no error.

**Single precision:** `Fixed[float32]` has the method `Variance` with the same meaning. It works in single precision.

**Example:**

```go
x, _ := uncertain.New(3, 0.4)
fmt.Printf("%.3g\n", x.Variance())
```

```text
0.16
```

**Method:** It is the covariance of the value with itself.

### `Derivatives`

**In plain words:** Tells you which inputs a value depends on, and how strongly. Use it to find which input adds most to the uncertainty.

**Call:** `func (u Uncertain) Derivatives() []Derivative`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `Uncertain` | any unit | The value that you call the method on. | None. |

**Result:** `[]Derivative`, in order of input identity. Each `Derivative` has the field `ID` (`VarID`, the input identity) and the field `Value` (`float64`, the slope for that input). The slice is a copy.

**Errors:** None. The method returns no error.

**Single precision:** `Fixed[float32]` has the method `Derivatives` with the same meaning. It works in single precision.

**Example:**

```go
x, _ := uncertain.New(3, 0.4)
y := x.MulFloat(2)
fmt.Println(y.Derivatives()[0].Value)
```

```text
2
```

**Method:** It returns the stored first-order derivatives.

### `Add`

**In plain words:** Gives a sum of two values. Use it in place of the operator `+`.

**Call:** `func (u Uncertain) Add(b Uncertain) Uncertain`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `Uncertain` | any unit | The left value. | None. |
| `b` | `Uncertain` | same unit as `u` for Add and Sub, any unit for Mul and Div | The right value. | For Div: a `b` of zero gives infinity or NaN. |

**Result:** `Uncertain`. The result keeps the shared inputs of `u` and `b`.

**Errors:** None. The method returns no error. A zero divisor in `Div` gives infinity or NaN.

**Single precision:** `Fixed[float32]` has the method `Add` with the same meaning. It works in single precision.

**Example:**

```go
x, _ := uncertain.New(3, 0.4)
w, _ := uncertain.New(2, 0.3)
z := x.Add(w)
fmt.Printf("%.4g +/- %.2g\n", z.Nominal(), z.StdDev())
```

```text
5 +/- 0.5
```

**Method:** It adds the nominal values and the derivatives.

### `Sub`

**In plain words:** Gives a difference of two values. Use it in place of the operator `-`.

**Call:** `func (u Uncertain) Sub(b Uncertain) Uncertain`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `Uncertain` | any unit | The left value. | None. |
| `b` | `Uncertain` | same unit as `u` for Add and Sub, any unit for Mul and Div | The right value. | For Div: a `b` of zero gives infinity or NaN. |

**Result:** `Uncertain`. The result keeps the shared inputs of `u` and `b`.

**Errors:** None. The method returns no error. A zero divisor in `Div` gives infinity or NaN.

**Single precision:** `Fixed[float32]` has the method `Sub` with the same meaning. It works in single precision.

**Example:**

```go
x, _ := uncertain.New(3, 0.4)
w, _ := uncertain.New(2, 0.3)
z := x.Sub(w)
fmt.Printf("%.4g +/- %.2g\n", z.Nominal(), z.StdDev())
```

```text
1 +/- 0.5
```

**Method:** It subtracts the nominal values and the derivatives.

### `Mul`

**In plain words:** Gives a product of two values. Use it in place of the operator `*`.

**Call:** `func (u Uncertain) Mul(b Uncertain) Uncertain`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `Uncertain` | any unit | The left value. | None. |
| `b` | `Uncertain` | same unit as `u` for Add and Sub, any unit for Mul and Div | The right value. | For Div: a `b` of zero gives infinity or NaN. |

**Result:** `Uncertain`. The result keeps the shared inputs of `u` and `b`.

**Errors:** None. The method returns no error. A zero divisor in `Div` gives infinity or NaN.

**Single precision:** `Fixed[float32]` has the method `Mul` with the same meaning. It works in single precision.

**Example:**

```go
x, _ := uncertain.New(3, 0.4)
w, _ := uncertain.New(2, 0.3)
z := x.Mul(w)
fmt.Printf("%.4g +/- %.2g\n", z.Nominal(), z.StdDev())
```

```text
6 +/- 1.2
```

**Method:** It multiplies the nominal values and uses the product rule for the derivatives.

### `Div`

**In plain words:** Gives a quotient of two values. Use it in place of the operator `/`.

**Call:** `func (u Uncertain) Div(b Uncertain) Uncertain`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `Uncertain` | any unit | The left value. | None. |
| `b` | `Uncertain` | same unit as `u` for Add and Sub, any unit for Mul and Div | The right value. | For Div: a `b` of zero gives infinity or NaN. |

**Result:** `Uncertain`. The result keeps the shared inputs of `u` and `b`.

**Errors:** None. The method returns no error. A zero divisor in `Div` gives infinity or NaN.

**Single precision:** `Fixed[float32]` has the method `Div` with the same meaning. It works in single precision.

**Example:**

```go
x, _ := uncertain.New(3, 0.4)
w, _ := uncertain.New(2, 0.3)
z := x.Div(w)
fmt.Printf("%.4g +/- %.2g\n", z.Nominal(), z.StdDev())
```

```text
1.5 +/- 0.3
```

**Method:** It divides the nominal values and uses the quotient rule for the derivatives.

### `Neg`

**In plain words:** Changes the sign of a value. The uncertainty stays the same.

**Call:** `func (u Uncertain) Neg() Uncertain`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `Uncertain` | any unit | The value that you call the method on. | None. |

**Result:** `Uncertain`, the negative of `u`.

**Errors:** None. The method returns no error.

**Single precision:** `Fixed[float32]` has the method `Neg` with the same meaning. It works in single precision.

**Example:**

```go
x, _ := uncertain.New(3, 0.4)
y := x.Neg()
fmt.Printf("%.4g +/- %.2g\n", y.Nominal(), y.StdDev())
```

```text
-3 +/- 0.4
```

**Method:** It negates the nominal value and the derivatives.

### `AddFloat`

**In plain words:** Same as `Add`, but the second number is an exact `float64` with no uncertainty.

**Call:** `func (u Uncertain) AddFloat(f float64) Uncertain`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `Uncertain` | any unit | The value that you call the method on. | None. |
| `f` | `float64` | any unit | An exact number. | Any `float64`. For DivFloat: zero gives infinity or NaN. |

**Result:** `Uncertain`.

**Errors:** None. The method returns no error.

**Single precision:** `Fixed[float32]` has the method `AddFloat` with the same meaning. It works in single precision.

**Example:**

```go
x, _ := uncertain.New(3, 0.4)
y := x.AddFloat(2)
fmt.Printf("%.4g +/- %.2g\n", y.Nominal(), y.StdDev())
```

```text
5 +/- 0.4
```

**Method:** It calls `Add` with `Exact(f)`.

### `SubFloat`

**In plain words:** Same as `Sub`, but the second number is an exact `float64` with no uncertainty.

**Call:** `func (u Uncertain) SubFloat(f float64) Uncertain`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `Uncertain` | any unit | The value that you call the method on. | None. |
| `f` | `float64` | any unit | An exact number. | Any `float64`. For DivFloat: zero gives infinity or NaN. |

**Result:** `Uncertain`.

**Errors:** None. The method returns no error.

**Single precision:** `Fixed[float32]` has the method `SubFloat` with the same meaning. It works in single precision.

**Example:**

```go
x, _ := uncertain.New(3, 0.4)
y := x.SubFloat(2)
fmt.Printf("%.4g +/- %.2g\n", y.Nominal(), y.StdDev())
```

```text
1 +/- 0.4
```

**Method:** It calls `Sub` with `Exact(f)`.

### `MulFloat`

**In plain words:** Same as `Mul`, but the second number is an exact `float64` with no uncertainty.

**Call:** `func (u Uncertain) MulFloat(f float64) Uncertain`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `Uncertain` | any unit | The value that you call the method on. | None. |
| `f` | `float64` | any unit | An exact number. | Any `float64`. For DivFloat: zero gives infinity or NaN. |

**Result:** `Uncertain`.

**Errors:** None. The method returns no error.

**Single precision:** `Fixed[float32]` has the method `MulFloat` with the same meaning. It works in single precision.

**Example:**

```go
x, _ := uncertain.New(3, 0.4)
y := x.MulFloat(2)
fmt.Printf("%.4g +/- %.2g\n", y.Nominal(), y.StdDev())
```

```text
6 +/- 0.8
```

**Method:** It calls `Mul` with `Exact(f)`.

### `DivFloat`

**In plain words:** Same as `Div`, but the second number is an exact `float64` with no uncertainty.

**Call:** `func (u Uncertain) DivFloat(f float64) Uncertain`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `Uncertain` | any unit | The value that you call the method on. | None. |
| `f` | `float64` | any unit | An exact number. | Any `float64`. For DivFloat: zero gives infinity or NaN. |

**Result:** `Uncertain`.

**Errors:** None. The method returns no error.

**Single precision:** `Fixed[float32]` has the method `DivFloat` with the same meaning. It works in single precision.

**Example:**

```go
x, _ := uncertain.New(3, 0.4)
y := x.DivFloat(2)
fmt.Printf("%.4g +/- %.2g\n", y.Nominal(), y.StdDev())
```

```text
1.5 +/- 0.2
```

**Method:** It calls `Div` with `Exact(f)`.

### `Exp`

**In plain words:** Finds e raised to the value. Use it when your formula has this step and the input is a measured value.

**Call:** `func (u Uncertain) Exp() Uncertain`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `Uncertain` | no unit | The value that you call the method on. | Any real number. |

**Result:** `Uncertain`.

**Errors:** None. The method returns no error. Outside the limits the result is NaN or infinity.

**Single precision:** `Fixed[float32]` has the method `Exp` with the same meaning. It works in single precision.

**Example:**

```go
x, _ := uncertain.New(1, 0.01)
y := x.Exp()
fmt.Printf("%.4g +/- %.2g\n", y.Nominal(), y.StdDev())
```

```text
2.718 +/- 0.027
```

**Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `Exp2`

**In plain words:** Finds 2 raised to the value. Use it when your formula has this step and the input is a measured value.

**Call:** `func (u Uncertain) Exp2() Uncertain`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `Uncertain` | no unit | The value that you call the method on. | Any real number. |

**Result:** `Uncertain`.

**Errors:** None. The method returns no error. Outside the limits the result is NaN or infinity.

**Single precision:** `Fixed[float32]` has the method `Exp2` with the same meaning. It works in single precision.

**Example:**

```go
x, _ := uncertain.New(3, 0.01)
y := x.Exp2()
fmt.Printf("%.4g +/- %.2g\n", y.Nominal(), y.StdDev())
```

```text
8 +/- 0.055
```

**Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `ExpM1`

**In plain words:** Finds e raised to the value, minus 1, exact for small values. Use it when your formula has this step and the input is a measured value.

**Call:** `func (u Uncertain) ExpM1() Uncertain`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `Uncertain` | no unit | The value that you call the method on. | Any real number. |

**Result:** `Uncertain`.

**Errors:** None. The method returns no error. Outside the limits the result is NaN or infinity.

**Single precision:** `Fixed[float32]` has the method `ExpM1` with the same meaning. It works in single precision.

**Example:**

```go
x, _ := uncertain.New(0.1, 0.01)
y := x.ExpM1()
fmt.Printf("%.4g +/- %.2g\n", y.Nominal(), y.StdDev())
```

```text
0.1052 +/- 0.011
```

**Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `Ln`

**In plain words:** Finds the natural logarithm of the value. Use it when your formula has this step and the input is a measured value.

**Call:** `func (u Uncertain) Ln() Uncertain`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `Uncertain` | no unit | The value that you call the method on. | More than zero. |

**Result:** `Uncertain`.

**Errors:** None. The method returns no error. Outside the limits the result is NaN or infinity.

**Single precision:** `Fixed[float32]` has the method `Ln` with the same meaning. It works in single precision.

**Example:**

```go
x, _ := uncertain.New(2, 0.01)
y := x.Ln()
fmt.Printf("%.4g +/- %.2g\n", y.Nominal(), y.StdDev())
```

```text
0.6931 +/- 0.005
```

**Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `Ln1p`

**In plain words:** Finds the natural logarithm of 1 plus the value, exact for small values. Use it when your formula has this step and the input is a measured value.

**Call:** `func (u Uncertain) Ln1p() Uncertain`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `Uncertain` | no unit | The value that you call the method on. | More than -1. |

**Result:** `Uncertain`.

**Errors:** None. The method returns no error. Outside the limits the result is NaN or infinity.

**Single precision:** `Fixed[float32]` has the method `Ln1p` with the same meaning. It works in single precision.

**Example:**

```go
x, _ := uncertain.New(0.5, 0.01)
y := x.Ln1p()
fmt.Printf("%.4g +/- %.2g\n", y.Nominal(), y.StdDev())
```

```text
0.4055 +/- 0.0067
```

**Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `Log10`

**In plain words:** Finds the logarithm to base 10 of the value. Use it when your formula has this step and the input is a measured value.

**Call:** `func (u Uncertain) Log10() Uncertain`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `Uncertain` | no unit | The value that you call the method on. | More than zero. |

**Result:** `Uncertain`.

**Errors:** None. The method returns no error. Outside the limits the result is NaN or infinity.

**Single precision:** `Fixed[float32]` has the method `Log10` with the same meaning. It works in single precision.

**Example:**

```go
x, _ := uncertain.New(100, 0.01)
y := x.Log10()
fmt.Printf("%.4g +/- %.2g\n", y.Nominal(), y.StdDev())
```

```text
2 +/- 4.3e-05
```

**Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `Log2`

**In plain words:** Finds the logarithm to base 2 of the value. Use it when your formula has this step and the input is a measured value.

**Call:** `func (u Uncertain) Log2() Uncertain`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `Uncertain` | no unit | The value that you call the method on. | More than zero. |

**Result:** `Uncertain`.

**Errors:** None. The method returns no error. Outside the limits the result is NaN or infinity.

**Single precision:** `Fixed[float32]` has the method `Log2` with the same meaning. It works in single precision.

**Example:**

```go
x, _ := uncertain.New(8, 0.01)
y := x.Log2()
fmt.Printf("%.4g +/- %.2g\n", y.Nominal(), y.StdDev())
```

```text
3 +/- 0.0018
```

**Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `Sqrt`

**In plain words:** Finds the square root of the value. Use it when your formula has this step and the input is a measured value.

**Call:** `func (u Uncertain) Sqrt() Uncertain`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `Uncertain` | any unit | The value that you call the method on. | Zero or more. |

**Result:** `Uncertain`.

**Errors:** None. The method returns no error. Outside the limits the result is NaN or infinity.

**Single precision:** `Fixed[float32]` has the method `Sqrt` with the same meaning. It works in single precision.

**Example:**

```go
x, _ := uncertain.New(4, 0.01)
y := x.Sqrt()
fmt.Printf("%.4g +/- %.2g\n", y.Nominal(), y.StdDev())
```

```text
2 +/- 0.0025
```

**Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `Cbrt`

**In plain words:** Finds the cube root of the value. Use it when your formula has this step and the input is a measured value.

**Call:** `func (u Uncertain) Cbrt() Uncertain`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `Uncertain` | any unit | The value that you call the method on. | Any real number. |

**Result:** `Uncertain`.

**Errors:** None. The method returns no error. Outside the limits the result is NaN or infinity.

**Single precision:** `Fixed[float32]` has the method `Cbrt` with the same meaning. It works in single precision.

**Example:**

```go
x, _ := uncertain.New(8, 0.01)
y := x.Cbrt()
fmt.Printf("%.4g +/- %.2g\n", y.Nominal(), y.StdDev())
```

```text
2 +/- 0.00083
```

**Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `Sin`

**In plain words:** Finds the sine of an angle. Use it when your formula has this step and the input is a measured value.

**Call:** `func (u Uncertain) Sin() Uncertain`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `Uncertain` | radian | The value that you call the method on. | Any real number. |

**Result:** `Uncertain`.

**Errors:** None. The method returns no error. Outside the limits the result is NaN or infinity.

**Single precision:** `Fixed[float32]` has the method `Sin` with the same meaning. It works in single precision.

**Example:**

```go
x, _ := uncertain.New(0.5, 0.01)
y := x.Sin()
fmt.Printf("%.4g +/- %.2g\n", y.Nominal(), y.StdDev())
```

```text
0.4794 +/- 0.0088
```

**Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `Cos`

**In plain words:** Finds the cosine of an angle. Use it when your formula has this step and the input is a measured value.

**Call:** `func (u Uncertain) Cos() Uncertain`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `Uncertain` | radian | The value that you call the method on. | Any real number. |

**Result:** `Uncertain`.

**Errors:** None. The method returns no error. Outside the limits the result is NaN or infinity.

**Single precision:** `Fixed[float32]` has the method `Cos` with the same meaning. It works in single precision.

**Example:**

```go
x, _ := uncertain.New(0.5, 0.01)
y := x.Cos()
fmt.Printf("%.4g +/- %.2g\n", y.Nominal(), y.StdDev())
```

```text
0.8776 +/- 0.0048
```

**Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `Tan`

**In plain words:** Finds the tangent of an angle. Use it when your formula has this step and the input is a measured value.

**Call:** `func (u Uncertain) Tan() Uncertain`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `Uncertain` | radian | The value that you call the method on. | Any real number. Not an odd multiple of pi/2. |

**Result:** `Uncertain`.

**Errors:** None. The method returns no error. Outside the limits the result is NaN or infinity.

**Single precision:** `Fixed[float32]` has the method `Tan` with the same meaning. It works in single precision.

**Example:**

```go
x, _ := uncertain.New(0.5, 0.01)
y := x.Tan()
fmt.Printf("%.4g +/- %.2g\n", y.Nominal(), y.StdDev())
```

```text
0.5463 +/- 0.013
```

**Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `Asin`

**In plain words:** Finds the angle whose sine is the value. Use it when your formula has this step and the input is a measured value.

**Call:** `func (u Uncertain) Asin() Uncertain`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `Uncertain` | no unit | The value that you call the method on. | From -1 to 1. |

**Result:** `Uncertain`, in radians.

**Errors:** None. The method returns no error. Outside the limits the result is NaN or infinity.

**Single precision:** `Fixed[float32]` has the method `Asin` with the same meaning. It works in single precision.

**Example:**

```go
x, _ := uncertain.New(0.5, 0.01)
y := x.Asin()
fmt.Printf("%.4g +/- %.2g\n", y.Nominal(), y.StdDev())
```

```text
0.5236 +/- 0.012
```

**Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `Acos`

**In plain words:** Finds the angle whose cosine is the value. Use it when your formula has this step and the input is a measured value.

**Call:** `func (u Uncertain) Acos() Uncertain`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `Uncertain` | no unit | The value that you call the method on. | From -1 to 1. |

**Result:** `Uncertain`, in radians.

**Errors:** None. The method returns no error. Outside the limits the result is NaN or infinity.

**Single precision:** `Fixed[float32]` has the method `Acos` with the same meaning. It works in single precision.

**Example:**

```go
x, _ := uncertain.New(0.5, 0.01)
y := x.Acos()
fmt.Printf("%.4g +/- %.2g\n", y.Nominal(), y.StdDev())
```

```text
1.047 +/- 0.012
```

**Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `Atan`

**In plain words:** Finds the angle whose tangent is the value. Use it when your formula has this step and the input is a measured value.

**Call:** `func (u Uncertain) Atan() Uncertain`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `Uncertain` | no unit | The value that you call the method on. | Any real number. |

**Result:** `Uncertain`, in radians.

**Errors:** None. The method returns no error. Outside the limits the result is NaN or infinity.

**Single precision:** `Fixed[float32]` has the method `Atan` with the same meaning. It works in single precision.

**Example:**

```go
x, _ := uncertain.New(0.5, 0.01)
y := x.Atan()
fmt.Printf("%.4g +/- %.2g\n", y.Nominal(), y.StdDev())
```

```text
0.4636 +/- 0.008
```

**Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `Sinh`

**In plain words:** Finds the hyperbolic sine of the value. Use it when your formula has this step and the input is a measured value.

**Call:** `func (u Uncertain) Sinh() Uncertain`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `Uncertain` | no unit | The value that you call the method on. | Any real number. |

**Result:** `Uncertain`.

**Errors:** None. The method returns no error. Outside the limits the result is NaN or infinity.

**Single precision:** `Fixed[float32]` has the method `Sinh` with the same meaning. It works in single precision.

**Example:**

```go
x, _ := uncertain.New(0.5, 0.01)
y := x.Sinh()
fmt.Printf("%.4g +/- %.2g\n", y.Nominal(), y.StdDev())
```

```text
0.5211 +/- 0.011
```

**Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `Cosh`

**In plain words:** Finds the hyperbolic cosine of the value. Use it when your formula has this step and the input is a measured value.

**Call:** `func (u Uncertain) Cosh() Uncertain`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `Uncertain` | no unit | The value that you call the method on. | Any real number. |

**Result:** `Uncertain`.

**Errors:** None. The method returns no error. Outside the limits the result is NaN or infinity.

**Single precision:** `Fixed[float32]` has the method `Cosh` with the same meaning. It works in single precision.

**Example:**

```go
x, _ := uncertain.New(0.5, 0.01)
y := x.Cosh()
fmt.Printf("%.4g +/- %.2g\n", y.Nominal(), y.StdDev())
```

```text
1.128 +/- 0.0052
```

**Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `Tanh`

**In plain words:** Finds the hyperbolic tangent of the value. Use it when your formula has this step and the input is a measured value.

**Call:** `func (u Uncertain) Tanh() Uncertain`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `Uncertain` | no unit | The value that you call the method on. | Any real number. |

**Result:** `Uncertain`.

**Errors:** None. The method returns no error. Outside the limits the result is NaN or infinity.

**Single precision:** `Fixed[float32]` has the method `Tanh` with the same meaning. It works in single precision.

**Example:**

```go
x, _ := uncertain.New(0.5, 0.01)
y := x.Tanh()
fmt.Printf("%.4g +/- %.2g\n", y.Nominal(), y.StdDev())
```

```text
0.4621 +/- 0.0079
```

**Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `Asinh`

**In plain words:** Finds the inverse hyperbolic sine of the value. Use it when your formula has this step and the input is a measured value.

**Call:** `func (u Uncertain) Asinh() Uncertain`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `Uncertain` | no unit | The value that you call the method on. | Any real number. |

**Result:** `Uncertain`.

**Errors:** None. The method returns no error. Outside the limits the result is NaN or infinity.

**Single precision:** `Fixed[float32]` has the method `Asinh` with the same meaning. It works in single precision.

**Example:**

```go
x, _ := uncertain.New(0.5, 0.01)
y := x.Asinh()
fmt.Printf("%.4g +/- %.2g\n", y.Nominal(), y.StdDev())
```

```text
0.4812 +/- 0.0089
```

**Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `Acosh`

**In plain words:** Finds the inverse hyperbolic cosine of the value. Use it when your formula has this step and the input is a measured value.

**Call:** `func (u Uncertain) Acosh() Uncertain`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `Uncertain` | no unit | The value that you call the method on. | One or more. |

**Result:** `Uncertain`.

**Errors:** None. The method returns no error. Outside the limits the result is NaN or infinity.

**Single precision:** `Fixed[float32]` has the method `Acosh` with the same meaning. It works in single precision.

**Example:**

```go
x, _ := uncertain.New(2, 0.01)
y := x.Acosh()
fmt.Printf("%.4g +/- %.2g\n", y.Nominal(), y.StdDev())
```

```text
1.317 +/- 0.0058
```

**Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `Atanh`

**In plain words:** Finds the inverse hyperbolic tangent of the value. Use it when your formula has this step and the input is a measured value.

**Call:** `func (u Uncertain) Atanh() Uncertain`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `Uncertain` | no unit | The value that you call the method on. | More than -1 and less than 1. |

**Result:** `Uncertain`.

**Errors:** None. The method returns no error. Outside the limits the result is NaN or infinity.

**Single precision:** `Fixed[float32]` has the method `Atanh` with the same meaning. It works in single precision.

**Example:**

```go
x, _ := uncertain.New(0.5, 0.01)
y := x.Atanh()
fmt.Printf("%.4g +/- %.2g\n", y.Nominal(), y.StdDev())
```

```text
0.5493 +/- 0.013
```

**Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `Abs`

**In plain words:** Gives the size of a value and drops its sign. Use it when only the distance from zero matters.

**Call:** `func (u Uncertain) Abs() Uncertain`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `Uncertain` | any unit | The value that you call the method on. | Any real number. At zero the slope is not defined. |

**Result:** `Uncertain`.

**Errors:** None. The method returns no error. Outside the limits the result is NaN or infinity.

**Single precision:** `Fixed[float32]` has the method `Abs` with the same meaning. It works in single precision.

**Example:**

```go
x, _ := uncertain.New(-3, 0.01)
y := x.Abs()
fmt.Printf("%.4g +/- %.2g\n", y.Nominal(), y.StdDev())
```

```text
3 +/- 0.01
```

**Method:** It copies the value and changes the sign of the derivatives if the value is negative.

### `Erf`

**In plain words:** Finds the error function, which gives the chance that a normal measurement falls within a range. Use it when your formula has this step and the input is a measured value.

**Call:** `func Erf(u Uncertain) Uncertain`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `Uncertain` | no unit | The value. | Any real number. |

**Result:** `Uncertain`.

**Errors:** None. The function returns no error. Outside the limits the result is NaN or infinity.

**Single precision:** `Fixed[float32]` has the method `Erf` with the same meaning. The call is `v.Erf()`.

**Example:**

```go
x, _ := uncertain.New(0.5, 0.01)
y := uncertain.Erf(x)
fmt.Printf("%.4g +/- %.2g\n", y.Nominal(), y.StdDev())
```

```text
0.5205 +/- 0.0088
```

**Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `Erfc`

**In plain words:** Finds the complementary error function, which is one minus the error function. Use it when your formula has this step and the input is a measured value.

**Call:** `func Erfc(u Uncertain) Uncertain`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `Uncertain` | no unit | The value. | Any real number. |

**Result:** `Uncertain`.

**Errors:** None. The function returns no error. Outside the limits the result is NaN or infinity.

**Single precision:** `Fixed[float32]` has the method `Erfc` with the same meaning. The call is `v.Erfc()`.

**Example:**

```go
x, _ := uncertain.New(0.5, 0.01)
y := uncertain.Erfc(x)
fmt.Printf("%.4g +/- %.2g\n", y.Nominal(), y.StdDev())
```

```text
0.4795 +/- 0.0088
```

**Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `Gamma`

**In plain words:** Finds the gamma function, which extends the factorial to real numbers. Use it when your formula has this step and the input is a measured value.

**Call:** `func Gamma(u Uncertain) Uncertain`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `Uncertain` | no unit | The value. | Not zero and not a negative whole number. |

**Result:** `Uncertain`.

**Errors:** None. The function returns no error. Outside the limits the result is NaN or infinity.

**Single precision:** `Fixed[float32]` has the method `Gamma` with the same meaning. The call is `v.Gamma()`.

**Example:**

```go
x, _ := uncertain.New(3, 0.01)
y := uncertain.Gamma(x)
fmt.Printf("%.4g +/- %.2g\n", y.Nominal(), y.StdDev())
```

```text
2 +/- 0.018
```

**Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `Log`

**In plain words:** Takes the logarithm of a value to a base that you choose. Use it to find how many times you multiply the base to reach the value.

**Call:** `func (u Uncertain) Log(base float64) Uncertain`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `Uncertain` | any unit | The value that you call the method on. | More than zero. |
| `base` | `float64` | no unit | The base of the logarithm. | More than zero and not one. |

**Result:** `Uncertain`.

**Errors:** None. The method returns no error. Outside the limits the result is NaN or infinity.

**Single precision:** `Fixed[float32]` has the method `Log` with the same meaning. It works in single precision.

**Example:**

```go
x, _ := uncertain.New(8, 0.01)
y := x.Log(2)
fmt.Printf("%.4g +/- %.2g\n", y.Nominal(), y.StdDev())
```

```text
3 +/- 0.0018
```

**Method:** It divides the natural logarithm of the value by the natural logarithm of the base.

### `Powi`

**In plain words:** Raises a value to a whole-number power. Use it for squares and cubes of a measured value.

**Call:** `func (u Uncertain) Powi(n int32) Uncertain`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `Uncertain` | any unit | The value that you call the method on. | Not zero when `n` is negative. |
| `n` | `int32` | no unit | The exponent, a whole number. | Any `int32`. |

**Result:** `Uncertain`.

**Errors:** None. The method returns no error. A zero value with a negative exponent gives infinity or NaN.

**Single precision:** `Fixed[float32]` has the method `Powi` with the same meaning. It works in single precision.

**Example:**

```go
x, _ := uncertain.New(3, 0.01)
y := x.Powi(2)
fmt.Printf("%.4g +/- %.2g\n", y.Nominal(), y.StdDev())
```

```text
9 +/- 0.06
```

**Method:** It multiplies the uncertainty by n times the value to the power n-1.

### `Powf`

**In plain words:** Raises a value to a fixed real power. Use it for roots or other powers of a measured value.

**Call:** `func (u Uncertain) Powf(p float64) Uncertain`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `Uncertain` | any unit | The value that you call the method on. | More than zero when `p` is not a whole number. |
| `p` | `float64` | no unit | The exponent. | Any `float64`. |

**Result:** `Uncertain`.

**Errors:** None. The method returns no error. Outside the limits the result is NaN or infinity.

**Single precision:** `Fixed[float32]` has the method `Powf` with the same meaning. It works in single precision.

**Example:**

```go
x, _ := uncertain.New(4, 0.01)
y := x.Powf(0.5)
fmt.Printf("%.4g +/- %.2g\n", y.Nominal(), y.StdDev())
```

```text
2 +/- 0.0025
```

**Method:** It uses the derivative n times x to the power n-1.

### `Pow`

**In plain words:** Raises one uncertain value to the power of another uncertain value. Use it when the exponent is also measured.

**Call:** `func (u Uncertain) Pow(b Uncertain) Uncertain`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `Uncertain` | any unit | The base. | More than zero, or `b` is a whole number. |
| `b` | `Uncertain` | no unit | The exponent. | Any real number. |

**Result:** `Uncertain`.

**Errors:** None. The method returns no error. Outside the limits the result is NaN or infinity.

**Single precision:** `Fixed[float32]` has the method `Pow` with the same meaning. It works in single precision.

**Example:**

```go
x, _ := uncertain.New(3, 0.01)
w, _ := uncertain.New(4, 0.01)
y := x.Pow(w)
fmt.Printf("%.4g +/- %.2g\n", y.Nominal(), y.StdDev())
```

```text
81 +/- 1.4
```

**Method:** It adds the derivative for the base and the derivative for the exponent.

### `Atan2`

**In plain words:** Finds the angle of a point from its two coordinates. Use it for the direction of a vector with measured parts.

**Call:** `func (u Uncertain) Atan2(b Uncertain) Uncertain`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `Uncertain` | same unit as `b` | The y value. | Not both zero. |
| `b` | `Uncertain` | same unit as `u` | The x value. | Any real number. |

**Result:** `Uncertain`, in radians.

**Errors:** None. The method returns no error. Outside the limits the result is NaN or infinity.

**Single precision:** `Fixed[float32]` has the method `Atan2` with the same meaning. It works in single precision.

**Example:**

```go
x, _ := uncertain.New(3, 0.01)
w, _ := uncertain.New(4, 0.01)
y := x.Atan2(w)
fmt.Printf("%.4g +/- %.2g\n", y.Nominal(), y.StdDev())
```

```text
0.6435 +/- 0.002
```

**Method:** It uses the partial derivatives of the two-argument arc tangent.

### `Hypot`

**In plain words:** Finds the length of the long side of a right triangle from the two short sides. Use it for the distance between two points.

**Call:** `func (u Uncertain) Hypot(b Uncertain) Uncertain`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `Uncertain` | same unit as `b` | The first side. | Any real number. |
| `b` | `Uncertain` | same unit as `u` | The second side. | Any real number. |

**Result:** `Uncertain`.

**Errors:** None. The method returns no error. Outside the limits the result is NaN or infinity.

**Single precision:** `Fixed[float32]` has the method `Hypot` with the same meaning. It works in single precision.

**Example:**

```go
x, _ := uncertain.New(3, 0.01)
w, _ := uncertain.New(4, 0.01)
y := x.Hypot(w)
fmt.Printf("%.4g +/- %.2g\n", y.Nominal(), y.StdDev())
```

```text
5 +/- 0.01
```

**Method:** It uses the partial derivatives of the square root of the sum of squares.

### `Covariance`

**In plain words:** Tells you how much two results move together. Use it when you add or compare results that share an input.

**Call:** `func Covariance(a, b Uncertain) float64`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `Uncertain` | any unit | The first value. | None. |
| `b` | `Uncertain` | any unit | The second value. | None. |

**Result:** `float64`, in the unit of `a` times the unit of `b`.

**Errors:** None. The function returns no error. A NaN input gives NaN.

**Single precision:** `Fixed[float32]` has the method `Covariance` with the same meaning. The call is `a.Covariance(...)`.

**Example:**

```go
x, _ := uncertain.New(3, 0.4)
y := x.MulFloat(2)
fmt.Printf("%.3g\n", uncertain.Covariance(x, y))
```

```text
0.32
```

**Method:** It sums, over the shared inputs, the two derivatives times the input variance.

### `Correlation`

**In plain words:** Tells you how strongly two results move together, as a number from -1 to 1. Use it to see if two results are linked.

**Call:** `func Correlation(a, b Uncertain) float64`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `Uncertain` | any unit | The first value. | None. |
| `b` | `Uncertain` | any unit | The second value. | None. |

**Result:** `float64`, from -1 to 1. It has no unit.

**Errors:** None. The function returns no error. A value with zero uncertainty gives NaN.

**Single precision:** `Fixed[float32]` has the method `Correlation` with the same meaning. The call is `a.Correlation(...)`.

**Example:**

```go
x, _ := uncertain.New(3, 0.4)
y := x.MulFloat(2)
fmt.Printf("%.3g\n", uncertain.Correlation(x, y))
```

```text
1
```

**Method:** It divides the covariance by the product of the two standard deviations.

### `CovarianceMatrix`

**In plain words:** Gives a table of how every pair in a list of results moves together. Use it to keep the full picture of a set of results.

**Call:** `func CovarianceMatrix(values []Uncertain) [][]float64`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `[]Uncertain` | any unit | The values. | Can be empty. |

**Result:** `[][]float64`, a square table with one row for each value.

**Errors:** None. The function returns no error.

**Example:**

```go
x, _ := uncertain.New(3, 0.4)
y := x.MulFloat(2)
fmt.Println(uncertain.CovarianceMatrix([]uncertain.Uncertain{x, y}))
```

```text
[[0.16000000000000003 0.32000000000000006] [0.32000000000000006 0.6400000000000001]]
```

**Method:** It finds the covariance of each pair.

### `CorrelatedValues`

**In plain words:** Makes a set of measured values that you know move together. Use it when you have a covariance table from an earlier fit or measurement.

**Call:** `func CorrelatedValues(nominals []float64, cov [][]float64) ([]Uncertain, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nominals` | `[]float64` | any unit | The best guesses. | Any `float64`. |
| `cov` | `[][]float64` | unit of each pair multiplied | The table of covariances. | Square, as wide as `nominals`, finite, symmetric and positive semidefinite. |

**Result:** `[]Uncertain`, one for each nominal. The function also returns an `error`.

**Errors:** `ErrDimensionMismatch`: the table size is wrong. Give one row and one column for each nominal. `ErrNonFiniteCovariance`: an entry is NaN or infinite. Give finite entries. `ErrNotSymmetric`: the table is not symmetric. Make `cov[i][j]` equal to `cov[j][i]`. `ErrNotPositiveSemidefinite`: the table is not positive semidefinite. Give a table that comes from real data. `ErrVarIDExhausted`: all input identities are used.

**Single precision:** Use `CorrelatedN` to make correlated `Fixed[float32]` or `Fixed[float64]` values.

**Example:**

```go
v, err := uncertain.CorrelatedValues([]float64{1, 2}, [][]float64{{1, 0.5}, {0.5, 1}})
if err != nil {
	panic(err)
}
fmt.Printf("%.3g\n", uncertain.Correlation(v[0], v[1]))
```

```text
0.5
```

**Method:** It splits the table with a Cholesky factorisation and builds each value from shared base inputs.

### `InputN`

**In plain words:** Makes a measured value for a fixed-size calculation. Use it for each input that you measured.

**Call:** `func InputN[T Float](n, index int, nominal, stdDev T) (Fixed[T], bool)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | no unit | The number of inputs. | More than zero. |
| `index` | `int` | no unit | The place of this input. | From 0 to n-1. |
| `nominal` | `T` | any unit | The best guess. | Any number. |
| `stdDev` | `T` | same unit as `nominal` | The uncertainty. | Zero or more. Not NaN. |

**Result:** `Fixed[T]` and a `bool`. The `bool` is `false` when an argument is not valid.

**Errors:** No error value. The second result is `false` when `n` is not more than zero, `index` is out of range, or `stdDev` is negative or NaN.

**Single precision:** `T` is `float32` or `float64`. Use `float32` for single precision.

**Example:**

```go
x, ok := uncertain.InputN(2, 0, float32(3), float32(0.4))
fmt.Println(ok, x.Nominal(), x.StdDev())
```

```text
true 3 0.4
```

**Method:** It stores the value with derivative 1 in the place `index`.

### `ExactN`

**In plain words:** Makes a constant for a fixed-size calculation.

**Call:** `func ExactN[T Float](n int, v T) Fixed[T]`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | no unit | The number of inputs. | Zero or more. |
| `v` | `T` | any unit | The number. | Any number. |

**Result:** `Fixed[T]` with uncertainty zero.

**Errors:** None. The function does not fail.

**Single precision:** `T` is `float32` or `float64`. Use `float32` for single precision.

**Example:**

```go
c := uncertain.ExactN(2, float32(2.5))
fmt.Println(c.Nominal(), c.StdDev())
```

```text
2.5 0
```

**Method:** It stores the value with all derivatives zero.

### `CorrelatedN`

**In plain words:** Makes a set of fixed-size values that move together, from a covariance table.

**Call:** `func CorrelatedN[T Float](nominals []T, cov [][]T) ([]Fixed[T], bool)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nominals` | `[]T` | any unit | The best guesses. | Any numbers. |
| `cov` | `[][]T` | unit of each pair multiplied | The covariance table. | Square, as wide as `nominals`, finite, symmetric and positive semidefinite. |

**Result:** `[]Fixed[T]` and a `bool`. The `bool` is `false` when the table is not valid.

**Errors:** No error value. The second result is `false` when the table has the wrong size, is not finite, is not symmetric or is not positive semidefinite.

**Single precision:** `T` is `float32` or `float64`. Use `float32` for single precision.

**Example:**

```go
v, ok := uncertain.CorrelatedN([]float64{1, 2}, [][]float64{{1, 0.5}, {0.5, 1}})
fmt.Println(ok, v[0].Correlation(v[1]))
```

```text
true 0.5000000000000001
```

**Method:** It uses a Cholesky factorisation of the table.

### `AddBatch`

**In plain words:** Adds two lists of values, item by item. Use it for many calculations of the same kind.

**Call:** `func AddBatch[T Float](a, b, out []Fixed[T]) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `[]Fixed[T]` | any unit | The first slice. | Same length as `b` and `out`. Can be empty. |
| `b` | `[]Fixed[T]` | any unit | The second slice. | Same length as `a`. |
| `out` | `[]Fixed[T]` | any unit | The slice for the results. | Same length as `a`. |

**Result:** `error`. It is `nil` when the work is done. The results are in `out`.

**Errors:** `*LengthMismatchError`: the three slices have different lengths. Nothing is written. Give slices of one length. Test it with `errors.As`.

**Single precision:** The type parameter `T` is `float32` or `float64`, so this function works in single precision.

**Example:**

```go
a, _ := uncertain.InputN(2, 0, 3.0, 0.4)
b, _ := uncertain.InputN(2, 1, 2.0, 0.3)
x := []uncertain.Fixed[float64]{a}
w := []uncertain.Fixed[float64]{b}
out := make([]uncertain.Fixed[float64], 1)
if err := uncertain.AddBatch(x, w, out); err != nil {
	panic(err)
}
fmt.Printf("%.3g +/- %.3g\n", out[0].Nominal(), out[0].StdDev())
```

```text
5 +/- 0.5
```

**Method:** It calls the method `Add` of `Fixed` for each item.

### `SubBatch`

**In plain words:** Subtracts two lists of values, item by item. Use it for many calculations of the same kind.

**Call:** `func SubBatch[T Float](a, b, out []Fixed[T]) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `[]Fixed[T]` | any unit | The first slice. | Same length as `b` and `out`. Can be empty. |
| `b` | `[]Fixed[T]` | any unit | The second slice. | Same length as `a`. |
| `out` | `[]Fixed[T]` | any unit | The slice for the results. | Same length as `a`. |

**Result:** `error`. It is `nil` when the work is done. The results are in `out`.

**Errors:** `*LengthMismatchError`: the three slices have different lengths. Nothing is written. Give slices of one length. Test it with `errors.As`.

**Single precision:** The type parameter `T` is `float32` or `float64`, so this function works in single precision.

**Example:**

```go
a, _ := uncertain.InputN(2, 0, 3.0, 0.4)
b, _ := uncertain.InputN(2, 1, 2.0, 0.3)
x := []uncertain.Fixed[float64]{a}
w := []uncertain.Fixed[float64]{b}
out := make([]uncertain.Fixed[float64], 1)
if err := uncertain.SubBatch(x, w, out); err != nil {
	panic(err)
}
fmt.Printf("%.3g +/- %.3g\n", out[0].Nominal(), out[0].StdDev())
```

```text
1 +/- 0.5
```

**Method:** It calls the method `Sub` of `Fixed` for each item.

### `MulBatch`

**In plain words:** Multiplies two lists of values, item by item. Use it for many calculations of the same kind.

**Call:** `func MulBatch[T Float](a, b, out []Fixed[T]) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `[]Fixed[T]` | any unit | The first slice. | Same length as `b` and `out`. Can be empty. |
| `b` | `[]Fixed[T]` | any unit | The second slice. | Same length as `a`. |
| `out` | `[]Fixed[T]` | any unit | The slice for the results. | Same length as `a`. |

**Result:** `error`. It is `nil` when the work is done. The results are in `out`.

**Errors:** `*LengthMismatchError`: the three slices have different lengths. Nothing is written. Give slices of one length. Test it with `errors.As`.

**Single precision:** The type parameter `T` is `float32` or `float64`, so this function works in single precision.

**Example:**

```go
a, _ := uncertain.InputN(2, 0, 3.0, 0.4)
b, _ := uncertain.InputN(2, 1, 2.0, 0.3)
x := []uncertain.Fixed[float64]{a}
w := []uncertain.Fixed[float64]{b}
out := make([]uncertain.Fixed[float64], 1)
if err := uncertain.MulBatch(x, w, out); err != nil {
	panic(err)
}
fmt.Printf("%.3g +/- %.3g\n", out[0].Nominal(), out[0].StdDev())
```

```text
6 +/- 1.2
```

**Method:** It calls the method `Mul` of `Fixed` for each item.

### `DivBatch`

**In plain words:** Divides two lists of values, item by item. Use it for many calculations of the same kind.

**Call:** `func DivBatch[T Float](a, b, out []Fixed[T]) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `[]Fixed[T]` | any unit | The first slice. | Same length as `b` and `out`. Can be empty. |
| `b` | `[]Fixed[T]` | any unit | The second slice. | Same length as `a`. |
| `out` | `[]Fixed[T]` | any unit | The slice for the results. | Same length as `a`. |

**Result:** `error`. It is `nil` when the work is done. The results are in `out`.

**Errors:** `*LengthMismatchError`: the three slices have different lengths. Nothing is written. Give slices of one length. Test it with `errors.As`.

**Single precision:** The type parameter `T` is `float32` or `float64`, so this function works in single precision.

**Example:**

```go
a, _ := uncertain.InputN(2, 0, 3.0, 0.4)
b, _ := uncertain.InputN(2, 1, 2.0, 0.3)
x := []uncertain.Fixed[float64]{a}
w := []uncertain.Fixed[float64]{b}
out := make([]uncertain.Fixed[float64], 1)
if err := uncertain.DivBatch(x, w, out); err != nil {
	panic(err)
}
fmt.Printf("%.3g +/- %.3g\n", out[0].Nominal(), out[0].StdDev())
```

```text
1.5 +/- 0.301
```

**Method:** It calls the method `Div` of `Fixed` for each item.

### `CovarianceBatch`

**In plain words:** Finds how pairs of items move together, item by item.

**Call:** `func CovarianceBatch[T Float](a, b []Fixed[T], out []T) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `[]Fixed[T]` | any unit | The first slice. | Same length as `b` and `out`. |
| `b` | `[]Fixed[T]` | any unit | The second slice. | Same length as `a`. |
| `out` | `[]T` | unit of `a` times unit of `b` | The slice for the results. | Same length as `a`. |

**Result:** `error`. It is `nil` when the work is done. The results are in `out`.

**Errors:** `*LengthMismatchError`: the three slices have different lengths. Nothing is written. Test it with `errors.As`.

**Single precision:** The type parameter `T` is `float32` or `float64`, so this function works in single precision.

**Example:**

```go
a, _ := uncertain.InputN(2, 0, 3.0, 0.4)
b, _ := uncertain.InputN(2, 1, 2.0, 0.3)
x := []uncertain.Fixed[float64]{a}
w := []uncertain.Fixed[float64]{b}
out := make([]float64, 1)
if err := uncertain.CovarianceBatch(x, w, out); err != nil {
	panic(err)
}
fmt.Printf("%.3g\n", out[0])
```

```text
0
```

**Method:** It calls the method `Covariance` of `Fixed` for each item.

### `VarianceBatch`

**In plain words:** Finds the spread of each item in a list.

**Call:** `func VarianceBatch[T Float](values []Fixed[T], out []T) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `[]Fixed[T]` | any unit | The slice of values. | Same length as `out`. |
| `out` | `[]T` | unit squared | The slice for the results. | Same length as `values`. |

**Result:** `error`. It is `nil` when the work is done. The results are in `out`.

**Errors:** `*LengthMismatchError`: the slices have different lengths. Nothing is written. Test it with `errors.As`.

**Single precision:** The type parameter `T` is `float32` or `float64`, so this function works in single precision.

**Example:**

```go
a, _ := uncertain.InputN(2, 0, 3.0, 0.4)
x := []uncertain.Fixed[float64]{a}
out := make([]float64, 1)
if err := uncertain.VarianceBatch(x, out); err != nil {
	panic(err)
}
fmt.Printf("%.3g\n", out[0])
```

```text
0.16
```

**Method:** It calls the method `Variance` of `Fixed` for each item.

### `MonteCarlo`

**In plain words:** Tries many random inputs through your formula. Use it to check that the quick method is good for your formula. The feature `mc` must be on.

**Call:** `func MonteCarlo(inputs []Uncertain, f func(x []float64) float64, samples int, seed uint64) McResult`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `inputs` | `[]Uncertain` | any unit | The uncertain inputs. | Can be empty. |
| `f` | `func(x []float64) float64` | your unit | Your function. It gets one number for each input. Do not keep the slice. | None. |
| `samples` | `int` | no unit | How many tries. | Use 2 or more. |
| `seed` | `uint64` | no unit | The start of the random numbers. The same seed gives the same result in Go. | Any `uint64`. |

**Result:** `McResult` with the fields `Samples` (`int`), `Mean`, `StdDev`, `Low` and `High` (`float64`, in the unit of `f`). `Low` and `High` are the 2.5 % and 97.5 % points.

**Errors:** None. No error is returned. When `samples` is 0, or the covariance of the inputs cannot be factored, every field except `Samples` is NaN. With one sample `StdDev` is NaN.

**Example:**

```go
x, _ := uncertain.New(2, 0.1)
r := uncertain.MonteCarlo([]uncertain.Uncertain{x}, func(v []float64) float64 { return v[0] * v[0] }, 10000, 20261129)
fmt.Printf("%.3g +/- %.3g\n", r.Mean, r.StdDev)
```

```text
4.01 +/- 0.398
```

**Method:** It draws from a normal distribution with the covariance of the inputs, and summarises the results of `f`.

### `AgreesWith`

**In plain words:** Tells you if the quick method and the Monte Carlo method give the same spread. Use it after `MonteCarlo`.

**Call:** `func (r McResult) AgreesWith(linear Uncertain, relTol float64) bool`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | `McResult` | your unit | The Monte Carlo result. | None. |
| `linear` | `Uncertain` | same unit as `r` | The result of the quick method. | None. |
| `relTol` | `float64` | no unit | The allowed difference as a fraction of `r.StdDev`. | Zero or more. Not NaN. |

**Result:** `bool`.

**Errors:** None. The method returns no error. It returns `false` when a value or the tolerance is NaN.

**Example:**

```go
x, _ := uncertain.New(2, 0.1)
r := uncertain.MonteCarlo([]uncertain.Uncertain{x}, func(v []float64) float64 { return v[0] * v[0] }, 10000, 20261129)
fmt.Println(r.AgreesWith(x.Mul(x), 0.1))
```

```text
true
```

**Method:** It checks that the two standard deviations differ by at most `relTol` times the Monte Carlo deviation.

## Errors

`New` and `CorrelatedValues` return an `error`. The error is a value of the type `UncertainError`. Each error value is a constant. Test it with `errors.Is`:

| Error value | Cause | What to correct |
|---|---|---|
| `ErrInvalidStdDev` | The standard deviation is negative or NaN. | Give a standard deviation of zero or more. |
| `ErrDimensionMismatch` | The covariance table is not as wide as the list of nominal values. | Give one row and one column for each nominal value. |
| `ErrNonFiniteCovariance` | A covariance entry is NaN or infinite. | Give finite entries. |
| `ErrNotSymmetric` | The covariance table is not symmetric. | Make entry `[i][j]` equal to entry `[j][i]`. |
| `ErrNotPositiveSemidefinite` | A direction in the covariance table has a negative spread. | Give a table that comes from real data. |
| `ErrVarIDExhausted` | All input identities are used. | Make fewer independent inputs. |

The batch functions return the error type `*LengthMismatchError` when the slices have different lengths. It has the fields `A`, `B` and `Out`, the three lengths. Test it with `errors.As`, as the second quick start program shows.

The `Fixed` functions `InputN` and `CorrelatedN` return a `bool` in place of an error. Other functions return no error. They follow IEEE 754 and can return NaN or infinity.

## Number types

- `Uncertain` holds a `float64` nominal value and its derivatives.
- `Fixed[T]` holds the same for a fixed number of inputs. `T` is `float32` (single precision) or `float64` (double precision).
- `Derivative` has the fields `ID` (`VarID`) and `Value` (`float64`).
- `VarID` is a `uint64` that names one independent input.
- `McResult` has the fields `Samples` (`int`), `Mean`, `StdDev`, `Low` and `High` (`float64`).
- `Powi` takes an `int32` exponent. `MonteCarlo` takes an `int` count of samples and a `uint64` seed.
- A value with no uncertainty is an exact value. Its standard deviation is zero.

## Accuracy

Arithmetic and covariance use the same operation order as the Rust crate of this library. They give the same bits for the same inputs. Other transcendental functions use Go's `math` package. They can differ from the Rust results in the last bits. Each function was compared with a calculation at 50 digits and with the Python package `uncertainties`. The tests use the tolerances that are in the headers of the comparison data. The Monte Carlo summary can also differ from Rust in the last bits. For the same seed it gives the same result in Go.

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-uncertain/blob/main/go/CHANGELOG.md).

- **0.1.1:** the first Go version. It has `New`, `Exact`, the arithmetic methods, `Covariance`, `Correlation`, `CovarianceMatrix`, `CorrelatedValues`, the math methods, `Erf`, `Erfc`, `Gamma`, the fixed-size values (`Fixed`, `InputN`, `ExactN`, `CorrelatedN`) and `MonteCarlo`. It is not tagged yet, so `go get` does not work yet. Build it from a checkout as the Install section shows.

## Help

If something is wrong or unclear, open an issue: https://github.com/ricemath/ricemath-uncertain/issues

## Technical notes

- The Go module is a port of the Rust crate of this repository. It uses the Go standard library only.
- Each release will be a git tag of the form `go/vX.Y.Z`. The version is the version of the Rust crate. Version v0 makes no stability promise.
- Go documentation: https://pkg.go.dev/ricemath.com/uncertain (after the first release) and [docs/go.md](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/go.md).
- The Rust names map to Go names as the table in [docs/go.md](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/go.md) shows.
- The tests of this page run each example with `go run` and compare the printed result with the block after it (`go/docs_test.go`).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-uncertain/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-uncertain/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
