#!/usr/bin/env python3
"""Write the measured math oracle report from committed inputs and outputs."""
from contextlib import redirect_stdout
import io
import json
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


def main():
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
        print('O independently maps to mpmath functions, using sign(x)*root(abs(x),3) for the real cube root and log(x,2) for log2. It differentiates the full expression at 50 decimal digits with mp.diff, in a normalized coordinate x = x0 + abs(x0)*t (unit scale at zero), and 20 extra working bits. Saturated-function derivatives use stable closed forms: tanh derivative = 1/cosh(x)^2, erf derivative = 2*exp(-x^2)/sqrt(pi), erfc derivative = -2*exp(-x^2)/sqrt(pi), with the surrounding arithmetic differentiated analytically. It forms the full covariance quadratic form for standard deviation. No X evaluator or derivative code is shared.\n')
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
        print('\nLarge X tolerances reflect raw package limitations at extreme probes; they are not evidence of high crate accuracy. Later replay should report component maxima, retain the tighter O check, and exclude nonfinite pairs and endpoint X comparisons. No larger O tolerance was measured.\n')
        print('## Reproduction\n\nUse the exact versions in tools/oracle/requirements.txt (generator-only dependencies). From the repository root:\n\n```sh\n.venv/bin/python tools/oracle/gen_cases_math.py\n.venv/bin/python tools/oracle/gen_route_o_math.py --date 2026-11-29\n.venv/bin/python tools/oracle/gen_route_x_math.py --date 2026-11-29\n.venv/bin/python tools/oracle/compare_math_routes.py\n.venv/bin/python tools/oracle/verify_math_oracles.py\n.venv/bin/python tools/oracle/write_math_report.py\nnice -n 10 cargo test --offline -j 2 --test fixtures_math math_fixture_headers_and_counts\nnice -n 10 tools/gate.sh\n```\n')
        print('The verifier regenerates twice with the same date, checks identical bytes, checks arithmetic files remain unchanged, checks measured header overrides and analytically checks tiny-domain derivatives. The Rust test only reads committed files and runs without Python or network. Copy the printed comparison table into the final commit message; the launcher owns commits in this session.\n')
        print('Sources: uncertainties 3.2.4 public API; locator = gen_route_x_math.py function evaluate and generated raw endpoint rows; read = direct (API execution). mpmath 1.3.0 public API; locator = gen_route_o_math.py functions evaluate and rows; read = direct (API execution). Python math public API; locator = compare_math_routes.py function binary64; read = direct (API execution). Licence provenance is recorded in PROVENANCE.md.')
    (ROOT / 'docs/oracle-math.md').write_text(out.getvalue())


if __name__ == '__main__':
    main()
