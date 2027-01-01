# correlation

Functions:

- `new`: Makes an independent input from a nominal value and a standard deviation; invalid input returns an error.
- `exact`: Makes a value with no uncertainty (no input derivatives).
- `exact_i64`: Makes an exact value from a 64-bit whole number for both the allocating and fixed-size types; refuses an input that binary64 cannot hold exactly and names it in the error.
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

Derivatives refer to the original independent inputs; zero derivatives are discarded; clones share input identities (`docs/core-spec.md`).

## Where this comes from

- | lmfit/uncertainties | tag 3.2.4, commit 3045fe423e6d4e8f3f9d4baaa86dfa2376591c70 | BSD-3-Clause | source, tests, docs | behaviour to match; route X fixtures (computed by the Python package) |
- | JCGM 100:2008, JCGM 101:2008 | as published by BIPM | free documents | text | definitions; Monte Carlo method |
- | NumPy | 2.3.5 | BSD-3-Clause | public API, metadata | route X correlated_values backend |
- distributions of JCGM 101 (source: JCGM 101:2008, locator: missing, read: via the project plan). `McResult::agrees_with(&linear, rel_tol)` tells whether the linear
- Uncertain::new, Uncertain::exact, Uncertain::nominal, Uncertain::std_dev, Uncertain::variance, Uncertain::derivatives, covariance, correlation, covariance_matrix, correlated_values, UncertainN::input, UncertainN::exact, UncertainN::correlated, UncertainN::nominal, derivatives, std_dev, variance, covariance, correlation, UncertainN::log, powi, powf, pow, atan2, hypot and the unary math methods, monte_carlo, McResult::agrees_with: source = uncertainties 3.2.4; locator: not recorded; read: not recorded

## How we know it is right

- Property and numerical routes: `tests/core.rs` (shared inputs cancel, central finite differences, covariance round trips, 1,000 deterministic quadratic forms).
- Fixed-size type: `tests/replay_fixed.rs` replays route O and route X fixtures.
- Checked whole-number constructors: `tests/whole_numbers.rs` checks exact values at 2^53, both 32-bit endpoints, rejection of positive and negative 2^53 + 1, and exact acceptance of the 64-bit minimum with rejection of the 64-bit maximum.
- Monte Carlo: `tests/mc.rs` (linear agreement, exp underestimate, same seed same bits, degenerate inputs).
- Tolerance rule of `docs/core-spec.md`: covariance symmetry and Cholesky residual checks use 1e-12 times the largest absolute matrix entry; analytic comparisons use relative 1e-12 with floor 1e-12; finite differences use step 1e-5 and relative 1e-8 with floor 1e-8.

## Measured

These functions have no row in `docs/validation-report.json`; the report covers the arithmetic and math functions only. Their checks are the tests named above.
