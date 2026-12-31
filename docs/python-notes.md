# pyrmathuncertain: notes for Python users

## Number types

Pass `int` or `float` for a nominal value, a standard deviation or a scalar operand.
`Uncertain` stores `float` values with 64 bits, and the package has no f32 form of its functions.
A property such as `nominal` or `std_dev` returns a Python `float`.
Each arithmetic operator accepts an `Uncertain` or a real number on either side.
A `str` or another object that is not a real number gives `TypeError` for an operator.

```python
from pyrmathuncertain import Uncertain

x = Uncertain(10, 0.5)
print(x + 1)
print(2 * x)
print((x**2).nominal)
```

The first line prints `Uncertain(nominal=11.0, std_dev=0.5)`.
The second line prints `Uncertain(nominal=20.0, std_dev=1.0)`.
The third line prints `100.0`.

## Repeated inputs

The package keeps track of the inputs that a value uses.
A value that you subtract from itself has no uncertainty.
`copy()` keeps the correlations of its source.
A new `Uncertain` with the same numbers is a new, independent input.
`Uncertain.exact` makes a constant with zero uncertainty.

```python
from pyrmathuncertain import Uncertain

x = Uncertain(10.0, 0.5)
print((x - x).std_dev)
print((x - x.copy()).std_dev)
print((x - Uncertain(10.0, 0.5)).std_dev)
```

The first two lines print `0.0`.
The third line prints `0.7071067811865476`.

## Powers

`x ** n` calls `powi` when `n` is an `int` in the signed 32-bit range.
`x ** n` calls `powf` for another `int` or a `float`.
`x ** y` calls `pow` when `y` is an `Uncertain`.
`2 ** x` also works with an `Uncertain` exponent.
`pow(x, n, m)` with a modulo raises `TypeError`.
`powi` raises `OverflowError` for an exponent outside the signed 32-bit range.

## Sequences and buffers

`correlated_values(nominals, cov)` takes a sequence of numbers and a square matrix as nested sequences.
It returns a `list` of `Uncertain` values.
`covariance_matrix(values)` returns a nested `list` of `float` values in input order.
`monte_carlo` takes a sequence of `Uncertain` values as its inputs.

```python
from pyrmathuncertain import correlated_values, covariance_matrix

a, b = correlated_values([3.0, 2.0], [[0.16, 0.06], [0.06, 0.09]])
print((a * b).nominal)
print(covariance_matrix([a, b])[0][1])
```

The first line prints `6.0`.
The second line prints `0.06`.

The compiled module also has the batch functions `add_batch`, `sub_batch`, `mul_batch` and `div_batch`.
They are in `pyrmathuncertain._native_pyo3` and not in `pyrmathuncertain`.
They take seven one-dimensional buffers: four inputs, two outputs and a status buffer.
Use the format `d` for f64 or `f` for f32, and `i` for the status.
A lane with an invalid standard deviation gets NaN and the status 1.
NumPy is not needed.

```python
# not run
import array

from pyrmathuncertain import _native_pyo3 as native

a, a_sd = array.array("d", [10.0, 2.0]), array.array("d", [0.5, -1.0])
b, b_sd = array.array("d", [3.0, 4.0]), array.array("d", [0.2, 0.1])
out, out_sd = array.array("d", [0.0, 0.0]), array.array("d", [0.0, 0.0])
status = array.array("i", [0, 0])
native.mul_batch(a, a_sd, b, b_sd, out, out_sd, status)
print(out, out_sd, status)
```

The program prints `array('d', [30.0, nan]) array('d', [2.5, nan]) array('i', [0, 1])`.
Buffers of different lengths raise `LengthMismatchError`, a subclass of `ValueError`.

## NaN and infinity

A standard deviation that is NaN raises `InvalidStdDevError`.
A negative standard deviation raises the same error.
A nominal value of NaN does not raise an error.
A math domain error gives NaN or infinity and no exception.
An undefined derivative can give a NaN uncertainty.
`correlation` returns NaN when one deviation is zero.

```python
import math

from pyrmathuncertain import InvalidStdDevError, Uncertain

print(Uncertain(-1.0, 0.1).sqrt().nominal)
try:
    Uncertain(1.0, math.nan)
except InvalidStdDevError as error:
    print(error.status, error.status_name)
```

The first line prints `nan`.
The second line prints `1 invalid_std_dev`.

## Exceptions

All errors of the package are subclasses of `UncertainError`.
Each error has the fields `status` and `status_name`.
The status numbers are the C status codes of the C library.
The wording of the message differs between the two layers, so do not test the message.

| Exception | Status | Status name |
|---|---|---|
| `InvalidStdDevError` | 1 | `invalid_std_dev` |
| `DimensionMismatchError` | 2 | `dimension_mismatch` |
| `NonFiniteCovarianceError` | 3 | `non_finite_covariance` |
| `NotSymmetricError` | 4 | `not_symmetric` |
| `NotPositiveSemidefiniteError` | 8 | `not_positive_semidefinite` |
| `InexactIntegerError` | 33 | `inexact_integer` |
| `VarIdExhaustedError` | 9 | `var_id_exhausted` |
| `NotAnInputError` | 10 | `not an input` |

`UncertainError` itself covers the C statuses 5, 6 and 7 (`null_pointer`, `panic` and `unknown_error`).
It also covers every other status that has no class.
`LibraryNotFoundError` is a subclass of `OSError` and has no C status.
`derivative` raises `NotAnInputError` when its argument does not depend on exactly one input.

```python
from pyrmathuncertain import NotAnInputError, Uncertain

x, y = Uncertain(10.0, 0.5), Uncertain(3.0, 0.2)
print((x * y).derivative(x))
try:
    (x * y).derivative(x * y)
except NotAnInputError as error:
    print(error.status)
```

The first line prints `3.0`.
The second line prints `10`.

## Monte Carlo

`monte_carlo(inputs, f, samples, seed)` calls `f` with one tuple of sampled floats.
`f` must return a real number, or `monte_carlo` raises `TypeError`.
The function runs `f` in the calling thread, one sample at a time.
The first exception of `f` stops later calls of `f` and then reaches your code.
A sample count or a seed outside its unsigned range raises `OverflowError`.
Zero samples give a `McResult` with NaN fields.
`McResult` is a frozen object with the fields `mean`, `std_dev`, `low`, `high` and `samples`.

```python
from pyrmathuncertain import Uncertain, monte_carlo

x = Uncertain(2.0, 0.3)
result = monte_carlo([x], lambda v: 3.0 * v[0], 1000, 1)
print(result.samples)
print(result.agrees_with(3.0 * x, 0.5))
```

The first line prints `1000`.
The second line prints `True`.

## Threads and the GIL

The compiled module does not release the GIL in `Uncertain` operations or in `monte_carlo`.
Your callback needs the GIL in any case.
The batch functions copy the buffers while they hold the GIL.
They release the GIL during the calculation.
The `ctypes` layer releases the GIL during each call into the C library.
It takes the GIL again for each call of your callback.
The only global state of the core is an atomic counter for the input identity.
The test `python/tests/test_threads.py` runs eight threads and compares each result with a serial call.

## Source package and free-threaded Python

The source package holds the Rust sources and no built C library, and the ctypes layer falls back to the exports of the compiled module file when no other C library is found.
The free-threaded wheel is built with `--no-default-features --features free-threaded`, because the abi3 wheels cannot run on a free-threaded build, and the module declares that it does not need the GIL.
Both are built by `.github/workflows/wheels.yml` as artifacts named `extra-...`, and the publish job does not take them.

## The layer in use

The package has two layers with the same names, signatures and exception classes.
The package uses the compiled pyo3 module `pyrmathuncertain._native_pyo3` when it is present.
It uses the `ctypes` layer when the module is absent, for example in a source checkout.
Values of the two layers do not mix.
Use a value only with the layer that made it.

```python
import sys

import pyrmathuncertain

print("pyrmathuncertain._native_pyo3" in sys.modules)
print(pyrmathuncertain.Uncertain.__module__)
```

The first line prints `True` when the compiled module is in use.
The second line prints `pyrmathuncertain` for the compiled module and `pyrmathuncertain._value` for the `ctypes` layer.

## Differences from the Rust API

Rust reads a value with the methods `nominal()`, `std_dev()` and `variance()`.
Python has the properties `nominal`, `std_dev` and `variance`.
`Uncertain::new` returns a `Result` in Rust, and the Python constructor raises an exception.
The Rust function of `monte_carlo` gets a slice of samples, and the Python function gets a tuple.
The Rust crate also has the type `UncertainN` with a fixed number of inputs, which the batch functions use.
Python has operators for real numbers on both sides, so `2 * x` works.
Python has no unit types, so use consistent units.
