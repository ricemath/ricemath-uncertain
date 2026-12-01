# Propagate uncertainty through math functions

Propagate uncertainty through logarithms, powers, trigonometry, and special functions using analytic first derivatives and `libm`.
Logarithms take dimensionless inputs; trigonometric inputs use radians. Default features enable `Uncertain` (`f64`).

## Compute a natural logarithm with uncertainty

```rust
use ricemath_uncertain::{Uncertain, UncertainError};
let ratio = Uncertain::new(2.0, 0.125)?; // dimensionless
let logarithm = ratio.ln();
println!("ln(ratio) = {} +/- {} (dimensionless)", logarithm.nominal(), logarithm.std_dev());
assert!(logarithm.nominal().is_finite());
assert!(logarithm.std_dev().is_finite());
let edge = Uncertain::new(0.0, 0.125)?.sqrt();
assert_eq!(edge.nominal(), 0.0);
assert!(edge.std_dev().is_nan());
Ok::<(), UncertainError>(())
```

## Choose inputs inside derivative domains

| Input or method | Unit | Valid derivative domain | Outside domain |
|---|---|---|---|
| `std_dev` | Same as nominal | Nonnegative, not NaN; positive infinity accepted | Negative or NaN: `InvalidStdDev` |
| `ln`, `log2`, `log10` | Dimensionless | `x > 0` | NaN uncertainty |
| `log(base)` | Dimensionless | `x > 0`, `base > 0`, `base != 1` | NaN uncertainty |
| `sqrt`, `cbrt` | Quantity unit; output root unit | `sqrt`: `x > 0`; `cbrt`: `x != 0` | NaN uncertainty |
| `sin`, `cos` | rad | Every finite real argument | Nonfinite results follow `libm` |
| `asin`, `acos` | Dimensionless; output rad | `abs(x) < 1` | NaN uncertainty |

## Handle domain errors

Constructor errors return `UncertainError`; propagate them with `?` or match them.
Math calls do not return `Result`. Check both nominal and deviation for NaN or infinity.
Undefined derivatives give NaN uncertainty even when the nominal exists, as at `sqrt(0)`.
An exact value has no input derivatives and retains zero uncertainty, even with a NaN nominal.
The [derivative domains](../derivatives.md) list every method, including gamma poles and power edge cases.

## Check accuracy

For `ln`, the [validation report](../../validation-report.json), `functions` rows, records maxima
`3.1972679940999407e-16` (X) and `4.1772303486973743e-16` (O), with 81 cases per route.
Across math replay the maxima are `9.528401197918681e-11` (X) and `9.424720133179679e-14` (O).
Each route has 2,494 cases, including 14 undefined-derivative endpoints; X skips 232 named components.
The metric covers nominal, deviation and derivatives, with absolute error at zero reference.
These fixture results do not bound every input or the first-order approximation.

## Avoid domain and unit mistakes

Normalize a dimensional quantity before taking its logarithm; convert degrees to radians before trigonometry.
Check the model over its uncertainty range, not only at its nominal input.
`f32` rounding can move an input onto a domain edge; use the [fixed-size rounding rule](../f32.md).

## Related

Use root functions `erf`, `erfc`, and `gamma` for special functions on `Uncertain`.
See [arithmetic](propagate-measurement-uncertainty.md), [correlation](compute-covariance-and-correlated-inputs.md),
[Monte Carlo](check-uncertainty-with-monte-carlo.md), and [fixed storage](propagate-uncertainty-without-alloc.md).
