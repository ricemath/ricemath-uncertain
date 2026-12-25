"""Covariance round trips, identities, dimensions and native error statuses."""

import math

import pyrmathuncertain as u
import pytest


def test_round_trip() -> None:
    """Given a covariance matrix, when inputs are made, then the matrix is retained."""
    cov = [[0.04, 0.012], [0.012, 0.09]]
    x, y = u.correlated_values([1, 2], cov)
    for actual, expected in zip(u.covariance_matrix([x, y]), cov, strict=True):
        assert actual == pytest.approx(expected, rel=1e-15)
    assert (x + y).variance == pytest.approx(sum(map(sum, cov)), rel=1e-15)
    assert u.covariance_matrix([x, x.copy()]) == [[x.variance] * 2] * 2
    assert u.correlated_values([], []) == u.covariance_matrix([]) == []


@pytest.mark.parametrize(
    ("cov", "error", "status"),
    [
        ([[1], [0, 1]], u.DimensionMismatchError, 2),
        ([[1, 0]], u.DimensionMismatchError, 2),
        ([[math.nan, 0], [0, 1]], u.NonFiniteCovarianceError, 3),
        ([[1, math.inf], [math.inf, 1]], u.NonFiniteCovarianceError, 3),
        ([[1, 0.1], [0.2, 1]], u.NotSymmetricError, 4),
        ([[1, 2], [2, 1]], u.NotPositiveSemidefiniteError, 8),
    ],
)
def test_errors(
    cov: list[list[float]], error: type[u.UncertainError], status: int
) -> None:
    """Given invalid covariance, when converted, then its typed status is preserved."""
    with pytest.raises(error) as caught:
        u.correlated_values([1, 2], cov)
    assert caught.value.status == status
