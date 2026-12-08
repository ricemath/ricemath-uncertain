# pyrmathuncertain

`pyrmathuncertain` calculates measurement uncertainty and error propagation for engineers and scientists who use Python.
It uses GUM first-order propagation with correlation tracking.
It also uses JCGM 101 Monte Carlo propagation of distributions.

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

Read the [install guide](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/python-wheels.md) and the [notes for Python users](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/python-notes.md).

## Example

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

## What you can calculate

The package has no unit types. Use consistent units.

- Values: `Uncertain` makes an input, and `Uncertain.exact` makes a constant.
- Properties: `nominal`, `std_dev` and `variance`.
- Arithmetic: `+`, `-`, `*`, `/`, `**`, unary `-` and `abs`.
- Exponentials and logarithms: `exp`, `exp2`, `exp_m1`, `ln`, `ln_1p`, `log10`, `log2` and `log`.
- Powers and roots: `sqrt`, `cbrt`, `powi`, `powf` and `pow`.
- Trigonometry in radians: `sin`, `cos`, `tan`, `asin`, `acos`, `atan` and `atan2`.
- Hyperbolic functions: `sinh`, `cosh`, `tanh`, `asinh`, `acosh` and `atanh`.
- Distance: `hypot`.
- Special functions: `erf`, `erfc` and `gamma`.
- Correlation: `covariance`, `correlation`, `covariance_matrix` and `correlated_values`.
- Sensitivity: `derivative` gives the derivative with respect to one input.
- Copies: `copy` keeps the correlations of its source.
- Monte Carlo: `monte_carlo` samples normal inputs and returns a `McResult`.
- Comparison: `McResult.agrees_with` compares the sampled and linear standard deviations.

The [Python document](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/python.md) gives each signature and rule.

## Errors and number types

Pass `int` or `float` values. Results are `float` values (64-bit).
A standard deviation must not be negative or NaN.

These exceptions are subclasses of `UncertainError`:

| Exception | Cause |
|---|---|
| `InvalidStdDevError` | A standard deviation is negative or NaN. |
| `DimensionMismatchError` | The covariance dimensions differ. |
| `NonFiniteCovarianceError` | A covariance entry is not finite. |
| `NotSymmetricError` | The covariance matrix is not symmetric. |
| `NotPositiveSemidefiniteError` | The covariance matrix is not positive semidefinite. |
| `VarIdExhaustedError` | No input identity is left. |
| `NotAnInputError` | The argument of `derivative` does not depend on exactly one input. |

`LibraryNotFoundError` is a subclass of `OSError`.
The package raises it at import when it cannot load its library.
`powi` raises `OverflowError` for an exponent outside the signed 32-bit range.
`monte_carlo` raises `OverflowError` for a sample count or seed outside its unsigned range.

A math domain error can give NaN or infinity without an exception.
An undefined derivative can give a NaN uncertainty.

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/validation-report.json) records test results of the Rust core against two references.
The references are `uncertainties` 3.2.4 and mpmath 1.3.0 derivatives at 50 decimal digits.
For arithmetic, the largest relative errors are `2.12e-15` and `3.16e-15`, in that order.
For math functions, they are `9.53e-11` and `9.42e-14`.
These are results for test cases. They are not bounds for each input.
The package tests compare these test cases with the Rust core bit for bit.

## Rust core

The package calls the Rust crate [`ricemath-uncertain`](https://crates.io/crates/ricemath-uncertain).

## Licence

`MIT OR Apache-2.0`
