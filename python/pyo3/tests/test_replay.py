"""Replay every oracle case and the Monte Carlo runs through the pyo3 package."""

import importlib.util
import json
import math
import os
from array import array
from pathlib import Path

from pyrmathuncertain import _native_pyo3 as native  # pyright: ignore[reportMissingModuleSource]

ROOT = Path(__file__).resolve().parents[3]
_SPEC = importlib.util.spec_from_file_location(
    "replay_support", ROOT / "python" / "tests" / "replay_support.py"
)
assert _SPEC is not None
assert _SPEC.loader is not None
support = importlib.util.module_from_spec(_SPEC)
_SPEC.loader.exec_module(support)


def core_lines() -> list[dict]:
    """Read the core results file named by RICEMATH_UNCERTAIN_CORE, or fail naming it."""
    name = os.environ.get("RICEMATH_UNCERTAIN_CORE")
    assert name, "RICEMATH_UNCERTAIN_CORE is unset: it must name the core results file"
    path = Path(name)
    assert path.is_file(), f"RICEMATH_UNCERTAIN_CORE names a missing file: {path}"
    return [json.loads(line) for line in path.read_text().splitlines() if line.strip()]


def case_lines() -> list[dict]:
    """Return the core result lines of the cases, without the Monte Carlo lines."""
    return [line for line in core_lines() if "mc" not in line]


def test_every_case_equal_bits_pyo3() -> None:
    """Given the core results, when each case is replayed, then all bits are equal."""
    lines = case_lines()
    cases = support.load_cases()
    assert len(lines) == len(cases), (
        f"line count {len(lines)} != case count {len(cases)}"
    )
    differences = []
    for line, (file, case) in zip(lines, cases, strict=True):
        assert (line["file"], line["id"]) == (file, case["id"]), f"order: {line['id']}"
        nominal, std_dev, matrix = support.case_result(case, native)
        for quantity, actual, wanted in (
            ("nominal", nominal, line["nominal"]),
            ("std_dev", std_dev, line["std_dev"]),
            ("matrix", matrix, line["matrix"]),
        ):
            if actual != wanted:
                differences.append(
                    f"{file}, case {case['id']}, {quantity}: {actual} != {wanted}"
                )
    assert not differences, "\n".join(
        [f"{len(differences)} differences", *differences[:10]]
    )


def _exp(v: list[float]) -> float:
    # Python's math.exp is not the Rust libm value; exact(x).exp() of the package is.
    return native.Uncertain.exact(v[0]).exp().nominal


def _sin_times(v: list[float]) -> float:
    # Python's math.sin is not the Rust libm value; exact(x).sin() of the package is.
    return native.Uncertain.exact(v[0]).sin().nominal * v[1]


def _linear(v: list[float]) -> float:
    return 3.0 * v[0] - 2.0 * v[1] + 0.5 * v[2] + 1.0


def test_monte_carlo_equal_bits_pyo3() -> None:
    """Given the four mc lines, when repeated, then mean, spread, range and samples are equal."""
    lines = {line["mc"]: line for line in core_lines() if "mc" in line}
    assert set(lines) == {"linear", "exp", "sin_times", "no_samples"}
    linear_inputs = [
        native.Uncertain(2.0, 0.3),
        *native.correlated_values([1.0, -0.5], [[0.04, 0.012], [0.012, 0.09]]),
    ]
    sets = {
        "linear": (linear_inputs, _linear),
        "exp": ([native.Uncertain(1.0, 0.5)], _exp),
        "sin_times": (
            [native.Uncertain(1.0, 0.2), native.Uncertain(-3.0, 1.5)],
            _sin_times,
        ),
        "no_samples": (linear_inputs, _linear),
    }
    for name, line in lines.items():
        inputs, fn = sets[name]
        result = native.monte_carlo(inputs, fn, line["samples"], int(line["seed"]))
        assert result.samples == line["samples"], name
        for field in ("mean", "std_dev", "low", "high"):
            assert support.bits(getattr(result, field)) == line[field], (
                f"{name}.{field}"
            )


def _two_input_cases() -> list[tuple[dict, dict]]:
    """Select (case, core line) of two-input arithmetic cases."""
    lines = {(line["file"], line["id"]): line for line in case_lines()}
    chosen = []
    for file, case in support.load_cases():
        node = case["expression"]
        covariance = case["covariance"]
        if file != "cases_arith.json" or len(case["nominals"]) != 2:
            continue
        if covariance[0][1] != 0.0 or covariance[1][0] != 0.0:
            continue
        if node.get("op") not in support.ARITHMETIC:
            continue
        if [arg.get("input") for arg in node["args"]] != [0, 1]:
            continue
        chosen.append((case, lines[(file, case["id"])]))
    return chosen


def test_batch_against_cases() -> None:
    """Given two-input arithmetic cases, when run as batch lanes, then the line bits are equal."""
    chosen = _two_input_cases()
    print(f"two-input batch cases: {len(chosen)}")
    assert chosen
    for op in support.ARITHMETIC:
        group = [
            (case, line) for case, line in chosen if case["expression"]["op"] == op
        ]
        if not group:
            continue
        columns = [array("d") for _ in range(4)]
        for case, _line in group:
            nominals = case["nominals"]
            covariance = case["covariance"]
            values = (
                nominals[0],
                math.sqrt(covariance[0][0]),
                nominals[1],
                math.sqrt(covariance[1][1]),
            )
            for column, value in zip(columns, values, strict=True):
                column.append(value)
        out = [
            array("d", [0.0] * len(group)),
            array("d", [0.0] * len(group)),
            array("i", [0] * len(group)),
        ]
        getattr(native, f"{op}_batch")(*columns, *out)
        for k, (case, line) in enumerate(group):
            assert out[2][k] == 0, f"{op} case {case['id']}: status"
            assert support.bits(out[0][k]) == line["nominal"], (
                f"{op} case {case['id']}: nominal"
            )
            assert support.bits(out[1][k]) == line["std_dev"], (
                f"{op} case {case['id']}: std_dev"
            )
