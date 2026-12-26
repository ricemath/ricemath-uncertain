# pyrmathuncertain

**Languages:** [Rust](https://github.com/ricemath/ricemath-uncertain/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-uncertain/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-uncertain/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-uncertain/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-uncertain/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-uncertain/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-uncertain/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-uncertain/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-uncertain/blob/main/cobol/README.md)

Every measurement has a small error. A tape measure may be wrong by a millimetre. A scale may be wrong by a gram. This library lets you write a formula with such numbers. It then tells you how big the error in the answer is.

You can pass values of the packages `uncertainties` and `pint` to this library and get them back. See the [interop page](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/python-interop.md).

Each number has a best guess and an uncertainty. The uncertainty tells you how far the true value can be from the guess. The library follows the uncertainty through each step of your formula.

For example, you measure a room that is 4.00 m long, with an error of 0.02 m, and 3.00 m wide, with an error of 0.01 m. You want the floor area. The library gives 12.00 square metres, and tells you the area is uncertain by about 0.07 square metres. You then know how much paint or floor board to buy.

Engineers, scientists, students and makers use it. You use it when your answer depends on measured numbers. The library works in Rust, and you can use it from other languages.

## Install

```sh
pip install pyrmathuncertain
```

You need Python 3.11 or later (`requires-python = ">=3.11"`).
Wheels are built for these platforms:

- Linux x86_64 and aarch64.
- macOS x86_64 and arm64.
- Windows amd64.

A wheel has no runtime dependency.

| Platform | Package | State |
| --- | --- | --- |
| Linux, macOS and Windows with CPython 3.11 or newer | wheels (abi3) | on PyPI |
| Other systems that have Rust (for example FreeBSD, riscv64, ppc64le) | source package | not on PyPI yet |
| Free-threaded Python 3.14t | free-threaded wheels | built and tested; not on PyPI yet |

Read the [install guide](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/python-wheels.md) and the [notes for Python users](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/python-notes.md).

Import the package with `import pyrmathuncertain`.

Try it in a notebook: [first steps](https://colab.research.google.com/github/ricemath/ricemath-uncertain/blob/main/notebooks/first_steps.ipynb) (Google Colab, opens the notebook from GitHub).

## Quick start

This example calculates the area of a rectangle from a length and a width.
Each input has a nominal value in metres and a standard deviation in metres.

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

The second line shows that the package keeps track of a repeated input.

This complete program shows an invalid standard deviation:

```python
from pyrmathuncertain import InvalidStdDevError, Uncertain

try:
    Uncertain(4.0, -0.02)
except InvalidStdDevError as error:
    print(type(error).__name__)
    print(error.status, error.status_name)
```

```text
InvalidStdDevError
1 invalid_std_dev
```

## Functions

The package has no unit types. Use consistent units.
The following words describe the inputs and results:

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
- **Cholesky factorisation:** a way to split a covariance table so that you can make values that move together.
- **Positive semidefinite:** a property of a covariance table. It means that no direction has a negative spread.

A method is a function that you call on an object, such as `x.sin()`.
In the signatures, `self` is that object. Do not pass it again.
`Sequence` means a list or tuple. `Callable` means a function you supply.
`e` is the natural exponential base, about 2.71828.
`NaN` means not a number. Infinity is a value outside the finite number range.
A radian is an angle unit. A half turn is pi radians.
A logarithm gives the exponent that produces a number from a base.
Hyperbolic functions combine exponentials instead of angles.
A factorial multiplies all positive whole numbers up to a given number.
The functions accept 64-bit numbers. There are no `_f32` forms in the Python API.
For valid argument types, the Errors lines list the function's calculation errors.
A wrong argument type can raise `TypeError` (built-in base `Exception`); pass the stated types.
A Python integer too large to convert to `float` can raise `OverflowError` (built-in base `ArithmeticError`); use a representable value.
`UncertainError` (built-in base `Exception`) is the fallback for an unexpected calculation failure.
If it occurs with valid inputs, report the call and its error attributes on the issues page.

- [`Uncertain`](#uncertain)
- [`exact`](#exact)
- [`nominal`](#nominal)
- [`std_dev`](#std_dev)
- [`variance`](#variance)
- [`copy`](#copy)
- [`format`](#format)
- [`derivative`](#derivative)
- [`exp`](#exp)
- [`exp2`](#exp2)
- [`exp_m1`](#exp_m1)
- [`ln`](#ln)
- [`ln_1p`](#ln_1p)
- [`log10`](#log10)
- [`log2`](#log2)
- [`sqrt`](#sqrt)
- [`cbrt`](#cbrt)
- [`sin`](#sin)
- [`cos`](#cos)
- [`tan`](#tan)
- [`asin`](#asin)
- [`acos`](#acos)
- [`atan`](#atan)
- [`sinh`](#sinh)
- [`cosh`](#cosh)
- [`tanh`](#tanh)
- [`asinh`](#asinh)
- [`acosh`](#acosh)
- [`atanh`](#atanh)
- [`abs`](#abs)
- [`powi`](#powi)
- [`powf`](#powf)
- [`pow`](#pow)
- [`log`](#log)
- [`atan2`](#atan2)
- [`hypot`](#hypot)
- [`erf`](#erf)
- [`erfc`](#erfc)
- [`gamma`](#gamma)
- [`covariance`](#covariance)
- [`correlation`](#correlation)
- [`ratio_interval`](#ratio_interval)
- [`ratio_interval_of`](#ratio_interval_of)
- [`covariance_matrix`](#covariance_matrix)
- [`correlated_values`](#correlated_values)
- [`monte_carlo`](#monte_carlo)
- [`agrees_with`](#agrees_with)
- [Arithmetic operators](#arithmetic-operators)

Not in this language: add_batch, sub_batch, mul_batch, div_batch, covariance_batch, variance_batch, batch_kernel

### `Uncertain`

**In plain words:** Makes a measured value from your best guess and its uncertainty. Use it for each input that you measured.

**Call:** `Uncertain(nominal: float, std_dev: float)`

The constructor signature is `Uncertain.__init__(self, nominal: float, std_dev: float) -> None`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nominal` | `float` | Input unit | Best guess. | Any value of this type. |
| `std_dev` | `float` | Input unit | Standard deviation. | Zero or more; not NaN. Infinity is accepted. |

**Result:** `Uncertain`, with these read-only properties: `nominal: float` (best guess, result unit), `std_dev: float` (standard deviation, result unit), and `variance: float` (spread squared, result unit squared). The new input is independent of other inputs.

**Errors:** `InvalidStdDevError` (`UncertainError`, built-in base `Exception`): negative or NaN deviation; pass a nonnegative deviation. `VarIdExhaustedError` (`UncertainError`, `Exception`): all input identities are used; reduce independent inputs in the process. Deleting an input does not reuse its identity.

**Example:**

```python
from pyrmathuncertain import Uncertain

x = Uncertain(4.0, 0.02)
print(f"{x.nominal:.2f} +/- {x.std_dev:.2f} m")
```

```text
4.00 +/- 0.02 m
```

**Method:** It stores the value, and gives the value a new identity with derivative 1.

### `exact`

**In plain words:** Makes a constant that has no uncertainty. Use it for a number that you know exactly, such as a conversion factor.

**Call:** `Uncertain.exact(value: float) -> Uncertain`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `value` | `float` | Chosen unit | Exact constant. | NaN and infinity are accepted. |

**Result:** `Uncertain` in the chosen unit, with zero uncertainty.

**Errors:** No exception for valid argument types. NaN or infinity can occur for an undefined or out-of-range result.

**Example:**

```python
from pyrmathuncertain import Uncertain

x = Uncertain.exact(1000.0)
print(x.nominal, x.std_dev)
```

```text
1000.0 0.0
```

**Method:** It stores the value with no input identity.

### `nominal`

**In plain words:** Tells you the best guess of a value. Use it when you want the plain number.

**Call:** `Uncertain.nominal: float`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `Uncertain` | Input unit | Value to read. | Any value of this type. |

**Result:** `float`. Best guess. Unit: input unit.

**Errors:** No exception for valid argument types. NaN or infinity can occur for an undefined or out-of-range result.

**Example:**

```python
from pyrmathuncertain import Uncertain

print(Uncertain(4.0, 0.02).nominal)
```

```text
4.0
```

**Method:** It returns the stored value.

### `std_dev`

**In plain words:** Tells you how uncertain a value is. Use it when you want the size of the spread.

**Call:** `Uncertain.std_dev: float`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `Uncertain` | Input unit | Value to read. | Any value of this type. |

**Result:** `float`. Standard deviation. Unit: input unit.

**Errors:** No exception for valid argument types. NaN or infinity can occur for an undefined or out-of-range result.

**Example:**

```python
from pyrmathuncertain import Uncertain

print(Uncertain(4.0, 0.02).std_dev)
```

```text
0.02
```

**Method:** It combines the stored derivatives with the input uncertainties, as a square root of a sum of squares.

### `variance`

**In plain words:** Tells you the spread of a value as a squared number. Use it when you add or compare spreads.

**Call:** `Uncertain.variance: float`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `Uncertain` | Input unit | Value to read. | Any value of this type. |

**Result:** `float`. Variance. Unit: input unit squared.

**Errors:** No exception for valid argument types. NaN or infinity can occur for an undefined or out-of-range result.

**Example:**

```python
from pyrmathuncertain import Uncertain

print(Uncertain(4.0, 0.02).variance)
```

```text
0.0004
```

**Method:** It is the covariance of the value with itself.

### `copy`

**In plain words:** Makes a copy that keeps the same inputs and correlations. Use it when you need a second object for the same measured value.

**Call:** `Uncertain.copy(self) -> Uncertain`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `Uncertain` | Input unit | Value to copy. | Any value of this type. |

**Result:** `Uncertain` with the same value, unit and correlations.

**Errors:** No exception for valid argument types. NaN or infinity can occur for an undefined or out-of-range result.

`copy.copy(x)` calls `Uncertain.__copy__(self) -> Uncertain` and gives the same result.

**Example:**

```python
from pyrmathuncertain import Uncertain

x = Uncertain(4.0, 0.02)
print((x - x.copy()).std_dev)
```

```text
0.0
```

**Method:** It copies the value and its stored input derivatives.

### `format`

**In plain words:** Writes the value and its uncertainty as text, for example `1.234+/-0.056`. `str(x)` is not changed and still gives the repr.

**Call:** `Uncertain.format(self, options: object = None) -> str`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `Uncertain` | Input unit | Value to write. | Any value of this type. |
| `options` | `TextOptions` or `None` | None | Digits, style, exponent and sign choice. `None` gives 2 digits and the `+/-` style. | Digits 1 to 3. |

**Result:** `str` in UTF-8 text.

**Errors:** `UncertainError` when the options are not valid.

**Example:**

```python
from pyrmathuncertain import Uncertain

print(Uncertain(1.234, 0.056).format())
```

```text
1.234+/-0.056
```

**Method:** It calls the C function `rm_uncertain_format` with a caller buffer.

### `derivative`

**In plain words:** Tells you how fast a result changes when one input changes. Use it to find a sensitive input.

**Call:** `Uncertain.derivative(self, input_: Uncertain) -> float`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `Uncertain` | Result unit | Result to inspect. | Any value of this type. |
| `input_` | `Uncertain` | Input unit | Input whose slope you need. | Must depend on exactly one independent input. |

**Result:** `float`, in result units per input unit. Zero if the result does not depend on that input.

**Errors:** `NotAnInputError` (`UncertainError`, built-in base `Exception`): the argument depends on zero or several independent inputs; pass an original measured input.

**Example:**

```python
from pyrmathuncertain import Uncertain

length = Uncertain(4.0, 0.02)
area = length * length
print(area.derivative(length))
```

```text
8.0
```

**Method:** It reads the stored derivative for the input identity.

### `exp`

**In plain words:** Finds e raised to the value. Use it when your formula has this step and the input is a measured value.

**Call:** `Uncertain.exp(self) -> Uncertain`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `Uncertain` | No unit | Value to transform. | Any real nominal value; large values can overflow. |

**Result:** `Uncertain`. Unit: no unit. Correlations with the inputs remain.

**Errors:** No exception for valid argument types. NaN or infinity can occur for an undefined or out-of-range result.

**Example:**

```python
from pyrmathuncertain import Uncertain

y = Uncertain(1.0, 0.01).exp()
print(f"{y.nominal:.6f} +/- {y.std_dev:.6f}")
```

```text
2.718282 +/- 0.027183
```

**Method:** It uses first-order propagation with the derivative of `exp`.

### `exp2`

**In plain words:** Finds 2 raised to the value. Use it when your formula has this step and the input is a measured value.

**Call:** `Uncertain.exp2(self) -> Uncertain`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `Uncertain` | No unit | Value to transform. | Any real nominal value; large values can overflow. |

**Result:** `Uncertain`. Unit: no unit. Correlations with the inputs remain.

**Errors:** No exception for valid argument types. NaN or infinity can occur for an undefined or out-of-range result.

**Example:**

```python
from pyrmathuncertain import Uncertain

y = Uncertain(2.0, 0.01).exp2()
print(f"{y.nominal:.6f} +/- {y.std_dev:.6f}")
```

```text
4.000000 +/- 0.027726
```

**Method:** It uses first-order propagation with the derivative of `exp2`.

### `exp_m1`

**In plain words:** Finds e raised to the value, minus 1, exact for small values. Use it when your formula has this step and the input is a measured value.

**Call:** `Uncertain.exp_m1(self) -> Uncertain`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `Uncertain` | No unit | Value to transform. | Any real nominal value; large values can overflow. |

**Result:** `Uncertain`. Unit: no unit. Correlations with the inputs remain.

**Errors:** No exception for valid argument types. NaN or infinity can occur for an undefined or out-of-range result.

**Example:**

```python
from pyrmathuncertain import Uncertain

y = Uncertain(0.001, 0.01).exp_m1()
print(f"{y.nominal:.6f} +/- {y.std_dev:.6f}")
```

```text
0.001001 +/- 0.010010
```

**Method:** It uses first-order propagation with the derivative of `exp_m1`.

### `ln`

**In plain words:** Finds the natural logarithm of the value. Use it when your formula has this step and the input is a measured value.

**Call:** `Uncertain.ln(self) -> Uncertain`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `Uncertain` | No unit | Value to transform. | Positive nominal value for a finite real result. |

**Result:** `Uncertain`. Unit: no unit. Correlations with the inputs remain.

**Errors:** No exception for valid argument types. NaN or infinity can occur for an undefined or out-of-range result.

**Example:**

```python
from pyrmathuncertain import Uncertain

y = Uncertain(2.0, 0.01).ln()
print(f"{y.nominal:.6f} +/- {y.std_dev:.6f}")
```

```text
0.693147 +/- 0.005000
```

**Method:** It uses first-order propagation with the derivative of `ln`.

### `ln_1p`

**In plain words:** Finds the natural logarithm of 1 plus the value, exact for small values. Use it when your formula has this step and the input is a measured value.

**Call:** `Uncertain.ln_1p(self) -> Uncertain`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `Uncertain` | No unit | Value to transform. | Nominal value greater than -1 for a finite real result. |

**Result:** `Uncertain`. Unit: no unit. Correlations with the inputs remain.

**Errors:** No exception for valid argument types. NaN or infinity can occur for an undefined or out-of-range result.

**Example:**

```python
from pyrmathuncertain import Uncertain

y = Uncertain(0.01, 0.01).ln_1p()
print(f"{y.nominal:.6f} +/- {y.std_dev:.6f}")
```

```text
0.009950 +/- 0.009901
```

**Method:** It uses first-order propagation with the derivative of `ln_1p`.

### `log10`

**In plain words:** Finds the logarithm to base 10 of the value. Use it when your formula has this step and the input is a measured value.

**Call:** `Uncertain.log10(self) -> Uncertain`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `Uncertain` | No unit | Value to transform. | Positive nominal value for a finite real result. |

**Result:** `Uncertain`. Unit: no unit. Correlations with the inputs remain.

**Errors:** No exception for valid argument types. NaN or infinity can occur for an undefined or out-of-range result.

**Example:**

```python
from pyrmathuncertain import Uncertain

y = Uncertain(10.0, 0.01).log10()
print(f"{y.nominal:.6f} +/- {y.std_dev:.6f}")
```

```text
1.000000 +/- 0.000434
```

**Method:** It uses first-order propagation with the derivative of `log10`.

### `log2`

**In plain words:** Finds the logarithm to base 2 of the value. Use it when your formula has this step and the input is a measured value.

**Call:** `Uncertain.log2(self) -> Uncertain`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `Uncertain` | No unit | Value to transform. | Positive nominal value for a finite real result. |

**Result:** `Uncertain`. Unit: no unit. Correlations with the inputs remain.

**Errors:** No exception for valid argument types. NaN or infinity can occur for an undefined or out-of-range result.

**Example:**

```python
from pyrmathuncertain import Uncertain

y = Uncertain(8.0, 0.01).log2()
print(f"{y.nominal:.6f} +/- {y.std_dev:.6f}")
```

```text
3.000000 +/- 0.001803
```

**Method:** It uses first-order propagation with the derivative of `log2`.

### `sqrt`

**In plain words:** Finds the square root of the value. Use it when your formula has this step and the input is a measured value.

**Call:** `Uncertain.sqrt(self) -> Uncertain`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `Uncertain` | Input unit | Value to transform. | Nonnegative nominal value; derivative is undefined at zero. |

**Result:** `Uncertain`. Unit: square root of input unit. Correlations with the inputs remain.

**Errors:** No exception for valid argument types. NaN or infinity can occur for an undefined or out-of-range result.

**Example:**

```python
from pyrmathuncertain import Uncertain

y = Uncertain(4.0, 0.01).sqrt()
print(f"{y.nominal:.6f} +/- {y.std_dev:.6f}")
```

```text
2.000000 +/- 0.002500
```

**Method:** It uses first-order propagation with the derivative of `sqrt`.

### `cbrt`

**In plain words:** Finds the cube root of the value. Use it when your formula has this step and the input is a measured value.

**Call:** `Uncertain.cbrt(self) -> Uncertain`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `Uncertain` | Input unit | Value to transform. | Any real nominal value; derivative is undefined at zero. |

**Result:** `Uncertain`. Unit: cube root of input unit. Correlations with the inputs remain.

**Errors:** No exception for valid argument types. NaN or infinity can occur for an undefined or out-of-range result.

**Example:**

```python
from pyrmathuncertain import Uncertain

y = Uncertain(8.0, 0.01).cbrt()
print(f"{y.nominal:.6f} +/- {y.std_dev:.6f}")
```

```text
2.000000 +/- 0.000833
```

**Method:** It uses first-order propagation with the derivative of `cbrt`.

### `sin`

**In plain words:** Finds the sine of an angle. Use it when your formula has this step and the input is a measured value.

**Call:** `Uncertain.sin(self) -> Uncertain`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `Uncertain` | Radians | Value to transform. | Any real angle. |

**Result:** `Uncertain`. Unit: no unit. Correlations with the inputs remain.

**Errors:** No exception for valid argument types. NaN or infinity can occur for an undefined or out-of-range result.

**Example:**

```python
from pyrmathuncertain import Uncertain

y = Uncertain(0.5, 0.01).sin()
print(f"{y.nominal:.6f} +/- {y.std_dev:.6f}")
```

```text
0.479426 +/- 0.008776
```

**Method:** It uses first-order propagation with the derivative of `sin`.

### `cos`

**In plain words:** Finds the cosine of an angle. Use it when your formula has this step and the input is a measured value.

**Call:** `Uncertain.cos(self) -> Uncertain`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `Uncertain` | Radians | Value to transform. | Any real angle. |

**Result:** `Uncertain`. Unit: no unit. Correlations with the inputs remain.

**Errors:** No exception for valid argument types. NaN or infinity can occur for an undefined or out-of-range result.

**Example:**

```python
from pyrmathuncertain import Uncertain

y = Uncertain(0.5, 0.01).cos()
print(f"{y.nominal:.6f} +/- {y.std_dev:.6f}")
```

```text
0.877583 +/- 0.004794
```

**Method:** It uses first-order propagation with the derivative of `cos`.

### `tan`

**In plain words:** Finds the tangent of an angle. Use it when your formula has this step and the input is a measured value.

**Call:** `Uncertain.tan(self) -> Uncertain`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `Uncertain` | Radians | Value to transform. | Avoid odd multiples of pi/2, where tangent is undefined. |

**Result:** `Uncertain`. Unit: no unit. Correlations with the inputs remain.

**Errors:** No exception for valid argument types. NaN or infinity can occur for an undefined or out-of-range result.

**Example:**

```python
from pyrmathuncertain import Uncertain

y = Uncertain(0.5, 0.01).tan()
print(f"{y.nominal:.6f} +/- {y.std_dev:.6f}")
```

```text
0.546302 +/- 0.012984
```

**Method:** It uses first-order propagation with the derivative of `tan`.

### `asin`

**In plain words:** Finds the angle whose sine is the value. Use it when your formula has this step and the input is a measured value.

**Call:** `Uncertain.asin(self) -> Uncertain`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `Uncertain` | No unit | Value to transform. | Nominal value in [-1, 1]; derivative is undefined at the endpoints. |

**Result:** `Uncertain`. Unit: radians. Correlations with the inputs remain.

**Errors:** No exception for valid argument types. NaN or infinity can occur for an undefined or out-of-range result.

**Example:**

```python
from pyrmathuncertain import Uncertain

y = Uncertain(0.5, 0.01).asin()
print(f"{y.nominal:.6f} +/- {y.std_dev:.6f}")
```

```text
0.523599 +/- 0.011547
```

**Method:** It uses first-order propagation with the derivative of `asin`.

### `acos`

**In plain words:** Finds the angle whose cosine is the value. Use it when your formula has this step and the input is a measured value.

**Call:** `Uncertain.acos(self) -> Uncertain`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `Uncertain` | No unit | Value to transform. | Nominal value in [-1, 1]; derivative is undefined at the endpoints. |

**Result:** `Uncertain`. Unit: radians. Correlations with the inputs remain.

**Errors:** No exception for valid argument types. NaN or infinity can occur for an undefined or out-of-range result.

**Example:**

```python
from pyrmathuncertain import Uncertain

y = Uncertain(0.5, 0.01).acos()
print(f"{y.nominal:.6f} +/- {y.std_dev:.6f}")
```

```text
1.047198 +/- 0.011547
```

**Method:** It uses first-order propagation with the derivative of `acos`.

### `atan`

**In plain words:** Finds the angle whose tangent is the value. Use it when your formula has this step and the input is a measured value.

**Call:** `Uncertain.atan(self) -> Uncertain`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `Uncertain` | No unit | Value to transform. | Any real nominal value. |

**Result:** `Uncertain`. Unit: radians. Correlations with the inputs remain.

**Errors:** No exception for valid argument types. NaN or infinity can occur for an undefined or out-of-range result.

**Example:**

```python
from pyrmathuncertain import Uncertain

y = Uncertain(0.5, 0.01).atan()
print(f"{y.nominal:.6f} +/- {y.std_dev:.6f}")
```

```text
0.463648 +/- 0.008000
```

**Method:** It uses first-order propagation with the derivative of `atan`.

### `sinh`

**In plain words:** Finds the hyperbolic sine of the value. Use it when your formula has this step and the input is a measured value.

**Call:** `Uncertain.sinh(self) -> Uncertain`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `Uncertain` | No unit | Value to transform. | Any real nominal value; large values can overflow. |

**Result:** `Uncertain`. Unit: no unit. Correlations with the inputs remain.

**Errors:** No exception for valid argument types. NaN or infinity can occur for an undefined or out-of-range result.

**Example:**

```python
from pyrmathuncertain import Uncertain

y = Uncertain(0.5, 0.01).sinh()
print(f"{y.nominal:.6f} +/- {y.std_dev:.6f}")
```

```text
0.521095 +/- 0.011276
```

**Method:** It uses first-order propagation with the derivative of `sinh`.

### `cosh`

**In plain words:** Finds the hyperbolic cosine of the value. Use it when your formula has this step and the input is a measured value.

**Call:** `Uncertain.cosh(self) -> Uncertain`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `Uncertain` | No unit | Value to transform. | Any real nominal value; large values can overflow. |

**Result:** `Uncertain`. Unit: no unit. Correlations with the inputs remain.

**Errors:** No exception for valid argument types. NaN or infinity can occur for an undefined or out-of-range result.

**Example:**

```python
from pyrmathuncertain import Uncertain

y = Uncertain(0.5, 0.01).cosh()
print(f"{y.nominal:.6f} +/- {y.std_dev:.6f}")
```

```text
1.127626 +/- 0.005211
```

**Method:** It uses first-order propagation with the derivative of `cosh`.

### `tanh`

**In plain words:** Finds the hyperbolic tangent of the value. Use it when your formula has this step and the input is a measured value.

**Call:** `Uncertain.tanh(self) -> Uncertain`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `Uncertain` | No unit | Value to transform. | Any real nominal value. |

**Result:** `Uncertain`. Unit: no unit. Correlations with the inputs remain.

**Errors:** No exception for valid argument types. NaN or infinity can occur for an undefined or out-of-range result.

**Example:**

```python
from pyrmathuncertain import Uncertain

y = Uncertain(0.5, 0.01).tanh()
print(f"{y.nominal:.6f} +/- {y.std_dev:.6f}")
```

```text
0.462117 +/- 0.007864
```

**Method:** It uses first-order propagation with the derivative of `tanh`.

### `asinh`

**In plain words:** Finds the inverse hyperbolic sine of the value. Use it when your formula has this step and the input is a measured value.

**Call:** `Uncertain.asinh(self) -> Uncertain`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `Uncertain` | No unit | Value to transform. | Any real nominal value. |

**Result:** `Uncertain`. Unit: no unit. Correlations with the inputs remain.

**Errors:** No exception for valid argument types. NaN or infinity can occur for an undefined or out-of-range result.

**Example:**

```python
from pyrmathuncertain import Uncertain

y = Uncertain(0.5, 0.01).asinh()
print(f"{y.nominal:.6f} +/- {y.std_dev:.6f}")
```

```text
0.481212 +/- 0.008944
```

**Method:** It uses first-order propagation with the derivative of `asinh`.

### `acosh`

**In plain words:** Finds the inverse hyperbolic cosine of the value. Use it when your formula has this step and the input is a measured value.

**Call:** `Uncertain.acosh(self) -> Uncertain`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `Uncertain` | No unit | Value to transform. | Nominal value at least 1; derivative is undefined at 1. |

**Result:** `Uncertain`. Unit: no unit. Correlations with the inputs remain.

**Errors:** No exception for valid argument types. NaN or infinity can occur for an undefined or out-of-range result.

**Example:**

```python
from pyrmathuncertain import Uncertain

y = Uncertain(2.0, 0.01).acosh()
print(f"{y.nominal:.6f} +/- {y.std_dev:.6f}")
```

```text
1.316958 +/- 0.005774
```

**Method:** It uses first-order propagation with the derivative of `acosh`.

### `atanh`

**In plain words:** Finds the inverse hyperbolic tangent of the value. Use it when your formula has this step and the input is a measured value.

**Call:** `Uncertain.atanh(self) -> Uncertain`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `Uncertain` | No unit | Value to transform. | Nominal value strictly between -1 and 1 for a finite result. |

**Result:** `Uncertain`. Unit: no unit. Correlations with the inputs remain.

**Errors:** No exception for valid argument types. NaN or infinity can occur for an undefined or out-of-range result.

**Example:**

```python
from pyrmathuncertain import Uncertain

y = Uncertain(0.5, 0.01).atanh()
print(f"{y.nominal:.6f} +/- {y.std_dev:.6f}")
```

```text
0.549306 +/- 0.013333
```

**Method:** It uses first-order propagation with the derivative of `atanh`.

### `abs`

**In plain words:** Gives the size of a value and drops its sign. Use it when only the distance from zero matters.

**Call:** `Uncertain.abs(self) -> Uncertain`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `Uncertain` | Input unit | Value to transform. | Any real nominal value; sign changes at zero. |

**Result:** `Uncertain`. Unit: input unit. Correlations with the inputs remain.

**Errors:** No exception for valid argument types. NaN or infinity can occur for an undefined or out-of-range result.

`abs(x)` calls `Uncertain.__abs__(self) -> Uncertain` and gives the same result.

**Example:**

```python
from pyrmathuncertain import Uncertain

y = Uncertain(-4.0, 0.01).abs()
print(f"{y.nominal:.6f} +/- {y.std_dev:.6f}")
```

```text
4.000000 +/- 0.010000
```

**Method:** It copies the value and changes the sign of the derivatives if the value is negative.

### `powi`

**In plain words:** Raises a value to a whole-number power. Use it for squares and cubes of a measured value.

**Call:** `Uncertain.powi(self, exponent: int) -> Uncertain`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `Uncertain` | Input unit | Base value. | Any real nominal value; zero to a negative power is undefined. |
| `exponent` | `int` | No unit | Exponent. | Signed 32-bit integer: -2147483648 to 2147483647. |

**Result:** `Uncertain`. Unit: input unit raised to the exponent.

**Errors:** No exception for valid argument types. NaN or infinity can occur for an undefined or out-of-range result. `OverflowError` (built-in base `ArithmeticError`): exponent is outside the stated range; use a smaller exponent or `powf`.

**Example:**

```python
from pyrmathuncertain import Uncertain

y = Uncertain(4.0, 0.02).powi(3)
print(f"{y.nominal:.6f} +/- {y.std_dev:.6f}")
```

```text
64.000000 +/- 0.960000
```

**Method:** It multiplies the uncertainty by n times the value to the power n-1.

### `powf`

**In plain words:** Raises a value to a fixed real power. Use it for roots or other powers of a measured value.

**Call:** `Uncertain.powf(self, exponent: float) -> Uncertain`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `Uncertain` | Input unit | Base value. | Use a positive base for a general real exponent. |
| `exponent` | `float` | No unit | Exponent. | Any float; the base must permit a real result. |

**Result:** `Uncertain`. Unit: input unit raised to the exponent.

**Errors:** No exception for valid argument types. NaN or infinity can occur for an undefined or out-of-range result.

**Example:**

```python
from pyrmathuncertain import Uncertain

y = Uncertain(4.0, 0.02).powf(0.5)
print(f"{y.nominal:.6f} +/- {y.std_dev:.6f}")
```

```text
2.000000 +/- 0.005000
```

**Method:** It uses the derivative n times x to the power n-1.

### `pow`

**In plain words:** Raises one uncertain value to the power of another uncertain value. Use it when the exponent is also measured.

**Call:** `Uncertain.pow(self, other: Uncertain) -> Uncertain`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `Uncertain` | No unit | Base value. | Use a positive, unitless base for an uncertain exponent. |
| `other` | `Uncertain` | No unit | Exponent. | Any uncertain value; the base must be positive. |

**Result:** `Uncertain`. Unit: no unit.

**Errors:** No exception for valid argument types. NaN or infinity can occur for an undefined or out-of-range result.

**Example:**

```python
from pyrmathuncertain import Uncertain

y = Uncertain(4.0, 0.02).pow(Uncertain(2.0, 0.01))
print(f"{y.nominal:.6f} +/- {y.std_dev:.6f}")
```

```text
16.000000 +/- 0.273493
```

**Method:** It adds the derivative for the base and the derivative for the exponent.

### `log`

**In plain words:** Takes the logarithm of a value to a base that you choose. Use it to find how many times you multiply the base to reach the value.

**Call:** `Uncertain.log(self, base: float) -> Uncertain`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `Uncertain` | No unit | Value whose logarithm you need. | Base must be positive and different from 1. Input nominal must be positive. |
| `base` | `float` | No unit | Logarithm base. | Base must be positive and different from 1. Input nominal must be positive. |

**Result:** `Uncertain`. Unit: no unit.

**Errors:** No exception for valid argument types. NaN or infinity can occur for an undefined or out-of-range result.

**Example:**

```python
from pyrmathuncertain import Uncertain

y = Uncertain(4.0, 0.02).log(10.0)
print(f"{y.nominal:.6f} +/- {y.std_dev:.6f}")
```

```text
0.602060 +/- 0.002171
```

**Method:** It divides the natural logarithm of the value by the natural logarithm of the base.

### `atan2`

**In plain words:** Finds the angle of a point from its two coordinates. Use it for the direction of a vector with measured parts.

**Call:** `Uncertain.atan2(self, other: Uncertain) -> Uncertain`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `Uncertain` | Input unit | y coordinate. | Both coordinates must use the same unit; direction is undefined at (0, 0). |
| `other` | `Uncertain` | Same as self | x coordinate. | Both coordinates must use the same unit; direction is undefined at (0, 0). |

**Result:** `Uncertain`. Unit: radians.

**Errors:** No exception for valid argument types. NaN or infinity can occur for an undefined or out-of-range result.

**Example:**

```python
from pyrmathuncertain import Uncertain

y = Uncertain(4.0, 0.02).atan2(Uncertain(3.0, 0.01))
print(f"{y.nominal:.6f} +/- {y.std_dev:.6f}")
```

```text
0.927295 +/- 0.002884
```

**Method:** It uses the partial derivatives of the two-argument arc tangent.

### `hypot`

**In plain words:** Finds the length of the long side of a right triangle from the two short sides. Use it for the distance between two points.

**Call:** `Uncertain.hypot(self, other: Uncertain) -> Uncertain`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `Uncertain` | Input unit | First length. | Both lengths must use the same unit; derivatives are undefined at (0, 0). |
| `other` | `Uncertain` | Same as self | Second length. | Both lengths must use the same unit; derivatives are undefined at (0, 0). |

**Result:** `Uncertain`. Unit: input unit.

**Errors:** No exception for valid argument types. NaN or infinity can occur for an undefined or out-of-range result.

**Example:**

```python
from pyrmathuncertain import Uncertain

y = Uncertain(4.0, 0.02).hypot(Uncertain(3.0, 0.01))
print(f"{y.nominal:.6f} +/- {y.std_dev:.6f}")
```

```text
5.000000 +/- 0.017088
```

**Method:** It uses the partial derivatives of the square root of the sum of squares.

### `erf`

**In plain words:** Finds the error function, which gives the chance that a normal measurement falls within a range. Use it when your formula has this step and the input is a measured value.

**Call:** `erf(x: Uncertain) -> Uncertain`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `Uncertain` | No unit | Value to transform. | Any real nominal value. |

**Result:** `Uncertain`, with no unit.

**Errors:** No exception for valid argument types. NaN or infinity can occur for an undefined or out-of-range result.

**Example:**

```python
from pyrmathuncertain import Uncertain, erf

y = erf(Uncertain(0.5, 0.01))
print(f"{y.nominal:.6f} +/- {y.std_dev:.6f}")
```

```text
0.520500 +/- 0.008788
```

**Method:** It uses first-order propagation with the derivative of `erf`.

### `erfc`

**In plain words:** Finds the complementary error function, which is one minus the error function. Use it when your formula has this step and the input is a measured value.

**Call:** `erfc(x: Uncertain) -> Uncertain`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `Uncertain` | No unit | Value to transform. | Any real nominal value. |

**Result:** `Uncertain`, with no unit.

**Errors:** No exception for valid argument types. NaN or infinity can occur for an undefined or out-of-range result.

**Example:**

```python
from pyrmathuncertain import Uncertain, erfc

y = erfc(Uncertain(0.5, 0.01))
print(f"{y.nominal:.6f} +/- {y.std_dev:.6f}")
```

```text
0.479500 +/- 0.008788
```

**Method:** It uses first-order propagation with the derivative of `erfc`.

### `gamma`

**In plain words:** Finds the gamma function, which extends the factorial to real numbers. Use it when your formula has this step and the input is a measured value.

**Call:** `gamma(x: Uncertain) -> Uncertain`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `Uncertain` | No unit | Value to transform. | Avoid zero and negative integers, where the function is undefined. |

**Result:** `Uncertain`, with no unit.

**Errors:** No exception for valid argument types. NaN or infinity can occur for an undefined or out-of-range result.

**Example:**

```python
from pyrmathuncertain import Uncertain, gamma

y = gamma(Uncertain(3.0, 0.01))
print(f"{y.nominal:.6f} +/- {y.std_dev:.6f}")
```

```text
2.000000 +/- 0.018456
```

**Method:** It uses first-order propagation with the derivative of `gamma`.

### `ratio_interval`

**In plain words:** Gives every ratio of two measured numbers that agrees with the data, and tells when the range is in two parts or has no end.

**Call:** `ratio_interval(a: float, u_a: float, b: float, u_b: float, correlation: float, k: float) -> RatioInterval`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `float` | Any | Numerator. | Finite. |
| `u_a` | `float` | Unit of a | Standard deviation of `a`. | 0 or more. |
| `b` | `float` | Any | Denominator. | Finite. |
| `u_b` | `float` | Unit of b | Standard deviation of `b`. | 0 or more; not 0 together with `b` 0. |
| `correlation` | `float` | None | Correlation of `a` and `b`. | -1 to 1. |
| `k` | `float` | None | Coverage factor, for example 1.96 for about 95 %. | Above 0. |

**Result:** a `RatioInterval` with `kind` (`"Bounded"`, `"Outside"`, `"AtMost"`, `"AtLeast"` or `"Unlimited"`), `low` and `high`. `Bounded`: every ratio from `low` to `high`. `Outside`: every ratio up to `low` or from `high` (do not read it as a range). `AtMost`: every ratio up to `high`. `AtLeast`: every ratio from `low`. `Unlimited`: every ratio. A limit that does not exist is `None`. Both Python forms give the same result.

**Errors:** `UncertainError` with the status name `ratio_non_finite`, `ratio_negative_std_dev`, `ratio_invalid_correlation`, `ratio_invalid_factor` or `ratio_zero_denominator`.

**Example:**

```python
from pyrmathuncertain import ratio_interval

r = ratio_interval(10.0, 0.5, 4.0, 2.4, 0.0, 1.96)
print(r.kind, f"{r.low:.4f}", f"{r.high:.4f}")
```

```text
Outside -14.1943 1.1387
```

**Method:** It calls the ratio interval of the Rust library (the interval of Fieller); Python does not compute it again.

### `ratio_interval_of`

**In plain words:** The same interval for two values that share inputs; the correlation comes from the shared inputs.

**Call:** `ratio_interval_of(a: Uncertain, b: Uncertain, k: float) -> RatioInterval`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `Uncertain` | Any | Numerator. | Any value of this type. |
| `b` | `Uncertain` | Any | Denominator. | Any value of this type. |
| `k` | `float` | None | Coverage factor. | Above 0. |

**Result:** a `RatioInterval`, as `ratio_interval`.

**Errors:** As `ratio_interval`.

**Example:**

```python
from pyrmathuncertain import Uncertain, ratio_interval_of

x = Uncertain(10.0, 0.5)
print(ratio_interval_of(x, x, 1.96))
```

```text
RatioInterval(kind='Bounded', low=1.0, high=1.0)
```

**Method:** It reads the covariance from the shared inputs and calls the ratio interval of the Rust library.

An exact fraction is a number with no uncertainty: `fractions.Fraction(1, 3) * x` gives one third of the value and one third of its uncertainty, and adds none of its own.

### `covariance`

**In plain words:** Tells you how much two results move together. Use it when you add or compare results that share an input.

**Call:** `covariance(a: Uncertain, b: Uncertain) -> float`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `Uncertain` | Unit of a | First value. | Any value of this type. |
| `b` | `Uncertain` | Unit of b | Second value. | Any value of this type. |

**Result:** `float`, in the unit of `a` times the unit of `b`.

**Errors:** No exception for valid argument types. NaN or infinity can occur for an undefined or out-of-range result.

The method `Uncertain.covariance(self, b: Uncertain) -> float` gives the same result.

**Example:**

```python
from pyrmathuncertain import Uncertain, covariance

x = Uncertain(4.0, 0.02)
print(f"{covariance(x, 2 * x):.6f}")
```

```text
0.000800
```

**Method:** It sums, over the shared inputs, the two derivatives times the input variance.

### `correlation`

**In plain words:** Tells you how strongly two results move together, as a number from -1 to 1. Use it to see if two results are linked.

**Call:** `correlation(a: Uncertain, b: Uncertain) -> float`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `Uncertain` | Unit of a | First value. | Any value of this type. |
| `b` | `Uncertain` | Unit of b | Second value. | Any value of this type. |

**Result:** `float`, with no unit, from -1 to 1. NaN if either standard deviation is zero.

**Errors:** No exception for valid argument types. NaN or infinity can occur for an undefined or out-of-range result.

The method `Uncertain.correlation(self, b: Uncertain) -> float` gives the same result.

**Example:**

```python
from pyrmathuncertain import Uncertain, correlation

x = Uncertain(4.0, 0.02)
print(f"{correlation(x, 2 * x):.6f}")
```

```text
1.000000
```

**Method:** It divides the covariance by the product of the two standard deviations.

### `covariance_matrix`

**In plain words:** Gives a table of how every pair in a list of results moves together. Use it to keep the full picture of a set of results.

**Call:** `covariance_matrix(values: Sequence[Uncertain]) -> list[list[float]]`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `Sequence[Uncertain]` | Each value has its own unit | Values in the required row order. | May be empty. |

**Result:** `list[list[float]]`. Entry `[i][j]` is the covariance of `values[i]` and `values[j]`, in their units multiplied together.

**Errors:** No exception for valid argument types. NaN or infinity can occur for an undefined or out-of-range result.

**Example:**

```python
from pyrmathuncertain import Uncertain, covariance_matrix

x = Uncertain(4.0, 0.02)
print(covariance_matrix([x, 2 * x]))
```

```text
[[0.0004, 0.0008], [0.0008, 0.0016]]
```

**Method:** It finds the covariance of each pair.

### `correlated_values`

**In plain words:** Makes a set of measured values that you know move together. Use it when you have a covariance table from an earlier fit or measurement.

**Call:** `correlated_values(nominals: Sequence[float], cov: Sequence[Sequence[float]]) -> list[Uncertain]`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nominals` | `Sequence[float]` | Each input has its own unit | Best guesses. | Any floats; may be empty. |
| `cov` | `Sequence[Sequence[float]]` | Entry i,j: unit i times unit j | Covariance table. | Square; size equals len(nominals); finite, symmetric and positive semidefinite. |

**Result:** `list[Uncertain]`, one value per nominal, with the given units and covariance.

**Errors:** `DimensionMismatchError`: use one row and column per nominal. `NonFiniteCovarianceError`: replace NaN or infinite entries with finite covariances. `NotSymmetricError`: make entries `[i][j]` and `[j][i]` equal. `NotPositiveSemidefiniteError`: use a covariance table with no negative spread in any direction. `VarIdExhaustedError`: all input identities are used; reduce independent inputs in the process. Each has base `UncertainError` and built-in base `Exception`.

**Example:**

```python
from pyrmathuncertain import correlated_values, correlation

length, width = correlated_values([4.0, 3.0], [[0.0004, 0.0001], [0.0001, 0.0004]])
print(f"{correlation(length, width):.2f}")
```

```text
0.25
```

**Method:** It splits the table with a Cholesky factorisation and builds each value from shared base inputs.

### `monte_carlo`

**In plain words:** Tries many random inputs through your formula. Use it to check that the quick method is good for your formula. The feature `mc` must be on.

**Call:** `monte_carlo(inputs: Sequence[Uncertain], f: Callable[[tuple[float, ...]], float], samples: int, seed: int) -> McResult`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `inputs` | `Sequence[Uncertain]` | Each input has its own unit | Inputs to sample. | May be empty; correlations remain. |
| `f` | `Callable[[tuple[float, ...]], float]` | Your result unit | Function of sampled input values. | Must return a real number. |
| `samples` | `int` | Count | Number of tries. | 0 to the platform unsigned pointer-size maximum; use at least 2. |
| `seed` | `int` | No unit | Starting value for the random sequence. | 0 to 18446744073709551615. |

**Result:** `McResult`, a read-only result object with these fields:

| Field | Type | Unit | Meaning |
|---|---|---|---|
| `mean` | `float` | Callback result unit | Average of the sampled results. |
| `std_dev` | `float` | Callback result unit | Sample standard deviation. |
| `low` | `float` | Callback result unit | 2.5% point of the sampled results. |
| `high` | `float` | Callback result unit | 97.5% point of the sampled results. |
| `samples` | `int` | Count | Number of samples. |

`low` and `high` enclose the central 95% of sampled results.
Zero samples or a covariance table that cannot be split gives NaN float fields.
A single sample gives a NaN standard deviation.

**Errors:** `OverflowError` (built-in base `ArithmeticError`): count or seed is outside its range; use the ranges above. `TypeError` (built-in base `Exception`): a count is not an integer or the callback returns no real number; correct that argument. Exceptions raised by your callback pass to your caller; correct the callback.

Monte Carlo is included in the Python package. No feature switch is needed. The same inputs, callback, sample count and seed give the same result.

**Example:**

```python
from pyrmathuncertain import Uncertain, monte_carlo

x = Uncertain(4.0, 0.02)
result = monte_carlo([x], lambda values: 2 * values[0], 20000, 42)
print(f"{result.mean:.2f} +/- {result.std_dev:.2f}")
```

```text
8.00 +/- 0.04
```

**Method:** It draws from a normal distribution with the covariance of the inputs, and summarises the results of your function.

### `agrees_with`

**In plain words:** Tells you if the quick method and the Monte Carlo method give the same spread. Use it after `monte_carlo`.

**Call:** `McResult.agrees_with(self, linear: Uncertain, rel_tol: float) -> bool`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `McResult` | Result unit | Monte Carlo result. | Any value of this type. |
| `linear` | `Uncertain` | Same result unit | First-order result to check. | Any value of this type. |
| `rel_tol` | `float` | No unit | Allowed difference for the mean and spread, as a fraction of the sampled deviation. | Zero or more; not NaN. |

**Result:** `bool`, with no unit. In the installed wheel, both checks must pass:

- The standard deviations differ by at most `rel_tol * self.std_dev`.
- The linear nominal value differs from the sampled mean by at most the same amount.

A NaN value or NaN tolerance gives False. Compare the interval limits separately.

**Errors:** No exception for valid argument types. NaN or infinity can occur for an undefined or out-of-range result.

**Example:**

```python
from pyrmathuncertain import Uncertain, monte_carlo

x = Uncertain(4.0, 0.02)
result = monte_carlo([x], lambda values: 2 * values[0], 20000, 42)
print(result.agrees_with(2 * x, 0.02))
```

```text
True
```

**Method:** It compares the two standard deviations, and the two means, within the tolerance.

### Arithmetic operators

Use `+`, `-`, `*`, `/`, `**`, unary `-` and `abs` with uncertain values.
A plain `int` or `float` operand is an exact constant.
Both `x + 2` and `2 + x` work. The same rule applies to subtraction, multiplication and division.
The result is an `Uncertain` object. It keeps correlations with all shared inputs.
For addition and subtraction, use the same unit for both operands.
Multiplication multiplies units; division divides them.
Negation and `abs` keep the input unit.
`x ** n` uses `powi` for signed 32-bit integers, `powf` for other real constants, and `pow` for an uncertain exponent.
`2 ** x` uses an exact base and an uncertain exponent.
Modular powers such as `pow(x, 2, 3)` raise `TypeError`; omit the third argument.
An unsupported operand type raises `TypeError`; use a number or an `Uncertain` value.
Division by zero can give infinity or NaN without an exception.
The method is first-order propagation with the usual sum, product, quotient and power derivatives.
`repr(x)` returns text with `nominal` and `std_dev`; it is not a unit conversion.

## Errors

Each calculation exception below has base `UncertainError` and built-in base `Exception`.
It is not a subclass of `ValueError`.
Read `status` for its integer code and `status_name` for its short name.

| Exception | Cause | What to correct |
|---|---|---|
| `InvalidStdDevError` | Negative or NaN standard deviation. | Use zero or a positive deviation. |
| `DimensionMismatchError` | Wrong covariance dimensions. | Supply one row and column per input. |
| `NonFiniteCovarianceError` | NaN or infinite covariance. | Use finite entries. |
| `NotSymmetricError` | Unequal mirrored entries. | Use a symmetric table. |
| `NotPositiveSemidefiniteError` | A direction has negative spread. | Correct the covariance table. |
| `VarIdExhaustedError` | No input identity is left. | Reduce independent inputs per process; identities are not reused. |
| `NotAnInputError` | Derivative argument depends on zero or several inputs. | Pass an original independent input. |

Catch the base class when you want to handle all calculation errors:

```python
from pyrmathuncertain import Uncertain, UncertainError

try:
    Uncertain(4.0, -0.02)
except UncertainError as error:
    print(error.status)
    print(error.status_name)
```

```text
1
invalid_std_dev
```

`LibraryNotFoundError` has built-in base `OSError`.
It can occur at import if the package cannot load; reinstall the wheel for your platform.
For build and loading details, read the [Python document](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/python.md).
Math domain errors can give NaN (not a number) or infinity without an exception.
An undefined derivative can give a NaN uncertainty.

## Number types

Pass `int` or `float` values where the signature says `float`.
Results use Python `float`, with 64-bit precision.
A standard deviation must not be negative or NaN.
Infinity is accepted as a standard deviation, but it can give nonfinite results.
Properties such as `nominal` and `std_dev` are numbers, not methods.
`__version__` is the package's version string.

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/validation-report.json) records test results of the Rust core against two references.
The references are `uncertainties` 3.2.4 and mpmath 1.3.0 derivatives at 50 decimal digits.
For arithmetic, the largest relative errors are `2.12e-15` and `3.16e-15`, in that order.
For math functions, they are `9.53e-11` and `9.42e-14`.
These are results for test cases. They are not bounds for each input.
The package tests compare these test cases with the Rust core bit for bit.

## Release notes

### 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- `McResult.agrees_with` now also compares the means. The nominal value must be within `rel_tol` times the Monte Carlo standard deviation of the Monte Carlo mean. Before, it compared only the standard deviations.
- `correlation` now gives exactly 1 for two values that depend on the same inputs in the same way, for example a value and itself. Its result is always between -1 and 1.

### 0.1.1 (2026-12-11)

- First PyPI release of `pyrmathuncertain`.
- Measured values, first-order propagation, shared-input correlation tracking and math functions.
- Covariance tables and correlated inputs.
- Monte Carlo checks with repeatable results for the same seed.

Read the [full release notes](https://github.com/ricemath/ricemath-uncertain/blob/main/CHANGELOG.md).

## Help

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-uncertain/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-uncertain/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-uncertain/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
