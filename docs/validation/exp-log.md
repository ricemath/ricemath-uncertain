# exp-log

Functions:

- `exp`: e^x.
- `exp2`: 2^x.
- `exp_m1`: e^x - 1, accurate near zero.
- `ln`: Natural logarithm.
- `ln_1p`: ln(1 + x), accurate near zero.
- `log10`: Base-10 logarithm.
- `log2`: Base-2 logarithm.
- `log`: Logarithm with a constant base argument.

## What each function computes

- e^x. Derivative rule: exp(x).
- 2^x. Derivative rule: 2^x ln 2.
- e^x - 1, accurate near zero. Derivative rule: exp(x).
- Natural logarithm. Derivative rule: 1/x.
- ln(1 + x), accurate near zero. Derivative rule: 1/(1 + x).
- Base-10 logarithm. Derivative rule: 1/(x ln 10).
- Base-2 logarithm. Derivative rule: 1/(x ln 2).
- Logarithm with a constant base argument. Derivative rule: 1/(x ln base).

Operations with an undefined real derivative return NaN for it (U4), as `docs/derivatives.md` says. Rows of its table for this group:

| ln, log2, log10 | x <= 0 |
| log(base) | x <= 0, base <= 0, or base == 1 |
| ln_1p | x <= -1 |

## Where this comes from

- | lmfit/uncertainties | tag 3.2.4, commit 3045fe423e6d4e8f3f9d4baaa86dfa2376591c70 | BSD-3-Clause | source, tests, docs | behaviour to match; route X fixtures (computed by the Python package) |
- | mpmath | 1.3.0 | BSD-3-Clause | public API, metadata | route O, 50-digit differentiation and covariance quadratic form |
- | NumPy | 2.3.5 | BSD-3-Clause | public API, metadata | route X correlated_values backend |
- Source = committed independent oracle report; locator = docs/oracle-math.md,
- Cause citations: source = uncertainties 3.2.4; locator = core.py AffineScalarFunc.error_components and AffineScalarFunc.std_dev (lines 467-528); read = direct. Error components multiply a derivative by its input deviation; std_dev evaluates sqrt(sum(delta**2 for delta in self.error_components().values())). Squaring explains tiny_value and overflow_inf. Source = uncertainties 3.2.4; locator = umath_core.py fixed_derivatives, tanh (line 214); read = direct. The expression 1 - math.tanh(x) ** 2 explains saturated_zero and derivative_cancellation. Source = uncertainties 3.2.4; locator = umath_core.py num_deriv_funcs and dispatch (lines 61, 250-253), ops.py partial_derivative (lines 596-653); read = direct. Gamma is dispatched to a numerical central difference (shifted_f_plus - shifted_f_minus) / 2 / step, with step sqrt(epsilon)*abs(input), or sqrt(epsilon) at zero. This explains numerical_derivative and numerical_derivative_near_pole.
- Sources: uncertainties 3.2.4 public API; locator = gen_route_x_math.py function evaluate and generated raw endpoint rows; read = direct (API execution). mpmath 1.3.0 public API; locator = gen_route_o_math.py functions evaluate and rows; read = direct (API execution). Python math public API; locator = compare_math_routes.py function binary64; read = direct (API execution). Licence provenance is recorded in PROVENANCE.md.
- `exp`: source = uncertainties 3.2.4 (route X); locator: not recorded; read: not recorded
- `exp2`: source = uncertainties 3.2.4 (route X); locator: not recorded; read: not recorded
- `exp_m1`: source = uncertainties 3.2.4 (route X); locator: not recorded; read: not recorded
- `ln`: source = uncertainties 3.2.4 (route X); locator: not recorded; read: not recorded
- `ln_1p`: source = uncertainties 3.2.4 (route X); locator: not recorded; read: not recorded
- `log10`: source = uncertainties 3.2.4 (route X); locator: not recorded; read: not recorded
- `log2`: source = uncertainties 3.2.4 (route X); locator: not recorded; read: not recorded
- `log`: source = uncertainties 3.2.4 (route X); locator: not recorded; read: not recorded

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
| exp | o | 80 | 0 | 0 | 2.132e-16 | 1.000e-13 | 0.002 | 76 |
| exp | x | 80 | 0 | 2 | 4.309e-16 | 1.000e-12 | 0.000 | 67 |
| exp2 | o | 80 | 0 | 0 | 2.699e-16 | 1.000e-13 | 0.003 | 157 |
| exp2 | x | 80 | 0 | 2 | 3.673e-16 | 1.000e-12 | 0.000 | 139 |
| exp_m1 | o | 80 | 0 | 0 | 2.189e-15 | 1.000e-13 | 0.022 | 233 |
| exp_m1 | x | 80 | 0 | 2 | 3.795e-16 | 1.000e-12 | 0.000 | 171 |
| ln | o | 81 | 1 | 0 | 4.177e-16 | 1.000e-13 | 0.004 | 307 |
| ln | x | 81 | 1 | 2 | 3.197e-16 | 1.000e-12 | 0.000 | 319 |
| ln_1p | o | 81 | 1 | 0 | 2.192e-16 | 1.000e-13 | 0.002 | 398 |
| ln_1p | x | 81 | 1 | 0 | 6.576e-16 | 1.000e-12 | 0.001 | 398 |
| log | o | 80 | 0 | 0 | 6.894e-16 | 1.000e-13 | 0.007 | 641 |
| log | x | 80 | 0 | 2 | 3.063e-16 | 1.000e-12 | 0.000 | 594 |
| log10 | o | 80 | 0 | 0 | 1.024e-15 | 1.000e-13 | 0.010 | 481 |
| log10 | x | 80 | 0 | 2 | 1.270e-15 | 1.000e-12 | 0.001 | 473 |
| log2 | o | 80 | 0 | 0 | 1.929e-16 | 1.000e-13 | 0.002 | 553 |
| log2 | x | 80 | 0 | 2 | 2.870e-16 | 1.000e-12 | 0.000 | 535 |

Total cases, fixture math, route o: 642

Total cases, fixture math, route x: 642
