#!/usr/bin/env python3
"""Generator regression checks: reproducibility, unchanged arithmetic, tolerances.

Run manually with the pinned oracle environment; not part of the Rust-only gate.
"""
import hashlib
import json
from pathlib import Path
import subprocess
import sys
import time

ROOT = Path(__file__).resolve().parents[2]


def digest(path):
    return hashlib.sha256((ROOT / path).read_bytes()).hexdigest()


def main():
    start = time.monotonic()
    arithmetic = ['tools/oracle/cases_arith.json', 'tests/fixtures/arith_x.jsonl',
                  'tests/fixtures/arith_o.jsonl']
    before = [digest(path) for path in arithmetic]
    paths = ['tools/oracle/cases_math.json', 'tests/fixtures/math_x.jsonl',
             'tests/fixtures/math_o.jsonl']
    expected = [digest(path) for path in paths]
    original_o = [json.loads(line) for line in (ROOT / paths[2]).read_text().splitlines()][1:]
    for _ in range(2):
        for script in ('gen_cases_math.py', 'gen_route_o_math.py', 'gen_route_x_math.py'):
            command = [sys.executable, str(ROOT / 'tools/oracle' / script)]
            if script != 'gen_cases_math.py':
                command += ['--date', '2026-11-29']
            subprocess.run(command, cwd=ROOT, check=True)
        regenerated_o = [json.loads(line) for line in (ROOT / paths[2]).read_text().splitlines()][1:]
        assert [row.get('nominal') for row in regenerated_o] == [row.get('nominal') for row in original_o]
        assert [digest(path) for path in paths] == expected
        assert [digest(path) for path in arithmetic] == before
    from compare_math_routes import annotate_skips, components, measure, relative, tolerances
    cases = json.loads((ROOT / paths[0]).read_text())['cases']
    routes = [[json.loads(line) for line in (ROOT / path).read_text().splitlines()]
              for path in paths[1:]]
    measurements = measure(cases, routes[0][1:], routes[1][1:])
    for route, data in zip(('x', 'o'), routes):
        assert data[0]['tolerance_rel_by_function'] == tolerances(measurements, route)
    import copy
    annotated = copy.deepcopy(routes[0][1:])
    annotate_skips(cases, annotated, routes[1][1:])
    assert annotated == routes[0][1:]
    for case, x, o in zip(cases, routes[0][1:], routes[1][1:]):
        if case.get('undefined_derivative') or x['x_outcome'] != 'values' or o['o_outcome'] != 'values':
            continue
        limit = routes[0][0]['tolerance_rel_by_function'].get(case['function'], routes[0][0]['tolerance_rel'])
        for component, xv in components(x).items():
            if component not in x['x_skip']:
                error = relative(components(o)[component], xv)
                assert error is None or error <= limit, (case['id'], component, error)
    # Regression for tiny-domain differentiation: absolute steps cross zero.
    import mpmath as mp
    for case, row in zip(cases, routes[1][1:]):
        if case['function'] in ('ln', 'sqrt', 'cbrt') and case['nominals'][0] == 1e-300:
            value = mp.mpf(case['nominals'][0])
            derivative = {'ln': lambda: 1 / value,
                          'sqrt': lambda: 1 / (2 * mp.sqrt(value)),
                          'cbrt': lambda: 1 / (3 * mp.root(value, 3) ** 2)}[case['function']]()
            assert mp.almosteq(mp.mpf(row['derivatives'][0]), derivative)
    for case, row in zip(cases, routes[1][1:]):
        if case['function'] == 'gamma' and not case['composed']:
            value = mp.mpf(case['nominals'][0])
            expected_derivative = mp.gamma(value) * mp.digamma(value)
            error = abs(mp.mpf(row['derivatives'][0]) / expected_derivative - 1)
            assert error <= routes[1][0]['tolerance_rel']
    elapsed = time.monotonic() - start
    assert elapsed < 60, elapsed
    print(f'Two identical regenerations; arithmetic unchanged; measured tolerances verified ({elapsed:.2f}s).')


if __name__ == '__main__':
    main()
