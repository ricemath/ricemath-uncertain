#!/usr/bin/env python3
"""Route O: 50-digit real functions, differentiation and covariance form.

No route X evaluation is imported. Singular endpoints have no finite derivative;
nonfinite real nominals are recorded as outcomes, not fabricated oracle values.
"""
import argparse
import json
import operator
from datetime import date
from pathlib import Path

import mpmath as mp

ROOT = Path(__file__).resolve().parents[2]
VERSION = "3"
ARITHMETIC = {"add": operator.add, "sub": operator.sub,
              "mul": operator.mul, "div": operator.truediv}


def evaluate(node, values):
    if "input" in node:
        return values[node["input"]]
    if "constant" in node:
        return mp.mpf(node["constant"])
    args = [evaluate(arg, values) for arg in node["args"]]
    op: str = node["op"]
    a = args[0]
    if op in ARITHMETIC:
        return ARITHMETIC[op](*args)
    if op == "exp2":
        return mp.power(2, a)
    if op == "cbrt":
        return mp.sign(a) * mp.root(abs(a), 3)
    if op in ("powi", "powf", "pow"):
        return mp.power(*args)
    if op == "log2":
        return mp.log(a, 2)
    name = {"ln": "log", "ln_1p": "log1p", "exp_m1": "expm1", "abs": "fabs"}.get(op, op)
    return getattr(mp, name)(*args)


def encode(value):
    if mp.isnan(value):
        return "NaN"
    if mp.isinf(value):
        return "inf" if value > 0 else "-inf"
    return mp.nstr(value, 50)


def stable_derivative(case, values, index):
    """Compare P and 2P digits; never accept a premature pair of zeros."""
    def depends(node):
        return node.get("input") == index if "input" in node else any(
            depends(arg) for arg in node.get("args", []))

    dependent = depends(case["expression"])

    def at_precision(precision):
        with mp.workdps(precision):
            if not dependent:
                # The expression is constant in this coordinate. Still perform
                # the same precision checks on its exact zero derivative.
                return mp.diff(lambda t: mp.mpf(0), 0)
            value = values[index]
            scale = abs(value) or 1
            return mp.diff(
                lambda t: evaluate(case["expression"],
                                   values[:index] + (value + scale * t,)
                                   + values[index + 1:]),
                0, addprec=20) / scale

    precision = 100
    low = at_precision(precision)
    while precision <= 3200:
        high = at_precision(2 * precision)
        with mp.workdps(2 * precision):
            if (low and high and abs(low - high) <= abs(high) * mp.mpf("1e-40")):
                return high
            if precision == 3200 and low == high == 0:
                return high
        precision *= 2
        low = high
    raise SystemExit(f"unstable derivative: case {case['id']} d{index} at P=3200")


def rows(cases):
    assert mp.__version__ == "1.3.0"
    with mp.workdps(50):
        yield from evaluated_rows(cases)


def evaluated_rows(cases):
    """Evaluate rows within the precision context established by rows."""
    for case in cases:
        values = tuple(mp.mpf(x) for x in case["nominals"])
        row = {"id": case["id"], "function": case["function"]}
        try:
            nominal = evaluate(case["expression"], values)
        except (ValueError, ZeroDivisionError) as exc:
            if not case.get("undefined_derivative"):
                raise
            row.update(o_outcome="raises", exception=type(exc).__name__)
            yield row
            continue
        if not mp.isfinite(nominal):
            row.update(o_outcome="nonfinite_nominal", nominal=encode(nominal))
        elif case.get("undefined_derivative"):
            # Differentiate only on the open differentiable domain. A symmetric
            # finite-difference at a cusp would invent a derivative (e.g. abs(0)).
            row.update(o_outcome="undefined_derivative", nominal=encode(nominal))
        else:
            derivatives = [stable_derivative(case, values, i)
                           for i in range(len(values))]
            variance = mp.fsum(derivatives[i] * mp.mpf(cov) * derivatives[j]
                               for i, line in enumerate(case["covariance"])
                               for j, cov in enumerate(line))
            row.update(o_outcome="values", nominal=encode(nominal),
                       std_dev=encode(mp.sqrt(variance)),
                       derivatives=[encode(x) for x in derivatives])
        yield row


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", default=date.today().isoformat())
    args = parser.parse_args()
    date.fromisoformat(args.date)
    cases = json.loads((ROOT / "tools/oracle/cases_math.json").read_text())["cases"]
    answers = list(rows(cases))
    # Only the math-vs-mpmath measurement is needed for the O tolerance.
    from compare_math_routes import measure, tolerances
    measurements = measure(cases, None, answers)
    header = {"generator": "gen_route_o_math.py", "version": VERSION,
              "backend": "mpmath 1.3.0", "precision": "50 decimal digits",
              "date": args.date, "tolerance_rel": 1e-13,
              "tolerance_rel_by_function": tolerances(measurements, "o")}
    with (ROOT / "tests/fixtures/math_o.jsonl").open("w") as stream:
        for row in (header, *answers):
            stream.write(json.dumps(row, allow_nan=False) + "\n")


if __name__ == "__main__":
    main()
