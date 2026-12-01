# Compute covariance and construct correlated inputs

Compute covariance (product units), correlation (dimensionless), and correlated measurement inputs using Cholesky factorization.
With default features, `correlated_values` constructs `f64` inputs from nominals and a covariance matrix.

## Construct two correlated lengths

```rust
use ricemath_uncertain::{UncertainError, correlated_values, correlation, covariance, covariance_matrix};
let inputs = correlated_values(&[3.0, 2.0], &[vec![1.0, 0.5], vec![0.5, 1.0]])?;
let [a, b] = inputs.as_slice() else { return Err(UncertainError::DimensionMismatch) };
println!("covariance = {} m²; correlation = {}", covariance(a, b), correlation(a, b));
let matrix = covariance_matrix(&inputs);
assert_eq!(covariance(a, b), 0.5);
assert_eq!(matrix.len(), inputs.len());
assert!(matches!(correlated_values(&[3.0], &[]), Err(UncertainError::DimensionMismatch)));
Ok::<(), UncertainError>(())
```

## Supply a covariance matrix

| Input | Unit | Valid range | Outside range |
|---|---|---|---|
| Nominals | Each quantity's unit, here m | Any `f64`; finite values recommended | Nonfinite nominals are accepted |
| Matrix shape | None | Square, matching nominal count; empty accepted | `DimensionMismatch` |
| Matrix entries | `U_i·U_j`, here m² | Finite, symmetric, positive semidefinite; singular accepted | Errors below |

## Handle matrix errors

Match `NonFiniteCovariance`, `NotSymmetric`, or `NotPositiveSemidefinite` and correct the matrix before retrying.
`VarIdExhausted` means input identities are exhausted. Propagate errors with `?` when the caller handles them.
Symmetry and Cholesky residual checks use `1e-12` times the largest absolute entry;
see [core specification](../core-spec.md) for the matrix-relative rule.
`correlation` returns NaN when either standard deviation is zero; handle that before displaying a coefficient.

## Check accuracy

The [validation report](../../validation-report.json) covers arithmetic and math replay for `Uncertain<f64>`
(the actual type is `Uncertain`); it gives no separate covariance or Cholesky error maximum.
Its arithmetic maxima are `2.115355783234516e-15` (X) and `3.164135620181696e-15` (O).
The metric takes the largest nominal, deviation or derivative error, using absolute error at zero reference.
These fixture measurements are not covariance bounds. The [core specification](../core-spec.md)
documents analytic, quadratic-form and covariance round-trip checks.

## Avoid matrix and identity mistakes

Enter variances on the diagonal, not standard deviations. Off-diagonal entries carry product units.
Separate `Uncertain::new` calls discard the intended correlation; keep the returned inputs together.
Singular matrices are valid; do not reject perfect correlation merely because factorization has a zero pivot.
The report does not establish `f32` accuracy; `UncertainN::correlated` has a type-dependent tolerance.

## Related

Use `covariance_matrix` for many results and `correlation` for normalized dependence.
See [arithmetic](propagate-measurement-uncertainty.md), [Monte Carlo](check-uncertainty-with-monte-carlo.md),
[math functions](propagate-uncertainty-through-math-functions.md), and [fixed storage](propagate-uncertainty-without-alloc.md).
