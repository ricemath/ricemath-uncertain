# Math derivatives and validation

All 31 math operations use scalar values and analytic first derivatives from
`src/math.rs`. That private module is the only caller of libm. Correlation is
retained by the existing sorted input derivatives. Nominals follow libm,
including infinities and NaNs; undefined real derivatives propagate NaN (U4).
An exact value has no input derivatives and therefore zero uncertainty.

| Operation | Undefined real derivative or invalid real domain |
|---|---|
| ln, log2, log10 | x <= 0 |
| log(base) | x <= 0, base <= 0, or base == 1 |
| ln_1p | x <= -1 |
| sqrt | x <= 0 |
| cbrt | x == 0 |
| asin, acos | abs(x) >= 1 |
| acosh | x <= 1 |
| atanh | abs(x) >= 1 |
| atan2(y, x) | origin, and branch cut y == 0 with x < 0 |
| hypot(x, y) | origin |
| abs | x == 0 (including negative zero) |
| powi, powf | zero base with exponent < 1 except exponent 0; negative base with noninteger exponent |
| pow | same base partial as powf; exponent partial undefined for base <= 0 |
| gamma | nonpositive integer poles |
| tan | odd multiples of pi/2 (no exact finite binary64 representation) |

The remaining functions have defined derivatives for every finite real argument.
Overflow and underflow follow binary64 arithmetic. At power exponents zero and
one, the base derivatives are zero and one respectively. NaN arguments retain
NaN nominal results. Raw route X raises exceptions at several endpoints and
reports slope one for abs(0); the crate deliberately follows U4 instead.

Gamma uses libm::tgamma for the nominal and the signed product of
exp(libm::lgamma(x)) with digamma(x) for the derivative. Digamma uses recurrence
to x >= 16 and a Bernoulli asymptotic series through x^-16. Arguments below -32
use reflection with reduction by an integer before evaluating sine and cosine.
The independent mpmath gamma derivatives exercise this calculation, including
negative arguments and near-pole probes.

## Replay tolerances

`tests/replay_math.rs` reads tolerances from each committed fixture header;
no tolerance is set by the test. For expected nonzero values the error is
abs(actual - expected) / abs(expected); for expected zero it is absolute error.
Route O retains its existing replay, including its per-function header overrides.
Route X version 3 compares every regular component except those explicitly named
by that row's `x_skip`. Nominals are always compared for regular rows. Nonfinite
components without an annotation must match their raw nonfinite outcomes.

The route X header overrides are tanh = 2.397332923201129e-10 and
gamma = 9.528786005519279e-10; the default is 1e-12. These bounds are ten times
the measured retained-component discrepancy between routes. Tanh's slope suffers
cancellation in route X; gamma uses numerical differentiation. Explicit skip
reasons also cover tiny deviations, squared-norm overflow, saturated zero,
and numerical differentiation near gamma poles. Skips apply only to the named
partial or deviation and never to an entire regular row. The complete measured
values, closed skip rules, and cause citations are in
[the oracle report](oracle-math.md#replay-contract).

Source = committed independent oracle report; locator = docs/oracle-math.md,
sections Replay contract and Measured tolerance table; read = direct.

## Acceptance checks

Given the committed math routes, when the Rust replay evaluates all expressions,
then both routes pass their header tolerances and explicit skip contract
(`tests/features/math_replay.feature`, scenario Math routes replay successfully).

Given the source tree, when the math boundary check runs, then scalar
transcendentals and libm calls stay inside src/math.rs
(`tests/features/math_replay.feature`, scenario Scalar math stays in its module).

These scenarios use `tests/test_bdd_math_replay.py`; the Rust replay also checks
all 14 singular endpoint cases against U4 and includes correlated arithmetic
compositions. Tests have a 60-second timeout. No board reads or Petri net changes
are involved.
