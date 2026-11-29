"""Oracle contract checks; no Rust implementation is called."""
from copy import deepcopy
import json
from pathlib import Path
import subprocess
import sys

import mpmath as mp
import pytest
from pytest_bdd import given, when, then, scenarios

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / 'tools/oracle'))
from compare_math_routes import relative
from gen_route_x_math import (COMPARISON, LIMITED_REASONS, REASONS,
                              annotate_skips, components, skip_reason)

scenarios('features/math_x.feature')


# New shared setup loads the independent committed oracle data for all scenarios.
@given('the committed math oracle routes', target_fixture='data')
def routes():
    mp.mp.dps = 50
    cases = json.loads((ROOT / 'tools/oracle/cases_math.json').read_text())['cases']
    x, o = [[json.loads(line) for line in (ROOT / f'tests/fixtures/math_{r}.jsonl').read_text().splitlines()]
            for r in ('x', 'o')]
    return {'cases': cases, 'header': x[0], 'xs': x[1:], 'os': o[1:]}


# Metadata inspection shares its setup with the independent Rust header checks.
@when('the route X metadata is inspected')
def inspect_metadata(data):
    assert len(data['cases']) == len(data['xs']) == len(data['os'])


# The header check protects the schema version, denominator and tolerance ceiling.
@then('the version and tight tolerances are valid')
def header(data):
    h = data['header']
    assert h['version'] == '3'
    assert h['comparison'] == COMPARISON
    assert all(h['tolerance_rel'] < t <= 1e-9 for t in h['tolerance_rel_by_function'].values())


# Recomputing annotations detects stale skips and verifies the closed-rule cap.
@then('every skip is justified and exceptional rows obey their cap')
def skips(data):
    copies = deepcopy(data['xs'])
    annotate_skips(data['cases'], copies, data['os'])
    assert copies == data['xs']
    for case, row in zip(data['cases'], copies):
        assert set(row['x_skip']) <= {'std_dev', 'd0', 'd1'}
        assert set(row['x_skip'].values()) <= REASONS
        if case.get('undefined_derivative'):
            assert not row['x_skip']


# A stand-in replay checks retained values independently of generator annotation.
@when('route O is replayed as the actual implementation', target_fixture='replay')
def replay(data):
    errors = []
    for case, x, o in zip(data['cases'], data['xs'], data['os']):
        if case.get('undefined_derivative') or x['x_outcome'] != 'values' or o['o_outcome'] != 'values':
            continue
        for name, expected in components(x).items():
            if name in x['x_skip']:
                continue
            error = relative(components(o)[name], expected)
            if error is not None:
                tolerance = data['header']['tolerance_rel_by_function'].get(case['function'], data['header']['tolerance_rel'])
                errors.append((case['id'], name, error, tolerance))
    return errors


# Every finite retained component must satisfy the fixture tolerance using X as expected.
@then('every compared component passes its function tolerance')
def replay_passes(replay):
    assert replay
    for case, name, error, tolerance in replay:
        assert error <= tolerance, (case, name, error, tolerance)


# The originally failing pole case must carry its specific reason.
@then('gamma case 2414 skips its inaccurate partial and deviation')
def gamma(data):
    row = next(row for row in data['xs'] if row['id'] == 2414)
    assert row['x_skip'] == dict.fromkeys(('std_dev', 'd0'), 'numerical_derivative_near_pole')


# A subprocess exercises main's real exit status while mutating only an in-memory copy.
@when('a copied nominal is changed without an applicable rule', target_fixture='failure')
def unexplained(data):
    script = """
import sys
sys.path.insert(0, 'tools/oracle')
import gen_route_x_math as g
original = g.rows
def changed(cases):
    answers = list(original(cases))
    answers[0]['nominal'] = str(float(answers[0]['nominal']) * 2)
    return iter(answers)
g.rows = changed
g.main()
"""
    before = (ROOT / 'tests/fixtures/math_x.jsonl').read_bytes()
    result = subprocess.run([sys.executable, '-W', 'ignore', '-c', script], cwd=ROOT,
                            capture_output=True, text=True, timeout=30)
    assert (ROOT / 'tests/fixtures/math_x.jsonl').read_bytes() == before
    return result


# Failure diagnostics must make the unexplained discrepancy actionable.
@then('generation exits one and names the case component and values')
def rejected(failure):
    assert failure.returncode == 1
    assert 'Unmatched case 0 nominal: X=' in failure.stderr
    assert ', O=' in failure.stderr


# Direct boundary probes isolate the inclusive numerical and cancellation limits.
@when('the derivative rule boundaries are checked', target_fixture='bounds')
def boundaries():
    gamma = {'function': 'gamma', 'nominals': [1]}
    tanh = {'function': 'tanh', 'nominals': [1]}
    return [(gamma, mp.mpf('1e-6'), 'numerical_derivative'),
            (tanh, mp.mpf(2) ** -50, 'derivative_cancellation')]


# Above-bound candidates and all nominal candidates must remain unexplained.
@then('the inclusive bounds pass and larger errors have no rule')
def bounded(bounds):
    for case, bound, reason in bounds:
        for component in ('d0', 'std_dev'):
            assert skip_reason(case, component, mp.mpf(1), mp.mpf(1), bound, mp.mpf(1)) == reason
            assert skip_reason(case, component, mp.mpf(1), mp.mpf(1), bound * 2, mp.mpf(1)) is None
        assert skip_reason(case, 'nominal', mp.mpf(0), mp.mpf(0), bound, mp.mpf(1)) is None


# Copied existing generated values test the shared exceptional-row limit without fixtures.
@when('more than ten percent of copied rows need exceptional skips', target_fixture='cap_error')
def cap(data):
    triples = list(zip(data['cases'], data['xs'], data['os']))
    bad = next(t for t in triples if t[0]['function'] == 'exp' and t[1]['x_skip'])
    good = next(t for t in triples if t[0]['function'] == 'exp' and not t[1]['x_skip'])
    sample = [bad] * 9 + [good] * 71
    with pytest.raises(SystemExit) as failure:
        annotate_skips(*[deepcopy(list(column)) for column in zip(*sample)])
    # Exactly ten percent remains accepted.
    sample = [bad] * 8 + [good] * 72
    annotate_skips(*[deepcopy(list(column)) for column in zip(*sample)])
    return str(failure.value)


# The row limit failure must identify the affected function.
@then('generation rejects the function')
def cap_rejected(cap_error):
    assert 'Skip row limit exceeded for exp: 9/80' == cap_error


# Reading the generated report permits an exhaustive audit against the fixture.
@when('the generated report is read', target_fixture='report')
def read_report():
    return (ROOT / 'docs/oracle-math.md').read_text()


# Each actual skip must be visible with its original X and independent O value.
@then('the replay contract and each reason with both values are present')
def report_complete(data, report):
    assert '## Replay contract' in report
    for x, o in zip(data['xs'], data['os']):
        for component, reason in x['x_skip'].items():
            assert f"| {x['id']} | {x['function']} | {component} | {reason} | {components(x)[component]} | {components(o)[component]} |" in report
