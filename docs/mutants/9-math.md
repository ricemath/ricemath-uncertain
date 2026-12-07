Not caught before this row: 25; killed by this row: 0; listed as equivalent: 5.

# Mutants of src/math.rs (row 9)

The 25 mutants are the same 25 that `docs/mutants/7-math.md` classifies. They are in two groups:

- 5 comparison mutants are equivalent: no input can tell them from the real code (table 1).
- 20 `box_muller` mutants are only "missed" because the audit command builds without the
  `mc` feature. `box_muller` is `#[cfg(feature = "mc")]`, so the default build does not
  compile it and no default-feature test can call it. With `--features mc`, the existing unit
  tests `math::mutants_math::box_muller_radius_quadrants_and_endpoint` and
  `math::mutants_math::box_muller_unit_circle_geometry` kill them (table 2). This row does not
  count them as killed by this row.

This row adds `tests/mutants_9_math.rs`. Its tests pin the observable outcomes on both sides of
each equivalent guard through the public `UncertainN` API: slopes of `powf` at exponent one and
two at zero, `abs` slope signs at the smallest subnormals, `atan2` slopes on the branch cut,
and `gamma` slope signs and poles around the reflection threshold minus 32. The expected values
come from exact mathematics (one, zero, NaN and signs).

## Table 1: equivalent mutants

| Location in src/math.rs | Mutation | Code fact that makes it equal |
| --- | --- | --- |
| `182:34 d_powf` | `> → >=` | Equality `p == 1` returns from the earlier `else if p == k(1.0)` branch, so this comparison never sees `p == 1`. |
| `221:51 d_atan2` | `< → <=` | The added case `y == 0 && x == ±0` has `h == 0`, which `h != k(0.0)` already makes invalid. |
| `263:21 d_abs` | `> → >=` | Only `x == ±0` changes the sign, and `defined(x != k(0.0), sign)` returns NaN for both zeros. |
| `280:10 digamma` | `< → <=` | The added input `x == -32` is an integer at or below zero and returns NaN from the first guard. |
| `307:35 d_gamma` | `< → <=` | `copysign(1, y)` is always `-1` or `+1` (also for zero and NaN `y`), so it is never equal to zero. |

## Table 2: Box-Muller mutants (feature `mc`)

| Location in src/math.rs | Mutation | Outcome with `--features mc` |
| --- | --- | --- |
| `318:5 box_muller` | return each of the 9 constant pairs in {-1, 0, 1}² | Killed: the unit-circle triangle needs nonconstant, nonzero, unequal components. |
| `318:18 box_muller` | delete `-` | Killed: the log of a uniform in (0, 1) is negative, so the radius becomes NaN. |
| `318:23 box_muller` | `* → +`, `* → /` | Killed: the radius changes, so the triangle components change. |
| `319:17 box_muller` | `* → +`, `* → /` | Killed: the angle changes, so the 30-degree triangle is not hit. |
| `319:22 box_muller` | `* → +`, `* → /` | Killed: the angle changes, so the 30-degree triangle is not hit. |
| `320:8 box_muller` | `* → +`, `* → /` | Killed: the first component no longer doubles when the radius doubles. |
| `320:26 box_muller` | `* → +`, `* → /` | Killed: the second component no longer doubles when the radius doubles. |

Hand check in this row (fallback method of the task): line 319 `2.0 * PI` → `2.0 + PI`, line 320
body → `(0.0, 1.0)`, and line 318 with `-` deleted. Each was applied by hand, then
`cargo test --offline --features mc --lib box_muller` was run. Both tests failed for each one,
and the source was restored afterwards.

## Table 3: timeout mutants

| Location in src/math.rs | Mutation | Iteration limit |
| --- | --- | --- |
| `286:13 digamma` | `< → >` | No limit: for any finite input at or above 16, `x + 1` grows until it stops changing at 2^53, so the loop never ends (it also never ends for +infinity). |
| `288:15 digamma` | `+ → *` | No limit: `x * 1 == x`, so an input below 16 never reaches 16. |
| `288:15 digamma` | `+ → -` | No limit: `x - 1` moves away from 16 and stops changing near -2^53, still below 16. |

The real loop has no explicit iteration counter. It is bounded by the guards above it: the
input is finite, is not a pole, and is at least minus 32, so the loop runs at most 48 times.
These timeouts come from the mutated lines only. This row does not change the code. No defect
in the real code was found.

## Audit run

This session could not run the step 1 audit command
(`CARGO_NET_OFFLINE=true cargo mutants -p ricemath-uncertain -f src/math.rs --no-shuffle -j 4 -o target/mutants-math`):
the execution environment refused it without approval. The classification above comes from the
code and from the hand check. A default-feature audit is expected to report the same 25 MISSED,
because the new tests only exercise equivalent guards and the default build excludes `box_muller`.
