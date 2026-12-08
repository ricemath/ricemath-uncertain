#!/usr/bin/env python3
"""Generator regression checks: reproducibility, unchanged arithmetic, tolerances.

Run manually with the pinned oracle environment; not part of the Rust-only gate.
"""
import hashlib
import json
import runpy
import sys
import time
from pathlib import Path

import mpmath as mp
from compare_math_routes import measure, tolerances

ROOT = Path(__file__).resolve().parents[2]


def digest(path: str) -> str:
    """Return the sha256 hex digest of a repository file."""
    return hashlib.sha256((ROOT / path).read_bytes()).hexdigest()


def tiny_derivative(function: str, value: mp.mpf) -> mp.mpf:
    """Return the exact derivative of ln, sqrt or cbrt at a tiny positive value."""
    if function == "ln":
        return 1 / value
    if function == "sqrt":
        return 1 / (2 * mp.sqrt(value))
    if function == "cbrt":
        return 1 / (3 * mp.root(value, 3) ** 2)
    raise KeyError(function)


def regenerate(script: str) -> None:
    """Run one generator as __main__, in a fresh namespace, with the fixed date."""
    command = [str(ROOT / "tools/oracle" / script)]
    if script != "gen_cases_math.py":
        command += ["--date", "2026-11-29"]
    saved = sys.argv
    sys.argv = command
    try:
        runpy.run_path(command[0], run_name="__main__")
    finally:
        sys.argv = saved


def main() -> None:
    """Regenerate route X twice and check fixtures, tolerances and derivatives."""
    start = time.monotonic()
    arithmetic = ["tools/oracle/cases_arith.json", "tests/fixtures/arith_x.jsonl",
                  "tests/fixtures/arith_o.jsonl", "tests/fixtures/math_o.jsonl"]
    before = [digest(path) for path in arithmetic]
    paths = ["tools/oracle/cases_math.json", "tests/fixtures/math_x.jsonl",
             "tests/fixtures/math_o.jsonl"]
    expected = [digest(path) for path in paths]
    for _ in range(2):
        for script in ("gen_route_x_math.py",):
            regenerate(script)
        assert [digest(path) for path in paths] == expected
        assert [digest(path) for path in arithmetic] == before
    cases = json.loads((ROOT / paths[0]).read_text())["cases"]
    routes = [[json.loads(line) for line in (ROOT / path).read_text().splitlines()]
              for path in paths[1:]]
    measurements = measure(cases, routes[0][1:], routes[1][1:])
    for route, data in zip(("x", "o"), routes, strict=True):
        assert data[0]["tolerance_rel_by_function"] == tolerances(measurements, route)
    # Regression for tiny-domain differentiation: absolute steps cross zero.
    for case, row in zip(cases, routes[1][1:], strict=False):
        if case["function"] in ("ln", "sqrt", "cbrt") and case["nominals"][0] == 1e-300:
            value = mp.mpf(case["nominals"][0])
            derivative = tiny_derivative(case["function"], value)
            assert mp.almosteq(mp.mpf(row["derivatives"][0]), derivative)
    for case, row in zip(cases, routes[1][1:], strict=False):
        if case["function"] == "gamma" and not case["composed"]:
            value = mp.mpf(case["nominals"][0])
            expected_derivative = mp.gamma(value) * mp.digamma(value)
            error = abs(mp.mpf(row["derivatives"][0]) / expected_derivative - 1)
            assert error <= routes[1][0]["tolerance_rel"]
    elapsed = time.monotonic() - start
    assert elapsed < 60, elapsed
    print("Two identical X regenerations; arithmetic and O unchanged; "
          f"measured tolerances verified ({elapsed:.2f}s).")


if __name__ == "__main__":
    main()
