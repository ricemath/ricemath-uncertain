"""Text forms and weighted mean through the ctypes layer: replay of the common reference files."""

import json
from pathlib import Path
from typing import Any

import pytest

from pyrmathuncertain import Uncertain
from pyrmathuncertain._errors import UncertainError
from pyrmathuncertain._text import (
    ParseError,
    TextOptions,
    agrees_within,
    format_uncertain,
    parse_uncertain,
    weighted_mean,
    weighted_mean_correlated,
    weighted_mean_scaled,
    weights_of_mean,
)
from pyrmathuncertain._value import Uncertain as CtypesUncertain

_ROOT = Path(__file__).resolve().parents[2] / "tests/fixtures"
_STYLES = ["PlusMinus", "PlusMinusSign", "Parenthesis", "Latex", "Percent"]
_EXPS = ["Auto", "Never", "Always", "Engineering"]


def _f(values: list[Any]) -> list[float]:
    return [float(v) for v in values]


def _close(got: float, want: float, tol: float) -> bool:
    return abs(got - want) <= tol * max(abs(want), 1e-300) or (
        want == 0 and abs(got) <= tol
    )


def test_format_replay() -> None:
    """Given the format reference, when written and read back, then text and numbers match."""
    lines = (_ROOT / "format.json").read_text(encoding="utf-8").splitlines()[1:]
    parsed = 0
    for line in lines:
        case = json.loads(line)
        style = _STYLES.index(case["style"])
        options = TextOptions(
            case["digits"], style, _EXPS.index(case["exponent"]), case["always_sign"]
        )
        assert format_uncertain(case["v"], case["u"], options) == case["text"], line
        if style != 4:
            value, unc = parse_uncertain(case["text"])
            assert (value, unc) == (float(case["rv"]), float(case["ru"])), line
            parsed += 1
    assert len(lines) >= 700
    assert parsed > 500


def test_method_and_invalid_input() -> None:
    """Given a value, when formatted, then the text is right; invalid input raises."""
    x = Uncertain(0.2, 0.01)
    assert x.format() == "0.200+/-0.010"
    assert x.format(TextOptions(1, 2)) == "0.20(1)"
    with pytest.raises(ParseError) as caught:
        parse_uncertain("1.2(3")
    assert caught.value.position == 5
    with pytest.raises(UncertainError):
        format_uncertain(1.0, -1.0)


def test_weighted_mean_replay() -> None:
    """Given the combine reference, when combined, then results match within tolerance."""
    doc = json.loads((_ROOT / "combine.json").read_text(encoding="utf-8"))
    tol = doc["header"]["tolerance_rel"]
    for case in doc["cases"]:
        x = _f(case["x"])
        if case["kind"] == "plain":
            u = _f(case["u"])
            r = weighted_mean(x, u)
            assert _close(
                weighted_mean_scaled(x, u).u_external, float(case["u_scaled"]), tol
            )
            weights = weights_of_mean(u)
            assert all(
                _close(g, w, tol)
                for g, w in zip(weights, _f(case["weights"]), strict=True)
            )
        else:
            r = weighted_mean_correlated(x, _f(case["cov"]))
        for name in ("mean", "u_internal", "chi2", "u_external"):
            assert _close(getattr(r, name), float(case[name]), tol), (
                case["name"],
                name,
            )
        assert r.dof == case["dof"]


def test_mean_errors_and_helpers() -> None:
    """Given bad input, when combined, then an error is raised; helpers work."""
    with pytest.raises(UncertainError):
        weighted_mean([1.0, 2.0], [1.0, 0.0])
    with pytest.raises(UncertainError):
        weighted_mean([1.0, 2.0], [1.0])
    assert agrees_within((1.0, 1.0), (2.0, 1.0), 0.0, 1.0)
    mean, _ = CtypesUncertain.weighted_mean_of(
        [CtypesUncertain(10.0, 1.0), CtypesUncertain(12.0, 2.0)]
    )
    assert abs(mean.nominal - 10.4) < 1e-13
