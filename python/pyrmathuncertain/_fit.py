"""Fits of data with uncertainties through the C library (ctypes layer)."""

from __future__ import annotations

import ctypes as c
from dataclasses import dataclass
from typing import TYPE_CHECKING

from ._errors import check
from ._native import FitStats, lib

if TYPE_CHECKING:
    from collections.abc import Sequence


@dataclass(frozen=True)
class FitResult:
    """Parameters, row-major covariance, chi-squared, degrees of freedom and scale."""

    params: tuple[float, ...]
    cov: tuple[float, ...]
    chi2: float
    dof: int
    scale: float


@dataclass(frozen=True)
class YorkOptions:
    """Optional rho (correlation of x and y errors) and chi-squared scaling."""

    rho: Sequence[float] | None = None
    scale: bool = False


def _arr(values: Sequence[float] | None) -> c.Array[c.c_double] | None:
    if values is None:
        return None
    return (c.c_double * len(values))(*values)


def _run(call: object, p: int, extra: tuple[object, ...]) -> FitResult:
    params, cov, stats = (c.c_double * p)(), (c.c_double * (p * p))(), FitStats()
    check(call(*extra, params, cov, stats))  # type: ignore[operator]
    return FitResult(tuple(params), tuple(cov), stats.chi2, stats.dof, stats.scale)


def fit_line_weighted(
    x: Sequence[float], y: Sequence[float], sy: Sequence[float], *, scale: bool = False
) -> FitResult:
    """Weighted straight line y = a + b x; raises an error for invalid input."""
    n = len(x)
    xs, ys, ss = _arr(x), _arr(y), _arr(sy)
    call = lib.rm_uncertain_fit_line_weighted
    return _run(call, 2, (xs, ys, ss, n, int(scale)))


def fit_line_york(
    x: Sequence[float],
    y: Sequence[float],
    sx: Sequence[float],
    sy: Sequence[float],
    *,
    options: YorkOptions | None = None,
) -> FitResult:
    """York line fit with errors in both coordinates; rho and scale are options."""
    opt = options or YorkOptions()
    args = (_arr(x), _arr(y), _arr(sx), _arr(sy), _arr(opt.rho), len(x), int(opt.scale))
    return _run(lib.rm_uncertain_fit_line_york, 2, args)


def fit_polynomial(
    x: Sequence[float], y: Sequence[float], sy: Sequence[float], degree: int, *, scale: bool = False
) -> FitResult:
    """Weighted polynomial of the given degree; params run from power 0 upward."""
    p = degree + 1
    size = c.c_size_t()
    check(lib.rm_uncertain_fit_work_len_normal(p, c.byref(size)))
    work = (c.c_double * size.value)()
    args = (_arr(x), _arr(y), _arr(sy), len(x), degree, int(scale))
    params, cov, stats = (c.c_double * p)(), (c.c_double * (p * p))(), FitStats()
    check(lib.rm_uncertain_fit_polynomial(*args, params, cov, work, size.value, c.byref(stats)))
    return FitResult(tuple(params), tuple(cov), stats.chi2, stats.dof, stats.scale)


def line_predict(params: Sequence[float], cov: Sequence[float], x: float) -> tuple[float, float]:
    """Line value and standard deviation at x."""
    value, dev = c.c_double(), c.c_double()
    check(lib.rm_uncertain_line_predict(_arr(params), _arr(cov), x, c.byref(value), c.byref(dev)))
    return value.value, dev.value
