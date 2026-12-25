"""Pass values to and from the packages `uncertainties`, `pint` and NumPy.

None of the three is a required dependency. Each is imported at call time.
The names `nominal_value`, `std_dev` (uncertainties) are from its public documentation.
The names `magnitude` and `units` (pint) are not checked against pint.
"""

from __future__ import annotations

import importlib
from typing import TYPE_CHECKING, Any

from . import Uncertain, correlated_values, covariance_matrix

if TYPE_CHECKING:
    from collections.abc import Sequence


def from_ufloat(obj: Any) -> Uncertain:  # noqa: ANN401
    """Make a value from any object with `nominal_value` and `std_dev`."""
    return Uncertain(float(obj.nominal_value), float(obj.std_dev))


def _import(name: str, message: str) -> Any:  # noqa: ANN401
    try:
        return importlib.import_module(name)
    except ImportError as error:
        raise ImportError(message) from error


def to_ufloat(value: Uncertain) -> Any:  # noqa: ANN401
    """Give `uncertainties.ufloat(nominal, std_dev)`; the package is imported here."""
    module = _import("uncertainties", "install the package uncertainties to use to_ufloat")
    return module.ufloat(value.nominal, value.std_dev)


def from_ufloats(objs: Sequence[Any]) -> list[Uncertain]:
    """Make values from ufloat objects.

    With the package `uncertainties` installed, the correlations of the objects are kept
    (its `covariance_matrix` and our `correlated_values`). Without it, the values are independent.
    """
    objs = list(objs)
    try:
        module = importlib.import_module("uncertainties")
    except ImportError:
        return [from_ufloat(obj) for obj in objs]
    cov = module.covariance_matrix(objs)
    nominals = [float(obj.nominal_value) for obj in objs]
    return correlated_values(nominals, [[float(x) for x in row] for row in cov])


def to_ufloats(values: Sequence[Uncertain]) -> list[Any]:
    """Give ufloat objects that keep the correlations of the values."""
    module = _import("uncertainties", "install the package uncertainties to use to_ufloats")
    cov = covariance_matrix(list(values))
    return list(module.correlated_values([v.nominal for v in values], cov))


def from_quantity(obj: Any) -> tuple[Any, str]:  # noqa: ANN401
    """Split an object with `magnitude` and `units`; give `(value, units_text)`.

    The magnitude may be a float or an object with `nominal_value` and `std_dev`.
    No unit conversion happens. Not checked against pint.
    """
    magnitude = obj.magnitude
    if hasattr(magnitude, "nominal_value") and hasattr(magnitude, "std_dev"):
        return from_ufloat(magnitude), str(obj.units)
    return float(magnitude), str(obj.units)


def from_arrays(nominal: Any, std: Any) -> list[Uncertain]:  # noqa: ANN401
    """Make values from two NumPy arrays of equal length."""
    np = _import("numpy", "install numpy to use from_arrays")
    n, s = np.ravel(nominal), np.ravel(std)
    if n.shape != s.shape:
        message = "nominal and std must have the same length"
        raise ValueError(message)
    return [Uncertain(float(a), float(b)) for a, b in zip(n, s, strict=True)]


def to_arrays(values: Sequence[Uncertain]) -> tuple[Any, Any]:
    """Give two NumPy arrays: nominal values and standard deviations."""
    np = _import("numpy", "install numpy to use to_arrays")
    return (
        np.array([v.nominal for v in values], dtype=float),
        np.array([v.std_dev for v in values], dtype=float),
    )
