"""Concurrent calls preserve serial bits and isolate callback failures."""

from concurrent.futures import ThreadPoolExecutor
from time import perf_counter

import pyrmathuncertain as u
import pytest
from replay_support import bits, case_result, load_cases


def _sample() -> tuple[str, ...]:
    inputs = [u.Uncertain(2.0, 0.3)]
    result = u.monte_carlo(inputs, lambda v: 3.0 * v[0] + 1.0, 100, 20_261_129)
    return tuple(
        bits(getattr(result, field)) for field in ("mean", "std_dev", "low", "high")
    )


def test_threads_equal_serial_and_isolate_callback_failure() -> None:
    """Given eight workers, when replayed four times, then bits and failures stay local."""
    start = perf_counter()
    cases = [case for name, case in load_cases() if name == "cases_math.json"]
    assert cases
    serial = [case_result(case) for case in cases]
    serial_mc = _sample()
    error = ValueError("thread callback")
    calls = []

    def fail(values: tuple[float, ...]) -> float:
        calls.append(values)
        raise error

    def failing_run() -> None:
        u.monte_carlo([u.Uncertain(1.0, 0.1)], fail, 100, 0)

    # docs/c-api.md: calls may run concurrently; the only global state is the
    # atomic input identity counter. ctypes releases the Python lock during a
    # C call and takes it again for a Python callback. Each task builds its own
    # inputs; no handles are shared between threads.
    with ThreadPoolExecutor(max_workers=8) as pool:
        failed = pool.submit(failing_run)
        successful_mc = [pool.submit(_sample) for _ in range(4)]
        futures = [pool.submit(case_result, case) for _ in range(4) for case in cases]
        with pytest.raises(ValueError, match="thread callback") as caught:
            failed.result()
        assert caught.value is error
        for index, future in enumerate(futures):
            assert future.result() == serial[index % len(cases)]
        assert all(future.result() == serial_mc for future in successful_mc)
    assert len(calls) == 1
    assert perf_counter() - start < 20
