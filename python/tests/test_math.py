"""Math compared with direct C calls, the example, and analytic identities."""

import ctypes as c
import math
import struct
from pathlib import Path

import pytest
import ricemath_uncertain as u
from ricemath_uncertain._native import lib


@pytest.mark.parametrize(
    "name",
    [
        "exp",
        "exp2",
        "exp_m1",
        "ln",
        "ln_1p",
        "log10",
        "log2",
        "sqrt",
        "cbrt",
        "sin",
        "cos",
        "tan",
        "asin",
        "acos",
        "atan",
        "sinh",
        "cosh",
        "tanh",
        "asinh",
        "acosh",
        "atanh",
        "abs",
        "erf",
        "erfc",
        "gamma",
        "log",
        "powf",
        "powi",
        "pow",
        "atan2",
        "hypot",
    ],
)
def test_native_bits(name: str) -> None:
    """Given a math operation, when wrapped, then its result matches direct C bits."""
    x = u.Uncertain(1.5 if name == "acosh" else 0.5, 0.1)
    scalar = {"log": 3.0, "powf": 2.5, "powi": 3}
    args = (
        (scalar[name],) if name in scalar else ((x,) if name in {"pow", "atan2", "hypot"} else ())
    )
    result = getattr(u, name)(x) if name in {"erf", "erfc", "gamma"} else getattr(x, name)(*args)
    handle = c.c_void_p()
    assert getattr(lib, f"rm_uncertain_{name}")(x, *args, c.byref(handle)) == 0
    try:
        fields = []
        for field in ("nominal", "std_dev"):
            output = c.c_double()
            assert getattr(lib, f"rm_uncertain_{field}")(handle, c.byref(output)) == 0
            fields.append(output.value)
        assert struct.pack("dd", result.nominal, result.std_dev) == struct.pack("dd", *fields)
    finally:
        lib.rm_uncertain_free(handle)


def test_example_and_correlations() -> None:
    """Given shared inputs, when math runs, then example and analytic identities hold."""
    x = u.Uncertain(3, 0.4)
    result = x.sin()
    assert (
        f"sin(x): {result.nominal:.15g} {result.std_dev:.15g}" in Path("docs/c-api.md").read_text()
    )
    assert math.isnan(u.Uncertain(0, 1).sqrt().std_dev)
    for actual, expected in (
        (x.pow(x), x.powf(3) * (x.ln() * (x - 3)).exp()),
        (x.atan2(x), u.Uncertain.exact(math.pi / 4)),
        (x.hypot(x), abs(x) * math.sqrt(2)),
    ):
        assert actual.nominal == pytest.approx(expected.nominal, rel=1e-15)
        assert actual.std_dev == pytest.approx(expected.std_dev, rel=1e-15)
    assert (abs(-x) - x.abs()).std_dev == 0
    assert x.powi(-(2**31)).nominal == 0
    assert math.isinf(x.powi(2**31 - 1).nominal)
    for exponent in (-(2**31) - 1, 2**31):
        with pytest.raises(OverflowError):
            x.powi(exponent)
