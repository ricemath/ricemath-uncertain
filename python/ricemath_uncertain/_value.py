"""Owned uncertain values and correlation-preserving arithmetic."""

from __future__ import annotations

import ctypes as c
import weakref
from numbers import Real
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from types import NotImplementedType

from ._errors import check
from ._native import lib


class Uncertain:
    """A nominal value with first-order, correlated uncertainty."""

    def __init__(self, nominal: float, std_dev: float) -> None:
        """Create an independent input."""
        handle = c.c_void_p()
        check(lib.rm_uncertain_new(nominal, std_dev, c.byref(handle)))
        self._attach(handle)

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
