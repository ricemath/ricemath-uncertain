"""First-order uncertainty propagation through the ricemath C library."""

from ._errors import (
    DimensionMismatchError,
    InvalidStdDevError,
    NonFiniteCovarianceError,
    NotAnInputError,
    NotPositiveSemidefiniteError,
    NotSymmetricError,
    UncertainError,
    VarIdExhaustedError,
)
from ._mc import McResult, monte_carlo
from ._native import LibraryNotFoundError, lib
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
    "InvalidStdDevError",
    "LibraryNotFoundError",
    "McResult",
    "NonFiniteCovarianceError",
    "NotAnInputError",
    "NotPositiveSemidefiniteError",
    "NotSymmetricError",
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
]
__version__: str = lib.rm_uncertain_version().decode("ascii")
