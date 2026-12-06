"""Acceptance checks for the Rust math implementation and scalar boundary."""

import os
import subprocess
from importlib import import_module
from pathlib import Path

# The Python test plugin is required at runtime, outside the Rust-only gate.
bdd = import_module("pytest_bdd")

ROOT = Path(__file__).resolve().parents[1]
bdd.scenarios("features/math_replay.feature")

# Explicit registration keeps step callables visible to static usage checks.


# Existing oracle setup needs Python backends; these checks consume fixtures in Rust.
def rust_targets() -> None:
    """Check that the Rust acceptance targets belong to this checkout."""
    assert (ROOT / "Cargo.toml").is_file()


bdd.given("the Rust math acceptance targets")(rust_targets)


# This step reuses the existing Rust replay instead of duplicating its checks.
def replay() -> subprocess.CompletedProcess[str]:
    """Run the existing Rust replay for both independent math routes."""
    return subprocess.run(
        ["/usr/bin/nice", "-n", "10", "cargo", "test", "--offline", "-j", "2",
         "--test", "replay_math", "--", "--nocapture"],
        cwd=ROOT, env=os.environ | {"CARGO_NET_OFFLINE": "true"},
        capture_output=True, text=True, timeout=60, check=False,
    )


bdd.when("the Rust math replay runs", target_fixture="rust_replay")(replay)


# Successful Rust assertions prove both independent routes and singular cases.
def routes_pass(rust_replay: subprocess.CompletedProcess[str]) -> None:
    """Require successful replay assertions for both oracle routes."""
    assert rust_replay.returncode == 0, rust_replay.stdout + rust_replay.stderr
    assert "test replay::route_x ... ok" in rust_replay.stdout
    assert "test replay::route_o ... ok" in rust_replay.stdout


bdd.then("both routes pass their header tolerances")(routes_pass)


# This step executes the existing source-tree boundary check without duplicating it.
def boundary() -> subprocess.CompletedProcess[str]:
    """Run the existing check of the scalar math module boundary."""
    return subprocess.run(
        ["/usr/bin/nice", "-n", "10", "cargo", "test", "--offline", "-j", "2",
         "--test", "math_boundary", "--", "--nocapture"],
        cwd=ROOT, env=os.environ | {"CARGO_NET_OFFLINE": "true"},
        capture_output=True, text=True, timeout=60, check=False,
    )


bdd.when("the Rust scalar boundary check runs", target_fixture="rust_boundary")(boundary)


# A successful boundary assertion protects the single private libm module.
def boundary_passes(rust_boundary: subprocess.CompletedProcess[str]) -> None:
    """Require the scalar boundary assertion to execute successfully."""
    assert rust_boundary.returncode == 0, rust_boundary.stdout + rust_boundary.stderr
    assert "test transcendental_calls_stay_in_math_module ... ok" in rust_boundary.stdout


bdd.then("the scalar boundary check passes")(boundary_passes)


# Core regression orchestration reuses the Rust runner and existing repository setup.
def core_regressions() -> tuple[subprocess.CompletedProcess[str], subprocess.CompletedProcess[str]]:
    """Run the public and private Rust core mutation regressions."""
    integration = subprocess.run(
        ["/usr/bin/nice", "-n", "10", "cargo", "test", "--offline", "-j", "2",
         "--test", "mutants_core", "--", "--nocapture"],
        cwd=ROOT, env=os.environ | {"CARGO_NET_OFFLINE": "true"},
        capture_output=True, text=True, timeout=25, check=False,
    )
    private = subprocess.run(
        ["/usr/bin/nice", "-n", "10", "cargo", "test", "--offline", "-j", "2",
         "--lib", "mutants_core_tests"], cwd=ROOT,
        capture_output=True, text=True, timeout=25, check=False,
    )
    return integration, private


bdd.when("the Rust core mutation regressions run",
         target_fixture="core_regressions")(core_regressions)


# Both public observations and private Cholesky boundaries must execute successfully.
def core_regressions_result(
    core_regressions: tuple[subprocess.CompletedProcess[str], subprocess.CompletedProcess[str]],
) -> None:
    """Require both core regression suites to complete without failures."""
    for result in core_regressions:
        assert result.returncode == 0, result.stdout + result.stderr
        assert "0 failed" in result.stdout


bdd.then("the core mutation regressions pass")(core_regressions_result)
