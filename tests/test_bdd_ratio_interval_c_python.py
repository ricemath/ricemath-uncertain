"""Acceptance checks for the ratio interval in C and Python."""

import os
import subprocess
import sys
from importlib import import_module
from pathlib import Path

# The Python test plugin is required at runtime, outside the Rust-only gate.
bdd = import_module("pytest_bdd")

ROOT = Path(__file__).resolve().parents[1]
bdd.scenarios("features/ratio_interval_c_python.feature")


# Existing targets: the C tests are in capi/tests and the Python tests in python/tests.
def targets() -> None:
    """Check that the test files belong to this checkout."""
    assert (ROOT / "capi" / "tests" / "ratio_interval.rs").is_file()
    assert (ROOT / "python" / "tests" / "test_ratio_interval.py").is_file()


bdd.given("the ratio interval acceptance targets")(targets)


# This step reuses the Rust test of the C boundary instead of repeating its checks.
def run_c() -> subprocess.CompletedProcess[str]:
    """Run the replay, absent-limit, shared-input and edge tests of the C boundary."""
    return subprocess.run(
        ["/usr/bin/nice", "-n", "10", "cargo", "test", "--offline", "-j", "2",
         "-p", "ricemath-uncertain-capi", "--test", "ratio_interval"],
        cwd=ROOT, env=os.environ | {"CARGO_NET_OFFLINE": "true"},
        capture_output=True, text=True, timeout=60, check=False,
    )


bdd.when("the C ratio interval tests run", target_fixture="c_run")(run_c)


# Success of the Rust tests proves the C scenarios.
def c_passes(c_run: subprocess.CompletedProcess[str]) -> None:
    """Require a passing C test run."""
    assert c_run.returncode == 0, c_run.stdout + c_run.stderr


bdd.then("the C tests pass")(c_passes)


# This step reuses the Python tests of the ctypes form (the compiled form runs in the gate).
def run_python() -> subprocess.CompletedProcess[str]:
    """Run the Python ratio interval tests against the built C library."""
    env = os.environ | {
        "PYTHONPATH": str(ROOT / "python"),
        "RICEMATH_UNCERTAIN_LIB": str(ROOT / "target/release/libricemath_uncertain_capi.so"),
    }
    return subprocess.run(
        [sys.executable, "-m", "pytest", "-q", "-p", "no:cacheprovider",
         "python/tests/test_ratio_interval.py"],
        cwd=ROOT, env=env, capture_output=True, text=True, timeout=60, check=False,
    )


bdd.when("the Python ratio interval tests run", target_fixture="py_run")(run_python)


# Success of the Python tests proves the Python scenarios.
def py_passes(py_run: subprocess.CompletedProcess[str]) -> None:
    """Require a passing Python test run."""
    assert py_run.returncode == 0, py_run.stdout + py_run.stderr


bdd.then("the Python tests pass")(py_passes)
