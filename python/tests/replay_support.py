"""Case reader and expression evaluator for replaying oracle cases through a binding."""

import json
import math
import operator
import struct
from pathlib import Path
from types import ModuleType

import ricemath_uncertain

ROOT = Path(__file__).resolve().parents[2]
CASE_FILES = ("cases_arith.json", "cases_math.json")
UNARY = frozenset(
    (
        *("exp", "exp2", "exp_m1", "ln", "ln_1p", "log10", "log2", "sqrt", "cbrt"),
        *("sin", "cos", "tan", "asin", "acos", "atan", "sinh", "cosh", "tanh"),
        *("asinh", "acosh", "atanh", "abs"),
    )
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
    if math.isnan(x):
        return "nan"
    return struct.pack(">d", x).hex()


ARITHMETIC = {
    "add": operator.add,
    "sub": operator.sub,
    "mul": operator.mul,
    "div": operator.truediv,
}
# Operations that take the right operand's nominal value (or its integer constant for powi).
SCALAR = {
    "log": lambda left, right, _node: left.log(right.nominal),
    "powf": lambda left, right, _node: left.powf(right.nominal),
    "powi": lambda left, _right, node: left.powi(int(node["args"][1]["constant"])),
}


def _unary(
    op: str, left: ricemath_uncertain.Uncertain, api: ModuleType
) -> ricemath_uncertain.Uncertain:
    """Apply neg (unary minus), a module function (erf, erfc, gamma) or a method."""
    if op == "neg":
        return -left
    if op in FUNCTIONS:
        return getattr(api, op)(left)
    return getattr(left, op)()


def evaluate(
    node: dict, inputs: list, api: ModuleType = ricemath_uncertain
) -> ricemath_uncertain.Uncertain:
    """Build the value of an expression node, operation for operation as the Rust core does."""
    if "input" in node:
        return inputs[node["input"]]
    if "constant" in node:
        return api.Uncertain.exact(node["constant"])
    op = node["op"]
    if op not in OPERATIONS:
        message = f"unknown operation: {op}"
        raise ValueError(message)
    left = evaluate(node["args"][0], inputs, api)
    if op in OPERATIONS - BINARY - {"log", "powf", "powi"}:
        return _unary(op, left, api)
    right = evaluate(node["args"][1], inputs, api)
    if op in ARITHMETIC:
        return ARITHMETIC[op](left, right)
    if op in SCALAR:
        return SCALAR[op](left, right, node)
    return getattr(left, op)(right)


def case_result(case: dict, api: ModuleType = ricemath_uncertain) -> tuple[str, str, list[str]]:
    """Return (nominal bits, std_dev bits, covariance matrix bits) of a case."""
    inputs = api.correlated_values(case["nominals"], case["covariance"])
    result = evaluate(case["expression"], inputs, api)
    matrix = api.covariance_matrix([result, *inputs])
    return (
        bits(result.nominal),
        bits(result.std_dev),
        [bits(value) for row in matrix for value in row],
    )
