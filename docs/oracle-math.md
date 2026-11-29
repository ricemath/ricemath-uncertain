# Math oracle fixtures

2494 cases; 31 functions, 80 regular cases each (16 correlated compositions), plus 14 singular endpoints. No crate math implementation is called.

## Domains and edge probes

Seed 20261129. Interior samples and all four arithmetic compositions supplement these explicit probes. Dyadic Gram covariance forms include independent, positive and negative correlation. Powers include negative, zero and positive integer exponents; real powers use constant and uncertain half-integer exponents. Binary functions cover all quadrants through the signed second argument.

| Function | Domain | Explicit probes |
|---|---|---|
| exp | real; finite binary64 outputs below overflow | -700, -100, -1e-12, 0, 1e-12, 100, 700 |
| exp2 | real; finite binary64 outputs below overflow | -1000, -100, -1e-12, 0, 1e-12, 100, 1000 |
| exp_m1 | real | -700, -1e-12, 0, 1e-12, 100, 700 |
| ln | x > 0 | 1e-300, 1e-12, 0.9999999999999999, 1, 1.0000000000000002, 1e+300 |
| ln_1p | x > -1 | -0.9999999999999999, -1e-12, 0, 1e-12, 1e+100 |
| log10 | x > 0 | 1e-300, 1e-12, 1, 10, 1e+300 |
| log2 | x > 0 | 1e-300, 1e-12, 1, 2, 1e+300 |
| log | x > 0; base > 0, base != 1 (constant base) | 1e-200, 1e-12, 1, 2, 1e+200 |
| sqrt | x >= 0 | 1e-300, 1e-12, 1, 1e+300 |
| cbrt | real | -1e+300, -1e-12, 1e-300, 1e-12, 1e+300 |
| powi | real base, integer exponent; nonzero base for negative exponent | -100, -1e-12, 0, 1e-12, 100 |
| powf | positive base, constant real exponent | 1e-100, 1e-12, 1, 1e+100 |
| pow | positive base, uncertain real exponent | 1e-100, 1e-12, 1, 1e+100 |
| sin | real | -1000000000000.0, -3.141592653589793, -1e-12, 0, 1e-12, 3.141592653589793, 1000000000000.0 |
| cos | real | -1000000000000.0, -1.5707963267948966, 0, 1.5707963267948966, 1000000000000.0 |
| tan | real except odd multiples of pi/2 | -1.5707963267948963, -1e-12, 0, 1e-12, 1.5707963267948963 |
| asin | [-1, 1] | -0.9999999999999999, -1e-12, 0, 1e-12, 0.9999999999999999 |
| acos | [-1, 1] | -0.9999999999999999, -1e-12, 0, 1e-12, 0.9999999999999999 |
| atan | real | -1e+150, -1e-12, 0, 1e-12, 1e+150 |
| atan2 | (y, x) plane; origin singular, branch cut on negative x axis | -100, -1e-12, 0, 1e-12, 100 |
| sinh | real | -700, -1e-12, 0, 1e-12, 700 |
| cosh | real | -700, -1e-12, 0, 1e-12, 700 |
| tanh | real | -100, -1e-12, 0, 1e-12, 100 |
| asinh | real | -1e+150, -1e-12, 0, 1e-12, 1e+150 |
| acosh | x >= 1 | 1.0000000000000002, 2, 1e+150 |
| atanh | -1 < x < 1 | -0.9999999999999999, -1e-12, 0, 1e-12, 0.9999999999999999 |
| hypot | real plane; origin singular | -1e+150, -1e-150, 0, 1e-150, 1e+150 |
| abs | real; cusp at zero | -1e+150, -1e-150, 1e-150, 1e+150 |
| erf | real | -26, -6, -1e-12, 0, 1e-12, 6, 26 |
| erfc | real | -26, -6, -1e-12, 0, 1e-12, 6, 26 |
| gamma | real excluding nonpositive integers (poles) | -10.00000001, -9.99999999, -1e-08, 1e-08, 0.5, 1, 2, 100, 170 |

## Raw endpoint outcomes

Revision 2 supersedes the original blanket NaN fixture criterion. `undefined_derivative` labels mathematical singular probes; it does not force an oracle answer. Route X exceptions and finite derivatives are preserved. Endpoint X rows are excluded from crate replay comparisons. U4 must be checked by later crate tests in `tests/u4_endpoints.rs`. Route O supplies a nominal only where finite, without inventing singular derivatives.

| Function | Inputs | X outcome / partials | O outcome / nominal |
|---|---|---|---|
| ln | [0, 0.0] | raises: ValueError | nonfinite_nominal: -inf |
| ln_1p | [-1, 0.0] | raises: ValueError | nonfinite_nominal: -inf |
| sqrt | [0, 0.0] | values: ['NaN', '0.0'] | undefined_derivative: 0.0 |
| cbrt | [0, 0.0] | values: ['NaN', '0.0'] | undefined_derivative: 0.0 |
| asin | [-1, 0.0] | values: ['NaN', '0.0'] | undefined_derivative: -1.5707963267948966192313216916397514420985846996876 |
| asin | [1, 0.0] | values: ['NaN', '0.0'] | undefined_derivative: 1.5707963267948966192313216916397514420985846996876 |
| acos | [-1, 0.0] | values: ['NaN', '0.0'] | undefined_derivative: 3.1415926535897932384626433832795028841971693993751 |
| acos | [1, 0.0] | values: ['NaN', '0.0'] | undefined_derivative: 0.0 |
| atan2 | [0, 0.0] | values: ['NaN', 'NaN'] | undefined_derivative: 0.0 |
| acosh | [1, 0.0] | values: ['NaN', '0.0'] | undefined_derivative: 0.0 |
| atanh | [-1, 0.0] | raises: ValueError | nonfinite_nominal: -inf |
| atanh | [1, 0.0] | raises: ValueError | nonfinite_nominal: inf |
| hypot | [0, 0.0] | values: ['NaN', 'NaN'] | undefined_derivative: 0.0 |
| abs | [0, 0.0] | values: ['1.0', '0.0'] | undefined_derivative: 0.0 |

## Function formulas and independence

X uses native umath functions where available: expm1 for exp_m1, log1p for ln_1p, log(x, base) for log, and native erfc and gamma. exp2(x) = 2**x; log2(x) = umath.log(x, 2); cbrt(x) = sign(x)*abs(x)**(1/3), selecting the sign from the nominal, including package power behavior at zero. Integer and real powers use the package power operator; abs uses its absolute-value operator. No custom derivative is supplied to X.

O independently maps to mpmath functions, using sign(x)*root(abs(x),3) for the real cube root and log(x,2) for log2. It differentiates the full expression at 50 decimal digits with mp.diff, in a normalized coordinate x = x0 + abs(x0)*t (unit scale at zero), and 20 extra working bits. Saturated-function derivatives use stable closed forms: tanh derivative = 1/cosh(x)^2, erf derivative = 2*exp(-x^2)/sqrt(pi), erfc derivative = -2*exp(-x^2)/sqrt(pi), with the surrounding arithmetic differentiated analytically. It forms the full covariance quadratic form for standard deviation. No X evaluator or derivative code is shared.

## Measured tolerance table

For expected nonzero values, error = abs(actual-expected)/abs(expected); expected zero uses absolute error. Maximum finite discrepancies are measured across all regular cases; endpoint outcomes and nonfinite pairs are excluded. The paired column counts regular value rows, even when a component overflows; math cases counts finite nominal comparisons. Python math is evaluated on the function itself before any surrounding arithmetic, against the corresponding 50-digit function value.

| function | nominal X/O | std dev X/O | d0 X/O | d1 X/O | math/O | paired | math cases |
|---|---:|---:|---:|---:|---:|---:|---:|
| exp | 1.849752435e-16 | 1.000000000e+00 | 2.773099179e-16 | 0.000000000e+00 | 8.890058184e-17 | 80 | 80 |
| exp2 | 2.272344298e-16 | 1.000000000e+00 | 2.206812452e-16 | 0.000000000e+00 | 9.643321815e-17 | 80 | 80 |
| exp_m1 | 2.087809098e-15 | 3.237258229e-16 | 1.908198318e-16 | 0.000000000e+00 | 1.054393236e-16 | 80 | 80 |
| ln | 2.256599832e-16 | 1.000000000e+00 | 4.424895482e-16 | 0.000000000e+00 | 9.487532207e-17 | 80 | 80 |
| ln_1p | 2.126928239e-16 | 8.087014189e-16 | 1.768731241e-16 | 0.000000000e+00 | 1.017363832e-16 | 80 | 80 |
| log10 | 2.257388162e-16 | 1.000000000e+00 | 9.664523445e-16 | 0.000000000e+00 | 1.522647580e-16 | 80 | 80 |
| log2 | 1.609569937e-16 | 1.000000000e+00 | 1.860326853e-16 | 0.000000000e+00 | 8.941493935e-17 | 80 | 80 |
| log | 2.253947878e-16 | 1.000000000e+00 | 6.576455829e-16 | 0.000000000e+00 | 2.254868649e-16 | 80 | 80 |
| sqrt | 1.738034779e-16 | 8.718086839e-16 | 4.031852824e-16 | 0.000000000e+00 | 9.046363583e-17 | 80 | 80 |
| cbrt | 1.281750159e-14 | 1.000000000e+00 | 5.124499683e-14 | 0.000000000e+00 | 3.691424328e-16 | 80 | 80 |
| powi | 4.534674527e-16 | 3.432398812e-16 | 2.769837174e-16 | 0.000000000e+00 | 9.577262975e-17 | 80 | 80 |
| powf | 2.433144530e-16 | 3.690267272e-16 | 2.274616192e-16 | 0.000000000e+00 | 9.628772708e-17 | 80 | 80 |
| pow | 7.138118593e-15 | 3.801663232e-16 | 3.160767388e-16 | 1.994135305e-16 | 9.821923998e-17 | 80 | 80 |
| sin | 2.282278368e-16 | 2.869787033e-14 | 1.102922833e-14 | 0.000000000e+00 | 9.926641700e-17 | 80 | 80 |
| cos | 3.252764354e-16 | 1.016794060e-15 | 3.792359452e-16 | 0.000000000e+00 | 9.760717665e-17 | 80 | 80 |
| tan | 1.813305619e-16 | 3.645629956e-15 | 9.349325782e-16 | 0.000000000e+00 | 1.011649523e-16 | 80 | 80 |
| asin | 1.421772430e-16 | 7.675909978e-15 | 5.615641395e-15 | 0.000000000e+00 | 9.197139503e-17 | 80 | 80 |
| acos | 1.668944324e-16 | 7.760588896e-15 | 2.345604212e-15 | 0.000000000e+00 | 9.405809860e-17 | 80 | 80 |
| atan | 1.664827258e-16 | 3.625592511e-16 | 1.307037616e-15 | 0.000000000e+00 | 1.083268082e-16 | 80 | 80 |
| atan2 | 2.831423203e-16 | 4.067989372e-16 | 8.632199246e-15 | 1.749076726e-16 | 1.012038879e-16 | 80 | 80 |
| sinh | 2.667068175e-16 | 3.260481894e-16 | 2.077253484e-16 | 0.000000000e+00 | 1.553520368e-16 | 80 | 80 |
| cosh | 2.081576318e-16 | 3.972173881e-16 | 2.017627170e-16 | 0.000000000e+00 | 1.485626573e-16 | 80 | 80 |
| tanh | 2.242824765e-16 | 1.000000000e+00 | 1.000000000e+00 | 0.000000000e+00 | 2.211559708e-16 | 80 | 80 |
| asinh | 1.334968736e-16 | 1.154575538e-15 | 1.154575538e-15 | 0.000000000e+00 | 9.291810221e-17 | 80 | 80 |
| acosh | 1.711810491e-16 | 5.442874040e-16 | 3.793824148e-16 | 0.000000000e+00 | 9.018730751e-17 | 80 | 80 |
| atanh | 1.804830181e-16 | 4.741373165e-15 | 2.260381352e-15 | 0.000000000e+00 | 1.016331081e-16 | 80 | 80 |
| hypot | 3.310648983e-16 | 2.569929151e-15 | 9.432206930e-14 | 1.601564927e-16 | 1.032169125e-16 | 80 | 80 |
| abs | 1.250000000e-16 | 1.417205652e-16 | 1.038420335e-16 | 0.000000000e+00 | 0.000000000e+00 | 80 | 80 |
| erf | 1.579164241e-16 | 1.000000000e+00 | 1.313926481e-14 | 0.000000000e+00 | 5.509799133e-17 | 80 | 80 |
| erfc | 1.729977620e-16 | 1.000000000e+00 | 1.337301163e-14 | 0.000000000e+00 | 9.526149880e-17 | 80 | 80 |
| gamma | 4.119914170e-16 | 9.954760255e-01 | 1.004523975e+00 | 0.000000000e+00 | 4.033971221e-16 | 80 | 80 |
Route X overrides: {"cbrt": 10.0, "erf": 10.0, "erfc": 10.0, "exp": 10.0, "exp2": 10.0, "gamma": 10.045239745506054, "ln": 10.0, "log": 10.0, "log10": 10.0, "log2": 10.0, "tanh": 10.0}
Route O overrides: {}

Defaults: X 1e-12, O 1e-13. X override = 10*a when a > 1e-13, where a is the largest of the four X/O columns. O override = 8*b when b > 1.25e-14, where b is math/O. Only these rules write overrides.

| Route | Function | Measure | Tolerance | Reason |
|---|---|---:|---:|---|
| X | exp | 1 | 10 | The package squares binary64 error components; tiny standard deviations underflow to zero. |
| X | exp2 | 1 | 10 | The package squares binary64 error components; tiny standard deviations underflow to zero. |
| X | ln | 1 | 10 | At very large inputs, squaring tiny binary64 error components underflows to zero. |
| X | log10 | 1 | 10 | At very large inputs, squaring tiny binary64 error components underflows to zero. |
| X | log2 | 1 | 10 | At very large inputs, squaring tiny binary64 error components underflows to zero. |
| X | log | 1 | 10 | At very large inputs, squaring tiny binary64 error components underflows to zero. |
| X | cbrt | 1 | 10 | Large input gives a tiny derivative whose squared binary64 error component underflows; the exponent 1/3 is also rounded. |
| X | tanh | 1 | 10 | At saturated inputs the package derivative is zero, while the high-precision closed form remains nonzero. |
| X | erf | 1 | 10 | At large magnitude, squared binary64 error components underflow to zero. |
| X | erfc | 1 | 10 | At large magnitude, squared binary64 error components underflow to zero. |
| X | gamma | 1.0045239745506054 | 10.045239745506054 | The package uses numerical differentiation, which loses accuracy very close to poles. |

Large X tolerances reflect raw package limitations at extreme probes; they are not evidence of high crate accuracy. Later replay should report component maxima, retain the tighter O check, and exclude nonfinite pairs and endpoint X comparisons. No larger O tolerance was measured.

## Reproduction

Use the exact versions in tools/oracle/requirements.txt (generator-only dependencies). From the repository root:

```sh
.venv/bin/python tools/oracle/gen_cases_math.py
.venv/bin/python tools/oracle/gen_route_o_math.py --date 2026-11-29
.venv/bin/python tools/oracle/gen_route_x_math.py --date 2026-11-29
.venv/bin/python tools/oracle/compare_math_routes.py
.venv/bin/python tools/oracle/verify_math_oracles.py
.venv/bin/python tools/oracle/write_math_report.py
nice -n 10 cargo test --offline -j 2 --test fixtures_math math_fixture_headers_and_counts
nice -n 10 tools/gate.sh
```

The verifier regenerates twice with the same date, checks identical bytes, checks arithmetic files remain unchanged, checks measured header overrides and analytically checks tiny-domain derivatives. The Rust test only reads committed files and runs without Python or network. Copy the printed comparison table into the final commit message; the launcher owns commits in this session.

Sources: uncertainties 3.2.4 public API; locator = gen_route_x_math.py function evaluate and generated raw endpoint rows; read = direct (API execution). mpmath 1.3.0 public API; locator = gen_route_o_math.py functions evaluate and rows; read = direct (API execution). Python math public API; locator = compare_math_routes.py function binary64; read = direct (API execution). Licence provenance is recorded in PROVENANCE.md.
