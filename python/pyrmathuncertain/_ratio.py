"""Ratio interval through the C library (ctypes layer)."""

from __future__ import annotations

import ctypes as c
import inspect
import math
from dataclasses import dataclass
from typing import TYPE_CHECKING

from ._errors import check
from ._native import RatioIntervalStruct, lib

if TYPE_CHECKING:
    from ._value import Uncertain

_INPUTS = 6
_KINDS = ("Bounded", "Outside", "AtMost", "AtLeast", "Unlimited")


@dataclass(frozen=True)
class RatioInterval:
    """A kind and two limits; a limit that does not exist is None.

    Bounded: every r with low <= r <= high. Outside: every r <= low or r >= high (do not read
    it as a range). AtMost: every r <= high. AtLeast: every r >= low. Unlimited: every r.
    """

    kind: str
    low: float | None
    high: float | None


def _view(out: RatioIntervalStruct) -> RatioInterval:
    def limit(x: float) -> float | None:
        return None if math.isnan(x) else x

    return RatioInterval(_KINDS[out.kind], limit(out.low), limit(out.high))


def ratio_interval(*inputs: float) -> RatioInterval:
    """Interval of a / b: call with a, u_a, b, u_b, correlation, k; raises UncertainError."""
    if len(inputs) != _INPUTS:
        msg = f"ratio_interval takes a, u_a, b, u_b, correlation, k ({_INPUTS} numbers)"
        raise TypeError(msg)
    out = RatioIntervalStruct()
    check(lib.rm_uncertain_ratio_interval(*inputs, c.byref(out)))
    return _view(out)


# The function takes six numbers; its def has one star parameter, so the named signature is set here.
ratio_interval.__signature__ = inspect.Signature(  # type: ignore[attr-defined]
    [
        inspect.Parameter(name, inspect.Parameter.POSITIONAL_OR_KEYWORD, annotation=float)
        for name in ("a", "u_a", "b", "u_b", "correlation", "k")
    ],
    return_annotation=RatioInterval,
)


def ratio_interval_of(a: Uncertain, b: Uncertain, k: float) -> RatioInterval:
    """Interval of a / b for two uncertain values; the correlation comes from shared inputs."""
    out = RatioIntervalStruct()
    check(lib.rm_uncertain_ratio_interval_of(a, b, k, c.byref(out)))
    return _view(out)
