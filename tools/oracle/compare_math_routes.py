#!/usr/bin/env python3
"""Measure routes and binary64 math against mpmath; no crate calls."""
import json
import math
from pathlib import Path

import mpmath as mp

ROOT = Path(__file__).resolve().parents[2]


def binary64(node, values):
    if "input" in node:
        return values[node["input"]]
    if "constant" in node:
        return node["constant"]
    args = [binary64(arg, values) for arg in node["args"]]
    op = node["op"]
    a = args[0]
    if op == "add":
        return a + args[1]
    if op == "sub":
        return a - args[1]
    if op == "mul":
        return a * args[1]
    if op == "div":
        return a / args[1]
    if op in ("powi", "powf", "pow"):
        return math.pow(*args)
    if op == "abs":
        return abs(a)
    if op == "log2":
        return math.log2(a)
    name = {"ln": "log", "ln_1p": "log1p", "exp_m1": "expm1"}.get(op, op)
    return getattr(math, name)(*args)


def relative(actual, expected):
    actual, expected = mp.mpf(actual), mp.mpf(expected)
    if not (mp.isfinite(actual) and mp.isfinite(expected)):
        return None
    return abs(actual - expected) / (abs(expected) if expected else 1)


def measure(cases, x_rows, o_rows):
    mp.mp.dps = 50
    measurements = {c["function"]: {"nominal": mp.mpf(0), "std_dev": mp.mpf(0),
                                   "derivatives": [mp.mpf(0), mp.mpf(0)],
                                   "math": mp.mpf(0), "paired": 0, "math_cases": 0}
                    for c in cases}
    if x_rows is None:
        x_rows = [{} for _ in cases]
    assert len(cases) == len(x_rows) == len(o_rows)
    for case, x, o in zip(cases, x_rows, o_rows):
        entry = measurements[case["function"]]
        if o["o_outcome"] != "values":
            continue
        if x.get("x_outcome") == "values":
            entry["paired"] += 1
            for field in ("nominal", "std_dev"):
                if field in x.get("x_skip", {}):
                    continue
                error = relative(o[field], x[field])
                if error is not None:
                    entry[field] = max(entry[field], error)
            for i, (a, b) in enumerate(zip(x["derivatives"], o["derivatives"])):
                if f"d{i}" in x.get("x_skip", {}):
                    continue
                error = relative(b, a)
                if error is not None:
                    entry["derivatives"][i] = max(entry["derivatives"][i], error)
        try:
            from gen_route_o_math import evaluate
            node = case["expression"]["args"][0] if case["composed"] else case["expression"]
            value = binary64(node, case["nominals"])
            reference = evaluate(node, tuple(mp.mpf(x) for x in case["nominals"]))
        except (ValueError, OverflowError, ZeroDivisionError):
            continue
        error = relative(value, reference)
        if error is not None:
            entry["math_cases"] += 1
            entry["math"] = max(entry["math"], error)
    return measurements


def tolerances(measurements, route):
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


def table(measurements):
    print("| function | nominal replay | std dev replay | d0 replay | d1 replay | math/O | paired | math cases |")
    print("|---|---:|---:|---:|---:|---:|---:|---:|")
    for function, entry in measurements.items():
        numbers = [entry["nominal"], entry["std_dev"], *entry["derivatives"], entry["math"]]
        print("| " + function + " | " + " | ".join(f"{float(x):.9e}" for x in numbers)
              + f" | {entry['paired']} | {entry['math_cases']} |")
    for route in ("x", "o"):
        print(f"Route {route.upper()} overrides: " + json.dumps(tolerances(measurements, route), sort_keys=True))


def main():
    cases = json.loads((ROOT / "tools/oracle/cases_math.json").read_text())["cases"]
    routes = [[json.loads(line) for line in (ROOT / f"tests/fixtures/math_{r}.jsonl").read_text().splitlines()]
              for r in ("x", "o")]
    for rows in routes:
        assert [row["id"] for row in rows[1:]] == [case["id"] for case in cases]
    table(measure(cases, routes[0][1:], routes[1][1:]))


if __name__ == "__main__":
    main()
