"""Monte Carlo core replay and safe Python callback failures."""

import json
import math
import os
import struct
from pathlib import Path

import pyrmathuncertain as u
import pytest


def test_core_runs() -> None:
    """Given the core runs, when replayed, then finite and NaN fields agree."""
    inputs = [
        u.Uncertain(2, 0.3),
        *u.correlated_values([1, -0.5], [[0.04, 0.012], [0.012, 0.09]]),
    ]
    records = [
        json.loads(line)
        for line in Path(os.environ["RICEMATH_UNCERTAIN_CORE"]).read_text().splitlines()
    ]
    for record in (row for row in records if row.get("mc") in {"linear", "no_samples"}):
        result = u.monte_carlo(
            inputs,
            lambda v: 3.0 * v[0] - 2.0 * v[1] + 0.5 * v[2] + 1.0,
            record["samples"],
            20261129,
        )
        for field in ("mean", "std_dev", "low", "high"):
            actual = getattr(result, field)
            assert (
                math.isnan(actual)
                if record[field] == "nan"
                else struct.pack(">d", actual).hex() == record[field]
            )
        assert result.samples == record["samples"]
        linear = 3 * inputs[0] - 2 * inputs[1] + 0.5 * inputs[2] + 1
        assert result.agrees_with(linear, 0.02) == (record["mc"] == "linear")


@pytest.mark.parametrize("error", [ValueError("callback"), KeyboardInterrupt()])
def test_callback_exception(error: BaseException) -> None:
    """Given a callback failure, when sampled, then the same exception returns once."""
    calls = []

    def fail(values: tuple[float, ...]) -> float:
        calls.append(values)
        raise error

    with pytest.raises(type(error)) as caught:
        u.monte_carlo([u.Uncertain(1, 0.1)], fail, 100, 0)
    assert caught.value is error
    assert len(calls) == 1
    assert isinstance(calls[0], tuple)


def test_callback_types_and_boundaries() -> None:
    """Given invalid return types or native ranges, when sampled, then errors are safe."""
    for value in ("string", 1j):
        with pytest.raises(TypeError):
            u.monte_carlo([], lambda _, value=value: value, 10, 0)
    for seed in (-1, 2**64):
        with pytest.raises(OverflowError):
            u.monte_carlo([], lambda _: 1, 0, seed)
    for seed in (0, 2**64 - 1):
        result = u.monte_carlo([], lambda _: 1, 2, seed)
        assert result.mean == 1
        assert result.std_dev == 0
        assert result.agrees_with(u.Uncertain.exact(1), 0)
        assert not result.agrees_with(u.Uncertain.exact(1), math.nan)


def test_agrees_with_compares_means() -> None:
    """Given equal deviations, when means differ beyond the limit, then False; equal means True."""
    result = u.McResult(mean=0.0, std_dev=2.0, low=-4.0, high=4.0, samples=3)
    assert result.agrees_with(u.Uncertain(0.0, 2.0), 0.5)
    assert not result.agrees_with(u.Uncertain(1.5, 2.0), 0.5)
    nan = math.nan
    assert not u.McResult(
        mean=nan, std_dev=2.0, low=0.0, high=0.0, samples=3
    ).agrees_with(u.Uncertain(0.0, 2.0), 0.5)
    assert not result.agrees_with(u.Uncertain(0.0, 2.0), nan)
