# correlation

Functions:

- `new`: Makes an independent input from a nominal value and a standard deviation; invalid input returns an error.
- `exact`: Makes a value with no uncertainty (no input derivatives).
- `nominal`: Returns the nominal value.
- `std_dev`: Returns sqrt(sum((derivative * input std dev)^2)) over the inputs.
- `variance`: Returns the square of the standard deviation.
- `derivatives`: Iterates (input id, derivative) pairs, sorted, zeros dropped.
- `covariance`: Covariance of two values from their shared inputs.
- `correlation`: Covariance divided by both standard deviations.
- `covariance_matrix`: Covariance matrix of a slice of values.
- `correlated_values`: Makes correlated values from nominals and a covariance matrix (Cholesky).
- `input`: Declares fixed-size input `index` (no allocation).
- `exact`: Fixed-size value with no uncertainty.
- `correlated`: Fixed-size correlated values from a covariance array.
- UncertainN::nominal, derivatives, std_dev, variance, covariance, correlation
- UncertainN::log, powi, powf, pow, atan2, hypot and the unary math methods
- `monte_carlo`: Samples the inputs as a multivariate normal and returns an `McResult`.
- `agrees_with`: True when the linear standard deviation is within a relative tolerance of the sampled one.

## What each function computes

- Uncertain::new: Makes an independent input from a nominal value and a standard deviation; invalid input returns an error.
- Uncertain::exact: Makes a value with no uncertainty (no input derivatives).
- Uncertain::nominal: Returns the nominal value.
- Uncertain::std_dev: Returns sqrt(sum((derivative * input std dev)^2)) over the inputs.
- Uncertain::variance: Returns the square of the standard deviation.
- Uncertain::derivatives: Iterates (input id, derivative) pairs, sorted, zeros dropped.
- covariance: Covariance of two values from their shared inputs.
- correlation: Covariance divided by both standard deviations.
- covariance_matrix: Covariance matrix of a slice of values.
- correlated_values: Makes correlated values from nominals and a covariance matrix (Cholesky).
- UncertainN::input: Declares fixed-size input `index` (no allocation).
- UncertainN::exact: Fixed-size value with no uncertainty.
- UncertainN::correlated: Fixed-size correlated values from a covariance array.
- UncertainN::nominal, derivatives, std_dev, variance, covariance, correlation: Same meaning as the allocated methods, on dense arrays.
- UncertainN::log, powi, powf, pow, atan2, hypot and the unary math methods: Same rules as the allocated type; listed with their groups.
- monte_carlo: Samples the inputs as a multivariate normal and returns an `McResult`.
- McResult::agrees_with: True when the linear standard deviation is within a relative tolerance of the sampled one.

Derivatives refer to the original independent inputs; zero derivatives are discarded; clones share input identities (`docs/core-spec.md`).

## Where this comes from

- | lmfit/uncertainties | tag 3.2.4, commit 3045fe423e6d4e8f3f9d4baaa86dfa2376591c70 | BSD-3-Clause | source, tests, docs | behaviour to match; route X fixtures (computed by the Python package) |
- | JCGM 100:2008, JCGM 101:2008 | as published by BIPM | free documents | text | definitions; Monte Carlo method |
- | NumPy | 2.3.5 | BSD-3-Clause | public API, metadata | route X correlated_values backend |
- distributions of JCGM 101 (source: JCGM 101:2008, locator: missing, read: via the project plan). `McResult::agrees_with(&linear, rel_tol)` tells whether the linear
- Uncertain::new: source = uncertainties 3.2.4; locator: not recorded; read: not recorded
- Uncertain::exact: source = uncertainties 3.2.4; locator: not recorded; read: not recorded
- Uncertain::nominal: source = uncertainties 3.2.4; locator: not recorded; read: not recorded
- Uncertain::std_dev: source = uncertainties 3.2.4; locator: not recorded; read: not recorded
- Uncertain::variance: source = uncertainties 3.2.4; locator: not recorded; read: not recorded
- Uncertain::derivatives: source = uncertainties 3.2.4; locator: not recorded; read: not recorded
- covariance: source = uncertainties 3.2.4; locator: not recorded; read: not recorded
- correlation: source = uncertainties 3.2.4; locator: not recorded; read: not recorded
- covariance_matrix: source = uncertainties 3.2.4; locator: not recorded; read: not recorded
- correlated_values: source = uncertainties 3.2.4; locator: not recorded; read: not recorded
- UncertainN::input: source = uncertainties 3.2.4; locator: not recorded; read: not recorded
- UncertainN::exact: source = uncertainties 3.2.4; locator: not recorded; read: not recorded
- UncertainN::correlated: source = uncertainties 3.2.4; locator: not recorded; read: not recorded
- UncertainN::nominal, derivatives, std_dev, variance, covariance, correlation: source = uncertainties 3.2.4; locator: not recorded; read: not recorded
- UncertainN::log, powi, powf, pow, atan2, hypot and the unary math methods: source = uncertainties 3.2.4; locator: not recorded; read: not recorded
- monte_carlo: source = uncertainties 3.2.4; locator: not recorded; read: not recorded
- McResult::agrees_with: source = uncertainties 3.2.4; locator: not recorded; read: not recorded

## How we know it is right

- Property and numerical routes: `tests/core.rs` (shared inputs cancel, central finite differences, covariance round trips, 1,000 deterministic quadratic forms).
- Fixed-size type: `tests/replay_fixed.rs` replays route O and route X fixtures.
- Monte Carlo: `tests/mc.rs` (linear agreement, exp underestimate, same seed same bits, degenerate inputs).
- Tolerance rule of `docs/core-spec.md`: covariance symmetry and Cholesky residual checks use 1e-12 times the largest absolute matrix entry; analytic comparisons use relative 1e-12 with floor 1e-12; finite differences use step 1e-5 and relative 1e-8 with floor 1e-8.

## Measured

These functions have no row in `validation-report.json`; the report covers the arithmetic and math functions only. Their checks are the tests named above.
