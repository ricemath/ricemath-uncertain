"""Ratio interval in the compiled form: oracle rows, parity with ctypes, fractions."""

import importlib.util
from fractions import Fraction
from pathlib import Path

import pytest
from pyrmathuncertain import _ctypes as ctypes_form
from pyrmathuncertain import _native_pyo3 as native  # pyright: ignore[reportMissingModuleSource]

ROOT = Path(__file__).resolve().parents[3]
_SPEC = importlib.util.spec_from_file_location(
    "ratio_support", ROOT / "python" / "tests" / "ratio_support.py"
)
assert _SPEC is not None
assert _SPEC.loader is not None
support = importlib.util.module_from_spec(_SPEC)
_SPEC.loader.exec_module(support)


def test_every_oracle_row_replays_in_the_compiled_form() -> None:
    """Given each oracle row, when replayed, then kind equal and limits agree in tolerance."""
    assert support.replay(native) > 400


def test_both_forms_give_equal_kind_and_limits_on_every_row() -> None:
    """Given each oracle row, when run in both forms, then the results are equal."""
    for case in support.load()["cases"]:
        args = [
            float(case[key]) for key in ("a", "u_a", "b", "u_b", "correlation", "k")
        ]
        a, b = native.ratio_interval(*args), ctypes_form.ratio_interval(*args)
        assert (a.kind, a.low, a.high) == (b.kind, b.low, b.high), case["name"]


def test_absent_limit_is_none_and_errors_are_raised() -> None:
    """Given Unlimited input, then None limits; given a zero denominator, then an error."""
    got = native.ratio_interval(0.0, 1.0, 0.0, 1.0, 0.0, 1.96)
    assert (got.kind, got.low, got.high) == ("Unlimited", None, None)
    with pytest.raises(native.UncertainError, match="ratio_zero_denominator"):
        native.ratio_interval(10.0, 0.5, 0.0, 0.0, 0.0, 2.0)


def test_shared_inputs_set_the_correlation() -> None:
    """Given two values that share an input, then the call equals the plain call."""
    x, y = native.Uncertain(10.0, 0.5), native.Uncertain(4.0, 0.8)
    a, b = x + y, y.copy()
    got = native.ratio_interval_of(a, b, 1.96)
    rho = native.correlation(a, b)
    want = native.ratio_interval(a.nominal, a.std_dev, b.nominal, b.std_dev, rho, 1.96)
    assert got.kind == want.kind
    assert got.low == pytest.approx(want.low, rel=1e-9)
    assert got.high == pytest.approx(want.high, rel=1e-9)


def test_fraction_gives_equal_results_in_both_forms() -> None:
    """Given Fraction(1, 3), when multiplied in both forms, then the results are equal."""
    got = Fraction(1, 3) * native.Uncertain(9.0, 0.6)
    want = Fraction(1, 3) * ctypes_form.Uncertain(9.0, 0.6)
    assert got.nominal == pytest.approx(want.nominal, rel=1e-12)
    assert got.std_dev == pytest.approx(want.std_dev, rel=1e-12)
