#!/usr/bin/env python3
"""Route O: independent mpmath expression evaluation and numerical derivatives."""
import argparse
import json
from datetime import date
from pathlib import Path

import mpmath as mp

ROOT = Path(__file__).resolve().parents[2]
VERSION = "1"


def evaluate(node, values):
    if "input" in node:
        return values[node["input"]]
    if "constant" in node:
        return mp.mpf(node["constant"])
    args = [evaluate(arg, values) for arg in node["args"]]
    op = node["op"]
    if op == "add":
        return args[0] + args[1]
    if op == "sub":
        return args[0] - args[1]
    if op == "mul":
        return args[0] * args[1]
    if op == "div":
        return args[0] / args[1]
    if op == "neg":
        return -args[0]
    raise ValueError(op)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", default=date.today().isoformat())
    args = parser.parse_args()
    date.fromisoformat(args.date)
    assert mp.__version__ == "1.3.0"
    mp.mp.dps = 50
    cases = json.loads((ROOT / "tools/oracle/cases_arith.json").read_text())["cases"]
    header = {"generator": "gen_route_o.py", "version": VERSION,
              "backend": "mpmath 1.3.0", "precision": "50 decimal digits",
              "date": args.date, "tolerance_rel": 1e-13}
    with (ROOT / "tests/fixtures/arith_o.jsonl").open("w") as stream:
        stream.write(json.dumps(header) + "\n")
        for case in cases:
            values = tuple(mp.mpf(x) for x in case["nominals"])
            f = lambda *x: evaluate(case["expression"], x)
            derivatives = [mp.diff(f, values, tuple(int(i == j) for j in range(len(values))))
                           for i in range(len(values))]
            variance = mp.fsum(derivatives[i] * mp.mpf(cov) * derivatives[j]
                               for i, row in enumerate(case["covariance"])
                               for j, cov in enumerate(row))
            # Strings retain the 50-digit answers until the Rust replay parses f64.
            row = {"id": case["id"], "nominal": mp.nstr(f(*values), 50),
                   "std_dev": mp.nstr(mp.sqrt(variance), 50),
                   "derivatives": [mp.nstr(x, 50) for x in derivatives]}
            stream.write(json.dumps(row, allow_nan=False) + "\n")


if __name__ == "__main__":
    main()
