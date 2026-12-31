"""The ctypes layer over a C library: the fallback when the compiled module is absent."""

from ._errors import (
    DimensionMismatchError,
    InexactIntegerError,
    InvalidStdDevError,
    NonFiniteCovarianceError,
    NotAnInputError,
    NotPositiveSemidefiniteError,
    NotSymmetricError,
    UncertainError,
    VarIdExhaustedError,
)
from ._mc import McResult, monte_carlo
from ._native import lib
from ._ratio import RatioInterval, ratio_interval, ratio_interval_of
from ._value import (
    Uncertain,
    correlated_values,
    correlation,
    covariance,
    covariance_matrix,
    erf,
    erfc,
    gamma,
)

__all__ = [
    "DimensionMismatchError",
    "InexactIntegerError",
    "InvalidStdDevError",
    "McResult",
    "NonFiniteCovarianceError",
    "NotAnInputError",
    "NotPositiveSemidefiniteError",
    "NotSymmetricError",
    "RatioInterval",
    "Uncertain",
    "UncertainError",
    "VarIdExhaustedError",
    "__version__",
    "correlated_values",
    "correlation",
    "covariance",
    "covariance_matrix",
    "erf",
    "erfc",
    "gamma",
    "monte_carlo",
    "ratio_interval",
    "ratio_interval_of",
]
__version__: str = lib.rm_uncertain_version().decode("ascii")
