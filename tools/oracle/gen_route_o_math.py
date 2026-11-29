#!/usr/bin/env python3
"""Route O: 50-digit real functions, differentiation and covariance form.

No route X evaluation is imported. Singular endpoints have no finite derivative;
nonfinite real nominals are recorded as outcomes, not fabricated oracle values.
"""
import argparse
from datetime import date
import json
from pathlib import Path
import mpmath as mp

ROOT = Path(__file__).resolve().parents[2]
VERSION = '2'


def evaluate(node, values):
    if 'input' in node:
        return values[node['input']]
    if 'constant' in node:
        return mp.mpf(node['constant'])
    args = [evaluate(arg, values) for arg in node['args']]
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
    if op == 'exp2':
        return mp.power(2, a)
    if op == 'cbrt':
        return mp.sign(a) * mp.root(abs(a), 3)
    if op in ('powi', 'powf', 'pow'):
        return mp.power(*args)
    if op == 'log2':
        return mp.log(a, 2)
    name = {'ln': 'log', 'ln_1p': 'log1p', 'exp_m1': 'expm1', 'abs': 'fabs'}.get(op, op)
    return getattr(mp, name)(*args)


def encode(value):
    if mp.isnan(value):
        return 'NaN'
    if mp.isinf(value):
        return 'inf' if value > 0 else '-inf'
    return mp.nstr(value, 50)


def rows(cases):
    assert mp.__version__ == '1.3.0'
    mp.mp.dps = 50
    for case in cases:
        values = tuple(mp.mpf(x) for x in case['nominals'])
        f = lambda *x: evaluate(case['expression'], x)
        row = {'id': case['id'], 'function': case['function']}
        try:
            nominal = f(*values)
        except (ValueError, ZeroDivisionError) as exc:
            if not case.get('undefined_derivative'):
                raise
            row.update(o_outcome='raises', exception=type(exc).__name__)
            yield row
            continue
        if not mp.isfinite(nominal):
            row.update(o_outcome='nonfinite_nominal', nominal=encode(nominal))
        elif case.get('undefined_derivative'):
            # Differentiate only on the open differentiable domain. A symmetric
            # finite-difference at a cusp would invent a derivative (e.g. abs(0)).
            row.update(o_outcome='undefined_derivative', nominal=encode(nominal))
        else:
            derivatives = [
                mp.diff(lambda t: f(*(values[:i] + (value + (abs(value) or 1) * t,)
                                      + values[i + 1:])), 0, addprec=20) / (abs(value) or 1)
                for i, value in enumerate(values)]
            if case['function'] in ('tanh', 'erf', 'erfc'):
                x = values[0]
                if case['function'] == 'tanh':
                    d = 1 / mp.cosh(x) ** 2
                else:
                    d = 2 * mp.exp(-x * x) / mp.sqrt(mp.pi)
                    if case['function'] == 'erfc':
                        d = -d
                if case['composed']:
                    node = case['expression']
                    a = evaluate(node['args'][0], values)
                    b = evaluate(node['args'][1], values)
                    op = node['op']
                    d = {'add': lambda: d + 1, 'sub': lambda: d - 1,
                         'mul': lambda: d * b + a,
                         'div': lambda: (d * b - a) / b ** 2}[op]()
                derivatives = [d, mp.mpf(0)]
            variance = mp.fsum(derivatives[i] * mp.mpf(cov) * derivatives[j]
                               for i, line in enumerate(case['covariance'])
                               for j, cov in enumerate(line))
            row.update(o_outcome='values', nominal=encode(nominal),
                       std_dev=encode(mp.sqrt(variance)),
                       derivatives=[encode(x) for x in derivatives])
        yield row


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--date', default=date.today().isoformat())
    args = parser.parse_args()
    date.fromisoformat(args.date)
    cases = json.loads((ROOT / 'tools/oracle/cases_math.json').read_text())['cases']
    answers = list(rows(cases))
    # Only the math-vs-mpmath measurement is needed for the O tolerance.
    from compare_math_routes import measure, tolerances
    measurements = measure(cases, None, answers)
    header = {'generator': 'gen_route_o_math.py', 'version': VERSION,
              'backend': 'mpmath 1.3.0', 'precision': '50 decimal digits',
              'date': args.date, 'tolerance_rel': 1e-13,
              'tolerance_rel_by_function': tolerances(measurements, 'o')}
    with (ROOT / 'tests/fixtures/math_o.jsonl').open('w') as stream:
        for row in [header, *answers]:
            stream.write(json.dumps(row, allow_nan=False) + '\n')


if __name__ == '__main__':
    main()
