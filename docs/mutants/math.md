Previously missed: 64; killed: audit pending; equivalent: audit pending.

The regression tests are in `src/math.rs::mutants_math`, because all listed
helpers are private. Production code, generators, and fixtures are unchanged.

The comparison bound is the committed route O header's `tolerance_rel`, with
absolute error for magnitudes below one. Central differences use Richardson
extrapolation at smooth points. Digamma checks use recurrence, reflection at
half and quarter integers, and the ratio of the committed route O gamma
slope to its nominal. The Box–Muller checks use the radial distribution and
quadrants at eighth turns, including the zero-radius endpoint.

## Equivalent candidates

These code facts do not depend on a tolerance.

| Location | Mutation | Reason |
| --- | --- | --- |
| `129:34`, d_powf | `>` → `>=` | Equality means exponent one, which already returns from the preceding branch. |
| `168:51`, d_atan2 | `<` → `<=` | The added case has both coordinates zero, so the outer nonzero-radius check already rejects it. |
| `210:21`, d_abs | `>` → `>=` | Only zero changes the sign branch, and `defined(x != 0, sign)` discards that sign. |
| `227:10`, digamma | `<` → `<=` | The added input is the integer pole −32, which returns NaN before this branch. |
| `254:35`, d_gamma | `<` → `<=` | `copysign(1, y)` is always either −1 or +1, never zero. |

## Timeout audit

| Location | Mutation | Loop bound |
| --- | --- | --- |
| `235:15`, digamma | `+` → `*` | No iteration limit: multiplication by one leaves every finite input below 16 unchanged. |
| `235:15`, digamma | `+` → `-` | No iteration limit: subtracting one moves inputs away from the upper stopping threshold and eventually stagnates. |

Both mutations can run without a limit; this tests-only row leaves the loop unchanged.

## Validation

The initial audit uses cargo-mutants 27.1.0 with the default features. The
second audit enables `mc` so that Box–Muller is compiled and exercised. Both
use two workers, following the repository build limit. An exploratory unit-only
audit was stopped because it excluded existing integration coverage.

## Independent harmonic-limit accuracy contract

For positive x, digamma(x) is the limit of ln(N) minus the sum of
1/(x+k), k=0..N-1. The test sums in compensated double precision at
N=32,64,...,65536 and extrapolates in 1/N through order eleven.
The logarithm is N's binary exponent times ln(2), read at 50 digits from
the existing route O exp2 slope at zero. This route uses no digamma code,
reflection, recurrence reduction, or Bernoulli coefficients. Two existing
50-digit gamma slope/nominal quotients independently check its rounding.
The bounds below are absolute error budgets in units of the reference ULP;
0.5 requires correct rounding, and 11.5 allows eleven representable steps.

harmonic-probe: 4 0.5
harmonic-probe: 8.010585100137638 0.5
harmonic-probe: 1.698491301220048 11.5
