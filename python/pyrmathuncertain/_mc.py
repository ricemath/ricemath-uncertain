"""Monte Carlo sampling through the C library with Python callbacks."""

from __future__ import annotations

import ctypes as c
import operator
from contextlib import AbstractContextManager
from dataclasses import dataclass
from numbers import Real
from typing import TYPE_CHECKING

from ._errors import check
from ._native import MonteCarloResult, lib, rm_uncertain_mc_fn

if TYPE_CHECKING:
    from collections.abc import Callable, Sequence

    from ._value import Uncertain


@dataclass(frozen=True)
class McResult:
    """Sample mean, deviation, central 95% interval, and sample count."""

    mean: float
    std_dev: float
    low: float
    high: float
    samples: int

    def agrees_with(self, linear: Uncertain, rel_tol: float) -> bool:
        """Compare deviations and means relative to the Monte Carlo deviation.

        Both ``|linear.std_dev - std_dev|`` and ``|linear.nominal - mean|`` must be
        at most ``rel_tol * std_dev``. A NaN on either side gives False.
        """
        limit = rel_tol * self.std_dev
        return (
            abs(linear.std_dev - self.std_dev) <= limit
            and abs(linear.nominal - self.mean) <= limit
        )


class _CallbackFailure(AbstractContextManager["_CallbackFailure"]):
    error: BaseException | None = None

    def __exit__(self, _kind: object, error: BaseException | None, _tb: object) -> bool:
        if error is not None:
            self.error = error
        return True


def monte_carlo(
    inputs: Sequence[Uncertain],
    f: Callable[[tuple[float, ...]], float],
    samples: int,
    seed: int,
) -> McResult:
    """Sample inputs, re-raising the first callback exception after C returns."""
    seed, samples = operator.index(seed), operator.index(samples)
    if not 0 <= seed < 2**64 or not 0 <= samples <= c.c_size_t(-1).value:
        message = "seed or samples is outside its unsigned native range"
        raise OverflowError(message)
    failure = _CallbackFailure()

    @rm_uncertain_mc_fn
    def callback(values: c._Pointer[c.c_double], n: int, _data: c.c_void_p) -> float:
        if failure.error is None:
            with failure:
                result = f(tuple(values[i] for i in range(n)))
                if isinstance(result, Real):
                    return float(result)
                failure.error = TypeError(
                    "Monte Carlo callback must return a real number"
                )
        return float("nan")

    output = MonteCarloResult()
    handles = (c.c_void_p * len(inputs))(
        *(c.c_void_p.from_param(value) for value in inputs)
    )
    status = lib.rm_uncertain_monte_carlo(
        handles, len(inputs), callback, None, samples, seed, c.byref(output)
    )
    if failure.error is not None:
        raise failure.error
    check(status)
    return McResult(
        output.mean, output.std_dev, output.low, output.high, output.samples
    )
