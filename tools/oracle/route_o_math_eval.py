"""Shared mpmath expression evaluator for route O and route comparison."""
from __future__ import annotations

import operator
from typing import TYPE_CHECKING

import mpmath as mp

if TYPE_CHECKING:
    from collections.abc import Sequence

    from mpmath.ctx_mp_python import _mpf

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

