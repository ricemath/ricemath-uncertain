"""Given shared inputs, both Python bindings give the same math bits."""

import struct

import pytest
from pyrmathuncertain import _ctypes as ctypes
from pyrmathuncertain import _native_pyo3 as native  # pyright: ignore[reportMissingModuleSource]

UNARY = [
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
    "atanh",
    "abs",
]
COV = [[0.04, 0.012], [0.012, 0.09]]


def bits(value: float) -> bytes:
    """Preserve signed zero and every floating point bit."""
    return struct.pack("!d", value)


def same(a: object, b: object) -> None:
    """Then nominal and deviation agree bit for bit."""
    assert bits(a.nominal) == bits(b.nominal)
    assert bits(a.std_dev) == bits(b.std_dev)


def pair(module: object) -> tuple[object, object]:
    """Return two independent inputs of one package."""
    return module.Uncertain(0.5, 0.1), module.Uncertain(0.3, 0.05)


@pytest.mark.parametrize("name", UNARY)
def test_unary(name: str) -> None:
    """Given Uncertain(0.5, 0.1), when a unary method runs, then the bits match ctypes."""
    a, c = native.Uncertain(0.5, 0.1), ctypes.Uncertain(0.5, 0.1)
    same(getattr(a, name)(), getattr(c, name)())
    if name == "abs":
        same(abs(a), abs(c))


def test_acosh_and_binary() -> None:
    """Given inputs, when acosh and two-operand methods run, then the bits match ctypes."""
    acosh = ctypes.Uncertain(1.5, 0.1).acosh()  # pyright: ignore[reportAttributeAccessIssue]
    same(native.Uncertain(1.5, 0.1).acosh(), acosh)
    (a, b), (c, d) = pair(native), pair(ctypes)
    for name in ("pow", "atan2", "hypot"):
        same(getattr(a, name)(b), getattr(c, name)(d))
        same(getattr(a, name)(a), getattr(c, name)(c))
    same(a.log(3.0), c.log(3.0))
    same(a.powf(2.5), c.powf(2.5))
    same(a.powi(-3), c.powi(-3))
    for exponent in (2**31, -(2**31) - 1):
        with pytest.raises(OverflowError):
            a.powi(exponent)
    same(a.powi(-(2**31)), c.powi(-(2**31)))


@pytest.mark.parametrize("name", ["erf", "erfc", "gamma"])
def test_special(name: str) -> None:
    """Given Uncertain(0.5, 0.1), when a special function runs, then the bits match ctypes."""
    same(
        getattr(native, name)(native.Uncertain(0.5, 0.1)),
        getattr(ctypes, name)(ctypes.Uncertain(0.5, 0.1)),
    )


def test_correlated_and_matrix() -> None:
    """Given a valid matrix, when correlated, then values and matrix match ctypes."""
    mine = native.correlated_values([1.0, -0.5], COV)
    theirs = ctypes.correlated_values([1.0, -0.5], COV)
    assert isinstance(mine, list)
    for x, y in zip(mine, theirs, strict=True):
        same(x, y)
    matrix = native.covariance_matrix([*mine, mine[0] + mine[1]])
    expected = ctypes.covariance_matrix([*theirs, theirs[0] + theirs[1]])
    assert [[bits(v) for v in row] for row in matrix] == [
        [bits(v) for v in row] for row in expected
    ]
    assert native.covariance_matrix([]) == ctypes.covariance_matrix([]) == []
    assert native.correlated_values([], []) == []


@pytest.mark.parametrize(
    ("nominals", "cov"),
    [
        ([1.0, 2.0], [[1.0, 0.0], [0.0]]),
        ([1.0, 2.0], [[1.0, 0.0]]),
        ([1.0, 2.0], [[1.0, float("nan")], [float("nan"), 1.0]]),
        ([1.0, 2.0], [[1.0, 0.5], [0.1, 1.0]]),
        ([1.0, 2.0], [[1.0, 2.0], [2.0, 1.0]]),
    ],
)
def test_correlated_errors(nominals: list[float], cov: list[list[float]]) -> None:
    """Given a bad matrix, when correlated, then class and status match ctypes."""
    with pytest.raises(ctypes.UncertainError) as theirs:
        ctypes.correlated_values(nominals, cov)
    with pytest.raises(native.UncertainError) as mine:
        native.correlated_values(nominals, cov)
    assert type(mine.value).__name__ == type(theirs.value).__name__
    assert mine.value.status == theirs.value.status
    assert mine.value.status_name == theirs.value.status_name


def inputs(module: object) -> list[object]:
    """Return the inputs of the linear run of the core results example."""
    return [module.Uncertain(2.0, 0.3), *module.correlated_values([1.0, -0.5], COV)]


def linear(v: tuple[float, ...]) -> float:
    """Return the linear function of the core results example."""
    return 3.0 * v[0] - 2.0 * v[1] + 0.5 * v[2] + 1.0


def test_monte_carlo() -> None:
    """Given the linear run, when sampled, then the result equals ctypes."""
    mine = native.monte_carlo(inputs(native), linear, 20_000, 20_261_129)
    theirs = ctypes.monte_carlo(inputs(ctypes), linear, 20_000, 20_261_129)
    for name in ("mean", "std_dev", "low", "high"):
        assert bits(getattr(mine, name)) == bits(getattr(theirs, name))
    assert mine.samples == theirs.samples == 20_000
    assert native.McResult(1.0, 2.0, 3.0, 4.0, 5) == native.McResult(
        1.0, 2.0, 3.0, 4.0, 5
    )
    x = native.Uncertain(2.0, 0.3)
    run = native.monte_carlo([x], lambda v: 3.0 * v[0], 50_000, 1)
    assert run.agrees_with(3.0 * x, 0.05)
    assert not run.agrees_with(10.0 * x, 0.05)
    assert native.monte_carlo([x], linear, 0, 1).samples == 0


@pytest.mark.parametrize("seed", [-1, 2**64])
def test_monte_carlo_range(seed: int) -> None:
    """Given a seed outside u64, when sampled, then OverflowError is raised."""
    with pytest.raises(OverflowError):
        native.monte_carlo([native.Uncertain(1.0, 0.1)], lambda v: v[0], 10, seed)


def test_monte_carlo_failures() -> None:
    """Given a raising or non-number callback, when sampled, then it runs once and raises."""
    calls = []

    def boom(v: tuple[float, ...]) -> float:
        calls.append(v)
        message = "stop"
        raise KeyError(message)

    with pytest.raises(KeyError, match="stop"):
        native.monte_carlo([native.Uncertain(1.0, 0.1)], boom, 1000, 7)
    assert len(calls) == 1
    seen = []

    def text(v: tuple[float, ...]) -> str:
        seen.append(v)
        return "x"

    with pytest.raises(TypeError):
        native.monte_carlo([native.Uncertain(1.0, 0.1)], text, 1000, 7)
    assert len(seen) == 1
    assert all(isinstance(item, float) for item in calls[0])
