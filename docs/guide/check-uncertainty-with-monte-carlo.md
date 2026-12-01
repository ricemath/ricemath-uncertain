# Check linear uncertainty propagation with Monte Carlo

Check first-order measurement uncertainty against JCGM 101 Monte Carlo propagation of normally distributed inputs, keeping their covariance.
The sampled mean, standard deviation and quantiles use the model output's units.
Enable `features = ["mc"]`; this enables `alloc` and the `f64` Monte Carlo API.

## Compare linear and sampled squared length

```rust
use ricemath_uncertain::{Uncertain, UncertainError, monte_carlo};
let length = Uncertain::new(2.0, 0.3)?; // m, normal mean and standard deviation
let linear = &length * &length; // m²
let model = |values: &[f64]| values.first().map_or(f64::NAN, |x| x * x);
let sampled = monte_carlo(&[length], model, 200_000, 20_261_129);
println!("linear std dev = {} m²; sampled mean = {} m²; sampled std dev = {} m²",
    linear.std_dev(), sampled.mean, sampled.std_dev);
println!("quantiles = [{}, {}] m²; spread agrees: {}",
    sampled.low, sampled.high, sampled.agrees_with(&linear, 0.02));
assert_eq!(sampled.samples, 200_000);
assert!(sampled.std_dev.is_finite());
assert!(monte_carlo(&[], |_| 1.0, 0, 20_261_129).mean.is_nan());
assert!(monte_carlo(&[], |_| 1.0, 1, 20_261_129).std_dev.is_nan());
Ok::<(), UncertainError>(())
```

## Supply a model and sampling controls

| Input | Unit | Valid range | Outside range |
|---|---|---|---|
| Inputs | Each quantity's unit | Finite normal means, factorable finite covariance | Unfactorable covariance gives NaN summary |
| Model | Input units to output units | Must handle unbounded normal draws | Nonfinite outputs can make summaries nonfinite |
| Samples | Count | At least two for sample deviation | Zero: NaN summary; one: NaN deviation |
| Seed | None | Any `u64` | No excluded seed |
| `agrees_with` tolerance | Dimensionless fraction | Finite, nonnegative | NaN tolerance gives false |

## Handle failed comparisons and samples

Check summary fields for finiteness; this API returns no `Result` for sampling errors.
`agrees_with` checks only standard deviations: `abs(linear - mc) <= rel_tol * mc`.
It does not compare means or quantiles. A failed comparison calls for checking nonlinearity and sampling variability.
A zero sampled deviation requires zero linear deviation. Quantiles are 2.5 % and 97.5 %, not guaranteed coverage bounds.

## Check accuracy

The [validation report](../../validation-report.json) measures deterministic `Uncertain` arithmetic and math;
it contains no Monte Carlo accuracy bound. Do not apply those replay maxima to sampled summaries.
The [Monte Carlo specification](../monte-carlo.md#test-settings-and-measured-numbers) records independent linear and log-normal checks
with 200,000 samples, seed `20261129`, and agreement tolerance `0.02`.
Those are test settings and measurements, not an accuracy guarantee for other models.

## Avoid distribution and domain mistakes

Normal draws are unbounded; division near zero and restricted math domains need explicit handling.
The same seed repeats the result. More samples do not repair an incorrect distribution or model.
There is no `f32` Monte Carlo API. Input deviations are standard deviations, not variances.
Source: JCGM 101:2008; locator: missing; read: via [project Monte Carlo documentation](../monte-carlo.md).

## Related

See [linear arithmetic](propagate-measurement-uncertainty.md), [correlated inputs](compute-covariance-and-correlated-inputs.md),
[math domains](propagate-uncertainty-through-math-functions.md), and [fixed storage](propagate-uncertainty-without-alloc.md).
