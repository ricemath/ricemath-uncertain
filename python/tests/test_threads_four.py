"""Four threads replay the oracle rows with serial bits; the import keeps the GIL state."""

import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor

import pyrmathuncertain as u
from replay_support import case_result, load_cases


def _replay() -> list[tuple[str, str, list[str]]]:
    return [case_result(case) for _name, case in load_cases()]


def test_four_threads_equal_one_thread() -> None:
    """Given four threads, when each replays every row, then each result equals the serial bits."""
    assert u.Uncertain.exact(1.0).nominal == 1.0
    serial = _replay()
    assert serial
    with ThreadPoolExecutor(max_workers=4) as pool:
        runs = [pool.submit(_replay) for _ in range(4)]
        results = [run.result() for run in runs]
    assert all(result == serial for result in results)


def test_import_keeps_the_gil_state() -> None:
    """Given the GIL is off before the import, when the package loads, then it is still off."""
    result = subprocess.run(
        [
            sys.executable,
            "-c",
            (
                "import sys\n"
                "check = getattr(sys, '_is_gil_enabled', None)\n"
                "before = None if check is None else check()\n"
                "import pyrmathuncertain\n"
                "if before is False:\n"
                "    assert check() is False, 'the import turned the GIL on'\n"
            ),
        ],
        capture_output=True,
        text=True,
        check=False,
    )
    assert result.returncode == 0, result.stderr
