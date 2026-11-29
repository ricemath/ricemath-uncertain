#!/usr/bin/env python3
"""Route X: raw uncertainties behavior, including endpoint exceptions."""
import argparse
from datetime import date
import json
import math
from pathlib import Path
import uncertainties as unc
from uncertainties import umath

ROOT = Path(__file__).resolve().parents[2]
VERSION = '3'


def evaluate(node, inputs):
    if 'input' in node:
        return inputs[node['input']]
    if 'constant' in node:
        return node['constant']
    args = [evaluate(arg, inputs) for arg in node['args']]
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
        return 2 ** a
    if op == 'cbrt':
        # Real root on both signs; zero follows the package power behavior.
        return -((-a) ** (1 / 3)) if a.nominal_value < 0 else a ** (1 / 3)
    if op in ('powi', 'powf', 'pow'):
        return a ** args[1]
    if op == 'log2':
        return umath.log(a, 2)
    if op == 'log':
        return umath.log(a, args[1])
    if op == 'abs':
        return abs(a)
    name = {'ln': 'log', 'ln_1p': 'log1p', 'exp_m1': 'expm1'}.get(op, op)
    return getattr(umath, name)(*args)


def encode(value):
    if math.isnan(value):
        return 'NaN'
    return str(value)


def rows(cases):
    for case in cases:
        row = {'id': case['id'], 'function': case['function']}
        try:
            inputs = unc.correlated_values(case['nominals'], case['covariance'])
            result = evaluate(case['expression'], inputs)
            independent = [unc.ufloat(x, 1) for x in case['nominals']]
            partials = evaluate(case['expression'], independent).derivatives
            row.update(x_outcome='values', nominal=encode(result.nominal_value),
                       std_dev=encode(result.std_dev),
                       derivatives=[encode(partials.get(x, 0.0)) for x in independent])
        except (ValueError, ZeroDivisionError, OverflowError) as exc:
            row.update(x_outcome='raises', exception=type(exc).__name__)
        yield row


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--date', default=date.today().isoformat())
    args = parser.parse_args()
    date.fromisoformat(args.date)
    assert unc.__version__ == '3.2.4'
    cases = json.loads((ROOT / 'tools/oracle/cases_math.json').read_text())['cases']
    answers = list(rows(cases))
    # Comparison computes tolerances from these fresh answers and independent O.
    from compare_math_routes import COMPARISON_X, assign_skips, measure, tolerances
    from gen_route_o_math import rows as o_rows
    references = list(o_rows(cases))
    assign_skips(cases, answers, references)
    measurements = measure(cases, answers, references)
    header = {'generator': 'gen_route_x_math.py', 'version': VERSION,
              'backend': 'uncertainties 3.2.4', 'precision': 'binary64',
              'date': args.date, 'comparison': COMPARISON_X, 'tolerance_rel': 1e-12,
              'tolerance_rel_by_function': tolerances(measurements, 'x')}
    with (ROOT / 'tests/fixtures/math_x.jsonl').open('w') as stream:
        for row in [header, *answers]:
            stream.write(json.dumps(row, allow_nan=False) + '\n')


if __name__ == '__main__':
    main()
