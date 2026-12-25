"""Arithmetic checked against the C example, exact route, and identities."""

import copy
import ctypes as c
import gc
import math
import operator
import struct
from collections import Counter
from collections.abc import Callable
from pathlib import Path

import pyrmathuncertain as u
import pytest
from pyrmathuncertain._errors import check
from pyrmathuncertain._native import lib


class _NativeInput(u.Uncertain):
    @classmethod
    def correlated(cls) -> tuple[u.Uncertain, u.Uncertain]:
        values = (c.c_void_p * 2)()
        check(
            lib.rm_uncertain_correlated_values(
                (c.c_double * 2)(3, 2),
                (c.c_double * 4)(0.16, 0.06, 0.06, 0.09),
                2,
                values,
            )
        )
        return tuple(cls._owned(c.c_void_p(handle)) for handle in values)


def test_c_example() -> None:
    """Given the C inputs, arithmetic and correlation reproduce its documented lines."""
    x, y = _NativeInput.correlated()
    product, ratio, zero = x * y, x / y, x - x
    actual = [
        f"{name}: {v.nominal:.15g} {v.std_dev:.15g}"
        for name, v in zip(
            ("x * y", "x / y", "x - x"), (product, ratio, zero), strict=True
        )
    ]
    actual.append(f"correlation: {u.correlation(product, ratio):.15g}")
    document = Path("docs/c-api.md").read_text()
    assert all(line in document.splitlines() for line in actual)
    assert zero.std_dev == 0
    assert u.covariance(x, x) == x.variance
    assert u.covariance(x, y) == 0.06


@pytest.mark.parametrize(
    "operation", [operator.add, operator.sub, operator.mul, operator.truediv]
)
@pytest.mark.parametrize("reverse", [False, True])
@pytest.mark.parametrize("scalar", [2.0, 3, 1])
def test_scalar_exact_route(
    operation: Callable, scalar: float, *, reverse: bool
) -> None:
    """Given scalar operands, both orders have the exact route's bits and identities."""
    x = u.Uncertain(3, 0.5)
    a, b = (scalar, x) if reverse else (x, scalar)
    expected = (
        operation(u.Uncertain.exact(scalar), x)
        if reverse
        else operation(x, u.Uncertain.exact(scalar))
    )
    result = operation(a, b)
    assert struct.pack(
        "ddd", result.nominal, result.std_dev, result.variance
    ) == struct.pack("ddd", expected.nominal, expected.std_dev, expected.variance)
    assert (result - expected).std_dev == 0


def test_copy_negation_and_types() -> None:
    """Given a value, clones preserve correlation and unsupported operands raise TypeError."""
    x = u.Uncertain(3, 0.5)
    assert (x - x.copy()).std_dev == (x - copy.copy(x)).std_dev == (x + -x).std_dev == 0
    assert repr(x) == "Uncertain(nominal=3.0, std_dev=0.5)"
    assert x != x.copy()
    assert (-x).nominal == -3
    assert math.isnan(u.correlation(x, u.Uncertain.exact(1)))
    with pytest.raises(TypeError):
        operator.add(x, None)
    assert u.Uncertain(1, -0.0).std_dev == 0


@pytest.mark.parametrize("deviation", [-1, math.nan])
def test_invalid_std_dev(deviation: float) -> None:
    """Given negative or NaN deviation, construction reports the typed native status."""
    with pytest.raises(u.InvalidStdDevError) as caught:
        u.Uncertain(1, deviation)
    assert caught.value.status == 1
    assert caught.value.status_name == "invalid_std_dev"
    assert "standard deviation must be nonnegative and not NaN" in str(caught.value)


@pytest.mark.parametrize("status", [*range(1, 10), 99])
def test_error_mapping(status: int) -> None:
    """Given each failing status, check selects its declared class and retains the name."""
    classes = {
        1: u.InvalidStdDevError,
        2: u.DimensionMismatchError,
        3: u.NonFiniteCovarianceError,
        4: u.NotSymmetricError,
        8: u.NotPositiveSemidefiniteError,
        9: u.VarIdExhaustedError,
    }
    with pytest.raises(classes.get(status, u.UncertainError)) as caught:
        check(status)
    assert type(caught.value) is classes.get(status, u.UncertainError)
    assert caught.value.status == status
    assert caught.value.status_name == lib.rm_uncertain_status_name(status).decode()
    check(0)


def test_ownership(monkeypatch: pytest.MonkeyPatch) -> None:
    """Given ten thousand live handles, dropping them frees each exactly once."""
    freed: Counter[int] = Counter()
    free = lib.rm_uncertain_free

    def counted(handle: c.c_void_p) -> None:
        freed[handle.value] += 1
        free(handle)

    monkeypatch.setattr(lib, "rm_uncertain_free", counted)
    values = [u.Uncertain(i, 1) for i in range(10_000)]
    del values
    gc.collect()
    assert len(freed) == 10_000
    assert set(freed.values()) == {1}


def test_independent_analytic_route() -> None:
    """Given independent inputs, nominal arithmetic and derivative formulas agree exactly."""
    x, y = u.Uncertain(2, 0.5), u.Uncertain(4, 1)
    assert (x + y).nominal == 2 + 4
    assert (x - y).nominal == 2 - 4
    assert (x * y).nominal == 2 * 4
    assert (x / y).nominal == 2 / 4
    assert (x + y).variance == (x - y).variance == 0.5**2 + 1**2
    assert (x * y).variance == (4 * 0.5) ** 2 + (2 * 1) ** 2
    assert (x / y).variance == (0.5 / 4) ** 2 + (2 * 1 / 4**2) ** 2
    assert x.copy().variance == copy.copy(x).variance == (-x).variance == 0.5**2
    assert u.covariance(x, y) == 0
    assert u.covariance(x, x.copy()) == 0.5**2
    assert u.correlation(x, x.copy()) == 1
