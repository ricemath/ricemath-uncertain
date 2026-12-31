"""First-order uncertainty propagation through the ricemath Rust core.

The wheel holds the compiled module `_native_pyo3`. Without it (a source checkout), the
package uses the ctypes layer `_ctypes` over a self-built C library. Both expose the same names.
"""

from ._library_error import LibraryNotFoundError

try:
    from ._native_pyo3 import (  # pyright: ignore[reportMissingModuleSource]
        DimensionMismatchError,
        InexactIntegerError,
        InvalidStdDevError,
        McResult,
        NonFiniteCovarianceError,
        NotAnInputError,
        NotPositiveSemidefiniteError,
        NotSymmetricError,
        RatioInterval,
        Uncertain,
        UncertainError,
        VarIdExhaustedError,
        __version__,
        correlated_values,
        correlation,
        covariance,
        covariance_matrix,
        erf,
        erfc,
        gamma,
        monte_carlo,
        ratio_interval,
        ratio_interval_of,
    )
except ModuleNotFoundError as error:
    if error.name != f"{__name__}._native_pyo3":
        raise
    from ._ctypes import (
        DimensionMismatchError,
        InexactIntegerError,
        InvalidStdDevError,
        McResult,
        NonFiniteCovarianceError,
        NotAnInputError,
        NotPositiveSemidefiniteError,
        NotSymmetricError,
        RatioInterval,
        Uncertain,
        UncertainError,
        VarIdExhaustedError,
        __version__,
        correlated_values,
        correlation,
        covariance,
        covariance_matrix,
        erf,
        erfc,
        gamma,
        monte_carlo,
        ratio_interval,
        ratio_interval_of,
    )

__all__ = [
    "DimensionMismatchError",
    "InexactIntegerError",
    "InvalidStdDevError",
    "LibraryNotFoundError",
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
