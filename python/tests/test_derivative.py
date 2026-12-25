"""Sensitivity against route O and analytic identities; power operator dispatch."""

import json
import math
import struct

import pyrmathuncertain as u
import pytest
from replay_support import ROOT, evaluate, load_cases


def test_diagonal_oracle_derivatives() -> None:
    """Given diagonal oracle cases, when differentiated, then route O agrees."""
    fixtures = {}
    for part in ("arith", "math"):
        path = ROOT / "tests" / "fixtures" / f"{part}_o.jsonl"
        header, *rows = [json.loads(line) for line in path.read_text().splitlines()]
        fixtures[f"cases_{part}.json"] = (header, {row["id"]: row for row in rows})
    checked = 0
    for filename, case in load_cases():
        covariance = case["covariance"]
        if any(
            value != 0
            for i, row in enumerate(covariance)
            for j, value in enumerate(row)
            if i != j
        ):
            continue
        header, rows = fixtures[filename]
        reference = rows[case["id"]]
        inputs = [
            u.Uncertain(nominal, math.sqrt(covariance[i][i]))
            for i, nominal in enumerate(case["nominals"])
        ]
        result = evaluate(case["expression"], inputs)
        if "derivatives" not in reference:
            assert reference["o_outcome"] in {
                "undefined_derivative",
                "nonfinite_nominal",
            }
            assert math.isnan(result.std_dev)
            assert result.nominal == float(reference["nominal"])
            continue
        tolerance = header.get("tolerance_rel_by_function", {}).get(
            reference.get("function"), header["tolerance_rel"]
        )
        for value, expected in zip(inputs, reference["derivatives"], strict=True):
            actual, wanted = result.derivative(value), float(expected)
            assert (math.isnan(actual) and math.isnan(wanted)) or math.isclose(
                actual, wanted, rel_tol=tolerance, abs_tol=0.0
            ), (filename, case["id"], actual, wanted)
        checked += 1
    assert checked > 0


def test_derivative_identities_and_errors() -> None:
    """Given independent inputs, when differentiated, then identities and errors hold."""
    x, y = u.Uncertain(2.0, 0.1), u.Uncertain(3.0, 0.2)
    assert x.derivative(x) == 1.0
    assert (3.0 * x).derivative(x) == 3.0
    assert x.derivative(y) == 0.0
    assert (3.0 * x).derivative(3.0 * x) == 1.0
    assert x.derivative(x.copy()) == 1.0
    assert u.Uncertain.exact(7.0).derivative(x) == 0.0
    for invalid in (x + y, u.Uncertain.exact(2.0)):
        with pytest.raises(u.NotAnInputError) as error:
            x.derivative(invalid)
        assert isinstance(error.value, u.UncertainError)
        assert error.value.status == 10
        assert error.value.status_name == "not an input"


def _same_bits(
    actual: u.Uncertain, expected: u.Uncertain, inputs: list[u.Uncertain]
) -> None:
    for field in ("nominal", "std_dev", "variance"):
        assert struct.pack("!d", getattr(actual, field)) == struct.pack(
            "!d", getattr(expected, field)
        )
    for value in inputs:
        assert struct.pack("!d", actual.derivative(value)) == struct.pack(
            "!d", expected.derivative(value)
        )


@pytest.mark.parametrize(
    "exponent",
    [0, 1, -3, 3, -(2**31), 2**31 - 1, -(2**31) - 1, 2**31, 2.5, 3.0, True, False],
)
@pytest.mark.parametrize("nominal", [1.0, 1.25, -1.25])
def test_power_scalar_bits(exponent: float, nominal: float) -> None:
    """Given scalar exponents, when powered, then the selected named method has equal bits."""
    x = u.Uncertain(nominal, 0.1)
    expected = (
        x.powi(exponent)
        if isinstance(exponent, int) and -(2**31) <= exponent < 2**31
        else x.powf(exponent)
    )
    _same_bits(x**exponent, expected, [x])


def test_power_uncertain_and_reverse_bits() -> None:
    """Given uncertain powers and scalar bases, when powered, then named pow has equal bits."""
    x, y = u.Uncertain(2.0, 0.1), u.Uncertain(1.5, 0.2)
    _same_bits(x**y, x.pow(y), [x, y])
    _same_bits(x**x, x.pow(x), [x])
    for base in (2, 2.5):
        _same_bits(base**x, u.Uncertain.exact(float(base)).pow(x), [x])


def test_power_rejects_modulo_and_wrong_types() -> None:
    """Given unsupported powers, when invoked, then modulo raises and types defer."""
    x = u.Uncertain(2.0, 0.1)
    with pytest.raises(TypeError):
        pow(x, 3, 5)
    with pytest.raises(TypeError):
        x.__rpow__(2, 5)
    for other in ("2", 1j, object(), None):
        assert x.__pow__(other) is NotImplemented
        assert x.__rpow__(other) is NotImplemented
        with pytest.raises(TypeError):
            _ = x**other
        with pytest.raises(TypeError):
            _ = other**x
