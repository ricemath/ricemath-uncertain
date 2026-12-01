"""Owned uncertain values and correlation-preserving arithmetic."""

from __future__ import annotations

import ctypes as c
import weakref
from numbers import Real
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from collections.abc import Sequence
    from types import NotImplementedType

from ._errors import DimensionMismatchError, check
from ._native import lib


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
        """Create a constant with zero uncertainty."""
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
        return self._call("clone", self._handle)

    def __copy__(self) -> Uncertain:
        return self.copy()

    def _binary(
        self, other: object, name: str, *, reverse: bool = False
    ) -> Uncertain | NotImplementedType:
        if not isinstance(other, (Uncertain, Real)):
            return NotImplemented
        temporary = None if isinstance(other, Uncertain) else Uncertain.exact(float(other))
        operand = other if temporary is None else temporary
        try:
            return self._combine(operand, name, reverse=reverse)
        finally:
            if temporary is not None:
                Uncertain._dispose(temporary)

    def _dispose(self) -> None:
        self._finalizer()

    def _combine(self, other: Uncertain, name: str, *, reverse: bool) -> Uncertain:
        a, b = self._handle, other._handle
        return self._call(name, *((b, a) if reverse else (a, b)))

    def __add__(self, other: Uncertain | float) -> Uncertain | NotImplementedType:
        return self._binary(other, "add")

    def __radd__(self, other: Uncertain | float) -> Uncertain | NotImplementedType:
        return self._binary(other, "add", reverse=True)

    def __sub__(self, other: Uncertain | float) -> Uncertain | NotImplementedType:
        return self._binary(other, "sub")

    def __rsub__(self, other: Uncertain | float) -> Uncertain | NotImplementedType:
        return self._binary(other, "sub", reverse=True)

    def __mul__(self, other: Uncertain | float) -> Uncertain | NotImplementedType:
        return self._binary(other, "mul")

    def __rmul__(self, other: Uncertain | float) -> Uncertain | NotImplementedType:
        return self._binary(other, "mul", reverse=True)

    def __truediv__(self, other: Uncertain | float) -> Uncertain | NotImplementedType:
        return self._binary(other, "div")

    def __rtruediv__(self, other: Uncertain | float) -> Uncertain | NotImplementedType:
        return self._binary(other, "div", reverse=True)

    def __neg__(self) -> Uncertain:
        return self._call("neg", self._handle)

    def exp(self) -> Uncertain:
        """Apply the native exp function, retaining correlations."""
        return self._call("exp", self._handle)

    def exp2(self) -> Uncertain:
        """Apply the native exp2 function, retaining correlations."""
        return self._call("exp2", self._handle)

    def exp_m1(self) -> Uncertain:
        """Apply the native exp_m1 function, retaining correlations."""
        return self._call("exp_m1", self._handle)

    def ln(self) -> Uncertain:
        """Apply the native ln function, retaining correlations."""
        return self._call("ln", self._handle)

    def ln_1p(self) -> Uncertain:
        """Apply the native ln_1p function, retaining correlations."""
        return self._call("ln_1p", self._handle)

    def log10(self) -> Uncertain:
        """Apply the native log10 function, retaining correlations."""
        return self._call("log10", self._handle)

    def log2(self) -> Uncertain:
        """Apply the native log2 function, retaining correlations."""
        return self._call("log2", self._handle)

    def sqrt(self) -> Uncertain:
        """Apply the native sqrt function, retaining correlations."""
        return self._call("sqrt", self._handle)

    def cbrt(self) -> Uncertain:
        """Apply the native cbrt function, retaining correlations."""
        return self._call("cbrt", self._handle)

    def sin(self) -> Uncertain:
        """Apply the native sin function, retaining correlations."""
        return self._call("sin", self._handle)

    def cos(self) -> Uncertain:
        """Apply the native cos function, retaining correlations."""
        return self._call("cos", self._handle)

    def tan(self) -> Uncertain:
        """Apply the native tan function, retaining correlations."""
        return self._call("tan", self._handle)

    def asin(self) -> Uncertain:
        """Apply the native asin function, retaining correlations."""
        return self._call("asin", self._handle)

    def acos(self) -> Uncertain:
        """Apply the native acos function, retaining correlations."""
        return self._call("acos", self._handle)

    def atan(self) -> Uncertain:
        """Apply the native atan function, retaining correlations."""
        return self._call("atan", self._handle)

    def sinh(self) -> Uncertain:
        """Apply the native sinh function, retaining correlations."""
        return self._call("sinh", self._handle)

    def cosh(self) -> Uncertain:
        """Apply the native cosh function, retaining correlations."""
        return self._call("cosh", self._handle)

    def tanh(self) -> Uncertain:
        """Apply the native tanh function, retaining correlations."""
        return self._call("tanh", self._handle)

    def asinh(self) -> Uncertain:
        """Apply the native asinh function, retaining correlations."""
        return self._call("asinh", self._handle)

    def acosh(self) -> Uncertain:
        """Apply the native acosh function, retaining correlations."""
        return self._call("acosh", self._handle)

    def atanh(self) -> Uncertain:
        """Apply the native atanh function, retaining correlations."""
        return self._call("atanh", self._handle)

    def abs(self) -> Uncertain:
        """Apply the native abs function, retaining correlations."""
        return self._call("abs", self._handle)

    def __abs__(self) -> Uncertain:
        return self.abs()

    def log(self, base: float) -> Uncertain:
        """Take the logarithm with a constant base."""
        return self._call("log", self._handle, base)

    def powf(self, exponent: float) -> Uncertain:
        """Raise to a constant real exponent."""
        return self._call("powf", self._handle, exponent)

    def powi(self, exponent: int) -> Uncertain:
        """Raise to a signed 32-bit integer exponent."""
        if not -(2**31) <= exponent < 2**31:
            message = "exponent must fit int32_t"
            raise OverflowError(message)
        return self._call("powi", self._handle, exponent)

    def pow(self, other: Uncertain) -> Uncertain:
        """Apply native pow with a correlated operand."""
        return self._combine(other, "pow", reverse=False)

    def atan2(self, other: Uncertain) -> Uncertain:
        """Apply native atan2 with a correlated operand."""
        return self._combine(other, "atan2", reverse=False)

    def hypot(self, other: Uncertain) -> Uncertain:
        """Apply native hypot with a correlated operand."""
        return self._combine(other, "hypot", reverse=False)

    def __repr__(self) -> str:
        return f"Uncertain(nominal={self.nominal!r}, std_dev={self.std_dev!r})"

    @classmethod
    def _owned(cls, handle: c.c_void_p) -> Uncertain:
        result: Uncertain = cls.__new__(cls)
        result._attach(handle)
        return result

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

        Check row lengths here: C receives a flat row-major n*n array and cannot
        perform the Rust API's row-length validation.
        """
        n = len(nominals)
        if len(cov) != n or any(len(row) != n for row in cov):
            raise DimensionMismatchError(2)
        handles = (c.c_void_p * n)()
        check(
            lib.rm_uncertain_correlated_values(
                (c.c_double * n)(*nominals),
                (c.c_double * (n * n))(*(entry for row in cov for entry in row)),
                n,
                handles,
            )
        )
        return [cls._owned(c.c_void_p(handle)) for handle in handles]


correlated_values = _Functions.correlated_values


def erf(x: Uncertain) -> Uncertain:
    """Apply the native error function, retaining correlations."""
    return _Functions.apply("erf", x)


def erfc(x: Uncertain) -> Uncertain:
    """Apply the native complementary error function, retaining correlations."""
    return _Functions.apply("erfc", x)


def gamma(x: Uncertain) -> Uncertain:
    """Apply the native gamma function, retaining correlations."""
    return _Functions.apply("gamma", x)


def covariance_matrix(values: Sequence[Uncertain]) -> list[list[float]]:
    """Return the covariance matrix in input order."""
    n = len(values)
    output = (c.c_double * (n * n))()
    check(lib.rm_uncertain_covariance_matrix((c.c_void_p * n)(*(c.c_void_p.from_param(value) for value in values)), n, output))
    return [list(output[i * n : (i + 1) * n]) for i in range(n)]
