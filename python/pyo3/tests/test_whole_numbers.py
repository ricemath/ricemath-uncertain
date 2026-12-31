"""The compiled exact constructor checks Python integers before conversion."""

import pyrmathuncertain as u
import pytest


@pytest.mark.parametrize("value", [2**53 + 1, -(2**53 + 1), 2**63 - 1, 2**100 + 1, 2**1024])
def test_inexact_integer(value: int) -> None:
    """Given an inexact integer, the compiled binding preserves the error kind."""
    with pytest.raises(u.InexactIntegerError) as caught:
        u.Uncertain.exact(value)
    assert caught.value.status == 33
    assert caught.value.status_name == "inexact_integer"
    assert str(value) in str(caught.value)


@pytest.mark.parametrize("value", [-(2**31), 2**31 - 1, 2**53, 2**53 + 2, -(2**63), 2**100])
def test_exact_integer(value: int) -> None:
    """Given an exact integer, the compiled binding retains it with zero spread."""
    result = u.Uncertain.exact(value)
    assert result.nominal == value
    assert result.std_dev == 0
