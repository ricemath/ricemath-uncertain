Previously uncaught: 25; killed by this row: 20; equivalent: 5.

`cargo mutants` needs approval in this session, so a new mutation run was not done; each mutant was checked by reading `src/math.rs`.
The 20 `box_muller` mutants (lines 277 to 279) are killed by the existing test `box_muller_radius_quadrants_and_endpoint` in the `#[cfg(test)]` module of `src/math.rs`.
That test needs `--features mc`; `box_muller` is compiled only with that feature, so a run without it reports all 20 as MISSED.

## Equivalent mutants

| Location | Mutation | Reason it is equal |
|---|---|---|
| `src/math.rs` line 141 (`d_powf`), col 34 | `p > 1` to `p >= 1` | The branch `p == 1` on line 138 returns first, so `p` is never 1 on line 141. |
| `src/math.rs` line 180 (`d_atan2`), col 51 | `x < 0` to `x <= 0` | Both partials already need `h != 0`, and `y == 0 && x == 0` gives `h == 0`, so the changed case is false either way. |
| `src/math.rs` line 222 (`d_abs`), col 21 | `x > 0` to `x >= 0` | Only `x == 0` changes `sign`, and `defined(x != 0, sign)` returns NaN for `x == 0`. |
| `src/math.rs` line 239 (`digamma`), col 10 | `x < -32` to `x <= -32` | `-32.0` is a pole (a non-positive integer) and returns NaN on line 237 before this test. |
| `src/math.rs` line 266 (`d_gamma`), col 35 | `copysign(1, y) < 0` to `<= 0` | `copysign(1, y)` is `1` or `-1`, never `0`. |

## Mutants killed by existing tests

| Location | Mutation | Test |
|---|---|---|
| `src/math.rs` line 277 col 5 | `box_muller` replaced with a constant pair (9 mutants) | `box_muller_radius_quadrants_and_endpoint` checks `exp(-(x*x+y*y)/2) == u` and the signs of each quadrant. |
| `src/math.rs` line 277 | delete `-`; `*` to `+` or `/` in `-2.0 * log(u1)` | Same test: the radius check fails. |
| `src/math.rs` lines 278, 279 | `*` to `+` or `/` | Same test: the angle `2*PI*u2` and the products `r*cos`, `r*sin` are fixed by the radius and the quadrant signs. |

## TIMEOUT mutants (3)

All three are infinite loops. The loop `while x < 16.0` in `digamma` has no iteration limit; it ends only because `x` grows by 1 each pass.

| Location | Mutation | Why it does not stop |
|---|---|---|
| `src/math.rs` line 245 (`digamma`), col 13 | `x < 16` to `x > 16` | For `x > 16` the test stays true while `x + 1` grows, until `x + 1 == x` in `f64` (about 2^53); then the loop never ends. |
| `src/math.rs` line 247 (`digamma`), col 15 | `x + 1` to `x * 1` | `x` never changes, so `x < 16` stays true. |
| `src/math.rs` line 247 (`digamma`), col 15 | `x + 1` to `x - 1` | `x` falls, so `x < 16` stays true. |

The code is not changed in this row. In the real code the loop is bounded: the entry test `x < -32` sends large negative values to the reflection branch, so the loop runs at most 48 times (from `x >= -32` to 16).
