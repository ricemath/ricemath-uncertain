"""Fits of data with uncertainties through the C library (ctypes layer)."""

from __future__ import annotations

import ctypes as c
from dataclasses import dataclass
from typing import TYPE_CHECKING

from ._errors import check
from ._native import (
    BcesStats,
    FitStats,
    LineBayesFit,
    LineBayesOptions,
    LineScatterFit,
    LineScatterMlFit,
    lib,
)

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


_BCES = {"y_on_x": 0, "x_on_y": 1, "bisector": 2, "orthogonal": 3}


@dataclass(frozen=True)
class ScatterResult:
    """Line, covariance and the scatter result; `dof` is 0 for the maximum-likelihood fit."""

    params: tuple[float, ...]
    cov: tuple[float, ...]
    intrinsic_sd: float
    chi2: float
    dof: int


@dataclass(frozen=True)
class BcesResult:
    """BCES line, covariance, means and intrinsic variance (y squared, can be negative)."""

    params: tuple[float, ...]
    cov: tuple[float, ...]
    mean_x: float
    mean_y: float
    intrinsic_variance: float


@dataclass(frozen=True)
class MlResult:
    """Maximum-likelihood line with scatter; variance sd is NaN when it is not defined."""

    params: tuple[float, ...]
    cov: tuple[float, ...]
    intrinsic_sd: float
    intrinsic_variance: float
    intrinsic_variance_sd: float
    ln_likelihood: float


@dataclass(frozen=True)
class BayesOptions:
    """Sampler options; the defaults equal the Rust defaults."""

    components: int = 3
    burn_in: int = 5000
    samples: int = 20000
    thin: int = 1
    seed: int = 0


@dataclass(frozen=True)
class BayesResult:
    """Posterior mean and sd of the scatter, and the line (posterior means) with covariance."""

    params: tuple[float, ...]
    cov: tuple[float, ...]
    scatter_mean: float
    scatter_sd: float
    samples: int
    chain: tuple[float, ...] | None


def _five(
    x: Sequence[float],
    y: Sequence[float],
    sx: Sequence[float],
    sy: Sequence[float],
    rho: Sequence[float] | None,
) -> tuple[object, ...]:
    return (_arr(x), _arr(y), _arr(sx), _arr(sy), _arr(rho), len(x))


def fit_line_bces(  # noqa: PLR0913 -- one argument per data column
    x: Sequence[float],
    y: Sequence[float],
    sx: Sequence[float],
    sy: Sequence[float],
    *,
    line: str = "y_on_x",
    rho: Sequence[float] | None = None,
) -> BcesResult:
    """BCES line fit; `line` is y_on_x, x_on_y, bisector or orthogonal."""
    params, cov, st = (c.c_double * 2)(), (c.c_double * 4)(), BcesStats()
    check(lib.rm_uncertain_fit_line_bces(*_five(x, y, sx, sy, rho), _BCES[line], params, cov, st))
    return BcesResult(tuple(params), tuple(cov), st.mean_x, st.mean_y, st.intrinsic_variance)


def line_chi2(  # noqa: PLR0913, PLR0917 -- one argument per data column
    x: Sequence[float],
    y: Sequence[float],
    sx: Sequence[float],
    sy: Sequence[float],
    params: Sequence[float],
    intrinsic_sd: float,
    *,
    rho: Sequence[float] | None = None,
) -> float:
    """Chi squared of the line `params` (a, b) with scatter `intrinsic_sd`."""
    out = c.c_double()
    args = (*_five(x, y, sx, sy, rho), _arr(params), intrinsic_sd, c.byref(out))
    check(lib.rm_uncertain_line_chi2(*args))
    return out.value


def line_ln_likelihood(  # noqa: PLR0913, PLR0917 -- one argument per data column
    x: Sequence[float],
    y: Sequence[float],
    sx: Sequence[float],
    sy: Sequence[float],
    params: Sequence[float],
    intrinsic_sd: float,
    *,
    rho: Sequence[float] | None = None,
) -> float:
    """Natural log of the likelihood of the line `params` with scatter `intrinsic_sd`."""
    out = c.c_double()
    args = (*_five(x, y, sx, sy, rho), _arr(params), intrinsic_sd, c.byref(out))
    check(lib.rm_uncertain_line_ln_likelihood(*args))
    return out.value


def fit_line_scatter(  # noqa: PLR0913 -- one argument per data column
    x: Sequence[float],
    y: Sequence[float],
    sx: Sequence[float],
    sy: Sequence[float],
    *,
    rho: Sequence[float] | None = None,
    target_chi2: float | None = None,
) -> ScatterResult:
    """Line with the scatter that gives chi squared per degree of freedom 1 (or a target)."""
    params, cov, out = (c.c_double * 2)(), (c.c_double * 4)(), LineScatterFit()
    head = _five(x, y, sx, sy, rho)
    if target_chi2 is None:
        check(lib.rm_uncertain_fit_line_scatter(*head, params, cov, out))
    else:
        check(lib.rm_uncertain_line_scatter_at_chi2(*head, target_chi2, params, cov, out))
    return ScatterResult(tuple(params), tuple(cov), out.intrinsic_sd, out.chi2, out.dof)


def fit_line_scatter_ml(
    x: Sequence[float],
    y: Sequence[float],
    sx: Sequence[float],
    sy: Sequence[float],
    *,
    rho: Sequence[float] | None = None,
) -> MlResult:
    """Maximum-likelihood line with intrinsic scatter."""
    params, cov, out = (c.c_double * 2)(), (c.c_double * 4)(), LineScatterMlFit()
    check(lib.rm_uncertain_fit_line_scatter_ml(*_five(x, y, sx, sy, rho), params, cov, out))
    return MlResult(
        tuple(params),
        tuple(cov),
        out.intrinsic_sd,
        out.intrinsic_variance,
        out.intrinsic_variance_sd,
        out.ln_likelihood,
    )


def line_bayes_work_len(n: int, components: int) -> int:
    """Work length in doubles: 4 n + 7 components."""
    size = c.c_size_t()
    check(lib.rm_uncertain_line_bayes_work_len(n, components, c.byref(size)))
    return size.value


def fit_line_bayes(  # noqa: PLR0913 -- one argument per data column
    x: Sequence[float],
    y: Sequence[float],
    sx: Sequence[float],
    sy: Sequence[float],
    *,
    rho: Sequence[float] | None = None,
    upper_limit: Sequence[bool] | None = None,
    options: BayesOptions | None = None,
    keep_chain: bool = False,
) -> BayesResult:
    """Bayesian line fit with errors in both variables and upper limits (Kelly 2007)."""
    opt = options or BayesOptions()
    o = LineBayesOptions(opt.components, opt.burn_in, opt.samples, opt.thin, opt.seed)
    work = (c.c_double * line_bayes_work_len(len(x), opt.components))()
    chain = (c.c_double * (3 * opt.samples))() if keep_chain else None
    limits = None if upper_limit is None else (c.c_uint8 * len(x))(*[int(b) for b in upper_limit])
    params, cov, out = (c.c_double * 2)(), (c.c_double * 4)(), LineBayesFit()
    clen = len(chain) if chain is not None else 0
    check(
        lib.rm_uncertain_fit_line_bayes(
            *_five(x, y, sx, sy, rho)[:5],
            limits,
            len(x),
            c.byref(o),
            work,
            len(work),
            chain,
            clen,
            params,
            cov,
            out,
        )
    )
    kept = tuple(chain) if chain is not None else None
    return BayesResult(
        tuple(params), tuple(cov), out.scatter_mean, out.scatter_sd, out.samples, kept
    )
