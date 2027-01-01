"""Given a Python int, when it goes into exact, then it is exact or refused (LIB-NUM-04)."""

import pytest
from pyrmathuncertain import _native_pyo3 as native  # pyright: ignore[reportMissingModuleSource]


def test_two_pow_53_is_exact_and_the_next_int_is_refused() -> None:
    """Given 2**53 and 2**53 + 1, then the first is exact with deviation 0 and the second is refused."""
    x = native.Uncertain.exact(2**53)
    assert (x.nominal, x.std_dev) == (float(2**53), 0.0)
    assert native.Uncertain.exact(-(2**63)).std_dev == 0.0
    for value in (2**53 + 1, -(2**53 + 1), 2**63 - 1, 2**64):
        with pytest.raises(native.UncertainError, match="inexact_integer"):
            native.Uncertain.exact(value)
    assert native.Uncertain.exact(1.5).nominal == 1.5
