# Propagate uncertainty without an allocator

Propagate measurement uncertainty without allocation using fixed-size `UncertainN<f32, N>` or `UncertainN<f64, N>`, including `no_std` targets.
Disable default features with `default-features = false`; the fixed-size API needs no feature.

## Compute area with fixed input indices

The calculation allocates nothing. Printing below is for a host program; on a `no_std` target, send results through its output interface.

```rust
use ricemath_uncertain::UncertainN;
let length = UncertainN::<f64, 2>::input(0, 10.0, 0.5).ok_or("invalid length")?; // m
let width = UncertainN::<f64, 2>::input(1, 3.0, 0.2).ok_or("invalid width")?; // m
let area = length * width;
println!("area = {} +/- {} m²", area.nominal(), area.std_dev());
assert_eq!(area.nominal(), 30.0);
assert!(area.std_dev().is_finite());
assert_eq!((length - length).std_dev(), 0.0);
assert!(UncertainN::<f64, 2>::input(2, 3.0, 0.5).is_none());
Ok::<(), &str>(())
```

## Assign input units and indices

| Input | Unit | Valid range | Outside range |
|---|---|---|---|
| `index` | None | `0..N` | `input` returns `None` |
| `nominal` | Quantity unit, here m | Any `T`; finite values recommended | Nonfinite values are accepted |
| `std_dev` | Same as nominal | Nonnegative, not NaN; positive infinity and signed zero accepted | Negative or NaN gives `None` |
| `correlated` covariance | `U_i·U_j` | Finite, symmetric, positive semidefinite fixed matrix | Invalid matrix gives `None` |

## Handle invalid inputs and output buffers

Use `ok_or(...)?` as above or match `Option` before calculating.
`UncertainN::correlated` accepts empty and singular matrices; see [f32 specification](../f32.md) for residual checks.
Batch arithmetic functions return `BatchError::LengthMismatch` before writing if slice lengths differ; empty slices are valid.
Undefined math derivatives propagate NaN uncertainty; inspect results rather than expecting a constructor error.

## Check accuracy

The [validation report](../../validation-report.json) is for allocated `Uncertain` (`f64`), not a separate fixed-size accuracy claim.
Its arithmetic maxima are `2.115355783234516e-15` (X) and `3.164135620181696e-15` (O);
these measure nominal, deviation and derivative errors, using absolute error for a zero reference.
The [fixed-size specification](../f32.md) records `f64` replay with fixture-header tolerances.
For `f32`, its rule separates input rounding from arithmetic error and uses `256 * f32::EPSILON` as the excess-error allowance.
It excludes overflow, underflow and rounding across domain edges; do not use `f64` replay errors as `f32` bounds.

## Avoid index and precision mistakes

Reuse an index only for the same input with the same deviation. Distinct independent inputs need distinct indices.
Keep one input basis; do not mix unrelated results of `correlated` merely because their indices match.
`N` limits declared inputs, not the number of intermediate results. Choose consistent units yourself.
The covariance tolerance is `max(1e-12, 64 * T::EPSILON)` times the largest absolute entry.
For `f32`, a value near an endpoint can round onto it and produce NaN uncertainty.

## Related

Use `add_batch`, `sub_batch`, `mul_batch`, `div_batch`, `variance_batch`, and `covariance_batch` for slices.
See [allocated arithmetic](propagate-measurement-uncertainty.md), [correlated inputs](compute-covariance-and-correlated-inputs.md),
[math functions](propagate-uncertainty-through-math-functions.md), and [Monte Carlo](check-uncertainty-with-monte-carlo.md).
