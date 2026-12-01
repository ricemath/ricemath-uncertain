"""First-order uncertainty propagation through the ricemath C library."""

from ._errors import (
    DimensionMismatchError,
    InvalidStdDevError,
    NonFiniteCovarianceError,
    NotPositiveSemidefiniteError,
    NotSymmetricError,
    UncertainError,
    VarIdExhaustedError,
)
from ._native import LibraryNotFoundError, lib
from ._value import Uncertain, correlation, covariance

__all__ = [
    "DimensionMismatchError",
    "InvalidStdDevError",
    "LibraryNotFoundError",
    "NonFiniteCovarianceError",
    "NotPositiveSemidefiniteError",
    "NotSymmetricError",
    "Uncertain",
    "UncertainError",
    "VarIdExhaustedError",
    "__version__",
    "correlation",
    "covariance",
]
__version__: str = lib.rm_uncertain_version().decode("ascii")
