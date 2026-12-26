"""Interop with uncertainties and pint through stand-in classes; format letters; notebook text."""

from typing import Any

import pytest
from pyrmathuncertain import _value, interop

CtypesUncertain: Any = _value.Uncertain


class FakeUfloat:
    """Stand-in with the names of a ufloat."""

    def __init__(self, nominal_value: float, std_dev: float) -> None:
        """Keep the two values."""
        self.nominal_value = nominal_value
        self.std_dev = std_dev


class FakeQuantity:
    """Stand-in with the names of a pint quantity."""

    def __init__(self, magnitude: object, units: object) -> None:
        """Keep the two values."""
        self.magnitude = magnitude
        self.units = units


def _missing(name: str) -> bool:
    try:
        __import__(name)
    except ImportError:
        return True
    return False


def test_from_ufloat() -> None:
    """Check from ufloat."""
    v = interop.from_ufloat(FakeUfloat(1.5, 0.25))
    assert (v.nominal, v.std_dev) == (1.5, 0.25)


@pytest.mark.skipif(not _missing("uncertainties"), reason="uncertainties is installed")
def test_to_ufloat_without_package() -> None:
    """Check to ufloat without package."""
    with pytest.raises(
        ImportError, match="install the package uncertainties to use to_ufloat"
    ):
        interop.to_ufloat(CtypesUncertain(1.0, 0.1))


def test_to_ufloat_real() -> None:
    """Check to ufloat real."""
    uncertainties = pytest.importorskip("uncertainties")
    u: Any = interop.to_ufloat(CtypesUncertain(1.0, 0.1))
    assert (u.nominal_value, u.std_dev) == (1.0, 0.1)
    assert uncertainties is not None


def test_from_ufloats_independent_without_package() -> None:
    """Check from ufloats independent without package."""
    if not _missing("uncertainties"):
        pytest.skip("uncertainties is installed")
    a, b = interop.from_ufloats([FakeUfloat(1.0, 0.1), FakeUfloat(2.0, 0.2)])
    assert (a.nominal, b.std_dev) == (1.0, 0.2)
    assert a.correlation(b) == 0.0


def test_ufloats_roundtrip_real() -> None:
    """Check ufloats roundtrip real."""
    uncertainties = pytest.importorskip("uncertainties")
    x = uncertainties.ufloat(1.0, 0.1)
    y = x + uncertainties.ufloat(2.0, 0.2)
    a, b = interop.from_ufloats([x, y])
    assert abs(a.correlation(b) - 0.1 / (0.1**2 + 0.2**2) ** 0.5) < 1e-12
    back = interop.to_ufloats([a, b])
    assert abs(back[1].std_dev - y.std_dev) < 1e-12


def test_to_ufloats_without_package() -> None:
    """Check to ufloats without package."""
    if not _missing("uncertainties"):
        pytest.skip("uncertainties is installed")
    with pytest.raises(ImportError, match="uncertainties"):
        interop.to_ufloats([CtypesUncertain(1.0, 0.1)])


def test_from_quantity_float_and_ufloat() -> None:
    """Check from quantity float and ufloat."""
    assert interop.from_quantity(FakeQuantity(2.5, "meter")) == (2.5, "meter")
    v: Any
    v, units = interop.from_quantity(FakeQuantity(FakeUfloat(2.0, 0.5), "second"))
    assert (v.nominal, v.std_dev, units) == (2.0, 0.5, "second")


def test_arrays() -> None:
    """Check arrays."""
    np = pytest.importorskip("numpy")
    values = interop.from_arrays(np.array([1.0, 2.0]), np.array([0.1, 0.2]))
    n, s = interop.to_arrays(values)
    assert list(n) == [1.0, 2.0]
    assert list(s) == [0.1, 0.2]
    with pytest.raises(ValueError, match="same length"):
        interop.from_arrays(np.array([1.0]), np.array([0.1, 0.2]))


def test_arrays_without_numpy() -> None:
    """Check arrays without numpy."""
    if not _missing("numpy"):
        pytest.skip("numpy is installed")
    with pytest.raises(ImportError):
        interop.to_arrays([])


@pytest.mark.parametrize(
    ("spec", "want"),
    [(".1u", "0.20+/-0.01"), (".1uS", "0.20(1)"), (".2u", "0.200+/-0.010")],
)
def test_format_letters(spec: str, want: str) -> None:
    """Check format letters."""
    assert format(CtypesUncertain(0.2, 0.01), spec) == want


def test_format_other_letters_and_errors() -> None:
    """Check format other letters and errors."""
    v = CtypesUncertain(0.2, 0.01)
    assert "\\pm" in format(v, ".1uL") or "pm" in format(v, ".1uL")
    assert "±" in format(v, ".1uP")
    assert "e" in format(v, ".1ue")
    assert format(v, "") == repr(v)
    for bad in ("x", ".4u", "SL", "SS"):
        with pytest.raises(ValueError, match="format text"):
            format(v, bad)


def test_notebook_text() -> None:
    """Check notebook text."""
    v = CtypesUncertain(0.2, 0.01)
    latex = v._repr_latex_()
    assert latex.startswith("$")
    assert latex.endswith("$")
    assert "±" in v._repr_html_()
    assert str(v) == repr(v)
