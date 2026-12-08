Not caught before this row: 25; killed by this row: 0; listed as equivalent: 5.

# Mutants of src/math.rs (row 11)

The 25 mutants are the same 25 that `docs/mutants/7-math.md` and `docs/mutants/9-math.md`
classify. They are in two groups:

- 5 comparison mutants are equivalent: no input can tell them from the real code (table 1).
- 20 `box_muller` mutants are reported as MISSED only because the audit command builds with
  the default features. `box_muller` is `#[cfg(feature = "mc")]`, and `mc` is not a default
  feature, so the mutated function is not compiled and no default-feature test can call it.
  With `--features mc`, the unit tests `math::mutants_math::box_muller_unit_circle_geometry`
  and `math::mutants_math::box_muller_radius_quadrants_and_endpoint` kill them (table 2).
  They are not killed "by this row", and they are not equivalent, so neither count holds them.

To make the default audit count them, the audit needs `--features mc` (or a cargo-mutants
configuration with `additional_cargo_args`). That is a change to the audit command or to a
configuration file outside the file set of this row; this row makes no such change.

This row adds `tests/mutants_11_math.rs`. Its tests pin what a user sees next to each
equivalent guard and each timeout guard, through the public `UncertainN` API:

- the digamma recurrence `psi(x + 1) = psi(x) + 1/x` (exact mathematics) on pairs on both
  sides of the loop bound 16 and of the reflection bound -32, read as `Gamma'(x) / Gamma(x)`
  from the gamma slope, with the tolerance of the header of `tests/fixtures/math_o.jsonl`;
- a finite positive gamma slope that returns at once for inputs at and above 16, up to `1e15`,
  and a return for `+inf` (the three timeout mutants make these calls loop);
- the `powf` slope at zero for exponents one ulp above and below one;
- the `atan2` slope in `y` on the negative real axis for both zero signs of `y` and `x = -0.0`.

## Table 1: equivalent mutants

| Location in src/math.rs | Mutation | Code fact that makes it equal |
| --- | --- | --- |
| `182:34 d_powf` | `> → >=` | The case `p == 1` returns from the earlier `else if p == k(1.0)` branch, so this comparison never sees `p == 1`. |
| `221:51 d_atan2` | `< → <=` | The added case `y == 0 && x == ±0` has `h == 0`, which `h != k(0.0)` already makes invalid. |
| `263:21 d_abs` | `> → >=` | Only `x == ±0` changes the sign, and `defined(x != k(0.0), sign)` returns NaN for both zeros. |
| `280:10 digamma` | `< → <=` | The added input `x == -32` is an integer at or below zero, so the first guard returns NaN before this line. |
| `307:35 d_gamma` | `< → <=` | `copysign(1, y)` is always `-1` or `+1` (also for zero and NaN `y`), so it is never equal to zero. |

## Table 2: Box-Muller mutants (feature `mc`, not compiled in the default audit)

| Location in src/math.rs | Mutation | Outcome with `--features mc` |
| --- | --- | --- |
| `318:5 box_muller` | return each of the 9 constant pairs in {-1, 0, 1}² | Killed: the unit-circle triangle needs nonconstant, nonzero, unequal components. |
| `318:18 box_muller` | delete `-` | Killed: the log of a uniform in (0, 1) is negative, so the radius becomes NaN. |
| `318:23 box_muller` | `* → +`, `* → /` | Killed: the radius changes, so the triangle components change. |
| `319:17 box_muller` | `* → +`, `* → /` | Killed: the angle changes, so the 30-degree triangle is not hit. |
| `319:22 box_muller` | `* → +`, `* → /` | Killed: the angle changes, so the 30-degree triangle is not hit. |
| `320:8 box_muller` | `* → +`, `* → /` | Killed: the first component no longer doubles when the radius doubles. |
| `320:26 box_muller` | `* → +`, `* → /` | Killed: the second component no longer doubles when the radius doubles. |

## Table 3: timeout mutants

| Location in src/math.rs | Mutation | Iteration limit |
| --- | --- | --- |
| `286:13 digamma` | `< → >` | No limit: for a finite input at or above 16, `x + 1` grows until it stops changing at 2^53, so the loop never ends (it also never ends for +infinity). |
| `288:15 digamma` | `+ → *` | No limit: `x * 1 == x`, so an input below 16 never reaches 16. |
| `288:15 digamma` | `+ → -` | No limit: `x - 1` moves away from 16 and stops changing near -2^53, still below 16. |

The real loop has no explicit iteration counter. The guards above it bound it: the input is
not NaN, not a pole, and is at least -32, so the loop runs at most 48 times (and zero times
for `+inf`). The timeouts come from the mutated lines only. This row does not change the code.
No defect in the real code was found.

## Audit run

The full audit command of step 1 (`CARGO_NET_OFFLINE=true cargo mutants -p ricemath-uncertain -f src/math.rs --no-shuffle -j 4 -o target/mutants-math`)
finds 320 mutants. It tested 8 of them in the first 3 minutes, so a full run does not fit
the 40-minute session, and it was stopped. This row ran the same command restricted to the
listed lines (`--re 'src/math.rs:(182|221|263|280|286|288|307|318|319|320):'`), with the
new test file in place: "54 mutants tested in 8m: 25 missed, 25 caught, 1 unviable,
3 timeouts". The 25 MISSED are exactly the 25 of tables 1 and 2, and the 3 TIMEOUT are
those of table 3. The second audit, `--re 'src/math.rs:(318|319|320):' --features mc`,
checks table 2: "20 mutants tested in 4m: 20 caught".
