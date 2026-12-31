"""The compiled exact constructor checks Python integers before conversion."""

from pathlib import Path
from runpy import run_path

import pyrmathuncertain as u
import pytest

# Reuse the shared assertions and parameterization with the active compiled package.
test_exact_integer = run_path(
    str(Path(__file__).resolve().parents[2] / "tests" / "test_whole_numbers.py")
)["test_exact_integer"]


@pytest.mark.parametrize("value", [2**53 + 1, -(2**53 + 1), 2**63 - 1, 2**100 + 1, 2**1024])
def test_inexact_integer(value: int) -> None:
    """Given an inexact integer, the compiled binding preserves the error kind."""
    with pytest.raises(u.InexactIntegerError) as caught:
        u.Uncertain.exact(value)
    assert caught.value.status == 33
    assert caught.value.status_name == "inexact_integer"
    assert str(value) in str(caught.value)
