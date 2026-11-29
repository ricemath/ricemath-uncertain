#!/usr/bin/env python3
"""Seeded real-domain math inputs; no oracle answers are computed here."""
import json
from pathlib import Path
import random

ROOT = Path(__file__).resolve().parents[2]
VERSION = "2"
SEED = 20261129
FUNCTIONS = "exp exp2 exp_m1 ln ln_1p log10 log2 log sqrt cbrt powi powf pow sin cos tan asin acos atan atan2 sinh cosh tanh asinh acosh atanh hypot abs erf erfc gamma".split()


def op(name, *args):
    return {"op": name, "args": list(args)}


def points(name):
    if name in {"asin", "acos", "atanh"}:
        return [-1 + 2**-40, -0.99, -0.5, -2**-30, 0, 2**-30, 0.5, 0.99, 1 - 2**-40]
    if name == "acosh":
        return [1 + 2**-40, 1.001, 1.5, 2, 10, 1e6]
    if name == "ln_1p":
        return [-1 + 2**-40, -0.99, -0.5, -2**-40, 0, 2**-40, 1, 1e6]
    if name in {"ln", "log10", "log2", "log", "sqrt", "powf", "pow"}:
        return [2**-40, 1e-6, 0.125, 0.5, 1, 2, 10, 1e6]
    if name in {"exp", "exp2", "exp_m1", "sinh", "cosh"}:
        return [-200, -30, -1, -2**-30, 0, 2**-30, 1, 30, 200]
    if name == "gamma":
        return [-9.5, -3.125, -1.5, -0.125, 2**-20, 0.125, 0.5, 1, 2, 8, 40, 80]
    if name in {"erf", "erfc"}:
        return [-20, -8, -2, -0.5, -2**-30, 0, 2**-30, 0.5, 2, 8, 20]
    if name == "tan":
        return [-1.5707963267948963, -1.5, -0.5, -2**-30, 0, 2**-30, 0.5, 1.5, 1.5707963267948963, 1e6]
    return [-1e6, -30, -1, -2**-30, 0, 2**-30, 1, 30, 1e6]


def main():
    rng = random.Random(SEED)
    cases = []
    a, b = {"input": 0}, {"input": 1}
    endpoints = {"sqrt": [0], "abs": [0], "asin": [-1, 1], "acos": [-1, 1],
                 "ln": [0], "ln_1p": [-1], "acosh": [1], "atanh": [-1, 1],
                 "cbrt": [0], "powf": [0], "pow": [0]}

    def add(name, x, index, endpoint=False):
        y = [0.5, 2, 3, 10][index % 4]
        if name == "log":
            y = [0.5, 2, 10, 1 + 2**-20][index % 4]
        if name == "pow":
            y = [0.5, 1.5, 2.5, -0.5][index % 4] if not endpoint else 0.5
        arg = {"constant": [-3, -1, 2, 5][index % 4]} if name == "powi" else {"constant": 0.5} if name == "powf" else b
        expression = op(name, a, arg) if name in {"log", "atan2", "hypot", "powi", "powf", "pow"} else op(name, a)
        if index >= 64 and not endpoint:
            # All four arithmetic forms keep original inputs and their covariance.
            expression = op(["add", "sub", "mul", "div"][index % 4], expression, b)
        lower = [[rng.randint(1, 8) / 16, 0],
                 [([-3, 2, 4][index % 3] / 16), rng.randint(1, 8) / 16]]
        covariance = [[sum(u * v for u, v in zip(row, col)) for col in lower] for row in lower]
        case = {"id": len(cases), "function": name, "nominals": [x, y],
                "covariance": covariance, "expression": expression}
        if endpoint:
            case["undefined_derivative"] = True
            case["endpoint"] = x
        cases.append(case)

    for name in FUNCTIONS:
        domain = points(name)
        # 64 direct cases include every listed edge; seeded interior samples fill out coverage.
        for i in range(76):
            x = domain[i % len(domain)] if i < 2 * len(domain) or i >= 64 else rng.uniform(min(domain), max(domain))
            if name == "cbrt" and x == 0:
                x = 2**-30
            if name == "powi" and x == 0:
                x = 0.125
            add(name, x, i)
        for x in endpoints.get(name, []):
            add(name, x, 0, True)
    output = {"generator": "gen_cases_math.py", "version": VERSION, "seed": SEED, "cases": cases}
    (ROOT / "tools/oracle/cases_math.json").write_text(json.dumps(output, indent=2, allow_nan=False) + "\n")


if __name__ == "__main__":
    main()
