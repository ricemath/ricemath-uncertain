"""Case reader and expression evaluator for replaying oracle cases through a binding."""

import json
import struct
from pathlib import Path

import ricemath_uncertain

ROOT = Path(__file__).resolve().parents[2]
CASE_FILES = ("cases_arith.json", "cases_math.json")
UNARY = frozenset(
    "exp exp2 exp_m1 ln ln_1p log10 log2 sqrt cbrt sin cos tan asin acos atan "
    "sinh cosh tanh asinh acosh atanh abs".split()
)
FUNCTIONS = frozenset(("erf", "erfc", "gamma"))
BINARY = frozenset(("add", "sub", "mul", "div", "pow", "atan2", "hypot"))
OPERATIONS = {"neg", "log", "powf", "powi"} | UNARY | FUNCTIONS | BINARY


def load_cases() -> list[tuple[str, dict]]:
    """Return (file name, case) for every case of both oracle files, in file order."""
    cases = []
    for name in CASE_FILES:
        data = json.loads((ROOT / "tools" / "oracle" / name).read_text())
        cases.extend((name, case) for case in data["cases"])
    return cases


def bits(x: float) -> str:
    """Return the 16-digit hexadecimal IEEE bits of x (most significant first), or "nan"."""
    if x != x:
        return "nan"
    return struct.pack(">d", x).hex()


def evaluate(node: dict, inputs: list, api=ricemath_uncertain):
    """Build the value of an expression node, operation for operation as the Rust core does."""
    if "input" in node:
        return inputs[node["input"]]
    if "constant" in node:
        return api.Uncertain.exact(node["constant"])
    op = node["op"]
    if op not in OPERATIONS:
        raise ValueError(f"unknown operation: {op}")
    args = node["args"]
    left = evaluate(args[0], inputs, api)
    if op == "neg":
        return -left
    if op in UNARY:
        return getattr(left, op)()
    if op in FUNCTIONS:
        return getattr(api, op)(left)
    right = evaluate(args[1], inputs, api)
    if op == "add":
        return left + right
    if op == "sub":
        return left - right
    if op == "mul":
        return left * right
    if op == "div":
        return left / right
    if op == "log":
        return left.log(right.nominal)
    if op == "powf":
        return left.powf(right.nominal)
    if op == "powi":
        return left.powi(int(args[1]["constant"]))
    return getattr(left, op)(right)


def case_result(case: dict, api=ricemath_uncertain) -> tuple[str, str, list[str]]:
    """Return (nominal bits, std_dev bits, covariance matrix bits) of a case."""
    inputs = api.correlated_values(case["nominals"], case["covariance"])
    result = evaluate(case["expression"], inputs, api)
    matrix = api.covariance_matrix([result, *inputs])
    return (
        bits(result.nominal),
        bits(result.std_dev),
        [bits(value) for row in matrix for value in row],
    )
