"""Ratio interval in the ctypes form: oracle rows, absent limits, shared inputs, fractions."""

import math
from fractions import Fraction

import pytest
from pyrmathuncertain import _ctypes as form
from ratio_support import replay


def test_every_oracle_row_replays_in_the_ctypes_form() -> None:
    """Given each oracle row, when replayed, then kind equal and limits agree in tolerance."""
    assert replay(form) > 400


def test_absent_limits_are_none_and_the_kind_is_visible() -> None:
    """Given Outside and Unlimited inputs, then the kind shows and an absent limit is None."""
    outside = form.ratio_interval(10.0, 0.5, 4.0, 2.4, 0.0, 1.96)
    assert outside.kind == "Outside"
    assert outside.low is not None
    assert outside.high is not None
    assert outside.low < 0.0 < outside.high
    unlimited = form.ratio_interval(0.0, 1.0, 0.0, 1.0, 0.0, 1.96)
    assert (unlimited.kind, unlimited.low, unlimited.high) == ("Unlimited", None, None)


def test_edge_inputs() -> None:
    """Given zero uncertainties, b of zero and correlation limits, then the core decides."""
    point = form.ratio_interval(10.0, 0.0, 4.0, 0.0, 0.0, 2.0)
    assert point.kind == "Bounded"
    assert point.low == pytest.approx(2.5)
    assert point.high == pytest.approx(2.5)
    assert form.ratio_interval(10.0, 0.5, 0.0, 1.0, 0.0, 2.0).kind != "Bounded"
    with pytest.raises(form.UncertainError, match="ratio_zero_denominator"):
        form.ratio_interval(10.0, 0.5, 0.0, 0.0, 0.0, 2.0)
    for rho in (-1.0, 1.0):
        assert form.ratio_interval(10.0, 0.5, 4.0, 0.8, rho, 2.0).kind == "Bounded"
    with pytest.raises(form.UncertainError, match="ratio_invalid_correlation"):
        form.ratio_interval(10.0, 0.5, 4.0, 0.8, 1.5, 2.0)


def test_shared_inputs_set_the_correlation() -> None:
    """Given two values that share an input, then the call equals the plain call."""
    x, y = form.Uncertain(10.0, 0.5), form.Uncertain(4.0, 0.8)
    a, b = x + y, y.copy()
    got = form.ratio_interval_of(a, b, 1.96)
    rho = form.correlation(a, b)
    want = form.ratio_interval(a.nominal, a.std_dev, b.nominal, b.std_dev, rho, 1.96)
    assert got.kind == want.kind
    assert got.low == pytest.approx(want.low, rel=1e-9)
    assert got.high == pytest.approx(want.high, rel=1e-9)
    assert abs(rho) > 0.5


def test_a_fraction_is_exact() -> None:
    """Given Fraction(1, 3), when multiplied with a value, then both parts are a third."""
    x = form.Uncertain(9.0, 0.6)
    third = Fraction(1, 3) * x
    assert third.nominal == pytest.approx(3.0, rel=1e-12)
    assert third.std_dev == pytest.approx(0.2, rel=1e-12)
    assert math.isclose((x * Fraction(1, 3)).std_dev, third.std_dev, rel_tol=1e-15)
