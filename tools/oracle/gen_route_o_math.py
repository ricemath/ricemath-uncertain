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

if TYPE_CHECKING:
    from collections.abc import Iterator, Sequence

    from mpmath.ctx_mp_python import _mpf

ROOT = Path(__file__).resolve().parents[2]
VERSION = "3"
ARITHMETIC = {"add": operator.add, "sub": operator.sub,
              "mul": operator.mul, "div": operator.truediv}


RENAMED = {"ln": "log", "ln_1p": "log1p", "exp_m1": "expm1", "abs": "fabs",
           "exp2": "power", "powi": "power", "powf": "power", "pow": "power",
           "log2": "log"}


def evaluate(node: dict, values: Sequence[_mpf]) -> _mpf:
    """Evaluate one expression node with mpmath at the current precision."""
    if "input" in node:
        return values[node["input"]]
    if "constant" in node:
        return mp.mpf(node["constant"])
    args = [evaluate(arg, values) for arg in node["args"]]
    op: str = node["op"]
    if op in ARITHMETIC:
        return ARITHMETIC[op](*args)
    if op == "cbrt":
        return mp.sign(args[0]) * mp.root(abs(args[0]), 3)
    if op == "exp2":
        args = [2, args[0]]
    elif op == "log2":
        args = [args[0], 2]
    return getattr(mp, RENAMED.get(op, op))(*args)


def encode(value: _mpf) -> str:
    """Encode a value as 50 digits, or as NaN, inf or -inf."""
    if mp.isnan(value):
        return "NaN"
    if mp.isinf(value):
        return "inf" if value > 0 else "-inf"
    return str(mp.nstr(value, 50))


def stable_derivative(case: dict, values: tuple[_mpf, ...], index: int) -> _mpf:
    """Compare P and 2P digits; never accept a premature pair of zeros."""
    expression = case["expression"]
    pending, dependent = [expression], False
    while pending and not dependent:
        node = pending.pop()
        dependent = node.get("input") == index if "input" in node else False
        pending.extend(node.get("args", []))
    value = values[index]
    scale = abs(value) or 1
    low = None
    for precision in (100, 200, 400, 800, 1600, 3200, 6400):
        with mp.workdps(precision):
            if not dependent:
                # The expression is constant in this coordinate. Still perform
                # the same precision checks on its exact zero derivative.
                high = mp.diff(lambda _t: mp.mpf(0), 0)
            else:
                high = mp.diff(
                    lambda t: evaluate(expression,
                                       (*values[:index], value + scale * t,
                                        *values[index + 1:])),
                    0, addprec=20) / scale
            if low is None:
                low = high
                continue
            if (low and high and abs(low - high) <= abs(high) * mp.mpf("1e-40")):
                return high
            if precision == 6400 and low == high == 0:
                return high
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
    # The comparator imports evaluate; load it only after this module is initialized.
    from compare_math_routes import measure, tolerances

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
        stream.writelines(json.dumps(row, allow_nan=False) + "\n"
                          for row in (header, *answers))


if __name__ == "__main__":
    main()
