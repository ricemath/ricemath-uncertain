"""Typed C statuses with the core's Display messages."""

from ._native import lib


class UncertainError(Exception):
    """A failing native status, retaining its code and stable name."""

    status: int
    status_name: str

    def __init__(self, status: int) -> None:
        """Resolve the status name and core error description."""
        self.status = status
        self.status_name = lib.rm_uncertain_status_name(status).decode("ascii")
        detail = (_MESSAGES | _RATIO_MESSAGES).get(status, self.status_name)
        super().__init__(f"{self.status_name}: {detail}")


class InexactIntegerError(UncertainError):
    """Integer cannot be represented exactly."""


class InvalidStdDevError(UncertainError):
    """Negative or NaN standard deviation."""


class DimensionMismatchError(UncertainError):
    """Covariance dimensions differ from the nominal values."""


class NonFiniteCovarianceError(UncertainError):
    """Nonfinite covariance entry."""


class NotSymmetricError(UncertainError):
    """Asymmetric covariance matrix."""


class NotPositiveSemidefiniteError(UncertainError):
    """Indefinite covariance matrix."""


class VarIdExhaustedError(UncertainError):
    """Independent input identities exhausted."""


class NotAnInputError(UncertainError):
    """Value does not depend on exactly one independent input."""


_MESSAGES = {
    33: "integer cannot be represented exactly",
    1: "standard deviation must be nonnegative and not NaN",
    2: "covariance dimensions do not match nominal values",
    3: "covariance entries must be finite",
    4: "covariance matrix is not symmetric",
    8: "covariance matrix is not positive semidefinite",
    9: "independent input identities exhausted",
    10: "value does not depend on exactly one independent input",
}
_RATIO_MESSAGES = {
    28: "a value is not finite",
    29: "a standard deviation is negative",
    30: "the correlation is outside [-1, 1]",
    31: "the factor k is not above 0",
    32: "the denominator is 0 with standard deviation 0",
}
_ERRORS = dict(
    zip(
        _MESSAGES,
        (
            InexactIntegerError,
            InvalidStdDevError,
            DimensionMismatchError,
            NonFiniteCovarianceError,
            NotSymmetricError,
            NotPositiveSemidefiniteError,
            VarIdExhaustedError,
            NotAnInputError,
        ),
        strict=True,
    )
)


def check(status: int) -> None:
    """Raise the typed exception for a nonzero C status."""
    if status:
        raise _ERRORS.get(status, UncertainError)(status)
