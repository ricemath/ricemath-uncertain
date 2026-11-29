"""Acceptance checks for the Rust math implementation and scalar boundary."""
import os
from pathlib import Path
import subprocess

from pytest_bdd import scenarios, then, when
from test_bdd_math_x import routes  # noqa: F401: reuse the committed-route Given step

ROOT = Path(__file__).resolve().parents[1]
scenarios('features/math_replay.feature')


def run_rust(target):
    env = dict(os.environ, CARGO_NET_OFFLINE='true')
    return subprocess.run(
        ['nice', '-n', '10', 'cargo', 'test', '--offline', '-j', '2',
         '--test', target, '--', '--nocapture'],
        cwd=ROOT, env=env, capture_output=True, text=True, timeout=60,
    )


# This step connects the shared oracle Given to the actual Rust implementation.
@when('the Rust math replay runs', target_fixture='rust_replay')
def replay(data):
    assert data['cases']
    return run_rust('replay_math')


# Successful Rust assertions prove both independent routes and singular cases.
@then('both routes pass their header tolerances')
def routes_pass(rust_replay):
    assert rust_replay.returncode == 0, rust_replay.stdout + rust_replay.stderr
    assert 'test replay::route_x ... ok' in rust_replay.stdout
    assert 'test replay::route_o ... ok' in rust_replay.stdout


# This step executes the existing source-tree boundary check without duplicating it.
@when('the Rust scalar boundary check runs', target_fixture='rust_boundary')
def boundary():
    return run_rust('math_boundary')


# A successful boundary assertion protects the single private libm module.
@then('the scalar boundary check passes')
def boundary_passes(rust_boundary):
    assert rust_boundary.returncode == 0, rust_boundary.stdout + rust_boundary.stderr
    assert 'test transcendental_calls_stay_in_math_module ... ok' in rust_boundary.stdout
