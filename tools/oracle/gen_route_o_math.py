#!/usr/bin/env python3
"""Route O: 50-digit real functions, differentiation and covariance form.

No route X evaluation is imported. Singular endpoints have no finite derivative;
nonfinite real nominals are recorded as outcomes, not fabricated oracle values.
"""
from __future__ import annotations

import argparse
import json
import operator
from datetime import date, datetime
from pathlib import Path
from typing import TYPE_CHECKING

import mpmath as mp
from compare_math_routes import measure, tolerances

if TYPE_CHECKING:
    from collections.abc import Iterator, Sequence

ROOT = Path(__file__).resolve().parents[2]
VERSION = "3"
ARITHMETIC = {"add": operator.add, "sub": operator.sub,
              "mul": operator.mul, "div": operator.truediv}


def _exp2(a: mp.mpf, *_rest: mp.mpf) -> mp.mpf:
    return mp.power(2, a)


def _cbrt(a: mp.mpf, *_rest: mp.mpf) -> mp.mpf:
    return mp.sign(a) * mp.root(abs(a), 3)


def _log2(a: mp.mpf, *_rest: mp.mpf) -> mp.mpf:
    return mp.log(a, 2)


SPECIAL = {"exp2": _exp2, "cbrt": _cbrt, "powi": mp.power, "powf": mp.power,
           "pow": mp.power, "log2": _log2}
RENAMED = {"ln": "log", "ln_1p": "log1p", "exp_m1": "expm1", "abs": "fabs"}


def evaluate(node: dict, values: Sequence[mp.mpf]) -> mp.mpf:
    """Evaluate one expression node with mpmath at the current precision."""
    if "input" in node:
        return values[node["input"]]
    if "constant" in node:
        return mp.mpf(node["constant"])
    args = [evaluate(arg, values) for arg in node["args"]]
    op: str = node["op"]
    if op in ARITHMETIC:
        return ARITHMETIC[op](*args)
    if op in SPECIAL:
        return SPECIAL[op](*args)
    return getattr(mp, RENAMED.get(op, op))(*args)


def encode(value: mp.mpf) -> str:
    """Encode a value as 50 digits, or as NaN, inf or -inf."""
    if mp.isnan(value):
        return "NaN"
    if mp.isinf(value):
        return "inf" if value > 0 else "-inf"
    return mp.nstr(value, 50)


def stable_derivative(case: dict, values: tuple[mp.mpf, ...], index: int) -> mp.mpf:
    """Compare P and 2P digits; never accept a premature pair of zeros."""
    def depends(node: dict) -> bool:
        return node.get("input") == index if "input" in node else any(
            depends(arg) for arg in node.get("args", []))

    dependent = depends(case["expression"])

    def at_precision(precision: int) -> mp.mpf:
        with mp.workdps(precision):
            if not dependent:
                # The expression is constant in this coordinate. Still perform
                # the same precision checks on its exact zero derivative.
                return mp.diff(lambda _t: mp.mpf(0), 0)
            value = values[index]
            scale = abs(value) or 1
            return mp.diff(
                lambda t: evaluate(case["expression"],
                                   (*values[:index], value + scale * t,
                                    *values[index + 1:])),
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
    message = f"unstable derivative: case {case['id']} d{index} at P=3200"
    raise SystemExit(message)


def rows(cases: list[dict]) -> Iterator[dict]:
    """Yield one route O row per case, evaluated at 50 digits."""
    assert mp.__version__ == "1.3.0"
    with mp.workdps(50):
        yield from evaluated_rows(cases)


def evaluated_rows(cases: list[dict]) -> Iterator[dict]:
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


def main() -> None:
    """Write tests/fixtures/math_o.jsonl from tools/oracle/cases_math.json."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", default=datetime.now().astimezone().date().isoformat())
    args = parser.parse_args()
    date.fromisoformat(args.date)
    cases = json.loads((ROOT / "tools/oracle/cases_math.json").read_text())["cases"]
    answers = list(rows(cases))
    # Only the math-vs-mpmath measurement is needed for the O tolerance.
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
