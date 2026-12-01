# Propagate measurement uncertainty through arithmetic

Propagate measurement uncertainty (error propagation) with GUM first-order arithmetic and shared-input correlations.
Use consistent units: this example takes lengths in metres and returns area uncertainty in square metres.
Default features enable the allocated `Uncertain` type (`f64`).

## Compute area from measured lengths

```rust
use ricemath_uncertain::{Uncertain, UncertainError};
let length = Uncertain::new(10.0, 0.5)?; // m, standard deviation in m
let width = Uncertain::new(3.0, 0.2)?; // m, independent of length
let area = &length * &width;
println!("area = {} +/- {} m²", area.nominal(), area.std_dev());
assert_eq!(area.nominal(), 30.0);
assert!(area.std_dev().is_finite());
assert_eq!((&length - &length).std_dev(), 0.0);
assert!(matches!(Uncertain::new(3.0, -0.5), Err(UncertainError::InvalidStdDev)));
Ok::<(), UncertainError>(())
```

## Supply inputs in consistent units

| Input | Unit | Valid range | Outside range |
|---|---|---|---|
| `nominal` | Quantity unit, here m | Any `f64`; prefer finite values | NaN and infinity are accepted and propagate |
| `std_dev` | Same as nominal, here m | Nonnegative, not NaN; signed zero and positive infinity accepted | Negative or NaN returns `InvalidStdDev` |
| Divisor in `/` | Chosen denominator unit | Nonzero finite values for finite results | Zero can produce infinity or NaN |

## Handle errors and nonfinite results

Propagate constructor errors with `?`, as above, or match `UncertainError`.
`VarIdExhausted` means no independent input identities remain; stop creating inputs.
Arithmetic returns a value, not a `Result`; check `nominal()` and `std_dev()` for finiteness.

## Check accuracy

The [validation report](../../validation-report.json), `summary` arithmetic rows, records maximum errors of
`2.115355783234516e-15` for route X and `3.164135620181696e-15` for route O across 2,048 cases per route.
The metric covers nominal, deviation and derivatives; it uses absolute error for a zero reference.
These are recorded fixture results, not bounds for all inputs or for the linear approximation.

## Avoid correlation and unit mistakes

Clone or reuse a value to preserve its input identity. A second `new` creates an independent input.
Supply standard deviations, not variances or percentages. Convert units before adding lengths.
First-order propagation may miss nonlinear effects; check them with Monte Carlo.
For `f32`, use `UncertainN` and its separate rounding rule; do not assume these `f64` results apply.
GUM source: JCGM 100:2008; locator: missing; read: via [NOTICE](../../NOTICE).

## Related

Use `variance()` for squared uncertainty and `covariance` for shared-input dependence.
See [covariance and correlated inputs](compute-covariance-and-correlated-inputs.md),
[math functions](propagate-uncertainty-through-math-functions.md),
[Monte Carlo](check-uncertainty-with-monte-carlo.md), and [fixed storage](propagate-uncertainty-without-alloc.md).
