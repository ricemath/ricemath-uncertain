"""Integers are exact or refused, with the C error kind preserved."""

import ctypes as c
import math

import pyrmathuncertain as u
import pytest
from pyrmathuncertain._native import lib


@pytest.mark.parametrize(
    "value", [2**53 + 1, -(2**53 + 1), 2**63 - 1, 2**100 + 1, 2**1024]
)
def test_inexact_integer(value: int) -> None:
    """Given an inexact integer, the Python constructor names it and its kind."""
    with pytest.raises(u.InexactIntegerError) as caught:
        u.Uncertain.exact(value)
    assert caught.value.status == 33
    assert caught.value.status_name == "inexact_integer"
    assert str(value) in str(caught.value)
    if -(2**63) <= value < 2**63:
        out = c.c_void_p()
        status = lib.rm_uncertain_exact_i64(value, c.byref(out))
        assert status == caught.value.status
        assert lib.rm_uncertain_status_name(status).decode() == caught.value.status_name
        assert out.value is None


@pytest.mark.parametrize(
    "value", [0, -(2**31), 2**31 - 1, 2**53, 2**53 + 2, -(2**63), 2**100]
)
def test_exact_integer(value: int) -> None:
    """Given an exact integer, the nominal equals the integer and spread is zero."""
    result = u.Uncertain.exact(value)
    assert result.nominal == value
    assert result.std_dev == 0


def test_float_contract() -> None:
    """Given floats, NaN and infinity retain the original exact constructor contract."""
    assert math.isnan(u.Uncertain.exact(math.nan).nominal)
    assert u.Uncertain.exact(math.inf).nominal == math.inf
