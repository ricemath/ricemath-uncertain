"""Overhead of the ctypes package against the pyo3 package, in nanoseconds per call."""

import argparse
import platform
import statistics
import sys
import timeit
from array import array

from pyrmathuncertain import _ctypes as ct
from pyrmathuncertain import _native_pyo3 as pyo  # pyright: ignore[reportMissingModuleSource]


def per_call(function: object, number: int, repeat: int, lanes: int = 1) -> float:
    """Return the median over the repeats of nanoseconds per call (per lane)."""
    times = timeit.repeat(function, number=number, repeat=repeat)
    return statistics.median(times) / number / lanes * 1e9


def scalar_rows(module: object, number: int, repeat: int) -> list[float]:
    """Time construction, a product and a sine in one package."""
    x = module.Uncertain(2.0, 0.3)
    y = module.Uncertain(-1.5, 0.2)
    return [
        per_call(lambda: module.Uncertain(2.0, 0.3), number, repeat),
        per_call(lambda: x * y, number, repeat),
        per_call(x.sin, number, repeat),
    ]


def batch_row(number: int, repeat: int, lanes: int) -> tuple[float, float]:
    """Return (Python loop of x * y, mul_batch) in nanoseconds per lane, both pyo3."""
    xs = [pyo.Uncertain(1.0 + k / lanes, 0.1) for k in range(lanes)]
    ys = [pyo.Uncertain(2.0 - k / lanes, 0.2) for k in range(lanes)]
    a = array("d", [1.5] * lanes)
    s = array("d", [0.1] * lanes)
    out = [
        array("d", [0.0] * lanes),
        array("d", [0.0] * lanes),
        array("i", [0] * lanes),
    ]

    def loop() -> None:
        for p, q in zip(xs, ys, strict=True):
            _ = p * q

    def batch() -> None:
        pyo.mul_batch(a, s, a, s, *out)

    return per_call(loop, number, repeat, lanes), per_call(batch, number, repeat, lanes)


def main() -> None:
    """Print the Markdown table and the machine line."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--quick", action="store_true", help="fewer calls, under 10 s")
    quick = parser.parse_args().quick
    number, repeat, batch_number = (2000, 5, 5) if quick else (200_000, 5, 200)
    lanes = 10_000
    ctypes_ns = scalar_rows(ct, number, repeat)
    pyo3_ns = scalar_rows(pyo, number, repeat)
    loop_ns, batch_ns = batch_row(batch_number, repeat, lanes)
    names = ["Uncertain(2, 0.3)", "x * y", "x.sin()"]
    print("| function | ctypes ns/call | pyo3 ns/call | ratio |")
    print("|---|---|---|---|")
    for name, c, p in zip(names, ctypes_ns, pyo3_ns, strict=True):
        print(f"| {name} | {c:.1f} | {p:.1f} | {c / p:.2f} |")
    print(
        f"| mul_batch, {lanes} lanes (ns per lane; loop of x * y vs batch) "
        f"| {loop_ns:.1f} | {batch_ns:.1f} | {loop_ns / batch_ns:.2f} |"
    )
    print()
    print(
        f"Machine: {platform.machine()}, Python {platform.python_version()}, "
        f"batch kernel {pyo.batch_kernel()}"
    )
    sys.stdout.flush()


if __name__ == "__main__":
    main()
