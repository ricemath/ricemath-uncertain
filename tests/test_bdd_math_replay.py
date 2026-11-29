"""Acceptance checks for the Rust math implementation and scalar boundary."""

import os
import subprocess
from pathlib import Path

from pytest_bdd import given, scenarios, then, when

ROOT = Path(__file__).resolve().parents[1]
scenarios('features/math_replay.feature')

# Explicit registration keeps step callables visible to static usage checks.


# Existing oracle setup needs Python backends; these checks consume fixtures in Rust.
def rust_targets():
    assert (ROOT / 'Cargo.toml').is_file()


given('the Rust math acceptance targets')(rust_targets)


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


when('the Rust math replay runs', target_fixture='rust_replay')(replay)


# Successful Rust assertions prove both independent routes and singular cases.
def routes_pass(rust_replay):
    assert rust_replay.returncode == 0, rust_replay.stdout + rust_replay.stderr
    assert 'test replay::route_x ... ok' in rust_replay.stdout
    assert 'test replay::route_o ... ok' in rust_replay.stdout


then('both routes pass their header tolerances')(routes_pass)


# This step executes the existing source-tree boundary check without duplicating it.
def boundary():
    return run_rust('math_boundary')


when('the Rust scalar boundary check runs', target_fixture='rust_boundary')(boundary)


# A successful boundary assertion protects the single private libm module.
def boundary_passes(rust_boundary):
    assert rust_boundary.returncode == 0, rust_boundary.stdout + rust_boundary.stderr
    assert 'test transcendental_calls_stay_in_math_module ... ok' in rust_boundary.stdout


then('the scalar boundary check passes')(boundary_passes)
