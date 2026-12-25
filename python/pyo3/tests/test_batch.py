"""Given buffers of lanes, the batch functions give the scalar bits of each lane."""

import math
import operator
import struct
from array import array

import pytest
from pyrmathuncertain import _native_pyo3 as native  # pyright: ignore[reportMissingModuleSource]

OPS = {
    "add_batch": operator.add,
    "sub_batch": operator.sub,
    "mul_batch": operator.mul,
    "div_batch": operator.truediv,
}
NAMES = [
    "a_nominal",
    "a_std_dev",
    "b_nominal",
    "b_std_dev",
    "out_nominal",
    "out_std_dev",
    "out_status",
]


def bits(value: float) -> bytes:
    """Preserve signed zero and every floating point bit."""
    return struct.pack("!d", value)


def lanes(count: int) -> list[array]:
    """Return four fixed-seed input columns of `count` lanes."""
    seed = 20_261_201
    columns = [array("d") for _ in range(4)]
    for _ in range(count):
        values = []
        for _ in range(4):
            seed = (6364136223846793005 * seed + 1) % (2**64)
            values.append(seed / 2**64)
        x, sx, y, sy = values
        for column, value in zip(
            columns, (40 * x - 20, sx, 1 + 19 * y, sy), strict=True
        ):
            column.append(value)
    return columns


def outputs(count: int, code: str = "d") -> list[array]:
    """Return zeroed output buffers of one float format and a status buffer."""
    return [
        array(code, [0.0] * count),
        array(code, [0.0] * count),
        array("i", [0] * count),
    ]


@pytest.mark.parametrize("name", OPS)
@pytest.mark.parametrize("count", [0, 1, 63, 64, 65, 1000])
@pytest.mark.parametrize("wrap", [lambda buffer: buffer, memoryview])
def test_lanes_match_scalar(name: str, count: int, wrap: object) -> None:
    """Given lanes, when a batch function runs, then each lane equals the scalar result."""
    columns = lanes(count)
    out = outputs(count)
    getattr(native, name)(*map(wrap, columns), *map(wrap, out))
    for k in range(count):
        a = native.Uncertain(columns[0][k], columns[1][k])
        b = native.Uncertain(columns[2][k], columns[3][k])
        expected = OPS[name](a, b)
        assert bits(out[0][k]) == bits(expected.nominal)
        assert bits(out[1][k]) == bits(expected.std_dev)
        assert out[2][k] == 0


@pytest.mark.parametrize("name", OPS)
@pytest.mark.parametrize("column", [1, 3])
@pytest.mark.parametrize("bad", [-1.0, math.nan])
def test_invalid_deviation(name: str, column: int, bad: float) -> None:
    """Given an invalid deviation, when run, then only that lane has status 1 and NaN."""
    columns = lanes(5)
    reference = outputs(5)
    getattr(native, name)(*columns, *reference)
    columns[column][2] = bad
    out = outputs(5)
    getattr(native, name)(*columns, *out)
    assert list(out[2]) == [0, 0, 1, 0, 0]
    assert math.isnan(out[0][2])
    assert math.isnan(out[1][2])
    for k in (0, 1, 3, 4):
        assert bits(out[0][k]) == bits(reference[0][k])
        assert bits(out[1][k]) == bits(reference[1][k])


@pytest.mark.parametrize("name", OPS)
@pytest.mark.parametrize("count", [0, 1, 63, 64, 65, 1000])
def test_float32(name: str, count: int) -> None:
    """Given f32 lanes, when run, then they agree with f64 lanes within the f32 rule."""
    single = [array("f", column) for column in lanes(count)]
    out32 = outputs(count, "f")
    getattr(native, name)(*single, *out32)
    out64 = outputs(count)
    getattr(native, name)(*(array("d", column) for column in single), *out64)
    eps = 2.0**-23
    for index in (0, 1):
        for low, high in zip(out32[index], out64[index], strict=True):
            assert math.isfinite(low) == math.isfinite(high)
            scale = abs(high) or 1.0
            assert abs(low - high) / scale <= 256 * eps
    assert not any(out32[2])


@pytest.mark.parametrize("name", OPS)
@pytest.mark.parametrize("short", range(7))
def test_length_mismatch(name: str, short: int) -> None:
    """Given unequal lengths, when run, then LengthMismatchError leaves buffers unchanged."""
    buffers = [*lanes(4), *outputs(4)]
    buffers[short] = buffers[short][:3]
    marker = [bytes(buffer) for buffer in buffers]
    with pytest.raises(native.LengthMismatchError) as caught:
        getattr(native, name)(*buffers)
    assert caught.value.lengths == tuple(len(buffer) for buffer in buffers)
    assert isinstance(caught.value, ValueError)
    assert [bytes(buffer) for buffer in buffers] == marker


def test_buffer_errors() -> None:
    """Given unusable buffers, when run, then BufferError names it and leaves buffers unchanged."""
    columns = lanes(4)

    def run(*, replace: dict[int, object], named: int | None = None) -> None:
        buffers = [*columns, *outputs(4)]
        for index, value in replace.items():
            buffers[index] = value
        marker = [bytes(buffer) for buffer in buffers]
        with pytest.raises(
            BufferError, match=NAMES[min(replace) if named is None else named]
        ):
            native.add_batch(*buffers)
        assert [bytes(buffer) for buffer in buffers] == marker

    run(replace={4: bytes(32)})
    run(replace={4: b""})
    run(replace={6: memoryview(array("i")).toreadonly()})
    run(replace={5: memoryview(array("d", [0.0] * 4)).toreadonly()})
    run(replace={4: memoryview(array("d", [0.0] * 8))[::2]})
    run(replace={6: memoryview(array("i", [0] * 4)).toreadonly()})
    run(replace={6: array("d", [0.0] * 4)})
    run(replace={2: array("f", columns[2])})
    run(replace={0: array("f", columns[0]), 1: array("f", columns[1])}, named=2)


def test_kernel_name() -> None:
    """When asked, then the kernel is one of the known names."""
    assert native.batch_kernel() in ("scalar", "x86-64-v3 avx2", "aarch64 neon")
