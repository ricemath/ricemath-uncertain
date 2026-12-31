"""Owned uncertain values and correlation-preserving arithmetic."""

from __future__ import annotations

import ctypes as c
import weakref
from functools import partial
from itertools import chain
from numbers import Real
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from collections.abc import Callable, Sequence
    from fractions import Fraction
    from types import NotImplementedType

from . import _display
from ._errors import DimensionMismatchError, InexactIntegerError, check
from ._native import CombineStats, lib
from ._text import CombineResult, TextOptions, combine_result, format_uncertain


def _unary(name: str) -> Callable[[Uncertain], Uncertain]:
    def method(self: Uncertain) -> Uncertain:
        return self._call(name, self._as_parameter_)

    method.__doc__ = f"Apply native {name}, retaining correlations."
    return method


class Uncertain:
    """A nominal value with first-order, correlated uncertainty."""

    def __init__(self, nominal: float, std_dev: float) -> None:
        """Create an independent input."""
        handle = c.c_void_p()
        check(lib.rm_uncertain_new(nominal, std_dev, c.byref(handle)))
        self._attach(handle)

    @property
    def _as_parameter_(self) -> c.c_void_p:
        return self._handle

    def _attach(self, handle: c.c_void_p) -> None:
        self._handle = handle
        self._finalizer = weakref.finalize(self, lib.rm_uncertain_free, handle)

    @classmethod
    def _call(cls, name: str, *args: object) -> Uncertain:
        handle = c.c_void_p()
        check(getattr(lib, f"rm_uncertain_{name}")(*args, c.byref(handle)))
        return cls._owned(handle)

    @classmethod
    def exact(cls, value: float) -> Uncertain:
        """Create a constant; refuse integers that would be rounded."""
        if isinstance(value, int):
            try:
                nominal = float(value)
            except OverflowError:
                nominal = None
            if nominal != value:
                error = InexactIntegerError(33)
                error.args = (
                    f"inexact_integer: integer {value} cannot be represented exactly",
                )
                raise error
            if -(1 << 63) <= value < (1 << 63):
                return cls._call("exact_i64", value)
            return cls._call("exact", nominal)
        return cls._call("exact", value)

    def _read(self, name: str) -> float:
        output = c.c_double()
        check(getattr(lib, f"rm_uncertain_{name}")(self._handle, c.byref(output)))
        return output.value

    @property
    def nominal(self) -> float:
        """Return the nominal value."""
        return self._read("nominal")

    @property
    def std_dev(self) -> float:
        """Return the propagated standard deviation."""
        return self._read("std_dev")

    @property
    def variance(self) -> float:
        """Return the propagated variance."""
        return self._read("variance")

    def copy(self) -> Uncertain:
        """Clone the handle, retaining all correlations."""
        return self._call("clone", self._as_parameter_)

    def __copy__(self) -> Uncertain:
        return self.copy()

    def _binary(
        self, other: object, name: str, *, reverse: bool = False
    ) -> Uncertain | NotImplementedType:
        if isinstance(other, Uncertain):
            return self._combine(other, name, reverse=reverse)
        if not isinstance(other, Real):
            return NotImplemented
        temporary = Uncertain.exact(float(other))
        try:
            return self._combine(temporary, name, reverse=reverse)
        finally:
            Uncertain._dispose(temporary)

    def _dispose(self) -> None:
        self._finalizer()

    def _combine(self, other: Uncertain, name: str, *, reverse: bool) -> Uncertain:
        a, b = self._handle, other._handle
        return self._call(name, *((b, a) if reverse else (a, b)))

    def __add__(
        self, other: Uncertain | float | Fraction
    ) -> Uncertain | NotImplementedType:
        return self._binary(other, "add")

    def __radd__(
        self, other: Uncertain | float | Fraction
    ) -> Uncertain | NotImplementedType:
        return self._binary(other, "add", reverse=True)

    def __sub__(
        self, other: Uncertain | float | Fraction
    ) -> Uncertain | NotImplementedType:
        return self._binary(other, "sub")

    def __rsub__(
        self, other: Uncertain | float | Fraction
    ) -> Uncertain | NotImplementedType:
        return self._binary(other, "sub", reverse=True)

    def __mul__(
        self, other: Uncertain | float | Fraction
    ) -> Uncertain | NotImplementedType:
        return self._binary(other, "mul")

    def __rmul__(
        self, other: Uncertain | float | Fraction
    ) -> Uncertain | NotImplementedType:
        return self._binary(other, "mul", reverse=True)

    def __truediv__(
        self, other: Uncertain | float | Fraction
    ) -> Uncertain | NotImplementedType:
        return self._binary(other, "div")

    def __rtruediv__(
        self, other: Uncertain | float | Fraction
    ) -> Uncertain | NotImplementedType:
        return self._binary(other, "div", reverse=True)

    def __pow__(
        self, other: object, modulo: object = None
    ) -> Uncertain | NotImplementedType:
        """Raise to an uncertain or scalar exponent without modular arithmetic."""
        if modulo is not None:
            message = "modular power is not supported for Uncertain"
            raise TypeError(message)
        if isinstance(other, Uncertain):
            return self.pow(other)
        if isinstance(other, int) and -(2**31) <= other < 2**31:
            return self.powi(other)
        if isinstance(other, (int, float)):
            return self.powf(float(other))
        return NotImplemented

    def __rpow__(
        self, other: object, modulo: object = None
    ) -> Uncertain | NotImplementedType:
        """Raise a scalar base to this uncertain exponent."""
        if modulo is not None:
            message = "modular power is not supported for Uncertain"
            raise TypeError(message)
        if not isinstance(other, (int, float)):
            return NotImplemented
        temporary = Uncertain.exact(float(other))
        try:
            return temporary.pow(self)
        finally:
            temporary._dispose()

    def __neg__(self) -> Uncertain:
        return self._call("neg", self._as_parameter_)

    def __abs__(self) -> Uncertain:
        return self._call("abs", self._as_parameter_)

    def log(self, base: float) -> Uncertain:
        """Take the logarithm with a constant base."""
        return self._call("log", self._as_parameter_, base)

    def powf(self, exponent: float) -> Uncertain:
        """Raise to a constant real exponent."""
        return self._call("powf", self._as_parameter_, exponent)

    def powi(self, exponent: int) -> Uncertain:
        """Raise to a signed 32-bit integer exponent."""
        if not -(2**31) <= exponent < 2**31:
            message = "exponent must fit int32_t"
            raise OverflowError(message)
        return self._call("powi", self._as_parameter_, exponent)

    def pow(self, other: Uncertain) -> Uncertain:
        """Apply native pow with a correlated operand."""
        return self._combine(other, "pow", reverse=False)

    def atan2(self, other: Uncertain) -> Uncertain:
        """Apply native atan2 with a correlated operand."""
        return self._combine(other, "atan2", reverse=False)

    def hypot(self, other: Uncertain) -> Uncertain:
        """Apply native hypot with a correlated operand."""
        return self._combine(other, "hypot", reverse=False)

    def format(self, options: TextOptions | None = None) -> str:
        """Write this value as text, for example 1.234+/-0.056; __str__ stays the repr."""
        return format_uncertain(self.nominal, self.std_dev, options)

    def __format__(self, format_spec: str) -> str:
        """Format with `.1u`, `.2u` and the letters S, L, P and e; empty text gives the repr."""
        if not format_spec:
            return repr(self)
        return _display.format_spec(self.nominal, self.std_dev, format_spec)

    def _repr_latex_(self) -> str:
        return _display.repr_latex(self.nominal, self.std_dev)

    def _repr_html_(self) -> str:
        return _display.repr_html(self.nominal, self.std_dev)

    def __repr__(self) -> str:
        return f"Uncertain(nominal={self.nominal!r}, std_dev={self.std_dev!r})"

    @classmethod
    def _owned(cls, handle: c.c_void_p) -> Uncertain:
        result: Uncertain = cls.__new__(cls)
        result._attach(handle)
        return result

    @staticmethod
    def _handle_of(value: Uncertain) -> c.c_void_p:
        return value._handle

    @classmethod
    def weighted_mean_of(
        cls, values: Sequence[Uncertain]
    ) -> tuple[Uncertain, CombineResult]:
        """Mean of Uncertain values as a new Uncertain, with the statistics."""
        handles = (c.c_void_p * max(len(values), 1))(
            *[cls._handle_of(v) for v in values]
        )
        out, stats = c.c_void_p(), CombineStats()
        check(
            lib.rm_uncertain_weighted_mean_of(
                handles, len(values), c.byref(out), c.byref(stats)
            )
        )
        return cls._owned(out), combine_result(stats)

    def derivative(self, input_: Uncertain) -> float:
        """Return sensitivity to a value depending on exactly one independent input."""
        result = c.c_double()
        check(
            lib.rm_uncertain_derivative(self._handle, input_._handle, c.byref(result))
        )
        return result.value

    def covariance(self, b: Uncertain) -> float:
        """Return covariance with another value."""
        result = c.c_double()
        check(lib.rm_uncertain_covariance(self._handle, b._handle, c.byref(result)))
        return result.value

    def correlation(self, b: Uncertain) -> float:
        """Return correlation, or NaN for a zero deviation."""
        result = c.c_double()
        check(lib.rm_uncertain_correlation(self._handle, b._handle, c.byref(result)))
        return result.value


_UNARY_METHODS = (
    "exp exp2 exp_m1 ln ln_1p log10 log2 sqrt cbrt sin cos tan asin acos atan "
    "sinh cosh tanh asinh acosh atanh abs"
)
for _name in _UNARY_METHODS.split():
    setattr(Uncertain, _name, _unary(_name))


def covariance(a: Uncertain, b: Uncertain) -> float:
    """Return the covariance of two values."""
    return a.covariance(b)


def correlation(a: Uncertain, b: Uncertain) -> float:
    """Return correlation, or NaN if either deviation is zero."""
    return a.correlation(b)


class _Functions(Uncertain):
    @classmethod
    def apply(cls, name: str, x: Uncertain) -> Uncertain:
        return cls._call(name, x)

    @classmethod
    def correlated_values(
        cls, nominals: Sequence[float], cov: Sequence[Sequence[float]]
    ) -> list[Uncertain]:
        """Create correlated inputs from a square covariance matrix.

        Check Rust row lengths here because C receives flat row-major n*n data.
        """
        n = len(nominals)
        if len(cov) != n or any(len(row) != n for row in cov):
            raise DimensionMismatchError(2)
        handles = (c.c_void_p * n)()
        flat = (c.c_double * (n * n))(*chain.from_iterable(cov))
        check(
            lib.rm_uncertain_correlated_values(
                (c.c_double * n)(*nominals), flat, n, handles
            )
        )
        return [cls._owned(c.c_void_p(handle)) for handle in handles]


correlated_values = _Functions.correlated_values


erf = partial(_Functions.apply, "erf")
erfc = partial(_Functions.apply, "erfc")
gamma = partial(_Functions.apply, "gamma")


def covariance_matrix(values: Sequence[Uncertain]) -> list[list[float]]:
    """Return the covariance matrix in input order."""
    n = len(values)
    output = (c.c_double * (n * n))()
    handles = (c.c_void_p * n)(*(c.c_void_p.from_param(value) for value in values))
    check(lib.rm_uncertain_covariance_matrix(handles, n, output))
    return [output[i * n : (i + 1) * n] for i in range(n)]
