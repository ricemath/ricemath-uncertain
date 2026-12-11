Not caught before this row: 27; killed by this row: 0; listed as equivalent: 27.

# Mutants of src/math.rs (row 18)

The 27 MISSED mutants and the 3 TIMEOUT mutants are the same mutants as in
`docs/mutants/14-math.md` and `docs/mutants/16-math.md`; the reasons below are the code facts
of `src/math.rs` today. This session did not run `cargo mutants` (no long run here), so the
classification comes from reading the code. The new file `tests/mutants_18_math.rs` checks
the boundary outcomes through the public API; it kills none of the 27, as the table says.

## Equivalent mutants (7 in the default build)

| Location in src/math.rs | Mutation | Code fact that makes it equal |
| --- | --- | --- |
| `182:34 d_powf` | `> → >=` | The only added case is `p == 1`, and the earlier `else if p == k(1.0)` branch returns for it. |
| `221:51 d_atan2` | `< → <=` | The only added case is `y == 0 && x == 0`, where `h == 0` and `h != k(0.0)` is already false. |
| `263:21 d_abs` | `> → >=` | Only `x == ±0` changes the sign, and `defined(x != k(0.0), sign)` gives NaN for both zeros. |
| `301:10 digamma` | `< → <=` | The only added input is `x == -32`, an integer at or below 0, and the guard before it returns NaN. |
| `311:19 digamma` | `< → <=` | `T::EPSILON` is `2^-52` or `2^-23`, never `1e-10`. |
| `311:44 digamma` | `< → <=` | Only `|x - x0| == 1/16` is added; the series there is at least as accurate as the recurrence (55 ulp error at `x0 + 1/16`, see `docs/mutants/14-math.md`), so no accuracy test kills it. This shows a weakness of the real code at `src/math.rs:311`; it is not fixed in this row. |
| `341:35 d_gamma` | `< → <=` | `copysign(1, y)` is `-1` or `+1`, never 0. |

## box_muller (20 mutants): not compiled in the default build

`box_muller` is `#[cfg(feature = "mc")]`; `mc` is not a default feature, so the mutated text
is not compiled by the command of the row. They are killed with `--features mc` by the unit tests
`math::mutants_math::box_muller_unit_circle_geometry` and
`math::mutants_math::box_muller_radius_quadrants_and_endpoint`, which `tools/gate.sh` runs.
They are listed as equivalent here only for the command without that feature: lines 352
(constant pairs, `delete -`, `* → +`, `* → /`), 353 (cols 17 and 22) and 354 (cols 8 and 26).

## Timeout mutants

| Location | Mutation | Iteration limit |
| --- | --- | --- |
| `320:13 digamma` | `< → >` | No limit: for finite `x >= 16`, `x + 1` grows until it stops changing at 2^53; never ends. |
| `322:15 digamma` | `+ → *` | No limit: `x * 1 == x`, so `x` never reaches 16. |
| `322:15 digamma` | `+ → -` | No limit: `x - 1` moves away from 16. |

The real loop has no counter, but the guards above it (not NaN, not a pole, `x >= -32`) bound it
to 48 passes. A changed line can make this loop run with no limit: `src/math.rs:320-322`.
Code is not changed in this row.
