# arithmetic

Functions:

- `add`: Sum `a + b` of two values.
- `sub`: Difference `a - b`.
- `mul`: Product `a * b`.
- `div`: Quotient `a / b`.
- `neg`: Negation `-a`.

## What each function computes

- Sum `a + b` of two values. Derivative rule: d/da = 1, d/db = 1.
- Difference `a - b`. Derivative rule: d/da = 1, d/db = -1.
- Product `a * b`. Derivative rule: d/da = b, d/db = a.
- Quotient `a / b`. Derivative rule: d/da = 1/b, d/db = -a/b^2.
- Negation `-a`. Derivative rule: d/da = -1.

Operations with an undefined real derivative return NaN for it (U4), as `docs/derivatives.md` says. Rows of its table for this group:

(no row for this group; every finite real argument has a defined derivative)

## Where this comes from

- | lmfit/uncertainties | tag 3.2.4, commit 3045fe423e6d4e8f3f9d4baaa86dfa2376591c70 | BSD-3-Clause | source, tests, docs | behaviour to match; route X fixtures (computed by the Python package) |
- | mpmath | 1.3.0 | BSD-3-Clause | public API, metadata | route O, 50-digit differentiation and covariance quadratic form |
- | NumPy | 2.3.5 | BSD-3-Clause | public API, metadata | route X correlated_values backend |
- Source = committed independent oracle report; locator = docs/oracle-math.md,
- Sources: uncertainties 3.2.4 public API; locator = gen_route_x_math.py function evaluate and generated raw endpoint rows; read = direct (API execution). mpmath 1.3.0 public API; locator = gen_route_o_math.py functions evaluate and rows; read = direct (API execution). Python math public API; locator = compare_math_routes.py function binary64; read = direct (API execution). Licence provenance is recorded in PROVENANCE.md.
- `add`: source = uncertainties 3.2.4 (route X); locator: not recorded; read: not recorded
- `sub`: source = uncertainties 3.2.4 (route X); locator: not recorded; read: not recorded
- `mul`: source = uncertainties 3.2.4 (route X); locator: not recorded; read: not recorded
- `div`: source = uncertainties 3.2.4 (route X); locator: not recorded; read: not recorded
- `neg`: source = uncertainties 3.2.4 (route X); locator: not recorded; read: not recorded

## How we know it is right

- Route O (mpmath 1.3.0, 50 decimal digits): derivatives and values computed at 50 digits with no code shared with the crate. Replayed by `tests/replay_arith.rs`.
- Route X (uncertainties 3.2.4, binary64): the Python package, same cases. Replayed by `tests/replay_arith.rs`.
- Property and numerical routes of `tests/core.rs`: shared inputs cancel; central finite differences (step 1e-5, relative tolerance 1e-8, floor 1e-8) agree with the analytic derivatives.
- Tolerance rule of `docs/core-spec.md`: analytic comparisons use relative tolerance 1e-12 with an absolute floor of 1e-12. Replay tolerances come from the fixture headers, never from test code.

route O (mpmath 1.3.0, 50 decimal digits), route X (uncertainties 3.2.4, binary64).

## Measured

The numbers come from `validation-report.json`.

| function | route | cases | u4 endpoints | skipped components | max rel error | tolerance | error / tolerance | worst case |
|---|---|---|---|---|---|---|---|---|
| add | o | 342 | 0 | 0 | 3.164e-15 | 1.000e-13 | 0.032 | 607 |
| add | x | 342 | 0 | 0 | 1.240e-15 | 1.000e-12 | 0.001 | 499 |
| div | o | 682 | 0 | 0 | 1.719e-15 | 1.000e-13 | 0.017 | 1547 |
| div | x | 682 | 0 | 0 | 2.115e-15 | 1.000e-12 | 0.002 | 1601 |
| mul | o | 512 | 0 | 0 | 0.000e+00 | 1.000e-13 | 0.000 | - |
| mul | x | 512 | 0 | 0 | 1.047e-15 | 1.000e-12 | 0.001 | 766 |
| neg | o | 171 | 0 | 0 | 0.000e+00 | 1.000e-13 | 0.000 | - |
| neg | x | 171 | 0 | 0 | 3.553e-16 | 1.000e-12 | 0.000 | 652 |
| sub | o | 341 | 0 | 0 | 0.000e+00 | 1.000e-13 | 0.000 | - |
| sub | x | 341 | 0 | 0 | 1.192e-15 | 1.000e-12 | 0.001 | 853 |

Total cases, fixture arith, route o: 2048

Total cases, fixture arith, route x: 2048
