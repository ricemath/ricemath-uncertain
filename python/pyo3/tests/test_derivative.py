"""Check Uncertain.derivative and the ** operator of the pyo3 package."""

import importlib.util
import json
import math
from pathlib import Path

import pytest
from pyrmathuncertain import _native_pyo3 as native  # pyright: ignore[reportMissingModuleSource]

ROOT = Path(__file__).resolve().parents[3]
_SPEC = importlib.util.spec_from_file_location(
    "replay_support", ROOT / "python" / "tests" / "replay_support.py"
)
assert _SPEC is not None
assert _SPEC.loader is not None
support = importlib.util.module_from_spec(_SPEC)
_SPEC.loader.exec_module(support)


def _same(actual: float, wanted: float, tolerance: float) -> bool:
    if math.isnan(wanted) or math.isinf(wanted):
        return math.isnan(actual) if math.isnan(wanted) else actual == wanted
    gap = abs(actual - wanted)
    return gap <= tolerance * abs(wanted) or gap <= 1e-300


def test_derivative_against_route_o() -> None:
    """Given diagonal cases, when derivative is taken per input, then it matches route O."""
    routes = {}
    for name, stem in (("cases_arith.json", "arith"), ("cases_math.json", "math")):
        lines = (
            (ROOT / "tests" / "fixtures" / f"{stem}_o.jsonl").read_text().splitlines()
        )
        header = json.loads(lines[0])
        routes[name] = (
            header["tolerance_rel"],
            {row["id"]: row for row in map(json.loads, lines[1:]) if "id" in row},
        )
    checked = 0
    for file, case in support.load_cases():
        cov = case["covariance"]
        size = len(case["nominals"])
        if any(cov[i][j] != 0.0 for i in range(size) for j in range(size) if i != j):
            continue
        tolerance, rows = routes[file]
        wanted = rows[case["id"]].get("derivatives")
        if wanted is None:
            continue
        inputs = native.correlated_values(case["nominals"], cov)
        result = support.evaluate(case["expression"], inputs, native)
        for k, value in enumerate(inputs):
            try:
                actual = result.derivative(value)
            except native.NotAnInputError:
                assert cov[k][k] == 0.0, f"{file} case {case['id']} input {k}"
                continue
            assert _same(actual, float(wanted[k]), tolerance), (
                f"{file} case {case['id']} input {k}: {actual} != {wanted[k]}"
            )
            checked += 1
    assert checked > 100


def test_derivative_basics() -> None:
    """Given inputs, when derivative is taken, then exact values and errors follow."""
    x = native.Uncertain(2.0, 0.5)
    y = native.Uncertain(1.0, 0.1)
    assert x.derivative(input_=x) == 1.0
    assert x.derivative(2.0 * x) == 0.5
    assert (3.0 * x).derivative(x) == 3.0
    assert y.derivative(x) == 0.0
    for bad in ((x + y), 0.0 * x, native.Uncertain.exact(1.0)):
        with pytest.raises(native.NotAnInputError):
            x.derivative(bad)
    assert issubclass(native.NotAnInputError, native.UncertainError)


def _bits(value: native.Uncertain) -> tuple[str, str]:
    return support.bits(value.nominal), support.bits(value.std_dev)


def test_pow_operator() -> None:
    """Given operands, when ** is used, then it equals the named method bit for bit."""
    x = native.Uncertain(2.0, 0.5)
    y = native.Uncertain(1.5, 0.1)
    assert _bits(x**3) == _bits(x.powi(3))
    assert _bits(x.__pow__(3, None)) == _bits(x.powi(3))
    assert _bits(y.__rpow__(2, None)) == _bits(native.Uncertain.exact(2.0).pow(y))
    assert _bits(x**-2) == _bits(x.powi(-2))
    assert _bits(x**2.5) == _bits(x.powf(2.5))
    assert _bits(x ** (2**40)) == _bits(x.powf(float(2**40)))
    assert _bits(x**y) == _bits(x.pow(y))
    assert _bits(2.0**y) == _bits(native.Uncertain.exact(2.0).pow(y))
    assert _bits(2**y) == _bits(native.Uncertain.exact(2.0).pow(y))
    with pytest.raises(TypeError):
        x.__rpow__(2, 5)  # pyright: ignore[reportCallIssue, reportArgumentType]
    with pytest.raises(TypeError):
        x.__pow__(2, 5)  # pyright: ignore[reportCallIssue, reportArgumentType]
    with pytest.raises(TypeError):
        _ = x ** "a"  # type: ignore[operator]  # pyright: ignore[reportOperatorIssue]
    with pytest.raises(TypeError):
        _ = "a" ** x  # type: ignore[operator]  # pyright: ignore[reportOperatorIssue]
    assert x.__pow__("a") is NotImplemented
    assert x.__rpow__("a") is NotImplemented
