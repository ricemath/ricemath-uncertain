# hyperbolic

Functions:

- `sinh`: Hyperbolic sine.
- `cosh`: Hyperbolic cosine.
- `tanh`: Hyperbolic tangent.
- `asinh`: Inverse hyperbolic sine.
- `acosh`: Inverse hyperbolic cosine.
- `atanh`: Inverse hyperbolic tangent.

## What each function computes

- Hyperbolic sine. Derivative rule: cosh(x).
- Hyperbolic cosine. Derivative rule: sinh(x).
- Hyperbolic tangent. Derivative rule: 1 - tanh(x)^2.
- Inverse hyperbolic sine. Derivative rule: 1/sqrt(x^2 + 1).
- Inverse hyperbolic cosine. Derivative rule: 1/sqrt(x^2 - 1).
- Inverse hyperbolic tangent. Derivative rule: 1/(1 - x^2).

Operations with an undefined real derivative return NaN for it (U4), as `docs/derivatives.md` says. Rows of its table for this group:

| acosh | x <= 1 |
| atanh | abs(x) >= 1 |

## Where this comes from

- | lmfit/uncertainties | tag 3.2.4, commit 3045fe423e6d4e8f3f9d4baaa86dfa2376591c70 | BSD-3-Clause | source, tests, docs | behaviour to match; route X fixtures (computed by the Python package) |
- | mpmath | 1.3.0 | BSD-3-Clause | public API, metadata | route O, 50-digit differentiation and covariance quadratic form |
- | NumPy | 2.3.5 | BSD-3-Clause | public API, metadata | route X correlated_values backend |
- Source = committed independent oracle report; locator = docs/oracle-math.md,
- Cause citations: source = uncertainties 3.2.4; locator = core.py AffineScalarFunc.error_components and AffineScalarFunc.std_dev (lines 467-528); read = direct. Error components multiply a derivative by its input deviation; std_dev evaluates sqrt(sum(delta**2 for delta in self.error_components().values())). Squaring explains tiny_value and overflow_inf. Source = uncertainties 3.2.4; locator = umath_core.py fixed_derivatives, tanh (line 214); read = direct. The expression 1 - math.tanh(x) ** 2 explains saturated_zero and derivative_cancellation. Source = uncertainties 3.2.4; locator = umath_core.py num_deriv_funcs and dispatch (lines 61, 250-253), ops.py partial_derivative (lines 596-653); read = direct. Gamma is dispatched to a numerical central difference (shifted_f_plus - shifted_f_minus) / 2 / step, with step sqrt(epsilon)*abs(input), or sqrt(epsilon) at zero. This explains numerical_derivative and numerical_derivative_near_pole.
- Sources: uncertainties 3.2.4 public API; locator = gen_route_x_math.py function evaluate and generated raw endpoint rows; read = direct (API execution). mpmath 1.3.0 public API; locator = gen_route_o_math.py functions evaluate and rows; read = direct (API execution). Python math public API; locator = compare_math_routes.py function binary64; read = direct (API execution). Licence provenance is recorded in PROVENANCE.md.
- `sinh`: source = uncertainties 3.2.4 (route X); locator: not recorded; read: not recorded
- `cosh`: source = uncertainties 3.2.4 (route X); locator: not recorded; read: not recorded
- `tanh`: source = uncertainties 3.2.4 (route X); locator: not recorded; read: not recorded
- `asinh`: source = uncertainties 3.2.4 (route X); locator: not recorded; read: not recorded
- `acosh`: source = uncertainties 3.2.4 (route X); locator: not recorded; read: not recorded
- `atanh`: source = uncertainties 3.2.4 (route X); locator: not recorded; read: not recorded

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
| acosh | o | 81 | 1 | 0 | 3.576e-16 | 1.000e-13 | 0.004 | 1996 |
| acosh | x | 81 | 1 | 0 | 4.163e-16 | 1.000e-12 | 0.000 | 1990 |
| asinh | o | 80 | 0 | 0 | 1.202e-15 | 1.000e-13 | 0.012 | 1924 |
| asinh | x | 80 | 0 | 0 | 2.932e-16 | 1.000e-12 | 0.000 | 1928 |
| atanh | o | 82 | 2 | 0 | 2.245e-15 | 1.000e-13 | 0.022 | 2075 |
| atanh | x | 82 | 2 | 0 | 2.433e-15 | 1.000e-12 | 0.002 | 2075 |
| cosh | o | 80 | 0 | 0 | 2.176e-16 | 1.000e-13 | 0.002 | 1733 |
| cosh | x | 80 | 0 | 2 | 3.483e-16 | 1.000e-12 | 0.000 | 1754 |
| sinh | o | 80 | 0 | 0 | 2.169e-16 | 1.000e-13 | 0.002 | 1630 |
| sinh | x | 80 | 0 | 2 | 2.725e-16 | 1.000e-12 | 0.000 | 1652 |
| tanh | o | 80 | 0 | 0 | 4.146e-16 | 1.000e-13 | 0.004 | 1799 |
| tanh | x | 80 | 0 | 54 | 2.397e-11 | 2.397e-10 | 0.100 | 1791 |

Total cases, fixture math, route o: 483

Total cases, fixture math, route x: 483
