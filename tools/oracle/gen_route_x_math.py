#!/usr/bin/env python3
"""Route X: raw uncertainties behavior, including endpoint exceptions."""
import argparse
import json
import math
from datetime import date
from pathlib import Path

import uncertainties as unc
from uncertainties import umath

ROOT = Path(__file__).resolve().parents[2]
VERSION = "3"


def evaluate(node, inputs):
    if "input" in node:
        return inputs[node["input"]]
    if "constant" in node:
        return node["constant"]
    args = [evaluate(arg, inputs) for arg in node["args"]]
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
    if op == "exp2":
        return 2 ** a
    if op == "cbrt":
        # Real root on both signs; zero follows the package power behavior.
        return -((-a) ** (1 / 3)) if a.nominal_value < 0 else a ** (1 / 3)
    if op in ("powi", "powf", "pow"):
        return a ** args[1]
    if op == "log2":
        return umath.log(a, 2)
    if op == "log":
        return umath.log(a, args[1])
    if op == "abs":
        return abs(a)
    name = {"ln": "log", "ln_1p": "log1p", "exp_m1": "expm1"}.get(op, op)
    return getattr(umath, name)(*args)


def encode(value):
    if math.isnan(value):
        return "NaN"
    return str(value)


def rows(cases):
    for case in cases:
        row = {"id": case["id"], "function": case["function"]}
        try:
            inputs = unc.correlated_values(case["nominals"], case["covariance"])
            result = evaluate(case["expression"], inputs)
            independent = [unc.ufloat(x, 1) for x in case["nominals"]]
            partials = evaluate(case["expression"], independent).derivatives
            row.update(x_outcome="values", nominal=encode(result.nominal_value),
                       std_dev=encode(result.std_dev),
                       derivatives=[encode(partials.get(x, 0.0)) for x in independent])
        except (ValueError, ZeroDivisionError, OverflowError) as exc:
            row.update(x_outcome="raises", exception=type(exc).__name__)
        yield row


# The four exceptional-value rules share a row cap; bounded derivative rules do not.
LIMITED_REASONS = frozenset(("tiny_value", "saturated_zero", "overflow_inf",
                             "numerical_derivative_near_pole"))
REASONS = LIMITED_REASONS | {"numerical_derivative", "derivative_cancellation"}
COMPARISON = "abs(O - X) / abs(X) when X != 0; abs(O - X) when X == 0"


def components(row):
    return {"nominal": row["nominal"], "std_dev": row["std_dev"],
            **{f"d{i}": value for i, value in enumerate(row["derivatives"])}}


def skip_reason(case, component, x, o, error, o_d0):
    """Closed, source-explained rules; nominal values are always compared."""
    import mpmath as mp
    if component == "nominal":
        return None
    if component == "std_dev" and abs(o) < mp.mpf("1e-150"):
        return "tiny_value"
    if x == 0 and abs(o) < mp.mpf("1e-15"):
        return "saturated_zero"
    if component == "std_dev" and mp.isinf(x) and mp.isfinite(o) and abs(o) > mp.mpf("1e150"):
        return "overflow_inf"
    if case["function"] == "gamma" and component in ("d0", "std_dev"):
        value = mp.mpf(case["nominals"][0])
        near_pole = value < mp.mpf("1e-6") and abs(value - mp.nint(value)) < mp.mpf("1e-6")
        if near_pole:
            return "numerical_derivative_near_pole"
        if error is not None and error <= mp.mpf("1e-6"):
            return "numerical_derivative"
    if (case["function"] == "tanh" and component in ("d0", "std_dev")
            and error is not None and o_d0 != 0
            and error <= mp.mpf(2) ** -50 / abs(o_d0)):
        return "derivative_cancellation"
    return None


def annotate_skips(cases, answers, references):
    """Annotate fresh X values, rejecting unexplained discrepancies before writing."""
    from collections import Counter

    import mpmath as mp
    from compare_math_routes import relative
    mp.mp.dps = 50
    regular, limited = Counter(), Counter()
    assert len(cases) == len(answers) == len(references)
    for case, x_row, o_row in zip(cases, answers, references):
        assert case["id"] == x_row["id"] == o_row["id"]
        x_row["x_skip"] = {}
        if case.get("undefined_derivative"):
            continue
        function = case["function"]
        regular[function] += 1
        if x_row["x_outcome"] != "values" or o_row["o_outcome"] != "values":
            continue
        expected, reference = components(x_row), components(o_row)
        for component, value in expected.items():
            x, o = mp.mpf(value), mp.mpf(reference[component])
            error = relative(o, x)
            candidate = ((error is not None and error > mp.mpf("1e-10"))
                         or (x == 0 and o != 0)
                         or (not mp.isfinite(x) and mp.isfinite(o)))
            if not candidate:
                continue
            reason = skip_reason(case, component, x, o, error,
                                 mp.mpf(reference["d0"]))
            if reason is None:
                raise SystemExit(f"Unmatched case {case['id']} {component}: X={value}, O={reference[component]}")
            x_row["x_skip"][component] = reason
        if LIMITED_REASONS.intersection(x_row["x_skip"].values()):
            limited[function] += 1
    for function, count in limited.items():
        if count * 10 > regular[function]:
            raise SystemExit(f"Skip row limit exceeded for {function}: {count}/{regular[function]}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", default=date.today().isoformat())
    args = parser.parse_args()
    date.fromisoformat(args.date)
    assert unc.__version__ == "3.2.4"
    cases = json.loads((ROOT / "tools/oracle/cases_math.json").read_text())["cases"]
    answers = list(rows(cases))
    # Comparison computes tolerances from these fresh answers and independent O.
    from compare_math_routes import measure, tolerances
    references = [json.loads(line) for line in
                  (ROOT / "tests/fixtures/math_o.jsonl").read_text().splitlines()][1:]
    annotate_skips(cases, answers, references)
    measurements = measure(cases, answers, references)
    overrides = tolerances(measurements, "x")
    if any(value > 1e-9 for value in overrides.values()):
        raise SystemExit(f"Route X tolerance exceeds 1e-9: {overrides}")
    header = {"generator": "gen_route_x_math.py", "version": VERSION,
              "backend": "uncertainties 3.2.4", "precision": "binary64",
              "date": args.date, "tolerance_rel": 1e-12,
              "comparison": COMPARISON, "tolerance_rel_by_function": overrides}
    with (ROOT / "tests/fixtures/math_x.jsonl").open("w") as stream:
        for row in [header, *answers]:
            stream.write(json.dumps(row, allow_nan=False) + "\n")


if __name__ == "__main__":
    main()
