"""Given the ctypes layer and the pyo3 module, every public name matches in both."""

import inspect
from collections.abc import Callable

import pyrmathuncertain
import pytest
from pyrmathuncertain import _ctypes as ctypes
from pyrmathuncertain import _native_pyo3 as native  # pyright: ignore[reportMissingModuleSource]
from pyrmathuncertain._errors import _ERRORS

PUBLIC = sorted(set(ctypes.__all__) - {"__version__"})
# The text forms and the weighted mean exist in the ctypes layer only; the pages name this.
CTYPES_ONLY = {"format", "weighted_mean_of"}
ERRORS = [name for name in PUBLIC if name.endswith("Error")]


def parameters(obj: Callable[..., object]) -> list[str]:
    """Return the parameter names of a callable, without self and cls."""
    return [p for p in inspect.signature(obj).parameters if p not in {"self", "cls"}]


def test_same_public_names() -> None:
    """When the public names are compared, then each ctypes name exists in the pyo3 module."""
    assert set(ctypes.__all__) <= set(dir(native))
    assert native.__version__ == ctypes.__version__


@pytest.mark.parametrize("name", [n for n in PUBLIC if n not in ERRORS])
def test_same_signature(name: str) -> None:
    """When a function or class is inspected, then both layers take the same parameters."""
    left, right = getattr(ctypes, name), getattr(native, name)
    assert parameters(left) == parameters(right)
    if inspect.isclass(left):
        for member, value in vars(left).items():
            if (
                member.startswith("_")
                or isinstance(value, property)
                or member in CTYPES_ONLY
            ):
                continue
            assert hasattr(right, member), f"{name}.{member}"
            assert parameters(getattr(left, member)) == parameters(
                getattr(right, member)
            ), member


@pytest.mark.parametrize("name", ERRORS)
def test_same_error_classes(name: str) -> None:
    """When an error class is compared, then both derive from UncertainError with one status."""
    left, right = getattr(ctypes, name), getattr(native, name)
    assert issubclass(right, native.UncertainError)
    assert issubclass(left, ctypes.UncertainError)
    statuses = [status for status, cls in _ERRORS.items() if cls is left]
    if name != "UncertainError":
        assert statuses == [right.status]
        assert left(right.status).status_name == right.status_name


def test_package_uses_pyo3() -> None:
    """Given the compiled module is importable, when pyrmathuncertain loads, then it is in use."""
    assert pyrmathuncertain.Uncertain is native.Uncertain
    assert pyrmathuncertain.UncertainError is native.UncertainError
