#!/usr/bin/env python3
"""SVERIF fresh oracle points: inputs not in tests/fixtures/, route O and route X values.

Route O is tools/oracle/gen_route_o_math.py (imported, not changed). Route X is the
upstream package `uncertainties` from --upstream-src (a directory that holds it).
Each input is an f32 number (so f32 and f64 runs see the same input) and is checked
against every fixture input after rounding to f32 and to f64.
"""
import argparse
import json
import random
import struct
import sys
from datetime import date
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools/oracle"))
import gen_cases_math  # noqa: E402  (function list of the crate's oracle)
import gen_route_o_math  # noqa: E402
import mpmath  # noqa: E402

SEED = 20261208
# name: (interior low, interior high, range ends, regime changes)
DOMAINS = {
    "exp": (-20, 20, [-700, 88], [0]), "exp2": (-30, 30, [-1000, 127], [0]),
    "exp_m1": (-20, 20, [-700, 88], [0]), "ln": (0.01, 100, [1e-30], [1]),
    "ln_1p": (-0.5, 50, [-0.99], [0]), "log10": (0.01, 100, [1e-30], [1]),
    "log2": (0.01, 100, [1e-30], [1]), "log": (0.01, 100, [1e-30], [1]),
    "sqrt": (0.01, 100, [1e-30, 1e30], []), "cbrt": (-100, 100, [1e30], [0]),
    "powi": (-10, 10, [1e8], [0]), "powf": (0.01, 50, [1e-20], [1]),
    "pow": (0.01, 50, [1e-20], [1]), "sin": (-6, 6, [1e5], [3.14159265]),
    "cos": (-6, 6, [1e5], [1.57079633]), "tan": (-1.5, 1.5, [1.5707], [0]),
    "asin": (-0.9, 0.9, [-0.999, 0.999], [0]), "acos": (-0.9, 0.9, [-0.999, 0.999], [0]),
    "atan": (-50, 50, [1e20], [1]), "atan2": (-50, 50, [1e10], [0]),
    "sinh": (-20, 20, [-88, 88], [0]), "cosh": (-20, 20, [-88, 88], [0]),
    "tanh": (-5, 5, [-19, 19], [0]), "asinh": (-50, 50, [1e20], [0]),
    "acosh": (1.5, 50, [1.001, 1e20], []), "atanh": (-0.9, 0.9, [-0.999, 0.999], [0]),
    "hypot": (-50, 50, [1e-20, 1e20], [0]), "abs": (-50, 50, [1e20], [0]),
    "erf": (-3, 3, [-5.5, 5.5], [0]), "erfc": (-3, 3, [-5.5, 9], [0]),
    "gamma": (0.1, 30, [34], [1.4616]),
}
ARITH = ["add", "sub", "mul", "div", "neg"]
SECOND = {"log": 3.0, "powi": 3, "powf": 2.5}  # fixed second argument (constant)


def f32(v):
    try:
        return struct.unpack("f", struct.pack("f", v))[0]
    except OverflowError:
        return float("inf") if v > 0 else float("-inf")


def fixture_inputs():
    seen = set()
    for name in ("cases_math.json", "cases_arith.json"):
        for case in json.loads((ROOT / "tools/oracle" / name).read_text())["cases"]:
            for v in case["nominals"]:
                seen.update((float(v), f32(float(v))))
    return seen


def points(name, rng, seen):
    low, high, ends, regimes = DOMAINS.get(name, (-50, 50, [], []))
    raw = [rng.uniform(low, high), rng.uniform(low, high)]
    raw += [e * (1 - 2 ** -12) if e > 0 else e * (1 - 2 ** -12) for e in ends]
    for r in regimes:
        step = max(abs(r), 1) * 2 ** -14
        raw += [r - step, r + step]
    out = []
    for v in raw[:6]:
        v = f32(v)
        while v in seen or f32(v) in seen or v in out:
            v = f32(v * (1 + 2 ** -20) + 2 ** -30)
        out.append(v)
    return out


def case_for(op, x, y, sigma):
    inputs = [{"input": 0}]
    nominals, cov = [x], [[sigma * sigma]]
    if op == "neg":
        return nominals, cov, {"op": "sub", "args": [{"constant": 0}, inputs[0]]}
    if op in SECOND:
        return nominals, cov, {"op": op, "args": [inputs[0], {"constant": SECOND[op]}]}
    if y is not None:
        nominals.append(y)
        cov = [[sigma * sigma, 0.0], [0.0, sigma * sigma]]
        return nominals, cov, {"op": op, "args": [inputs[0], {"input": 1}]}
    return nominals, cov, {"op": op, "args": inputs}


def route_x(op, x, y, sigma):
    from uncertainties import ufloat, umath
    a = ufloat(x, sigma)
    b = ufloat(y, sigma) if y is not None else None
    table = {"add": lambda: a + b, "sub": lambda: a - b, "mul": lambda: a * b,
             "div": lambda: a / b, "neg": lambda: -a, "powi": lambda: a ** SECOND["powi"],
             "powf": lambda: a ** SECOND["powf"], "pow": lambda: a ** b,
             "log": lambda: umath.log(a, SECOND["log"]), "ln": lambda: umath.log(a),
             "ln_1p": lambda: umath.log1p(a), "exp_m1": lambda: umath.expm1(a),
             "exp2": lambda: 2 ** a, "abs": lambda: abs(a), "cbrt": lambda: None,
             "log2": lambda: umath.log(a, 2), "atan2": lambda: umath.atan2(a, b),
             "hypot": lambda: umath.hypot(a, b)}
    try:
        f = table.get(op) or (lambda: getattr(umath, op)(a))
        r = f()
    except (ValueError, ZeroDivisionError, AttributeError, OverflowError):
        return "-", "-"
    if r is None:
        return "-", "-"
    return repr(float(r.nominal_value)), repr(float(r.std_dev))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--upstream-src", help="directory that holds the uncertainties package")
    parser.add_argument("--date", default=date.today().isoformat())
    args = parser.parse_args()
    upstream = "none"
    if args.upstream_src:
        sys.path.insert(0, args.upstream_src)
        import uncertainties
        upstream = "uncertainties " + uncertainties.__version__
    rng, seen = random.Random(SEED), fixture_inputs()
    cases, meta = [], []
    for op in ARITH + gen_cases_math.FUNCTIONS:
        binary = op in ("add", "sub", "mul", "div", "pow", "atan2", "hypot")
        for x in points("abs" if op in ARITH else op, rng, seen):
            y = f32(rng.uniform(0.5, 4)) if binary else None
            if op == "pow" and x <= 0:
                continue
            sigma = f32(max(abs(x), 1.0) * 2 ** -8)
            nominals, cov, expr = case_for(op, x, y, sigma)
            cases.append({"id": len(cases), "function": op, "nominals": nominals,
                          "covariance": cov, "expression": expr})
            meta.append((op, x, y, sigma))
    lines = [f"# generator: tools/sverif/fresh_points.py {args.date} mpmath "
             f"{mpmath.__version__} upstream {upstream}",
             "# function\tx\ty\tsigma\tnominal_o\tstd_o\tnominal_x\tstd_x"]
    for (op, x, y, sigma), row in zip(meta, gen_route_o_math.rows(cases)):
        if row.get("o_outcome") != "values":
            continue
        nom = mpmath.nstr(mpmath.mpf(row["nominal"]), 17)
        std = mpmath.nstr(mpmath.mpf(row["std_dev"]), 17)
        nx, sx = route_x(op, x, y, sigma) if args.upstream_src else ("-", "-")
        lines.append("\t".join([op, repr(x), "-" if y is None else repr(y), repr(sigma),
                                nom, std, nx, sx]))
    out = ROOT / "tests/sverif/generated/fresh_points.tsv"
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()
