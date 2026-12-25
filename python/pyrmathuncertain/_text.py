"""Text forms of a value with uncertainty, and the weighted mean (ctypes layer)."""

from __future__ import annotations

import ctypes as c
from dataclasses import dataclass
from typing import TYPE_CHECKING

from ._errors import DimensionMismatchError, UncertainError, check
from ._native import CombineStats, FormatOptions, lib

if TYPE_CHECKING:
    from collections.abc import Sequence


@dataclass(frozen=True)
class TextOptions:
    """Digits 1 to 3; style 0 +/-, 1 plus-minus sign, 2 parenthesis, 3 LaTeX, 4 percent."""

    digits: int = 2
    style: int = 0
    exponent: int = 0
    always_sign: bool = False


@dataclass(frozen=True)
class CombineResult:
    """Mean, internal uncertainty, chi-squared, degrees of freedom, Birge ratio, quoted value."""

    mean: float
    u_internal: float
    chi2: float
    dof: int
    birge_ratio: float
    u_external: float


class ParseError(UncertainError):
    """The text is not a value with an uncertainty; `position` is the byte position."""

    position: int
    kind: int


def _options(options: TextOptions | None) -> FormatOptions:
    o = options or TextOptions()
    return FormatOptions(o.digits, o.style, o.exponent, int(o.always_sign))


def _text(call: object, value: float, uncertainty: float, options: TextOptions | None) -> str:
    o, needed = _options(options), c.c_size_t()
    check(call(value, uncertainty, c.byref(o), None, 0, c.byref(needed)))  # type: ignore[operator]
    buf = (c.c_uint8 * (needed.value + 1))()
    check(call(value, uncertainty, c.byref(o), buf, len(buf), c.byref(needed)))  # type: ignore[operator]
    return bytes(buf[: needed.value]).decode("utf-8")


def format_uncertain(value: float, uncertainty: float, options: TextOptions | None = None) -> str:
    """Write value and uncertainty as text, for example 1.234+/-0.056."""
    return _text(lib.rm_uncertain_format, value, uncertainty, options)


def format_uncertain_f32(
    value: float, uncertainty: float, options: TextOptions | None = None
) -> str:
    """As format_uncertain, with the inputs rounded to float first."""
    return _text(lib.rm_uncertain_format_f32, value, uncertainty, options)


def parse_uncertain(text: str, *, implied_last_digit: bool = False) -> tuple[float, float]:
    """Read text such as 1.234(56); raise ParseError with the byte position when invalid."""
    raw = text.encode("utf-8")
    value, unc, kind, pos = c.c_double(), c.c_double(), c.c_int32(), c.c_size_t()
    args = (raw, len(raw), int(implied_last_digit), c.byref(value), c.byref(unc))
    status = lib.rm_uncertain_parse(*args, c.byref(kind), c.byref(pos))
    if status == 21:
        error = ParseError(status)
        error.position, error.kind = pos.value, kind.value
        raise error
    check(status)
    return value.value, unc.value


def _arr(values: Sequence[float]) -> c.Array[c.c_double]:
    return (c.c_double * len(values))(*values)


def _result(stats: CombineStats) -> CombineResult:
    return CombineResult(
        stats.mean, stats.u_internal, stats.chi2, stats.dof, stats.birge_ratio, stats.u_external
    )


def _mean(call: object, values: Sequence[float], u: Sequence[float]) -> CombineResult:
    if len(values) != len(u):
        raise DimensionMismatchError(2)
    out = CombineStats()
    check(call(_arr(values), _arr(u), len(values), c.byref(out)))  # type: ignore[operator]
    return _result(out)


def weighted_mean(values: Sequence[float], u: Sequence[float]) -> CombineResult:
    """Inverse-variance mean; u_external is u_internal times the Birge ratio."""
    return _mean(lib.rm_uncertain_weighted_mean, values, u)


def weighted_mean_scaled(values: Sequence[float], u: Sequence[float]) -> CombineResult:
    """As weighted_mean, with u_external = u_internal times max(1, Birge ratio)."""
    return _mean(lib.rm_uncertain_weighted_mean_scaled, values, u)


def weighted_mean_correlated(values: Sequence[float], cov: Sequence[float]) -> CombineResult:
    """Mean of values with a row-major n by n covariance table."""
    n = len(values)
    if len(cov) != n * n:
        raise DimensionMismatchError(2)
    size = c.c_size_t()
    check(lib.rm_uncertain_combine_work_len(n, c.byref(size)))
    work, out = (c.c_double * max(size.value, 1))(), CombineStats()
    check(
        lib.rm_uncertain_weighted_mean_correlated(
            _arr(values), _arr(cov), n, work, size.value, c.byref(out)
        )
    )
    return _result(out)


def weighted_mean_of(values: Sequence[object]) -> tuple[object, CombineResult]:
    """Mean of Uncertain values as a new Uncertain, with the statistics."""
    from ._value import Uncertain  # noqa: PLC0415 - _value imports this module

    handles = (c.c_void_p * max(len(values), 1))(*[v._as_parameter_ for v in values])  # type: ignore[attr-defined]  # noqa: SLF001
    out, stats = c.c_void_p(), CombineStats()
    check(lib.rm_uncertain_weighted_mean_of(handles, len(values), c.byref(out), c.byref(stats)))
    return Uncertain._owned(out), _result(stats)  # noqa: SLF001


def weights_of_mean(u: Sequence[float]) -> tuple[float, ...]:
    """Weights of the inverse-variance mean; they sum to 1."""
    out = (c.c_double * max(len(u), 1))()
    check(lib.rm_uncertain_weights_of_mean(_arr(u), len(u), out))
    return tuple(out[: len(u)])


def agrees_within(  # noqa: PLR0913 - the C function has six numbers
    a: float, u_a: float, b: float, u_b: float, correlation: float, k: float
) -> bool:
    """True when a and b differ by at most k standard deviations of the difference."""
    out = c.c_int32()
    check(lib.rm_uncertain_agrees_within(a, u_a, b, u_b, correlation, k, c.byref(out)))
    return bool(out.value)
