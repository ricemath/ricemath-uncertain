# pyrmathuncertain

**Languages:** [Rust](https://github.com/ricemath/ricemath-uncertain/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-uncertain/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-uncertain/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-uncertain/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#vb)

`pyrmathuncertain` calculates measurement uncertainty for Python. You write a formula with measured numbers. The package tells you how big the error in the answer is.

Every measurement has a small error. A tape measure may be wrong by a millimetre. A scale may be wrong by a gram. This library lets you write a formula with such numbers. It then tells you how big the error in the answer is.

Each number has a best guess and an uncertainty. The uncertainty tells you how far the true value can be from the guess. The library follows the uncertainty through each step of your formula.

For example, you measure a room that is 4.00 m long, with an error of 0.02 m, and 3.00 m wide, with an error of 0.01 m. You want the floor area. The library gives 12.00 square metres, and tells you the area is uncertain by about 0.07 square metres. You then know how much paint or floor board to buy.

Engineers, scientists, students and makers use it. You use it when your answer depends on measured numbers. You need no Rust to use this package.

## Install

```sh
pip install pyrmathuncertain
```

You need Python 3.11 or later. A wheel (a ready-made package file) exists for these platforms:

- Linux x86_64 and aarch64.
- macOS x86_64 and arm64.
- Windows amd64.

The wheel has no other dependency. You need no compiler and no Rust. Import the package in this way:

```py
from pyrmathuncertain import Uncertain
```

More help: the [install guide](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/python-wheels.md) and the [notes for Python users](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/python-notes.md). The [Python document](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/python.md) tells how the package loads its library.

## Quick start

This program finds the area of a rectangle. Each input has a nominal value (the best guess) and a standard deviation (the usual size of the error), both in metres.

```python
from pyrmathuncertain import Uncertain

length = Uncertain(10.0, 0.5)
width = Uncertain(3.0, 0.2)
area = length * width
print(f"area: {area.nominal:.1f} m2, standard deviation {area.std_dev:.1f} m2")
print(f"length - length: standard deviation {(length - length).std_dev:.1f} m")
```

Output:

```text
area: 30.0 m2, standard deviation 2.5 m2
length - length: standard deviation 0.0 m
```

The second line shows that the package keeps track of a repeated input: `length - length` has no error.

This program shows an error. A standard deviation can not be negative.

```python
from pyrmathuncertain import InvalidStdDevError, Uncertain

try:
    Uncertain(10.0, -0.5)
except InvalidStdDevError as error:
    print(error.status, error.status_name)
```

Output:

```text
1 invalid_std_dev
```

## Functions

The package has no unit types. Use the same unit for all values. Angles are in radians.

- Make and read values: [`Uncertain`](#uncertain), [`Uncertain.exact`](#uncertainexact), [`nominal`](#nominal), [`std_dev`](#std_dev), [`variance`](#variance), [`copy`](#copy), [`derivative`](#derivative).
- Arithmetic: [`Arithmetic operators`](#arithmetic-operators), [`-x`](#-x), [`abs`](#abs).
- Powers and roots: [`powi`](#powi), [`powf`](#powf), [`pow`](#pow), [`sqrt`](#sqrt), [`cbrt`](#cbrt), [`hypot`](#hypot).
- Exponentials and logarithms: [`exp`](#exp), [`exp2`](#exp2), [`exp_m1`](#exp_m1), [`ln`](#ln), [`ln_1p`](#ln_1p), [`log10`](#log10), [`log2`](#log2), [`log`](#log).
- Trigonometry: [`sin`](#sin), [`cos`](#cos), [`tan`](#tan), [`asin`](#asin), [`acos`](#acos), [`atan`](#atan), [`atan2`](#atan2).
- Hyperbolic functions: [`sinh`](#sinh), [`cosh`](#cosh), [`tanh`](#tanh), [`asinh`](#asinh), [`acosh`](#acosh), [`atanh`](#atanh).
- Special functions: [`erf`](#erf), [`erfc`](#erfc), [`gamma`](#gamma).
- Correlation: [`covariance`](#covariance), [`correlation`](#correlation), [`covariance_matrix`](#covariance_matrix), [`correlated_values`](#correlated_values).
- Monte Carlo: [`monte_carlo`](#monte_carlo), [`McResult`](#mcresult), [`agrees_with`](#agrees_with).

Not in this language: add_batch, sub_batch, mul_batch, div_batch, covariance_batch, variance_batch, batch_kernel

The package does not export these batch functions.

The `_f32` forms of the Rust functions do not exist in this package. All numbers are 64-bit `float` values.

### Words to know

- **Uncertainty:** a number that tells you how far a value can be from the truth.
- **Nominal value:** the best guess of a measured value.
- **Standard deviation:** the usual size of the error. It is the measure of uncertainty in this library.
- **Variance:** the standard deviation multiplied by itself.
- **Covariance:** a number that tells you how much two values change together.
- **Correlation:** the covariance scaled to a number from -1 to 1.
- **Derivative:** how fast a result changes when an input changes. It is the slope.
- **Propagation:** carrying the uncertainty of the inputs through a formula to the result.
- **First order:** a method that treats the formula as a straight line near the input. It is good when the uncertainty is small.
- **Monte Carlo:** a check that tries many random inputs.
- **Positive semidefinite:** a property of a covariance table. It means that no direction has a negative spread.
- **Slice:** a list of values in one block of memory.

### `Uncertain`

**In plain words:** Makes a measured value from your best guess and its uncertainty. Use it for each input that you measured.

- **Call:** `Uncertain(nominal: float, std_dev: float) -> Uncertain`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nominal` | `float` | any | the best guess | any number |
| `std_dev` | `float` | same as `nominal` | the uncertainty (standard deviation) | zero or more, not NaN |

- **Result:** An `Uncertain` object that is independent of all others. It has the read-only fields `nominal`, `std_dev` and `variance`.
- **Errors:** `InvalidStdDevError` (base `UncertainError`, then `Exception`) when `std_dev` is negative or NaN: give a value of zero or more. `VarIdExhaustedError` when all input identities are used: start a new process.

- **Example:**

```python
from pyrmathuncertain import Uncertain

x = Uncertain(2.0, 0.1)
print(x)
```

Output:

```text
Uncertain(nominal=2.0, std_dev=0.1)
```

- **Method:** It stores the value, and gives the value a new identity with derivative 1.

### `Uncertain.exact`

**In plain words:** Makes a constant that has no uncertainty. Use it for a number that you know exactly, such as a conversion factor.

- **Call:** `Uncertain.exact(value: float) -> Uncertain`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `value` | `float` | any | the number | any `float`, also infinity and NaN |

- **Result:** An `Uncertain` with standard deviation zero.
- **Errors:** None.

- **Example:**

```python
from pyrmathuncertain import Uncertain

k = Uncertain.exact(2.54)
print(k)
```

Output:

```text
Uncertain(nominal=2.54, std_dev=0.0)
```

- **Method:** It stores the value with no input identity.

### `nominal`

**In plain words:** Tells you the best guess of a value. Use it when you want the plain number.

- **Call:** `Uncertain.nominal: float (read-only property)`
- **Inputs:**

None. You call it on a value, or you use an operator.

- **Result:** A `float` in the unit of the value.
- **Errors:** None.

- **Example:**

```python
from pyrmathuncertain import Uncertain

x = Uncertain(2.0, 0.1)
print(x.nominal)
```

Output:

```text
2.0
```

- **Method:** It returns the stored value.

### `std_dev`

**In plain words:** Tells you how uncertain a value is. Use it when you want the size of the spread.

- **Call:** `Uncertain.std_dev: float (read-only property)`
- **Inputs:**

None. You call it on a value, or you use an operator.

- **Result:** A `float` in the unit of the value.
- **Errors:** None.

- **Example:**

```python
from pyrmathuncertain import Uncertain

x = Uncertain(2.0, 0.1)
print(x.std_dev)
```

Output:

```text
0.1
```

- **Method:** It combines the stored derivatives with the input uncertainties, as a square root of a sum of squares.

### `variance`

**In plain words:** Tells you the spread of a value as a squared number. Use it when you add or compare spreads.

- **Call:** `Uncertain.variance: float (read-only property)`
- **Inputs:**

None. You call it on a value, or you use an operator.

- **Result:** A `float` in the unit of the value, squared.
- **Errors:** None.

- **Example:**

```python
from pyrmathuncertain import Uncertain

x = Uncertain(2.0, 0.1)
print(x.variance)
```

Output:

```text
0.010000000000000002
```

- **Method:** It is the covariance of the value with itself.

### `copy`

**In plain words:** Makes a copy of a value that keeps its links to the same inputs. Use it when you need the same value in two places and the errors must stay linked.

- **Call:** `Uncertain.copy() -> Uncertain`, also `copy.copy(x)`
- **Inputs:**

None. You call it on a value, or you use an operator.

- **Result:** A new `Uncertain` with the same correlations as its source.
- **Errors:** None.

- **Example:**

```python
from pyrmathuncertain import Uncertain

x = Uncertain(2.0, 0.1)
print((x - x.copy()).std_dev)
```

Output:

```text
0.0
```

- **Method:** It makes a new handle to the same value and the same input identities. A new `Uncertain(2.0, 0.1)` is a different input and does not do this.

### `derivative`

**In plain words:** Tells you which inputs a value depends on, and how strongly. Use it to find which input adds most to the uncertainty.

- **Call:** `Uncertain.derivative(input_: Uncertain) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `input_` | `Uncertain` | - | an input made with `Uncertain(...)` | must be an input, not a result |

- **Result:** A `float`: the slope of the value for that input (value unit per input unit).
- **Errors:** `NotAnInputError` (base `UncertainError`) when `input_` does not depend on exactly one input: pass a value made with `Uncertain(...)`. An undefined slope gives NaN, with no exception.

- **Example:**

```python
from pyrmathuncertain import Uncertain

x = Uncertain(2.0, 0.1)
y = x * x
print(y.derivative(x))
```

Output:

```text
4.0
```

- **Method:** It returns the stored first-order derivative of the value for that input.

### `Arithmetic operators`

**In plain words:** Adds, subtracts, multiplies or divides two values, or a value and a plain number. Use them as you use them for `float` values. The package follows the error through each step.

- **Call:** `x + y, x - y, x * y, x / y (also with a `float` on the left or right)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `Uncertain` | any | the left value | - |
| `y` | `Uncertain` or `float` | any | the right value | a divisor of zero gives infinity or NaN |

- **Result:** An `Uncertain`.
- **Errors:** None. A type that is not `Uncertain`, `int` or `float` gives `TypeError`: pass a number. Division by zero gives infinity or NaN with no exception.

- **Example:**

```python
from pyrmathuncertain import Uncertain

x = Uncertain(10.0, 0.5)
y = Uncertain(4.0, 0.2)
print(x + y)
print(x / y)
```

Output:

```text
Uncertain(nominal=14.0, std_dev=0.5385164807134505)
Uncertain(nominal=2.5, std_dev=0.1767766952966369)
```

- **Method:** It adds the nominal values and combines the derivatives by the first-order rule, and it keeps the shared input identities.

### `-x`

**In plain words:** Changes the sign of a value. The uncertainty stays the same.

- **Call:** `-x`
- **Inputs:**

None. You call it on a value, or you use an operator.

- **Result:** An `Uncertain`.
- **Errors:** None.

- **Example:**

```python
from pyrmathuncertain import Uncertain

print(-Uncertain(2.0, 0.1))
```

Output:

```text
Uncertain(nominal=-2.0, std_dev=0.1)
```

- **Method:** It negates the nominal value and the derivatives.

### `abs`

**In plain words:** Gives the size of a value and drops its sign. Use it when only the distance from zero matters.

- **Call:** `Uncertain.abs() -> Uncertain  (also abs(x))`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `Uncertain` | any | the value | - |

- **Result:** An `Uncertain` that is zero or more.
- **Errors:** None. At exactly zero the slope is not defined, so the uncertainty can be NaN.

- **Example:**

```python
from pyrmathuncertain import Uncertain

print(abs(Uncertain(-2.0, 0.1)))
```

Output:

```text
Uncertain(nominal=2.0, std_dev=0.1)
```

- **Method:** It copies the value and changes the sign of the derivatives if the value is negative.

### `powi`

**In plain words:** Raises a value to a whole-number power. Use it for squares and cubes of a measured value.

- **Call:** `Uncertain.powi(exponent: int) -> Uncertain`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `exponent` | `int` | none | the power | signed 32-bit integer |

- **Result:** An `Uncertain`.
- **Errors:** `OverflowError` (a built-in class) when the exponent is outside the signed 32-bit range: use a smaller exponent or `powf`. A zero value with a negative exponent gives infinity or NaN, with no exception.

- **Example:**

```python
from pyrmathuncertain import Uncertain

print(Uncertain(2.0, 0.1).powi(3))
```

Output:

```text
Uncertain(nominal=8.0, std_dev=1.2000000000000002)
```

- **Method:** It multiplies the uncertainty by n times the value to the power n-1.

### `powf`

**In plain words:** Raises a value to a fixed real power. Use it for roots or other powers of a measured value.

- **Call:** `Uncertain.powf(exponent: float) -> Uncertain`, also `x ** 0.5`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `exponent` | `float` | none | the power | any number |

- **Result:** An `Uncertain`.
- **Errors:** None. A domain fault (for example a negative value with a fraction as power) gives NaN.

- **Example:**

```python
from pyrmathuncertain import Uncertain

print(Uncertain(4.0, 0.2).powf(0.5))
```

Output:

```text
Uncertain(nominal=2.0, std_dev=0.05)
```

- **Method:** It uses the derivative n times x to the power n-1.

### `pow`

**In plain words:** Raises one uncertain value to the power of another uncertain value. Use it when the exponent is also measured.

- **Call:** `Uncertain.pow(other: Uncertain) -> Uncertain`, also `x ** y`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `other` | `Uncertain` | none | the power, with its own uncertainty | - |

- **Result:** An `Uncertain`.
- **Errors:** None. A domain fault gives NaN.

- **Example:**

```python
from pyrmathuncertain import Uncertain

print(Uncertain(2.0, 0.1).pow(Uncertain(3.0, 0.2)))
```

Output:

```text
Uncertain(nominal=8.0, std_dev=1.634001136973471)
```

- **Method:** It adds the derivative for the base and the derivative for the exponent.

### `sqrt`

**In plain words:** Finds the square root of the value. Use it when your formula has this step and the input is a measured value.

- **Call:** `Uncertain.sqrt() -> Uncertain`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `Uncertain` | any | the value, in the unit that the function needs | value >= 0 |

- **Result:** An `Uncertain`.
- **Errors:** None. A value outside the limits gives NaN or infinity, with no exception.

- **Example:**

```python
from pyrmathuncertain import Uncertain

x = Uncertain(4.0, 0.2)
print(x.sqrt())
```

Output:

```text
Uncertain(nominal=2.0, std_dev=0.05)
```

- **Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `cbrt`

**In plain words:** Finds the cube root of the value. Use it when your formula has this step and the input is a measured value.

- **Call:** `Uncertain.cbrt() -> Uncertain`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `Uncertain` | any | the value, in the unit that the function needs | any real number |

- **Result:** An `Uncertain`.
- **Errors:** None. A value outside the limits gives NaN or infinity, with no exception.

- **Example:**

```python
from pyrmathuncertain import Uncertain

x = Uncertain(8.0, 0.3)
print(x.cbrt())
```

Output:

```text
Uncertain(nominal=2.0, std_dev=0.024999999999999998)
```

- **Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `hypot`

**In plain words:** Finds the length of the long side of a right triangle from the two short sides. Use it for the distance between two points.

- **Call:** `Uncertain.hypot(other: Uncertain) -> Uncertain`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `other` | `Uncertain` | same as the value | the second side | - |

- **Result:** An `Uncertain`: the square root of the sum of squares.
- **Errors:** None.

- **Example:**

```python
from pyrmathuncertain import Uncertain

print(Uncertain(3.0, 0.1).hypot(Uncertain(4.0, 0.1)))
```

Output:

```text
Uncertain(nominal=5.0, std_dev=0.1)
```

- **Method:** It uses the partial derivatives of the square root of the sum of squares.

### `exp`

**In plain words:** Finds e raised to the value. Use it when your formula has this step and the input is a measured value.

- **Call:** `Uncertain.exp() -> Uncertain`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `Uncertain` | any | the value, in the unit that the function needs | any real number |

- **Result:** An `Uncertain`.
- **Errors:** None. A value outside the limits gives NaN or infinity, with no exception.

- **Example:**

```python
from pyrmathuncertain import Uncertain

x = Uncertain(1.0, 0.1)
print(x.exp())
```

Output:

```text
Uncertain(nominal=2.7182818284590455, std_dev=0.27182818284590454)
```

- **Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `exp2`

**In plain words:** Finds 2 raised to the value. Use it when your formula has this step and the input is a measured value.

- **Call:** `Uncertain.exp2() -> Uncertain`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `Uncertain` | any | the value, in the unit that the function needs | any real number |

- **Result:** An `Uncertain`.
- **Errors:** None. A value outside the limits gives NaN or infinity, with no exception.

- **Example:**

```python
from pyrmathuncertain import Uncertain

x = Uncertain(3.0, 0.1)
print(x.exp2())
```

Output:

```text
Uncertain(nominal=8.0, std_dev=0.5545177444479562)
```

- **Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `exp_m1`

**In plain words:** Finds e raised to the value, minus 1, exact for small values. Use it when your formula has this step and the input is a measured value.

- **Call:** `Uncertain.exp_m1() -> Uncertain`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `Uncertain` | any | the value, in the unit that the function needs | any real number |

- **Result:** An `Uncertain`.
- **Errors:** None. A value outside the limits gives NaN or infinity, with no exception.

- **Example:**

```python
from pyrmathuncertain import Uncertain

x = Uncertain(0.5, 0.05)
print(x.exp_m1())
```

Output:

```text
Uncertain(nominal=0.6487212707001282, std_dev=0.08243606353500642)
```

- **Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `ln`

**In plain words:** Finds the natural logarithm of the value. Use it when your formula has this step and the input is a measured value.

- **Call:** `Uncertain.ln() -> Uncertain`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `Uncertain` | any | the value, in the unit that the function needs | value > 0 |

- **Result:** An `Uncertain`.
- **Errors:** None. A value outside the limits gives NaN or infinity, with no exception.

- **Example:**

```python
from pyrmathuncertain import Uncertain

x = Uncertain(10.0, 0.5)
print(x.ln())
```

Output:

```text
Uncertain(nominal=2.302585092994046, std_dev=0.05)
```

- **Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `ln_1p`

**In plain words:** Finds the natural logarithm of 1 plus the value, exact for small values. Use it when your formula has this step and the input is a measured value.

- **Call:** `Uncertain.ln_1p() -> Uncertain`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `Uncertain` | any | the value, in the unit that the function needs | value > -1 |

- **Result:** An `Uncertain`.
- **Errors:** None. A value outside the limits gives NaN or infinity, with no exception.

- **Example:**

```python
from pyrmathuncertain import Uncertain

x = Uncertain(0.5, 0.05)
print(x.ln_1p())
```

Output:

```text
Uncertain(nominal=0.4054651081081644, std_dev=0.03333333333333333)
```

- **Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `log10`

**In plain words:** Finds the logarithm to base 10 of the value. Use it when your formula has this step and the input is a measured value.

- **Call:** `Uncertain.log10() -> Uncertain`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `Uncertain` | any | the value, in the unit that the function needs | value > 0 |

- **Result:** An `Uncertain`.
- **Errors:** None. A value outside the limits gives NaN or infinity, with no exception.

- **Example:**

```python
from pyrmathuncertain import Uncertain

x = Uncertain(100.0, 5.0)
print(x.log10())
```

Output:

```text
Uncertain(nominal=2.0, std_dev=0.021714724095162587)
```

- **Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `log2`

**In plain words:** Finds the logarithm to base 2 of the value. Use it when your formula has this step and the input is a measured value.

- **Call:** `Uncertain.log2() -> Uncertain`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `Uncertain` | any | the value, in the unit that the function needs | value > 0 |

- **Result:** An `Uncertain`.
- **Errors:** None. A value outside the limits gives NaN or infinity, with no exception.

- **Example:**

```python
from pyrmathuncertain import Uncertain

x = Uncertain(8.0, 0.4)
print(x.log2())
```

Output:

```text
Uncertain(nominal=3.0, std_dev=0.07213475204444818)
```

- **Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `log`

**In plain words:** Takes the logarithm of a value to a base that you choose. Use it to find how many times you multiply the base to reach the value.

- **Call:** `Uncertain.log(base: float) -> Uncertain`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `base` | `float` | none | the base of the logarithm | greater than 0 and not 1 |

- **Result:** An `Uncertain`.
- **Errors:** None. A bad base or value gives NaN or infinity.

- **Example:**

```python
from pyrmathuncertain import Uncertain

print(Uncertain(100.0, 5.0).log(10.0))
```

Output:

```text
Uncertain(nominal=2.0, std_dev=0.021714724095162587)
```

- **Method:** It divides the natural logarithm of the value by the natural logarithm of the base.

### `sin`

**In plain words:** Finds the sine of an angle. Use it when your formula has this step and the input is a measured value.

- **Call:** `Uncertain.sin() -> Uncertain`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `Uncertain` | radians | the value, in the unit that the function needs | any real number |

- **Result:** An `Uncertain`.
- **Errors:** None. A value outside the limits gives NaN or infinity, with no exception.

- **Example:**

```python
from pyrmathuncertain import Uncertain

x = Uncertain(0.5, 0.01)
print(x.sin())
```

Output:

```text
Uncertain(nominal=0.479425538604203, std_dev=0.008775825618903728)
```

- **Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `cos`

**In plain words:** Finds the cosine of an angle. Use it when your formula has this step and the input is a measured value.

- **Call:** `Uncertain.cos() -> Uncertain`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `Uncertain` | radians | the value, in the unit that the function needs | any real number |

- **Result:** An `Uncertain`.
- **Errors:** None. A value outside the limits gives NaN or infinity, with no exception.

- **Example:**

```python
from pyrmathuncertain import Uncertain

x = Uncertain(0.5, 0.01)
print(x.cos())
```

Output:

```text
Uncertain(nominal=0.8775825618903728, std_dev=0.00479425538604203)
```

- **Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `tan`

**In plain words:** Finds the tangent of an angle. Use it when your formula has this step and the input is a measured value.

- **Call:** `Uncertain.tan() -> Uncertain`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `Uncertain` | radians | the value, in the unit that the function needs | any real number |

- **Result:** An `Uncertain`.
- **Errors:** None. A value outside the limits gives NaN or infinity, with no exception.

- **Example:**

```python
from pyrmathuncertain import Uncertain

x = Uncertain(0.5, 0.01)
print(x.tan())
```

Output:

```text
Uncertain(nominal=0.5463024898437905, std_dev=0.012984464104095246)
```

- **Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `asin`

**In plain words:** Finds the angle whose sine is the value. Use it when your formula has this step and the input is a measured value.

- **Call:** `Uncertain.asin() -> Uncertain`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `Uncertain` | any | the value, in the unit that the function needs | -1 to 1 |

- **Result:** An `Uncertain`.
- **Errors:** None. A value outside the limits gives NaN or infinity, with no exception.

- **Example:**

```python
from pyrmathuncertain import Uncertain

x = Uncertain(0.5, 0.01)
print(x.asin())
```

Output:

```text
Uncertain(nominal=0.5235987755982989, std_dev=0.011547005383792518)
```

- **Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `acos`

**In plain words:** Finds the angle whose cosine is the value. Use it when your formula has this step and the input is a measured value.

- **Call:** `Uncertain.acos() -> Uncertain`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `Uncertain` | any | the value, in the unit that the function needs | -1 to 1 |

- **Result:** An `Uncertain`.
- **Errors:** None. A value outside the limits gives NaN or infinity, with no exception.

- **Example:**

```python
from pyrmathuncertain import Uncertain

x = Uncertain(0.5, 0.01)
print(x.acos())
```

Output:

```text
Uncertain(nominal=1.0471975511965979, std_dev=0.011547005383792518)
```

- **Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `atan`

**In plain words:** Finds the angle whose tangent is the value. Use it when your formula has this step and the input is a measured value.

- **Call:** `Uncertain.atan() -> Uncertain`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `Uncertain` | any | the value, in the unit that the function needs | any real number |

- **Result:** An `Uncertain`.
- **Errors:** None. A value outside the limits gives NaN or infinity, with no exception.

- **Example:**

```python
from pyrmathuncertain import Uncertain

x = Uncertain(0.5, 0.01)
print(x.atan())
```

Output:

```text
Uncertain(nominal=0.4636476090008061, std_dev=0.008)
```

- **Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `atan2`

**In plain words:** Finds the angle of a point from its two coordinates. Use it for the direction of a vector with measured parts.

- **Call:** `Uncertain.atan2(other: Uncertain) -> Uncertain`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `other` | `Uncertain` | same as the value | the x side | - |

- **Result:** An `Uncertain` angle in radians. The value is y and `other` is x.
- **Errors:** None.

- **Example:**

```python
from pyrmathuncertain import Uncertain

y = Uncertain(1.0, 0.05)
x = Uncertain(2.0, 0.05)
print(y.atan2(x))
```

Output:

```text
Uncertain(nominal=0.4636476090008061, std_dev=0.022360679774997897)
```

- **Method:** It uses the partial derivatives of the two-argument arc tangent.

### `sinh`

**In plain words:** Finds the hyperbolic sine of the value. Use it when your formula has this step and the input is a measured value.

- **Call:** `Uncertain.sinh() -> Uncertain`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `Uncertain` | any | the value, in the unit that the function needs | any real number |

- **Result:** An `Uncertain`.
- **Errors:** None. A value outside the limits gives NaN or infinity, with no exception.

- **Example:**

```python
from pyrmathuncertain import Uncertain

x = Uncertain(1.0, 0.1)
print(x.sinh())
```

Output:

```text
Uncertain(nominal=1.1752011936438014, std_dev=0.1543080634815244)
```

- **Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `cosh`

**In plain words:** Finds the hyperbolic cosine of the value. Use it when your formula has this step and the input is a measured value.

- **Call:** `Uncertain.cosh() -> Uncertain`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `Uncertain` | any | the value, in the unit that the function needs | any real number |

- **Result:** An `Uncertain`.
- **Errors:** None. A value outside the limits gives NaN or infinity, with no exception.

- **Example:**

```python
from pyrmathuncertain import Uncertain

x = Uncertain(1.0, 0.1)
print(x.cosh())
```

Output:

```text
Uncertain(nominal=1.543080634815244, std_dev=0.11752011936438014)
```

- **Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `tanh`

**In plain words:** Finds the hyperbolic tangent of the value. Use it when your formula has this step and the input is a measured value.

- **Call:** `Uncertain.tanh() -> Uncertain`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `Uncertain` | any | the value, in the unit that the function needs | any real number |

- **Result:** An `Uncertain`.
- **Errors:** None. A value outside the limits gives NaN or infinity, with no exception.

- **Example:**

```python
from pyrmathuncertain import Uncertain

x = Uncertain(1.0, 0.1)
print(x.tanh())
```

Output:

```text
Uncertain(nominal=0.7615941559557649, std_dev=0.04199743416140261)
```

- **Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `asinh`

**In plain words:** Finds the inverse hyperbolic sine of the value. Use it when your formula has this step and the input is a measured value.

- **Call:** `Uncertain.asinh() -> Uncertain`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `Uncertain` | any | the value, in the unit that the function needs | any real number |

- **Result:** An `Uncertain`.
- **Errors:** None. A value outside the limits gives NaN or infinity, with no exception.

- **Example:**

```python
from pyrmathuncertain import Uncertain

x = Uncertain(1.0, 0.1)
print(x.asinh())
```

Output:

```text
Uncertain(nominal=0.881373587019543, std_dev=0.07071067811865475)
```

- **Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `acosh`

**In plain words:** Finds the inverse hyperbolic cosine of the value. Use it when your formula has this step and the input is a measured value.

- **Call:** `Uncertain.acosh() -> Uncertain`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `Uncertain` | any | the value, in the unit that the function needs | value >= 1 |

- **Result:** An `Uncertain`.
- **Errors:** None. A value outside the limits gives NaN or infinity, with no exception.

- **Example:**

```python
from pyrmathuncertain import Uncertain

x = Uncertain(2.0, 0.1)
print(x.acosh())
```

Output:

```text
Uncertain(nominal=1.3169578969248166, std_dev=0.05773502691896259)
```

- **Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `atanh`

**In plain words:** Finds the inverse hyperbolic tangent of the value. Use it when your formula has this step and the input is a measured value.

- **Call:** `Uncertain.atanh() -> Uncertain`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `Uncertain` | any | the value, in the unit that the function needs | -1 to 1, not the ends |

- **Result:** An `Uncertain`.
- **Errors:** None. A value outside the limits gives NaN or infinity, with no exception.

- **Example:**

```python
from pyrmathuncertain import Uncertain

x = Uncertain(0.5, 0.05)
print(x.atanh())
```

Output:

```text
Uncertain(nominal=0.5493061443340548, std_dev=0.06666666666666667)
```

- **Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `erf`

**In plain words:** Finds the error function, which gives the chance that a normal measurement falls within a range. Use it when your formula has this step and the input is a measured value.

- **Call:** `erf(x: Uncertain) -> Uncertain`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `Uncertain` | none | the value | any real number |

- **Result:** An `Uncertain`.
- **Errors:** None. A bad input gives NaN or infinity.

- **Example:**

```python
from pyrmathuncertain import Uncertain, erf

print(erf(Uncertain(1.0, 0.1)))
```

Output:

```text
Uncertain(nominal=0.8427007929497149, std_dev=0.041510749742059476)
```

- **Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `erfc`

**In plain words:** Finds the complementary error function, which is one minus the error function. Use it when your formula has this step and the input is a measured value.

- **Call:** `erfc(x: Uncertain) -> Uncertain`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `Uncertain` | none | the value | any real number |

- **Result:** An `Uncertain`.
- **Errors:** None. A bad input gives NaN or infinity.

- **Example:**

```python
from pyrmathuncertain import Uncertain, erfc

print(erfc(Uncertain(1.0, 0.1)))
```

Output:

```text
Uncertain(nominal=0.15729920705028513, std_dev=0.041510749742059476)
```

- **Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `gamma`

**In plain words:** Finds the gamma function, which extends the factorial to real numbers. Use it when your formula has this step and the input is a measured value.

- **Call:** `gamma(x: Uncertain) -> Uncertain`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `Uncertain` | none | the value | any real number |

- **Result:** An `Uncertain`.
- **Errors:** None. A bad input gives NaN or infinity.

- **Example:**

```python
from pyrmathuncertain import Uncertain, gamma

print(gamma(Uncertain(1.0, 0.1)))
```

Output:

```text
Uncertain(nominal=1.0, std_dev=0.05772156649015334)
```

- **Method:** It applies the function to the best guess and multiplies the input uncertainty by the derivative of the function.

### `covariance`

**In plain words:** Tells you how much two results move together. Use it when you add or compare results that share an input.

- **Call:** `covariance(a: Uncertain, b: Uncertain) -> float  (also a.covariance(b))`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `Uncertain` | any | the first value | - |
| `b` | `Uncertain` | any | the second value | - |

- **Result:** A `float`: unit of `a` times unit of `b`.
- **Errors:** None. A NaN input gives NaN.

- **Example:**

```python
from pyrmathuncertain import Uncertain, covariance

x = Uncertain(2.0, 0.1)
print(covariance(x, x * 3.0))
```

Output:

```text
0.030000000000000006
```

- **Method:** It sums, over the shared inputs, the two derivatives times the input variance.

### `correlation`

**In plain words:** Tells you how strongly two results move together, as a number from -1 to 1. Use it to see if two results are linked.

- **Call:** `correlation(a: Uncertain, b: Uncertain) -> float  (also a.correlation(b))`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `Uncertain` | any | the first value | - |
| `b` | `Uncertain` | any | the second value | - |

- **Result:** A `float` from -1 to 1, with no unit.
- **Errors:** None. A value with zero uncertainty gives NaN.

- **Example:**

```python
from pyrmathuncertain import Uncertain, correlation

x = Uncertain(2.0, 0.1)
print(correlation(x, x * 3.0))
```

Output:

```text
1.0
```

- **Method:** It divides the covariance by the product of the two standard deviations.

### `covariance_matrix`

**In plain words:** Gives a table of how every pair in a list of results moves together. Use it to keep the full picture of a set of results.

- **Call:** `covariance_matrix(values: Sequence[Uncertain]) -> list[list[float]]`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | sequence of `Uncertain` | any | the values | can be empty |

- **Result:** A square list of lists. Row `i` and column `j` hold the covariance of value `i` and value `j`.
- **Errors:** None.

- **Example:**

```python
from pyrmathuncertain import Uncertain, covariance_matrix

x = Uncertain(2.0, 0.1)
y = Uncertain(3.0, 0.2)
print(covariance_matrix([x, x + y]))
```

Output:

```text
[[0.010000000000000002, 0.010000000000000002], [0.010000000000000002, 0.05000000000000001]]
```

- **Method:** It finds the covariance of each pair.

### `correlated_values`

**In plain words:** Makes a set of measured values that you know move together. Use it when you have a covariance table from an earlier fit or measurement.

- **Call:** `correlated_values(nominals: Sequence[float], cov: Sequence[Sequence[float]]) -> list[Uncertain]`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nominals` | sequence of `float` | any | the best guesses | - |
| `cov` | list of lists of `float` | unit squared | the covariance table | square, as wide as `nominals`, symmetric, positive semidefinite |

- **Result:** A list of `Uncertain`, one for each nominal value.
- **Errors:** `DimensionMismatchError` when the table has the wrong size: make it square and as wide as `nominals`. `NonFiniteCovarianceError` when an entry is not finite: replace it. `NotSymmetricError` when the table is not symmetric: fix the entries. `NotPositiveSemidefiniteError` when no direction can have a negative spread: check the table. All have the base class `UncertainError`.

- **Example:**

```python
from pyrmathuncertain import correlated_values

a, b = correlated_values([1.0, 2.0], [[1.0, 0.5], [0.5, 2.0]])
print(a.correlation(b))
```

Output:

```text
0.35355339059327373
```

- **Method:** It splits the table with a Cholesky factorisation and builds each value from shared base inputs.

### `monte_carlo`

**In plain words:** Tries many random inputs through your formula. Use it to check that the quick method is good for your formula. The feature `mc` must be on.

- **Call:** `monte_carlo(inputs: Sequence[Uncertain], f: Callable[[tuple[float, ...]], float], samples: int, seed: int) -> McResult`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `inputs` | sequence of `Uncertain` | any | the inputs | can be empty |
| `f` | function | - | takes a tuple of floats and gives one `float` | must return a number |
| `samples` | `int` | none | how many tries | 0 or more; use 2 or more; unsigned range |
| `seed` | `int` | none | start of the random numbers | unsigned 64-bit; the same seed gives the same result |

- **Result:** A `McResult`. Its fields are `mean`, `std_dev`, `low` (the 2.5 % point), `high` (the 97.5 % point) and `samples`. All are `float`, and `samples` is `int`. The object is frozen.
- **Errors:** `OverflowError` (built in) when `samples` or `seed` is outside its unsigned range: use a value of zero or more. `TypeError` (built in) when `f` does not return a real number. An error in `f` is raised again to you. With `samples` of 0, all fields but `samples` are NaN, with no exception.

- **Example:**

```python
from pyrmathuncertain import Uncertain, monte_carlo

x = Uncertain(10.0, 0.5)
r = monte_carlo([x], lambda v: v[0] * 2.0, 20000, 1)
print(f"{r.mean:.2f} {r.std_dev:.2f} {r.low:.2f} {r.high:.2f} {r.samples}")
```

Output:

```text
20.01 1.00 18.04 21.96 20000
```

- **Method:** It draws from a normal distribution with the covariance of the inputs, and summarises the results of your function.

### `McResult`

**In plain words:** The result of `monte_carlo`. It holds the summary of all random tries.

- **Fields:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `mean` | `float` | unit of `f` | the mean of the results |
| `std_dev` | `float` | unit of `f` | the standard deviation of the results |
| `low` | `float` | unit of `f` | the 2.5 % point |
| `high` | `float` | unit of `f` | the 97.5 % point |
| `samples` | `int` | none | the number of tries |

### `agrees_with`

**In plain words:** Tells you if the quick method and the Monte Carlo method give the same spread. Use it after `monte_carlo`.

- **Call:** `McResult.agrees_with(linear: Uncertain, rel_tol: float) -> bool`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `linear` | `Uncertain` | unit of `f` | the result of the quick method | - |
| `rel_tol` | `float` | none | the allowed difference as a fraction of the Monte Carlo spread | zero or more, not NaN |

- **Result:** A `bool`.
- **Errors:** None. It gives `False` when a value or the tolerance is NaN.

- **Example:**

```python
from pyrmathuncertain import Uncertain, monte_carlo

x = Uncertain(10.0, 0.5)
r = monte_carlo([x], lambda v: v[0] * 2.0, 20000, 1)
print(r.agrees_with(x * 2.0, 0.02))
```

Output:

```text
True
```

- **Method:** It compares the two standard deviations within the tolerance.

## Errors

Every error of the package has the base class `UncertainError`, which is a subclass of `Exception`. Each has two attributes: `status` (a number) and `status_name` (a short name).

```python
from pyrmathuncertain import UncertainError, Uncertain

try:
    Uncertain(1.0, float("nan"))
except UncertainError as error:
    print(type(error).__name__, error.status, error.status_name)
```

Output:

```text
InvalidStdDevError 1 invalid_std_dev
```

| Exception | Cause | What you correct |
|---|---|---|
| `InvalidStdDevError` | A standard deviation is negative or NaN. | Pass zero or more. |
| `DimensionMismatchError` | The covariance dimensions differ. | Make the table square and as wide as the list. |
| `NonFiniteCovarianceError` | A covariance entry is not finite. | Replace the entry. |
| `NotSymmetricError` | The covariance matrix is not symmetric. | Make it symmetric. |
| `NotPositiveSemidefiniteError` | The covariance matrix is not positive semidefinite. | Check the table. |
| `VarIdExhaustedError` | No input identity is left. | Start a new process. |
| `NotAnInputError` | The argument of `derivative` does not depend on exactly one input. | Pass a value made with `Uncertain(...)`. |

`LibraryNotFoundError` is a subclass of `OSError`. The package raises it at import when it cannot load its library. A wheel from PyPI does not give it.
`powi` raises the built-in `OverflowError` for an exponent outside the signed 32-bit range. `monte_carlo` raises `OverflowError` for a sample count or seed outside its unsigned range. A wrong argument type gives the built-in `TypeError`.
A math domain error can give NaN or infinity without an exception. An undefined derivative can give a NaN uncertainty.

## Number types

Pass `int` or `float` values. Results are 64-bit `float` values. A standard deviation must not be negative or NaN. The package has no unit types: use consistent units. `Uncertain` values of the compiled package and of a self-built library do not mix.

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/validation-report.json) records test results of the core against two references: the Python package `uncertainties` 3.2.4 and mpmath 1.3.0 derivatives at 50 decimal digits. For arithmetic, the largest relative errors are `2.12e-15` and `3.16e-15`, in that order. For math functions, they are `9.53e-11` and `9.42e-14`. These are results for test cases. They are not bounds for each input. The package tests compare these test cases with the core bit for bit.

## Release notes

Newest first. The list has only what a Python user can see.

- Unreleased: no change to the Python package yet.
- 0.1.1 (2026-12-11): the package `pyrmathuncertain` on PyPI, with the crate `ricemath-uncertain` 0.1.1 as its core.

The full list is in the [CHANGELOG](https://github.com/ricemath/ricemath-uncertain/blob/main/CHANGELOG.md).

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-uncertain/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-uncertain/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-uncertain/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
