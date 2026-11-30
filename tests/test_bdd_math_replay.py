"""Acceptance checks for the Rust math implementation and scalar boundary."""

import os
import subprocess
from importlib import import_module
from pathlib import Path

# The Python test plugin is required at runtime, outside the Rust-only gate.
bdd = import_module('pytest_bdd')

ROOT = Path(__file__).resolve().parents[1]
bdd.scenarios('features/math_replay.feature')

# Explicit registration keeps step callables visible to static usage checks.


# Existing oracle setup needs Python backends; these checks consume fixtures in Rust.
def rust_targets():
    assert (ROOT / 'Cargo.toml').is_file()


bdd.given('the Rust math acceptance targets')(rust_targets)


def run_rust(target):
    env = os.environ | {'CARGO_NET_OFFLINE': 'true'}
    return subprocess.run(
        ['nice', '-n', '10', 'cargo', 'test', '--offline', '-j', '2',
         '--test', target, '--', '--nocapture'],
        cwd=ROOT, env=env, capture_output=True, text=True, timeout=60, check=False,
    )


# This step reuses the existing Rust replay instead of duplicating its checks.
def replay():
    return run_rust('replay_math')


bdd.when('the Rust math replay runs', target_fixture='rust_replay')(replay)


# Successful Rust assertions prove both independent routes and singular cases.
def routes_pass(rust_replay):
    assert rust_replay.returncode == 0, rust_replay.stdout + rust_replay.stderr
    assert 'test replay::route_x ... ok' in rust_replay.stdout
    assert 'test replay::route_o ... ok' in rust_replay.stdout


bdd.then('both routes pass their header tolerances')(routes_pass)


# This step executes the existing source-tree boundary check without duplicating it.
def boundary():
    return run_rust('math_boundary')


bdd.when('the Rust scalar boundary check runs', target_fixture='rust_boundary')(boundary)


# A successful boundary assertion protects the single private libm module.
def boundary_passes(rust_boundary):
    assert rust_boundary.returncode == 0, rust_boundary.stdout + rust_boundary.stderr
    assert 'test transcendental_calls_stay_in_math_module ... ok' in rust_boundary.stdout


bdd.then('the scalar boundary check passes')(boundary_passes)


# Core regression orchestration reuses the Rust runner and existing repository setup.
def core_regressions():
    integration = run_rust('mutants_core')
    private = subprocess.run(
        ['nice', '-n', '10', 'cargo', 'test', '--offline', '-j', '2',
         '--lib', 'mutants_core_tests'], cwd=ROOT,
        capture_output=True, text=True, timeout=60, check=False,
    )
    return integration, private


bdd.when('the Rust core mutation regressions run',
         target_fixture='core_regressions')(core_regressions)


# Both public observations and private Cholesky boundaries must execute successfully.
def core_regressions_pass(results):
    for result in results:
        assert result.returncode == 0, result.stdout + result.stderr
        assert '0 failed' in result.stdout


def core_regressions_result(core_regressions):
    core_regressions_pass(core_regressions)


bdd.then('the core mutation regressions pass')(core_regressions_result)
