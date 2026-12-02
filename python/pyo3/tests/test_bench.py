"""Given the benchmark with --quick, it prints the table and the machine line in time."""

import re
import subprocess
import time
from pathlib import Path

BENCH = Path(__file__).resolve().parents[1] / "bench" / "overhead.py"


def test_quick_benchmark() -> None:
    """Given --quick, when run, then it ends in under 10 s with header, 4 rows, Machine line."""
    start = time.monotonic()
    done = subprocess.run(
        ["/usr/bin/env", "python3", "overhead.py", "--quick"],
        capture_output=True,
        text=True,
        check=True,
        cwd=BENCH.parent,
    )
    assert time.monotonic() - start < 10
    lines = done.stdout.splitlines()
    assert "| function | ctypes ns/call | pyo3 ns/call | ratio |" in lines
    rows = [line for line in lines if re.match(r"\| (?!function|-)", line)]
    assert len(rows) == 4, rows
    for row in rows:
        numbers = [float(cell) for cell in row.strip("|").split("|")[1:]]
        assert len(numbers) == 3
        assert all(number > 0 for number in numbers), row
    assert any(line.startswith("Machine:") for line in lines)
