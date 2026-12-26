"""Ratio interval through the C library (ctypes layer)."""

from __future__ import annotations

import ctypes as c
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


def ratio_interval(  # noqa: PLR0913, PLR0917 - the C call has six inputs
    a: float, u_a: float, b: float, u_b: float, correlation: float, k: float
) -> RatioInterval:
    """Interval of a / b at the factor k; raises UncertainError for invalid input."""
    out = RatioIntervalStruct()
    check(lib.rm_uncertain_ratio_interval(a, u_a, b, u_b, correlation, k, c.byref(out)))
    return _view(out)


def ratio_interval_of(a: Uncertain, b: Uncertain, k: float) -> RatioInterval:
    """Interval of a / b for two uncertain values; the correlation comes from shared inputs."""
    out = RatioIntervalStruct()
    check(lib.rm_uncertain_ratio_interval_of(a, b, k, c.byref(out)))
    return _view(out)
