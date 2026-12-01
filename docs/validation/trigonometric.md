# trigonometric

Functions:

- `sin`: Sine.
- `cos`: Cosine.
- `tan`: Tangent.
- `asin`: Arc sine.
- `acos`: Arc cosine.
- `atan`: Arc tangent.
- `atan2`: Two-argument arc tangent `atan2(y, x)`.

## What each function computes

- Sine. Derivative rule: cos(x).
- Cosine. Derivative rule: -sin(x).
- Tangent. Derivative rule: 1 + tan(x)^2.
- Arc sine. Derivative rule: 1/sqrt(1 - x^2).
- Arc cosine. Derivative rule: -1/sqrt(1 - x^2).
- Arc tangent. Derivative rule: 1/(1 + x^2).
- Two-argument arc tangent `atan2(y, x)`. Derivative rule: d/dy = x/(x^2 + y^2), d/dx = -y/(x^2 + y^2).

Operations with an undefined real derivative return NaN for it (U4), as `docs/derivatives.md` says. Rows of its table for this group:

| asin, acos | abs(x) >= 1 |
| atan2(y, x) | origin, and branch cut y == 0 with x < 0 |
| tan | odd multiples of pi/2 (no exact finite binary64 representation) |

## Where this comes from

- | lmfit/uncertainties | tag 3.2.4, commit 3045fe423e6d4e8f3f9d4baaa86dfa2376591c70 | BSD-3-Clause | source, tests, docs | behaviour to match; route X fixtures (computed by the Python package) |
- | mpmath | 1.3.0 | BSD-3-Clause | public API, metadata | route O, 50-digit differentiation and covariance quadratic form |
- | NumPy | 2.3.5 | BSD-3-Clause | public API, metadata | route X correlated_values backend |
- Source = committed independent oracle report; locator = docs/oracle-math.md,
- Cause citations: source = uncertainties 3.2.4; locator = core.py AffineScalarFunc.error_components and AffineScalarFunc.std_dev (lines 467-528); read = direct. Error components multiply a derivative by its input deviation; std_dev evaluates sqrt(sum(delta**2 for delta in self.error_components().values())). Squaring explains tiny_value and overflow_inf. Source = uncertainties 3.2.4; locator = umath_core.py fixed_derivatives, tanh (line 214); read = direct. The expression 1 - math.tanh(x) ** 2 explains saturated_zero and derivative_cancellation. Source = uncertainties 3.2.4; locator = umath_core.py num_deriv_funcs and dispatch (lines 61, 250-253), ops.py partial_derivative (lines 596-653); read = direct. Gamma is dispatched to a numerical central difference (shifted_f_plus - shifted_f_minus) / 2 / step, with step sqrt(epsilon)*abs(input), or sqrt(epsilon) at zero. This explains numerical_derivative and numerical_derivative_near_pole.
- Sources: uncertainties 3.2.4 public API; locator = gen_route_x_math.py function evaluate and generated raw endpoint rows; read = direct (API execution). mpmath 1.3.0 public API; locator = gen_route_o_math.py functions evaluate and rows; read = direct (API execution). Python math public API; locator = compare_math_routes.py function binary64; read = direct (API execution). Licence provenance is recorded in PROVENANCE.md.
- `sin`: source = uncertainties 3.2.4 (route X); locator: not recorded; read: not recorded
- `cos`: source = uncertainties 3.2.4 (route X); locator: not recorded; read: not recorded
- `tan`: source = uncertainties 3.2.4 (route X); locator: not recorded; read: not recorded
- `asin`: source = uncertainties 3.2.4 (route X); locator: not recorded; read: not recorded
- `acos`: source = uncertainties 3.2.4 (route X); locator: not recorded; read: not recorded
- `atan`: source = uncertainties 3.2.4 (route X); locator: not recorded; read: not recorded
- `atan2`: source = uncertainties 3.2.4 (route X); locator: not recorded; read: not recorded

## How we know it is right

- Route O (mpmath 1.3.0, 50 decimal digits): derivatives and values computed at 50 digits with no code shared with the crate. Replayed by `tests/replay_math.rs`.
- Route X (uncertainties 3.2.4, binary64): the Python package, same cases. Replayed by `tests/replay_math.rs`.
- Property and numerical routes of `tests/core.rs`: shared inputs cancel; central finite differences (step 1e-5, relative tolerance 1e-8, floor 1e-8) agree with the analytic derivatives.
- Tolerance rule of `docs/core-spec.md`: analytic comparisons use relative tolerance 1e-12 with an absolute floor of 1e-12. Replay tolerances come from the fixture headers, never from test code.

route O (mpmath 1.3.0, 50 decimal digits), route X (uncertainties 3.2.4, binary64).

## Measured

The numbers come from `validation-report.json`.

| function | route | cases | u4 endpoints | skipped components | max rel error | tolerance | error / tolerance | worst case |
|---|---|---|---|---|---|---|---|---|
| acos | o | 82 | 2 | 0 | 2.285e-15 | 1.000e-13 | 0.023 | 1442 |
| acos | x | 82 | 2 | 0 | 5.458e-15 | 1.000e-12 | 0.005 | 1442 |
| asin | o | 82 | 2 | 0 | 5.510e-15 | 1.000e-13 | 0.055 | 1349 |
| asin | x | 82 | 2 | 0 | 2.085e-15 | 1.000e-12 | 0.002 | 1349 |
| atan | o | 80 | 0 | 0 | 1.258e-15 | 1.000e-13 | 0.013 | 1518 |
| atan | x | 80 | 0 | 2 | 1.397e-15 | 1.000e-12 | 0.001 | 1518 |
| atan2 | o | 81 | 1 | 0 | 1.189e-14 | 1.000e-13 | 0.119 | 1607 |
| atan2 | x | 81 | 1 | 0 | 3.398e-15 | 1.000e-12 | 0.003 | 1607 |
| cos | o | 80 | 0 | 0 | 3.875e-16 | 1.000e-13 | 0.004 | 1197 |
| cos | x | 80 | 0 | 0 | 1.421e-15 | 1.000e-12 | 0.001 | 1197 |
| sin | o | 80 | 0 | 0 | 1.109e-14 | 1.000e-13 | 0.111 | 1121 |
| sin | x | 80 | 0 | 0 | 1.766e-14 | 1.000e-12 | 0.018 | 1121 |
| tan | o | 80 | 0 | 0 | 1.046e-15 | 1.000e-13 | 0.010 | 1277 |
| tan | x | 80 | 0 | 0 | 4.600e-15 | 1.000e-12 | 0.005 | 1277 |

Total cases, fixture math, route o: 565

Total cases, fixture math, route x: 565
