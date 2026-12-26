"""Replay every oracle case and the Monte Carlo runs against the Rust core bits."""

import json
import os
from pathlib import Path

import pyrmathuncertain as u
import pytest
from replay_support import bits, case_result, evaluate, load_cases


def core_lines() -> list[dict]:
    """Read the core results file named by RICEMATH_UNCERTAIN_CORE, or fail naming it."""
    name = os.environ.get("RICEMATH_UNCERTAIN_CORE")
    assert name, "RICEMATH_UNCERTAIN_CORE is unset: it must name the core results file"
    path = Path(name)
    assert path.is_file(), f"RICEMATH_UNCERTAIN_CORE names a missing file: {path}"
    return [json.loads(line) for line in path.read_text().splitlines() if line.strip()]


def test_every_case_equal_bits() -> None:
    """Given the core results, when each case is replayed, then all bits are equal."""
    lines = [line for line in core_lines() if "mc" not in line]
    cases = load_cases()
    assert len(lines) == len(cases), (
        f"line count {len(lines)} != case count {len(cases)}"
    )
    differences = []
    for line, (file, case) in zip(lines, cases, strict=True):
        assert (line["file"], line["id"]) == (file, case["id"]), f"order: {line['id']}"
        nominal, std_dev, matrix = case_result(case)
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
    # Python's math.exp is not the Rust libm value; the C library's exact(x).exp() is.
    return u.Uncertain.exact(v[0]).exp().nominal


def _sin_times(v: list[float]) -> float:
    # Python's math.sin is not the Rust libm value; the C library's exact(x).sin() is.
    return u.Uncertain.exact(v[0]).sin().nominal * v[1]


def test_monte_carlo_equal_bits() -> None:
    """Given the four mc lines, when repeated, then mean, spread, range and samples are equal."""
    lines = {line["mc"]: line for line in core_lines() if "mc" in line}
    assert set(lines) == {"linear", "exp", "sin_times", "no_samples"}
    linear_inputs = [
        u.Uncertain(2.0, 0.3),
        *u.correlated_values([1.0, -0.5], [[0.04, 0.012], [0.012, 0.09]]),
    ]
    sets = {
        "linear": (linear_inputs, lambda v: 3.0 * v[0] - 2.0 * v[1] + 0.5 * v[2] + 1.0),
        "exp": ([u.Uncertain(1.0, 0.5)], _exp),
        "sin_times": ([u.Uncertain(1.0, 0.2), u.Uncertain(-3.0, 1.5)], _sin_times),
        "no_samples": (
            linear_inputs,
            lambda v: 3.0 * v[0] - 2.0 * v[1] + 0.5 * v[2] + 1.0,
        ),
    }
    for name, line in lines.items():
        inputs, fn = sets[name]
        result = u.monte_carlo(inputs, fn, line["samples"], int(line["seed"]))
        assert result.samples == line["samples"], name
        for field in ("mean", "std_dev", "low", "high"):
            assert bits(getattr(result, field)) == line[field], f"{name}.{field}"


def test_unknown_operation() -> None:
    """Given an unknown operation, when evaluated, then ValueError names it."""
    with pytest.raises(ValueError, match="bogus"):
        evaluate({"op": "bogus", "args": []}, [])
