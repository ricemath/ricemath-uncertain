"""A whole number goes in exactly, or is refused (rule LIB-NUM-04)."""

import pyrmathuncertain as u
import pytest

TWO53 = 2**53


def test_two_pow_53_is_exact() -> None:
    """Given 2**53, when it goes into exact, then the nominal is exact and the deviation is 0."""
    for value in (TWO53, -TWO53, -(2**63)):
        x = u.Uncertain.exact(value)
        assert int(x.nominal) == value
        assert x.std_dev == 0.0


def test_two_pow_53_plus_one_is_refused() -> None:
    """Given 2**53 + 1 and i64 max, when they go into exact, then the error is inexact_integer."""
    for value in (TWO53 + 1, -(TWO53 + 1), 2**63 - 1, 2**64):
        with pytest.raises(u.UncertainError, match="inexact_integer"):
            u.Uncertain.exact(value)


def test_float_and_bool_keep_the_float_path() -> None:
    """Given a float or a bool, when it goes into exact, then it is not refused."""
    assert u.Uncertain.exact(float(TWO53 + 1)).nominal == float(TWO53)
    assert u.Uncertain.exact(bool(1)).nominal == 1.0
