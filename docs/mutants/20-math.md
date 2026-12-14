Not caught before this row: 27; killed by this row: 0; listed as equivalent: 27.

# Mutants of src/math.rs (row 20)

Lines are those of the head of this row. The tests of this row are in `tests/mutants_20_math.rs`;
they pin the boundary outcomes through the public API and kill none of the 27, as the table says.
Line numbers in the task text are one line lower than the file for `box_muller`, because of its `#[cfg]` line.

## Equivalent mutants (7 in the default build)

| Location in src/math.rs | Mutation | Code fact that makes it equal |
| --- | --- | --- |
| `182:34 d_powf` | `> → >=` | The only added case is `p == 1`, and the earlier `else if p == k(1.0)` branch returns for it. |
| `221:51 d_atan2` | `< → <=` | The only added case is `y == 0 && x == 0`, where `h == 0` and `h != k(0.0)` is already false. |
| `263:21 d_abs` | `> → >=` | Only `x == ±0` changes the sign, and `defined(x != k(0.0), sign)` gives NaN for both zeros. |
| `301:10 digamma` | `< → <=` | The only added input is `x == -32`, an integer at or below 0, and the guard before it returns NaN. |
| `311:19 digamma` | `< → <=` | `T::EPSILON` is `2^-52` or `2^-23`, never `1e-10`. |
| `311:44 digamma` | `< → <=` | Only `|x - x0| == 1/16` is added; the series there agrees with the recurrence to a few ulp, so no tolerance test tells them apart, and no reference of exact bits exists. The real code is not wrong there. |
| `341:35 d_gamma` | `< → <=` | `copysign(1, y)` is `-1` or `+1`, never 0. |

## box_muller (20 mutants): not compiled in the default build

`box_muller` is `#[cfg(feature = "mc")]`, and `mc` is not a default feature, so the mutated
text is not compiled by the command of the row. With `--features mc` the unit tests
`math::mutants_math::box_muller_unit_circle_geometry` and
`math::mutants_math::box_muller_radius_quadrants_and_endpoint` kill them. They are listed as
equivalent here only for the command without that feature: line 352 (constant pairs,
`delete -`, `* → +`, `* → /`), line 353 (cols 17 and 22) and line 354 (cols 8 and 26).

## Timeout mutants

| Location | Mutation | Iteration limit |
| --- | --- | --- |
| `320:13 digamma` | `< → >` | No limit: for finite `x >= 16`, `x + 1` grows until it stops changing at 2^53; never ends. |
| `322:15 digamma` | `+ → *` | No limit: `x * 1 == x`, so `x` never reaches 16. |
| `322:15 digamma` | `+ → -` | No limit: `x - 1` moves away from 16. |

The real loop has no counter, but the guards above it (not NaN, not a pole, `x >= -32`) bound it
to 48 passes. A changed line can make this loop run with no limit: `src/math.rs:320-322`.
Code is not changed in this row.
