#!/usr/bin/env python3
"""Write the measured math oracle report from committed inputs and outputs."""
import argparse
import io
import json
from contextlib import redirect_stdout
from pathlib import Path

from compare_math_routes import measure, table, tolerances
from gen_cases_math import EDGES

ROOT = Path(__file__).resolve().parents[2]
DOMAINS = {
    'exp': 'real; finite binary64 outputs below overflow', 'exp2': 'real; finite binary64 outputs below overflow',
    'exp_m1': 'real', 'ln': 'x > 0', 'ln_1p': 'x > -1', 'log10': 'x > 0', 'log2': 'x > 0',
    'log': 'x > 0; base > 0, base != 1 (constant base)', 'sqrt': 'x >= 0', 'cbrt': 'real',
    'powi': 'real base, integer exponent; nonzero base for negative exponent',
    'powf': 'positive base, constant real exponent', 'pow': 'positive base, uncertain real exponent',
    'sin': 'real', 'cos': 'real', 'tan': 'real except odd multiples of pi/2',
    'asin': '[-1, 1]', 'acos': '[-1, 1]', 'atan': 'real',
    'atan2': '(y, x) plane; origin singular, branch cut on negative x axis',
    'sinh': 'real', 'cosh': 'real', 'tanh': 'real', 'asinh': 'real',
    'acosh': 'x >= 1', 'atanh': '-1 < x < 1', 'hypot': 'real plane; origin singular',
    'abs': 'real; cusp at zero', 'erf': 'real', 'erfc': 'real',
    'gamma': 'real excluding nonpositive integers (poles)',
}
REASONS = {
    'exp': 'The package squares binary64 error components; tiny standard deviations underflow to zero.',
    'exp2': 'The package squares binary64 error components; tiny standard deviations underflow to zero.',
    'ln': 'At very large inputs, squaring tiny binary64 error components underflows to zero.',
    'log10': 'At very large inputs, squaring tiny binary64 error components underflows to zero.',
    'log2': 'At very large inputs, squaring tiny binary64 error components underflows to zero.',
    'log': 'At very large inputs, squaring tiny binary64 error components underflows to zero.',
    'cbrt': 'Large input gives a tiny derivative whose squared binary64 error component underflows; the exponent 1/3 is also rounded.',
    'erf': 'At large magnitude, squared binary64 error components underflow to zero.',
    'erfc': 'At large magnitude, squared binary64 error components underflow to zero.',
    'tanh': 'At saturated inputs the package derivative is zero, while the high-precision closed form remains nonzero.',
    'gamma': 'The package uses numerical differentiation, which loses accuracy very close to poles.',
}


def write_corrections(previous_o, current_rows, correction_section):
    """Print the correction audit, preserving it on later regenerations."""
    if previous_o:
        before = [json.loads(line) for line in previous_o.read_text().splitlines()][1:]
        after = current_rows
        assert len(before) == len(after)
        changes = []
        for old, new in zip(before, after):
            assert {k: v for k, v in old.items() if k not in ('derivatives', 'std_dev')} == {k: v for k, v in new.items() if k not in ('derivatives', 'std_dev')}
            if old != new:
                changes.append((old, new))
        print(f'{len(changes)} value lines changed. A comparison of all rows against the pre-correction fixture proved that every nominal and every field other than derivatives/std_dev is unchanged.\n')
        print('| Case | Function | Component | Old value | New value |\n|---|---|---|---|---|')
        for old, new in changes:
            for component, previous, current in (('std_dev', old['std_dev'], new['std_dev']), *((f'd{i}', a, b) for i, (a, b) in enumerate(zip(old['derivatives'], new['derivatives'])))):
                if previous != current:
                    print(f"| {new['id']} | {new['function']} | {component} | {previous} | {current} |")
    elif correction_section:
        print(correction_section.strip())
    else:
        raise SystemExit('First correction report requires --previous-o')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--previous-o', type=Path, help='old O fixture for the correction audit')
    args = parser.parse_args()
    prior_report = (ROOT / 'docs/oracle-math.md').read_text()
    correction_section = prior_report.split('## Route O corrections\n', 1)[1].split('\n## ', 1)[0] if '## Route O corrections\n' in prior_report else None
    cases = json.loads((ROOT / 'tools/oracle/cases_math.json').read_text())['cases']
    routes = [[json.loads(line) for line in (ROOT / f'tests/fixtures/math_{r}.jsonl').read_text().splitlines()]
              for r in ('x', 'o')]
    measurements = measure(cases, routes[0][1:], routes[1][1:])
    out = io.StringIO()
    with redirect_stdout(out):
        print('# Math oracle fixtures\n')
        print(f'{len(cases)} cases; 31 functions, 80 regular cases each (16 correlated compositions), plus 14 singular endpoints. No crate math implementation is called.\n')
        print('## Domains and edge probes\n')
        print('Seed 20261129. Interior samples and all four arithmetic compositions supplement these explicit probes. Dyadic Gram covariance forms include independent, positive and negative correlation. Powers include negative, zero and positive integer exponents; real powers use constant and uncertain half-integer exponents. Binary functions cover all quadrants through the signed second argument.\n')
        print('| Function | Domain | Explicit probes |\n|---|---|---|')
        for function, points in EDGES.items():
            print(f'| {function} | {DOMAINS[function]} | {", ".join(map(str, points))} |')
        print('\n## Raw endpoint outcomes\n')
        print('Revision 2 supersedes the original blanket NaN fixture criterion. `undefined_derivative` labels mathematical singular probes; it does not force an oracle answer. Route X exceptions and finite derivatives are preserved. Endpoint X rows are excluded from crate replay comparisons. U4 must be checked by later crate tests in `tests/u4_endpoints.rs`. Route O supplies a nominal only where finite, without inventing singular derivatives.\n')
        print('| Function | Inputs | X outcome / partials | O outcome / nominal |\n|---|---|---|---|')
        for case, x, o in zip(cases, routes[0][1:], routes[1][1:]):
            if case.get('undefined_derivative'):
                print(f"| {case['function']} | {case['nominals']} | {x['x_outcome']}: {x.get('exception', x.get('derivatives'))} | {o['o_outcome']}: {o.get('nominal', o.get('exception'))} |")
        print('\n## Function formulas and independence\n')
        print('X uses native umath functions where available: expm1 for exp_m1, log1p for ln_1p, log(x, base) for log, and native erfc and gamma. exp2(x) = 2**x; log2(x) = umath.log(x, 2); cbrt(x) = sign(x)*abs(x)**(1/3), selecting the sign from the nominal, including package power behavior at zero. Integer and real powers use the package power operator; abs uses its absolute-value operator. No custom derivative is supplied to X.\n')
        print('O independently maps to mpmath functions and differentiates the full expression in a normalized coordinate x=x0+abs(x0)*t (unit scale at zero). Version 3 checks each derivative at P and 2P decimal digits, starting at P=100 and doubling through P=3200 until relative agreement reaches 40 significant digits. Exact zeros are accepted only at P=3200; an unstable partial names the case and exits 1. Coordinates absent from an expression differentiate an exact constant. Stable partials feed the full covariance quadratic form. Nominals and output strings retain 50-digit precision; neither X nor crate math code is called.\n')
        print('## Route O corrections\n')
        write_corrections(args.previous_o, routes[1][1:], correction_section)
        print('\n## Route X regeneration blocker\n')
        print('With corrected O, the proposed X-denominator comparison rejects case 1775 (tanh input 10.548380262286429), component std_dev: X=6.883246195243942e-10, O=6.8832464197667742306463972002915548520845545435391e-10, relative error=3.2618742067628356e-8. None of the closed skip rules applies: O is above 1e-150, X is nonzero, and the function is not gamma. Generation exited 1 and the X fixture remains version 2. Route X component skips, tight tolerances and the new replay contract remain blocked; the following table still uses the existing version-2 comparison.\n')
        print('## Measured tolerance table\n')
        print('For expected nonzero values, error = abs(actual-expected)/abs(expected); expected zero uses absolute error. Maximum finite discrepancies are measured across all regular cases; endpoint outcomes and nonfinite pairs are excluded. The paired column counts regular value rows, even when a component overflows; math cases counts finite nominal comparisons. Python math is evaluated on the function itself before any surrounding arithmetic, against the corresponding 50-digit function value.\n')
        table(measurements)
        print('\nDefaults: X 1e-12, O 1e-13. X override = 10*a when a > 1e-13, where a is the largest of the four X/O columns. O override = 8*b when b > 1.25e-14, where b is math/O. Only these rules write overrides.\n')
        print('| Route | Function | Measure | Tolerance | Reason |\n|---|---|---:|---:|---|')
        for route in ('x', 'o'):
            for function, tolerance in tolerances(measurements, route).items():
                e = measurements[function]
                value = max(e['nominal'], e['std_dev'], *e['derivatives']) if route == 'x' else e['math']
                reason = REASONS.get(function, 'Measured binary64 rounding and cancellation over the composed cases.')
                print(f'| {route.upper()} | {function} | {float(value):.17g} | {tolerance:.17g} | {reason} |')
        print('Large X tolerances reflect raw package limitations at extreme probes; they are not evidence of high crate accuracy. Later replay should report component maxima, retain the tighter O check, and exclude nonfinite pairs and endpoint X comparisons. No larger O tolerance was measured.\n')
        print('## Reproduction\n\nUse the exact versions in tools/oracle/requirements.txt. Regenerate route O with gen_route_o_math.py --date 2026-11-29; run the Rust fixture tests and tools/gate.sh. Route X regeneration remains blocked as documented above.')
        print('The verifier regenerates twice with the same date, checks identical bytes, checks arithmetic files remain unchanged, checks measured header overrides and analytically checks tiny-domain derivatives. The Rust test only reads committed files and runs without Python or network. Copy the printed comparison table into the final commit message; the launcher owns commits in this session.\n')
        print('Sources: uncertainties 3.2.4 public API; locator = gen_route_x_math.py function evaluate and generated raw endpoint rows; read = direct (API execution). mpmath 1.3.0 public API; locator = gen_route_o_math.py functions evaluate and rows; read = direct (API execution). Python math public API; locator = compare_math_routes.py function binary64; read = direct (API execution). Licence provenance is recorded in PROVENANCE.md.\n')
    (ROOT / 'docs/oracle-math.md').write_text(out.getvalue())


if __name__ == '__main__':
    main()

