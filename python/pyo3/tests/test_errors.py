"""Given each core error variant, when raised, then its class name catches it (D5.15)."""

from array import array
from collections.abc import Callable

import pytest
from pyrmathuncertain import _native_pyo3 as native  # pyright: ignore[reportMissingModuleSource]

INF = float("inf")


def invalid_std_dev() -> object:
    """Pass a negative standard deviation."""
    return native.Uncertain(1.0, -1.0)


def dimension_mismatch() -> object:
    """Pass two nominal values with a 1 x 1 covariance matrix."""
    return native.correlated_values([1.0, 2.0], [[1.0]])


def non_finite_covariance() -> object:
    """Pass an infinite covariance entry."""
    return native.correlated_values([1.0], [[INF]])


def not_symmetric() -> object:
    """Pass off-diagonal entries that differ."""
    return native.correlated_values([1.0, 2.0], [[1.0, 0.5], [0.1, 1.0]])


def not_positive_semidefinite() -> object:
    """Pass a matrix with eigenvalues 3 and -1."""
    return native.correlated_values([1.0, 2.0], [[1.0, 2.0], [2.0, 1.0]])


def var_id_exhausted() -> object:
    """Raise the class directly: no public call exhausts 2**64 identities in a test."""
    raise native.VarIdExhaustedError


def length_mismatch() -> object:
    """Pass one input column shorter than the others."""
    columns = [array("d", [1.0]), *(array("d", [v, v]) for v in (0.1, 2.0, 0.2))]
    out = [array("d", [0.0, 0.0]), array("d", [0.0, 0.0]), array("i", [0, 0])]
    return native.add_batch(*columns, *out)


def inexact_integer() -> object:
    """Trigger the checked integer conversion error."""
    return native.Uncertain.exact(2**53 + 1)


CASES: dict[str, tuple[Callable[[], object], int | None]] = {
    "InexactIntegerError": (inexact_integer, 33),
    "InvalidStdDevError": (invalid_std_dev, 1),
    "DimensionMismatchError": (dimension_mismatch, 2),
    "NonFiniteCovarianceError": (non_finite_covariance, 3),
    "NotSymmetricError": (not_symmetric, 4),
    "NotPositiveSemidefiniteError": (not_positive_semidefinite, 8),
    "VarIdExhaustedError": (var_id_exhausted, 9),
    "LengthMismatchError": (length_mismatch, None),
}


@pytest.mark.parametrize("name", CASES)
def test_error_caught_by_class_name(name: str) -> None:
    """Given a call that fails, when run, then the class of that name catches it and no other."""
    call, status = CASES[name]
    error_class = getattr(native, name)
    with pytest.raises(error_class) as caught:
        call()
    assert type(caught.value).__name__ == name
    for other in CASES:
        if other != name:
            assert not isinstance(caught.value, getattr(native, other))
    if status is None:
        assert isinstance(caught.value, ValueError)
    else:
        assert isinstance(caught.value, native.UncertainError)
        assert caught.value.status == status


def test_every_core_variant_has_a_case() -> None:
    """Given the module, when its error classes are listed, then each one has a case above."""
    names = {n for n in dir(native) if n.endswith("Error")}
    assert names - {"UncertainError", "NotAnInputError"} == set(CASES)
