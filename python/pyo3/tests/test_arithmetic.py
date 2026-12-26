"""Given shared inputs, both Python bindings preserve native arithmetic bits."""

import copy
import math
import operator
import struct

import pytest
from pyrmathuncertain import _ctypes as ctypes
from pyrmathuncertain import _native_pyo3 as native  # pyright: ignore[reportMissingModuleSource]


def bits(value: float) -> bytes:
    """Preserve signed zero and every floating point bit."""
    return struct.pack("!d", value)


def same(a: object, b: object) -> None:
    """Then nominal, deviation and variance agree bit for bit."""
    for name in ("nominal", "std_dev", "variance"):
        assert bits(getattr(a, name)) == bits(getattr(b, name))


def test_arithmetic() -> None:
    """Given example and seeded pairs, when operated on, then bits match ctypes."""
    seed = 1201
    pairs = [(3.0, 0.4, 2.0, 0.3)]
    for _ in range(200):
        values = []
        for _ in range(4):
            seed = (6364136223846793005 * seed + 1) % (2**64)
            values.append(seed / 2**64)
        x, sx, y, sy = values
        pairs.append((40 * x - 20, sx, 1 + 19 * y, sy))
    for x, sx, y, sy in pairs:
        a, b = native.Uncertain(x, sx), native.Uncertain(y, sy)
        c, d = ctypes.Uncertain(x, sx), ctypes.Uncertain(y, sy)
        same(-a, -c)
        same(a - a, c - c)
        assert (a - a).std_dev == 0
        for op in (operator.add, operator.sub, operator.mul, operator.truediv):
            same(op(a, b), op(c, d))
            same(op(a, y), op(c, y))
            same(op(y, a), op(y, c))
        for f in ("covariance", "correlation"):
            for u, v, w, z in ((a, b, c, d), (a + b, a / b, c + d, c / d)):
                assert bits(getattr(native, f)(u, v)) == bits(getattr(ctypes, f)(w, z))
        same(a.copy(), c.copy())
        same(copy.copy(a) - a, copy.copy(c) - c)
        assert repr(a) == repr(c)


@pytest.mark.parametrize("module", [native, ctypes])
@pytest.mark.parametrize("deviation", [-1.0, math.nan])
def test_invalid_deviation(module: object, deviation: float) -> None:
    """Given invalid deviation, when constructed, then typed status is stable."""
    with pytest.raises(module.InvalidStdDevError) as caught:
        module.Uncertain(1, deviation)
    assert caught.value.status == 1
    assert caught.value.status_name == "invalid_std_dev"
    assert "standard deviation must be nonnegative and not NaN" in str(caught.value)


@pytest.mark.parametrize(
    "op", [operator.add, operator.sub, operator.mul, operator.truediv]
)
def test_foreign_operand(op: object) -> None:
    """Given mixed binding types, when combined, then Python rejects them."""
    a, b = native.Uncertain(1, 0.1), ctypes.Uncertain(1, 0.1)
    for left, right in ((a, b), (b, a), (a, object()), (object(), a)):
        with pytest.raises(TypeError):
            op(left, right)


def test_analytic() -> None:
    """Given one input, when scaled or copied, then analytic propagation holds."""
    x = native.Uncertain(3, 0.5)
    assert (2 * x).nominal == 6
    assert (2 * x).std_dev == 1
    assert native.covariance(x, 2 * x) == 0.5
    assert native.correlation(x, x.copy()) == 1
    assert native.Uncertain.exact(4).variance == 0
    assert math.isnan(native.correlation(x, native.Uncertain.exact(4)))
    for value in (-0.0, math.inf, -math.inf, math.nan, 1e100):
        assert repr(native.Uncertain.exact(value)) == repr(
            ctypes.Uncertain.exact(value)
        )
