#!/usr/bin/env python3
"""Measure routes and binary64 math against mpmath; no crate calls."""
import json
import math
from pathlib import Path
import mpmath as mp

ROOT = Path(__file__).resolve().parents[2]


def binary64(node, values):
    if 'input' in node:
        return values[node['input']]
    if 'constant' in node:
        return node['constant']
    args = [binary64(arg, values) for arg in node['args']]
    op = node['op']
    a = args[0]
    if op == 'add':
        return a + args[1]
    if op == 'sub':
        return a - args[1]
    if op == 'mul':
        return a * args[1]
    if op == 'div':
        return a / args[1]
    if op in ('powi', 'powf', 'pow'):
        return math.pow(*args)
    if op == 'abs':
        return abs(a)
    if op == 'log2':
        return math.log2(a)
    name = {'ln': 'log', 'ln_1p': 'log1p', 'exp_m1': 'expm1'}.get(op, op)
    return getattr(math, name)(*args)


def relative(actual, expected):
    actual, expected = mp.mpf(actual), mp.mpf(expected)
    if not (mp.isfinite(actual) and mp.isfinite(expected)):
        return None
    return abs(actual - expected) / (abs(expected) if expected else 1)


COMPONENTS = ('nominal', 'std_dev', 'd0', 'd1')
SKIP_REASONS = ('tiny_value', 'saturated_zero', 'numerical_derivative_near_pole')
COMPARISON = 'error = abs(O - X) / abs(X) when X != 0; abs(O - X) when X == 0'


def components(row):
    return dict(zip(COMPONENTS, [row['nominal'], row['std_dev'], *row['derivatives']]))


def skip_reason(case, component, x, o):
    x, o = mp.mpf(x), mp.mpf(o)
    if component == 'nominal':
        return None
    if component == 'std_dev' and abs(o) < mp.mpf('1e-150'):
        return 'tiny_value'
    if x == 0 and abs(o) < mp.mpf('1e-15'):
        return 'saturated_zero'
    value = mp.mpf(case['nominals'][0])
    if (case['function'] == 'gamma' and component in ('d0', 'std_dev')
            and abs(value - min(0, mp.nint(value))) < mp.mpf('1e-6')):
        return 'numerical_derivative_near_pole'
    return None


def annotate_skips(cases, x_rows, o_rows):
    """Fail closed before any fixture is written; never consult the crate."""
    counts = {}
    for case, x, o in zip(cases, x_rows, o_rows):
        if case.get('undefined_derivative'):
            continue
        total, skipped = counts.get(case['function'], (0, 0))
        x['x_skip'] = {}
        if x['x_outcome'] == o['o_outcome'] == 'values':
            for component, xv in components(x).items():
                ov = components(o)[component]
                error = relative(ov, xv)
                if error is None:
                    continue
                if error > mp.mpf('1e-9') or (mp.mpf(xv) == 0 and mp.mpf(ov) != 0):
                    reason = skip_reason(case, component, xv, ov)
                    if reason is None:
                        raise SystemExit(f"unmatched case {case['id']} {component}: X={xv} O={ov}")
                    x['x_skip'][component] = reason
        counts[case['function']] = (total + 1, skipped + bool(x['x_skip']))
    for function, (total, skipped) in counts.items():
        if skipped * 10 > total:
            raise SystemExit(f"skip limit exceeded: {function}: {skipped}/{total} rows")


def measure(cases, x_rows, o_rows):
    mp.mp.dps = 50
    measurements = {c['function']: {'nominal': mp.mpf(0), 'std_dev': mp.mpf(0),
                                   'derivatives': [mp.mpf(0), mp.mpf(0)],
                                   'math': mp.mpf(0), 'paired': 0, 'math_cases': 0,
                                   'compared': 0, 'skipped': dict.fromkeys(SKIP_REASONS, 0),
                                   'worst': None}
                    for c in cases}
    if x_rows is None:
        x_rows = [{} for _ in cases]
    assert len(cases) == len(x_rows) == len(o_rows)
    for case, x, o in zip(cases, x_rows, o_rows):
        entry = measurements[case['function']]
        if o['o_outcome'] != 'values':
            continue
        if x.get('x_outcome') == 'values':
            entry['paired'] += 1
            for component, xv in components(x).items():
                if component in x.get('x_skip', {}):
                    entry['skipped'][x['x_skip'][component]] += 1
                    continue
                error = relative(components(o)[component], xv)
                if error is not None:
                    previous = max(entry['nominal'], entry['std_dev'], *entry['derivatives'])
                    if error > previous:
                        entry['worst'] = (case['id'], component)
                    entry['compared'] += 1
                    if component.startswith('d') and component != 'std_dev':
                        i = int(component[1:])
                        entry['derivatives'][i] = max(entry['derivatives'][i], error)
                    else:
                        entry[component] = max(entry[component], error)
        try:
            from gen_route_o_math import evaluate
            node = case['expression']['args'][0] if case['composed'] else case['expression']
            value = binary64(node, case['nominals'])
            reference = evaluate(node, tuple(mp.mpf(x) for x in case['nominals']))
        except (ValueError, OverflowError, ZeroDivisionError):
            continue
        error = relative(value, reference)
        if error is not None:
            entry['math_cases'] += 1
            entry['math'] = max(entry['math'], error)
    return measurements


def tolerances(measurements, route):
    result = {}
    for function, entry in measurements.items():
        if route == 'x':
            error = max(entry['nominal'], entry['std_dev'], *entry['derivatives'])
            if 10 * error > mp.mpf('1e-9'):
                raise SystemExit(f"tolerance limit exceeded: {function} case/component {entry['worst']}")
            if error > mp.mpf('1e-13'):
                result[function] = float(10 * error)
        elif entry['math'] > mp.mpf('1.25e-14'):
            result[function] = float(8 * entry['math'])
    return result


def table(measurements):
    print('| function | nominal (X expected) | std dev (X expected) | d0 (X expected) | d1 (X expected) | math/O | paired | math cases |')
    print('|---|---:|---:|---:|---:|---:|---:|---:|')
    for function, entry in measurements.items():
        numbers = [entry['nominal'], entry['std_dev'], *entry['derivatives'], entry['math']]
        print('| ' + function + ' | ' + ' | '.join(f'{float(x):.9e}' for x in numbers)
              + f" | {entry['paired']} | {entry['math_cases']} |")
    for route in ('x', 'o'):
        print(f'Route {route.upper()} overrides: ' + json.dumps(tolerances(measurements, route), sort_keys=True))


def main():
    cases = json.loads((ROOT / 'tools/oracle/cases_math.json').read_text())['cases']
    routes = [[json.loads(line) for line in (ROOT / f'tests/fixtures/math_{r}.jsonl').read_text().splitlines()]
              for r in ('x', 'o')]
    for rows in routes:
        assert [row['id'] for row in rows[1:]] == [case['id'] for case in cases]
    table(measure(cases, routes[0][1:], routes[1][1:]))


if __name__ == '__main__':
    main()
