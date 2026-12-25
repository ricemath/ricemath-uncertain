"""Fits through the ctypes layer: replay of the common reference file and one invalid input."""

import json
from pathlib import Path

import pytest
from pyrmathuncertain import UncertainError
from pyrmathuncertain._fit import (
    BayesOptions,
    LineData,
    YorkOptions,
    fit_line_bayes,
    fit_line_bces,
    fit_line_scatter,
    fit_line_scatter_ml,
    fit_line_weighted,
    fit_line_york,
    fit_polynomial,
    line_bayes_work_len,
    line_chi2,
    line_ln_likelihood,
)

_DOC = json.loads(
    (Path(__file__).resolve().parents[2] / "tests/fixtures/fit.json").read_text()
)


def _f(values: list[object]) -> list[float]:
    return [float(v) for v in values]


def _close(got: tuple[float, ...], want: list[float], tol: float) -> bool:
    scale = max(abs(v) for v in want)
    return all(abs(g - w) <= tol * scale for g, w in zip(got, want, strict=True))


def test_reference_replay() -> None:
    """Given the reference cases, when fitted, then results match within tolerance."""
    tol = _DOC["header"]["tolerance_rel"]
    seen = 0
    for case in _DOC["cases"]:
        x, y = _f(case["x"]), _f(case["y"])
        if case["kind"] == "weighted_line":
            r = fit_line_weighted(x, y, _f(case["sy"]))
        elif case["kind"] == "york":
            r = fit_line_york(
                x,
                y,
                _f(case["sx"]),
                _f(case["sy"]),
                options=YorkOptions(rho=_f(case["rho"])),
            )
        elif case["kind"] == "polynomial":
            r = fit_polynomial(x, y, _f(case["sy"]), case["degree"])
        else:
            continue
        seen += 1
        assert _close(r.params, _f(case["params"]), tol), case["name"]
        assert _close(r.cov, _f(case["cov"]), tol), case["name"]
        assert r.dof == case["dof"]
        assert abs(r.chi2 - float(case["chi2"])) <= tol * abs(float(case["chi2"]))
    assert seen >= 4


def test_invalid_input() -> None:
    """Given a zero uncertainty, when fitted, then an error is raised."""
    with pytest.raises(UncertainError):
        fit_line_weighted([1.0, 2.0, 3.0], [1.0, 2.0, 3.0], [0.0, 1.0, 1.0])


_SC = json.loads(
    (
        Path(__file__).resolve().parents[2] / "tests/fixtures/line_scatter.json"
    ).read_text()
)
_BY = json.loads(
    (Path(__file__).resolve().parents[2] / "tests/fixtures/line_bayes.json").read_text()
)


def test_scatter_reference_replay() -> None:
    """Given the scatter reference file, when fitted, then results match within tolerance."""
    tol = _SC["header"]["tolerance_rel"]
    names = {
        "YOnX": "y_on_x",
        "XOnY": "x_on_y",
        "Bisector": "bisector",
        "Orthogonal": "orthogonal",
    }
    for case in _SC["cases"]:
        x, y, sx, sy = (_f(case[k]) for k in ("x", "y", "sx", "sy"))
        rho = None if case["rho"] is None else _f(case["rho"])
        for key, line in names.items():
            r = fit_line_bces(LineData(x, y, sx, sy, rho), line=line)
            assert _close(r.params, _f(case["bces"][key]["params"]), tol)
            assert _close(r.cov, _f(case["bces"][key]["cov"]), tol)
        e = case["eval"]
        ab = [e["a"], e["b"]]
        chi = line_chi2(LineData(x, y, sx, sy, rho), ab, e["eps"])
        assert abs(chi - float(e["chi2"])) <= 1e-12 * abs(float(e["chi2"]))
        ll = line_ln_likelihood(LineData(x, y, sx, sy, rho), ab, e["eps"])
        assert abs(ll - float(e["ln_likelihood"])) <= 1e-12 * abs(
            float(e["ln_likelihood"])
        )
        ml = fit_line_scatter_ml(LineData(x, y, sx, sy, rho))
        assert _close(ml.params, [float(case["ml"]["a"]), float(case["ml"]["b"])], tol)
        fit = fit_line_scatter(LineData(x, y, sx, sy, rho))
        at = fit_line_scatter(LineData(x, y, sx, sy, rho), target_chi2=len(x) - 2)
        assert fit.params == at.params
        assert fit.dof == len(x) - 2


def test_bayes_reference_replay() -> None:
    """Given the first fifty sweeps of the reference file, when sampled, then they agree."""
    c = _BY["chain"]
    opts = BayesOptions(components=3, burn_in=0, samples=50, thin=1, seed=c["seed"])
    r = fit_line_bayes(
        LineData(c["x"], c["y"], c["sx"], c["sy"], c["rho"]),
        upper_limit=c["upper"],
        options=opts,
        keep_chain=True,
    )
    assert r.samples == 50
    assert r.chain is not None
    for i, row in enumerate(c["chain"]):
        for j, w in enumerate(row):
            assert abs(r.chain[3 * i + j] - w) <= _BY["tolerance_chain_rel"] * max(
                abs(w), 1.0
            )
    assert line_bayes_work_len(len(c["x"]), 3) == 4 * len(c["x"]) + 21


def test_scatter_invalid_input() -> None:
    """Given a negative uncertainty or an unknown line, when fitted, then an error is raised."""
    x = [0.0, 1.0, 2.0, 3.0]
    with pytest.raises(UncertainError):
        fit_line_bces(LineData(x, x, [0.1] * 4, [-1.0] * 4))
    with pytest.raises(UncertainError):
        fit_line_scatter(LineData(x, x, [0.1] * 4, [-1.0] * 4))
    with pytest.raises(UncertainError):
        fit_line_bayes(LineData(x, x, [0.1] * 4, [0.1] * 4))
