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


_RATIO_ARGS = 6


def ratio_interval(*args: float) -> RatioInterval:
    """Return the interval of a / b from six numbers; raise UncertainError on bad input."""
    if len(args) != _RATIO_ARGS:
        message = f"ratio_interval takes 6 numbers, got {len(args)}"
        raise TypeError(message)
    out = RatioIntervalStruct()
    check(lib.rm_uncertain_ratio_interval(*args, c.byref(out)))
    return _view(out)


_NAMES = ("a", "u_a", "b", "u_b", "correlation", "k")
# Show the six named parameters to help() and to the stub check; the body takes *args.
ratio_interval.__signature__ = inspect.Signature(  # type: ignore[attr-defined]
    [
        inspect.Parameter(n, inspect.Parameter.POSITIONAL_OR_KEYWORD, annotation=float)
        for n in _NAMES
    ],
    return_annotation=RatioInterval,
)


def ratio_interval_of(a: Uncertain, b: Uncertain, k: float) -> RatioInterval:
    """Interval of a / b for two uncertain values; the correlation comes from shared inputs."""
    out = RatioIntervalStruct()
    check(lib.rm_uncertain_ratio_interval_of(a, b, k, c.byref(out)))
    return _view(out)
