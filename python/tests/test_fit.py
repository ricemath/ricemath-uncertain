"""Fits through the ctypes layer: replay of the common reference file and one invalid input."""

import json
from pathlib import Path

import pytest
from pyrmathuncertain import UncertainError
from pyrmathuncertain._fit import fit_line_weighted, fit_line_york, fit_polynomial

_DOC = json.loads((Path(__file__).resolve().parents[2] / "tests/fixtures/fit.json").read_text())


def _close(got: tuple[float, ...], want: list[float], tol: float) -> bool:
    scale = max(abs(v) for v in want)
    return all(abs(g - w) <= tol * scale for g, w in zip(got, want, strict=True))


def test_reference_replay() -> None:
    """Given the reference cases, when fitted, then results match within tolerance."""
    tol = _DOC["header"]["tolerance_rel"]
    seen = 0
    for case in _DOC["cases"]:
        x, y = case["x"], case["y"]
        if case["kind"] == "weighted_line":
            r = fit_line_weighted(x, y, case["sy"])
        elif case["kind"] == "york":
            r = fit_line_york(x, y, case["sx"], case["sy"], case["rho"])
        elif case["kind"] == "polynomial":
            r = fit_polynomial(x, y, case["sy"], case["degree"])
        else:
            continue
        seen += 1
        assert _close(r.params, case["params"], tol), case["name"]
        assert _close(r.cov, case["cov"], tol), case["name"]
        assert r.dof == case["dof"]
        assert abs(r.chi2 - float(case["chi2"])) <= tol * abs(float(case["chi2"]))
    assert seen >= 4


def test_invalid_input() -> None:
    """Given a zero uncertainty, when fitted, then an error is raised."""
    with pytest.raises(UncertainError):
        fit_line_weighted([1.0, 2.0, 3.0], [1.0, 2.0, 3.0], [0.0, 1.0, 1.0])
