"""Correlated arithmetic and a Monte Carlo check through the C library."""

import sys

import pyrmathuncertain as u

x, y = u.correlated_values([3.0, 2.0], [[0.16, 0.06], [0.06, 0.09]])
product, ratio = x * y, x / y
for name, result in (
    ("x * y", product),
    ("x / y", ratio),
    ("x - x", x - x),
    ("sin(x)", x.sin()),
):
    sys.stdout.write(f"{name}: {result.nominal:.15g} {result.std_dev:.15g}\n")
sys.stdout.write(f"correlation: {u.correlation(product, ratio):.15g}\n")
try:
    u.Uncertain(1.0, -1.0)
except u.InvalidStdDevError as error:
    sys.stdout.write(f"status: {error.status} {error.status_name}\n")

inputs = [
    u.Uncertain(2.0, 0.3),
    *u.correlated_values([1.0, -0.5], [[0.04, 0.012], [0.012, 0.09]]),
]
mc = u.monte_carlo(
    inputs, lambda v: 3.0 * v[0] - 2.0 * v[1] + 0.5 * v[2] + 1.0, 20_000, 20_261_129
)
linear = 3.0 * inputs[0] - 2.0 * inputs[1] + 0.5 * inputs[2] + 1.0
sys.stdout.write(f"monte carlo linear agrees: {mc.agrees_with(linear, 0.02)}\n")
