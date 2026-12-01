# powers

Functions:

- `sqrt`: Square root.
- `cbrt`: Cube root.
- `powi`: Power with a constant `i32` exponent.
- `powf`: Power with a constant `f64` exponent.
- `pow`: Power of two uncertain values `x^y`.
- `hypot`: sqrt(x^2 + y^2) of two uncertain values.
- `abs`: Absolute value.

## What each function computes

- Square root. Derivative rule: 1/(2 sqrt(x)).
- Cube root. Derivative rule: 1/(3 cbrt(x)^2).
- Power with a constant `i32` exponent. Derivative rule: n x^(n-1).
- Power with a constant `f64` exponent. Derivative rule: n x^(n-1).
- Power of two uncertain values `x^y`. Derivative rule: d/dx = y x^(y-1), d/dy = x^y ln x.
- sqrt(x^2 + y^2) of two uncertain values. Derivative rule: d/dx = x/h, d/dy = y/h.
- Absolute value. Derivative rule: sign(x), undefined at 0.

Operations with an undefined real derivative return NaN for it (U4), as `docs/derivatives.md` says. Rows of its table for this group:

| sqrt | x <= 0 |
| cbrt | x == 0 |
| hypot(x, y) | origin |
| abs | x == 0 (including negative zero) |
| powi, powf | zero base with exponent < 1 except exponent 0; negative base with noninteger exponent |
| pow | same base partial as powf; exponent partial undefined for base <= 0 |

## Where this comes from

- | lmfit/uncertainties | tag 3.2.4, commit 3045fe423e6d4e8f3f9d4baaa86dfa2376591c70 | BSD-3-Clause | source, tests, docs | behaviour to match; route X fixtures (computed by the Python package) |
- | mpmath | 1.3.0 | BSD-3-Clause | public API, metadata | route O, 50-digit differentiation and covariance quadratic form |
- | NumPy | 2.3.5 | BSD-3-Clause | public API, metadata | route X correlated_values backend |
- Source = committed independent oracle report; locator = docs/oracle-math.md,
- Cause citations: source = uncertainties 3.2.4; locator = core.py AffineScalarFunc.error_components and AffineScalarFunc.std_dev (lines 467-528); read = direct. Error components multiply a derivative by its input deviation; std_dev evaluates sqrt(sum(delta**2 for delta in self.error_components().values())). Squaring explains tiny_value and overflow_inf. Source = uncertainties 3.2.4; locator = umath_core.py fixed_derivatives, tanh (line 214); read = direct. The expression 1 - math.tanh(x) ** 2 explains saturated_zero and derivative_cancellation. Source = uncertainties 3.2.4; locator = umath_core.py num_deriv_funcs and dispatch (lines 61, 250-253), ops.py partial_derivative (lines 596-653); read = direct. Gamma is dispatched to a numerical central difference (shifted_f_plus - shifted_f_minus) / 2 / step, with step sqrt(epsilon)*abs(input), or sqrt(epsilon) at zero. This explains numerical_derivative and numerical_derivative_near_pole.
- Sources: uncertainties 3.2.4 public API; locator = gen_route_x_math.py function evaluate and generated raw endpoint rows; read = direct (API execution). mpmath 1.3.0 public API; locator = gen_route_o_math.py functions evaluate and rows; read = direct (API execution). Python math public API; locator = compare_math_routes.py function binary64; read = direct (API execution). Licence provenance is recorded in PROVENANCE.md.
- `sqrt`: source = uncertainties 3.2.4 (route X); locator: not recorded; read: not recorded
- `cbrt`: source = uncertainties 3.2.4 (route X); locator: not recorded; read: not recorded
- `powi`: source = uncertainties 3.2.4 (route X); locator: not recorded; read: not recorded
- `powf`: source = uncertainties 3.2.4 (route X); locator: not recorded; read: not recorded
- `pow`: source = uncertainties 3.2.4 (route X); locator: not recorded; read: not recorded
- `hypot`: source = uncertainties 3.2.4 (route X); locator: not recorded; read: not recorded
- `abs`: source = uncertainties 3.2.4 (route X); locator: not recorded; read: not recorded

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
| abs | o | 81 | 1 | 0 | 2.217e-16 | 1.000e-13 | 0.002 | 2248 |
| abs | x | 81 | 1 | 0 | 1.723e-16 | 1.000e-12 | 0.000 | 2243 |
| cbrt | o | 81 | 1 | 0 | 2.990e-15 | 1.000e-13 | 0.030 | 792 |
| cbrt | x | 81 | 1 | 3 | 5.134e-14 | 1.000e-12 | 0.051 | 723 |
| hypot | o | 81 | 1 | 0 | 9.425e-14 | 1.000e-13 | 0.942 | 2157 |
| hypot | x | 81 | 1 | 0 | 3.619e-15 | 1.000e-12 | 0.004 | 2165 |
| pow | o | 80 | 0 | 0 | 7.109e-15 | 1.000e-13 | 0.071 | 1037 |
| pow | x | 80 | 0 | 1 | 4.259e-16 | 1.000e-12 | 0.000 | 974 |
| powf | o | 80 | 0 | 0 | 3.230e-16 | 1.000e-13 | 0.003 | 949 |
| powf | x | 80 | 0 | 0 | 4.192e-16 | 1.000e-12 | 0.000 | 963 |
| powi | o | 80 | 0 | 0 | 2.782e-16 | 1.000e-13 | 0.003 | 879 |
| powi | x | 80 | 0 | 0 | 3.663e-16 | 1.000e-12 | 0.000 | 872 |
| sqrt | o | 81 | 1 | 0 | 3.387e-16 | 1.000e-13 | 0.003 | 709 |
| sqrt | x | 81 | 1 | 0 | 5.081e-16 | 1.000e-12 | 0.001 | 709 |

Total cases, fixture math, route o: 564

Total cases, fixture math, route x: 564
