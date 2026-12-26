# First steps with pyrmathuncertain

This notebook shows the Python package in short steps.
Each measurement has a small error.
The library follows that error through a formula.

## Install

Run this cell once to install the package from PyPI.
Lines that start with a percent sign are for Jupyter only.

```python
%pip install -q pyrmathuncertain==0.1.2
import pyrmathuncertain as u
```

## Make a value with an uncertainty

A value has a best guess and a standard deviation.
Both use the same unit. Here the length is 10.0 m, with a standard deviation of 0.5 m.

```python
L = u.Uncertain(10.0, 0.5)  # m, standard deviation in m
print(L.nominal, L.std_dev)
```

## Compute an area

Multiply a length in metres by a width in metres.
The result is in square metres. The width is 3.0 m, with a standard deviation of 0.2 m.

```python
W = u.Uncertain(3.0, 0.2)  # m, independent of L
A = L * W  # m²
A.format()
```

## Use the same input twice

Subtracting a value from itself gives zero spread.
A second call to Uncertain makes a new, independent input.

```python
self_sd = (L - L).std_dev  # m, same input, so zero
print(self_sd)
M = u.Uncertain(10.0, 0.5)  # m, a second independent input
print((L - M).std_dev)  # m, about 0.707
```

## Covariance and correlated inputs

Two lengths can share an error. Their covariance is in square metres.
The matrix below has standard deviations of 1.0 m for both lengths.

```python
a, b = u.correlated_values([3.0, 2.0], [[1.0, 0.5], [0.5, 1.0]])  # m, m²
cov = u.covariance(a, b)  # m²
corr = u.correlation(a, b)  # no unit
print(cov, corr)
```

## Check with Monte Carlo

Sampling checks the linear result from the arithmetic.
The input is 2.0 m, with a standard deviation of 0.3 m. The model is length squared, in m².
The seed 20261129 makes the run repeatable.

```python
x = u.Uncertain(2.0, 0.3)  # m
linear = x * x  # m²
r = u.monte_carlo([x], lambda v: v[0] * v[0], 200000, 20261129)  # m², 200000 samples
print(r.samples, r.mean, r.std_dev)
print(linear.std_dev, r.std_dev)  # m², linear and sampled spread
```

## Read an error

A negative standard deviation is not allowed.
The library raises an error. Catch it to read the message.

```python
try:
    u.Uncertain(3.0, -0.5)  # m, invalid
except u.UncertainError as error:
    print(type(error).__name__, error)
```

## Make a table with a loop

A loop prints the area for three widths in metres.
Each row uses the same length, 10.0 m, with a standard deviation of 0.5 m.

```python
for width in [1.0, 2.0, 3.0]:  # m
    print(width, (L * u.Uncertain(width, 0.2)).format())
```

## Exercise

Find the floor area of a room that is 4.00 m long and 3.00 m wide.
The length has a standard deviation of 0.02 m. The width has 0.01 m.
The answer is in the next cell.

```python
room_length = u.Uncertain(4.00, 0.02)  # m
room_width = u.Uncertain(3.00, 0.01)  # m
room = room_length * room_width  # m²
room.format()
```

## Links

The function page is [docs/python.md](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/python.md).
The source is [python/pyrmathuncertain/__init__.py](https://github.com/ricemath/ricemath-uncertain/blob/main/python/pyrmathuncertain/__init__.py).
