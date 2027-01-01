"""Measure routes and binary64 math against mpmath; no crate calls."""

from __future__ import annotations

import json
import math
import operator
from pathlib import Path
from typing import Any

import mpmath as mp
from route_o_math_eval import evaluate

Num = Any  # an mpmath mpf value (mp.mpf is an instance factory, not a type)

ROOT = Path(__file__).resolve().parents[2]
BINARY = {"add": operator.add, "sub": operator.sub, "mul": operator.mul, "div": operator.truediv}
POWERS = ("powi", "powf", "pow")
NAMES = {"ln": "log", "ln_1p": "log1p", "exp_m1": "expm1"}


def unary64(op: str, args: list[float]) -> float:
    """Apply the Python math function of a one-argument (or named) operation."""
    if op == "abs":
        return abs(args[0])
    if op == "log2":
        return math.log2(args[0])
    return getattr(math, NAMES.get(op, op))(*args)


def binary64(node: dict, values: list[float]) -> float:
    """Evaluate an expression node in binary64 with the Python math module."""
    if "input" in node:
        return values[node["input"]]
    if "constant" in node:
        return node["constant"]
    args = [binary64(arg, values) for arg in node["args"]]
    op = node["op"]
    if op in BINARY:
        return BINARY[op](args[0], args[1])
    if op in POWERS:
        return math.pow(*args)
    return unary64(op, args)


def relative(actual: float | Num, expected: float | Num) -> Num | None:
    """Return the relative error of actual against expected, or None when not finite."""
    got, want = mp.mpf(actual), mp.mpf(expected)
    if not (mp.isfinite(got) and mp.isfinite(want)):
        return None
    return abs(got - want) / (abs(want) if want else 1)


def pair_routes(entry: dict, x: dict, o: dict) -> None:
    """Add the route X against route O errors of one case to its entry."""
    entry["paired"] += 1
    for field in ("nominal", "std_dev"):
        if field in x.get("x_skip", {}):
            continue
        error = relative(o[field], x[field])
        if error is not None:
            entry[field] = max(entry[field], error)
    for i, (a, b) in enumerate(zip(x["derivatives"], o["derivatives"], strict=False)):
        if f"d{i}" in x.get("x_skip", {}):
            continue
        error = relative(b, a)
        if error is not None:
            entry["derivatives"][i] = max(entry["derivatives"][i], error)


def math_error(case: dict) -> Num | None:
    """Return the relative error of the binary64 nominal of a case, or None."""
    try:
        node = case["expression"]["args"][0] if case["composed"] else case["expression"]
        value = binary64(node, case["nominals"])
        reference = evaluate(node, tuple(mp.mpf(x) for x in case["nominals"]))
    except (ValueError, OverflowError, ZeroDivisionError):
        return None
    return relative(value, reference)


def measure(cases: list[dict], x_rows: list[dict] | None, o_rows: list[dict]) -> dict:
    """Measure the largest errors per function over all cases."""
    mp.mp.dps = 50
    measurements = {
        c["function"]: {
            "nominal": mp.mpf(0),
            "std_dev": mp.mpf(0),
            "derivatives": [mp.mpf(0), mp.mpf(0)],
            "math": mp.mpf(0),
            "paired": 0,
            "math_cases": 0,
        }
        for c in cases
    }
    if x_rows is None:
        x_rows = [{} for _ in cases]
    assert len(cases) == len(x_rows) == len(o_rows)
    for case, x, o in zip(cases, x_rows, o_rows, strict=True):
        entry = measurements[case["function"]]
        if o["o_outcome"] != "values":
            continue
        if x.get("x_outcome") == "values":
            pair_routes(entry, x, o)
        error = math_error(case)
        if error is not None:
            entry["math_cases"] += 1
            entry["math"] = max(entry["math"], error)
    return measurements


def tolerances(measurements: dict, route: str) -> dict:
    """Return the header tolerance overrides of a route."""
    result = {}
    for function, entry in measurements.items():
        if route == "x":
            error = max(entry["nominal"], entry["std_dev"], *entry["derivatives"])
            # Header overrides only when the measured rule exceeds the default.
            if error > mp.mpf("1e-13"):
                result[function] = float(10 * error)
        elif entry["math"] > mp.mpf("1.25e-14"):
            result[function] = float(8 * entry["math"])
    return result


def table(measurements: dict) -> None:
    """Print the measurements as a Markdown table, then the overrides."""
    print(
        "| function | nominal replay | std dev replay | d0 replay | d1 replay | math/O | paired"
        " | math cases |"
    )
    print("|---|---:|---:|---:|---:|---:|---:|---:|")
    for function, entry in measurements.items():
        numbers = [entry["nominal"], entry["std_dev"], *entry["derivatives"], entry["math"]]
        print(
            "| "
            + function
            + " | "
            + " | ".join(f"{float(x):.9e}" for x in numbers)
            + f" | {entry['paired']} | {entry['math_cases']} |"
        )
    for route in ("x", "o"):
        overrides = json.dumps(tolerances(measurements, route), sort_keys=True)
        print(f"Route {route.upper()} overrides: " + overrides)


def reference_value(name: str, *args: float) -> Num:
    """Return the mpmath result of one operation at 50 digits for the random check."""
    with mp.workdps(50):
        nodes = [{"input": index} for index in range(len(args))]
        if name in ("log", "powi", "powf"):
            nodes = [nodes[0], {"constant": args[1]}]
        if name == "neg":
            return -mp.mpf(args[0])
        return evaluate({"op": name, "args": nodes}, [mp.mpf(a) for a in args])


def main() -> None:
    """Load the cases and both route fixtures, then print the table."""
    cases = json.loads((ROOT / "tools/oracle/cases_math.json").read_text())["cases"]
    routes = [
        [
            json.loads(line)
            for line in (ROOT / f"tests/fixtures/math_{r}.jsonl").read_text().splitlines()
        ]
        for r in ("x", "o")
    ]
    for rows in routes:
        assert [row["id"] for row in rows[1:]] == [case["id"] for case in cases]
    table(measure(cases, routes[0][1:], routes[1][1:]))


if __name__ == "__main__":
    main()
