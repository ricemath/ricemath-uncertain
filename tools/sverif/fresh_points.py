"""SVERIF fresh points (f32 inputs not in tests/fixtures/), route O and route X (upstream)."""

import argparse
import hashlib
import importlib
import json
import math
import struct
import sys
from datetime import UTC, datetime
from pathlib import Path

import mpmath

ROOT = Path(__file__).resolve().parents[2]
SEED = 20261208
PI = math.pi
# name: (interior low, interior high, range ends, regime changes)
DOMAINS = {
    "exp": (-20, 20, [-700, 88], [0]), "exp2": (-30, 30, [-1000, 127], [0]),
    "exp_m1": (-20, 20, [-700, 88], [0]), "ln": (0.01, 100, [1e-30], [1]),
    "ln_1p": (-0.5, 50, [-0.99], [0]), "log10": (0.01, 100, [1e-30], [1]),
    "log2": (0.01, 100, [1e-30], [1]), "log": (0.01, 100, [1e-30], [1]),
    "sqrt": (0.01, 100, [1e-30, 1e30], []), "cbrt": (-100, 100, [1e30], [0]),
    "powi": (-10, 10, [1e8], [0]), "powf": (0.01, 50, [1e-20], [1]),
    "pow": (0.01, 50, [1e-20], [1]), "sin": (-6, 6, [1e5], [round(PI, 8)]),
    "cos": (-6, 6, [1e5], [round(PI / 2, 8)]), "tan": (-1.5, 1.5, [1.5707], [0]),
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
BINARY = ("add", "sub", "mul", "div", "pow", "atan2", "hypot")
SECOND = {"log": 3.0, "powi": 3, "powf": 2.5}  # fixed second argument (constant)

def f32(v: float) -> float:
    """Round to the nearest f32."""
    try:
        return struct.unpack("f", struct.pack("f", v))[0]
    except OverflowError:
        return math.copysign(math.inf, v)

class Draw:
    """Seeded uniform draws from SHA-256 (stdlib, reproducible, not for secrets)."""

    def __init__(self, seed: int) -> None:
        """Start the draw sequence at `seed`."""
        self.seed, self.n = seed, 0

    def uniform(self, low: float, high: float) -> float:
        """Return the next draw in [low, high)."""
        self.n += 1
        h = hashlib.sha256(f"{self.seed}:{self.n}".encode()).digest()
        return low + (high - low) * int.from_bytes(h[:7], "big") / 2**56

def points(name: str, rng: "Draw", seen: set[float]) -> list[float]:
    """Draw up to 6 fresh inputs: interior, near range ends, both sides of regime changes."""
    low, high, ends, regimes = DOMAINS.get(name, (-50, 50, [], []))
    raw = [rng.uniform(low, high), rng.uniform(low, high)] + [e * (1 - 2**-12) for e in ends]
    raw += [r + k * max(abs(r), 1) * 2**-14 for r in regimes for k in (-1, 1)]
    out: list[float] = []
    for r in raw[:6]:
        v = f32(r)
        while v in seen or f32(v) in seen or v in out:
            v = f32(v * (1 + 2**-20) + 2**-30)
        out.append(v)
    return out

def case_for(op: str, x: float, y: float | None, sigma: float) -> tuple[list, list, dict]:
    """Build the oracle case (nominals, covariance, expression)."""
    var, args = sigma * sigma, [{"input": 0}]
    if op == "neg":
        return [x], [[var]], {"op": "sub", "args": [{"constant": 0}, *args]}
    if op in SECOND:
        args.append({"constant": SECOND[op]})
    elif y is not None:
        return [x, y], [[var, 0.0], [0.0, var]], {"op": op, "args": [*args, {"input": 1}]}
    return [x], [[var]], {"op": op, "args": args}

def route_x(op: str, x: float, y: float | None, sigma: float) -> tuple[str, str]:
    """Nominal and std dev from the upstream package, or "-"."""
    unc = importlib.import_module("uncertainties")
    umath = importlib.import_module("uncertainties.umath")
    a, b = unc.ufloat(x, sigma), unc.ufloat(y, sigma) if y is not None else None
    table = {"add": lambda: a + b, "sub": lambda: a - b, "mul": lambda: a * b, "pow": lambda: a**b,
             "div": lambda: a / b, "neg": lambda: -a, "powi": lambda: a ** SECOND["powi"],
             "powf": lambda: a ** SECOND["powf"], "log": lambda: umath.log(a, SECOND["log"]),
             "ln": lambda: umath.log(a), "ln_1p": lambda: umath.log1p(a), "abs": lambda: abs(a),
             "exp_m1": lambda: umath.expm1(a), "exp2": lambda: 2**a, "cbrt": lambda: None,
             "log2": lambda: umath.log(a, 2), "atan2": lambda: umath.atan2(a, b),
             "hypot": lambda: umath.hypot(a, b)}
    try:
        r = table.get(op, lambda: getattr(umath, op)(a))()
    except (ValueError, ZeroDivisionError, AttributeError, OverflowError):
        return "-", "-"
    return ("-", "-") if r is None else (repr(float(r.nominal_value)), repr(float(r.std_dev)))

def main() -> None:
    """Write tests/sverif/generated/fresh_points.tsv."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--upstream-src", help="directory that holds the uncertainties package")
    parser.add_argument("--date", default=datetime.now(tz=UTC).date().isoformat())
    args = parser.parse_args()
    sys.path.insert(0, str(ROOT / "tools/oracle"))
    cases_math = importlib.import_module("gen_cases_math")  # function list of the oracle
    route_o = importlib.import_module("gen_route_o_math")
    upstream = "none"
    if args.upstream_src:
        sys.path.insert(0, args.upstream_src)
        upstream = "uncertainties " + importlib.import_module("uncertainties").__version__
    rng, seen = Draw(SEED), set()
    for name in ("cases_math.json", "cases_arith.json"):
        for case in json.loads((ROOT / "tools/oracle" / name).read_text())["cases"]:
            seen.update(x for v in case["nominals"] for x in (float(v), f32(float(v))))
    cases, meta = [], []
    for op in ARITH + cases_math.FUNCTIONS:
        for x in points("abs" if op in ARITH else op, rng, seen):
            y = f32(rng.uniform(0.5, 4)) if op in BINARY else None
            if op == "pow" and x <= 0:
                continue
            sigma = f32(max(abs(x), 1.0) * 2**-8)
            nominals, cov, expr = case_for(op, x, y, sigma)
            cases.append({"id": len(cases), "function": op, "nominals": nominals,
                          "covariance": cov, "expression": expr})
            meta.append((op, x, y, sigma))
    head = f"# generator: tools/sverif/fresh_points.py {args.date} mpmath {mpmath.__version__}"
    cols = "# function\tx\ty\tsigma\tnominal_o\tstd_o\tnominal_x\tstd_x"
    lines = [f"{head} upstream {upstream}", cols]
    for (op, x, y, sigma), row in zip(meta, route_o.rows(cases), strict=False):
        if row.get("o_outcome") != "values":
            continue
        nom, std = (str(mpmath.nstr(mpmath.mpf(row[k]), 17)) for k in ("nominal", "std_dev"))
        nx, sx = route_x(op, x, y, sigma) if args.upstream_src else ("-", "-")
        lines.append("\t".join([op, repr(x), repr(y) if y else "-", repr(sigma), nom, std, nx, sx]))
    out = ROOT / "tests/sverif/generated/fresh_points.tsv"
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text("\n".join(lines) + "\n")

if __name__ == "__main__":
    main()
