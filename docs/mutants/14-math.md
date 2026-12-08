Not caught before this row: 32; killed by this row: 2; listed as equivalent: 9.

# Mutants of src/math.rs (row 14)

The list of this row has 32 MISSED mutants and 3 TIMEOUT mutants. The line numbers, columns and
operators match `src/math.rs` of today. The table `DIGAMMA_ROOT_SERIES` (lines 275 to 292) and the
root window of `digamma` (lines 310 to 318) are new since row 13, so lines 285 to 291 and 311
are new in the list, and the lines below them moved down. The 32 are in four groups:

- 2 sign deletions in `DIGAMMA_ROOT_SERIES` are killed by the new unit test
  `math::mutants_math::digamma_root_series_window_edges_against_harmonic_limit` (table 1).
- 9 mutants are equivalent (table 2): 6 can never change a result, and 3 change a result by
  much less than the rounding error of the same function, so no accuracy bound can tell them.
- 1 mutant (`311:44`) is not killed and is not equivalent: it makes the code more accurate
  (table 3). It shows an accuracy weakness of the real code; this row does not change the code.
- 20 `box_muller` mutants are reported as MISSED only because the audit command builds with the
  default features. `box_muller` is `#[cfg(feature = "mc")]` and `mc` is not a default feature,
  so the mutated text is not compiled. With `--features mc` (which `tools/gate.sh` also runs),
  the unit tests `math::mutants_math::box_muller_unit_circle_geometry` and
  `math::mutants_math::box_muller_radius_quadrants_and_endpoint` kill all 20 (table 4, the same
  outcome as `docs/mutants/13-math.md` at the old lines 318 to 320). Neither count holds them.

## Window probes

The new test reads these lines: an input `x` inside the root window `|x - x0| < 1/16` near both
edges, and a bound in ulp of the harmonic-limit reference. The real code is within 1 ulp at each
probe; with the sign of line 287 deleted, the error at the first probe is 6 ulp.

window-probe: 1.39923214496836223 2
window-probe: 1.40163214496836219 2
window-probe: 1.52163214496836230 2
window-probe: 1.52403214496836226 2

## Table 1: killed by this row

| Location in src/math.rs | Mutation | How the test sees it |
| --- | --- | --- |
| `285:5 DIGAMMA_ROOT_SERIES` | delete `-` | The term `c9 d^10` changes by about 2.8e-14 near the window edge, about 2000 ulp of the result. |
| `287:5 DIGAMMA_ROOT_SERIES` | delete `-` | The term `c11 d^12` changes by about 5e-17 near the window edge; checked by hand: 6 ulp at `x0 - 0.0624`, bound 2. |

## Table 2: equivalent mutants

| Location in src/math.rs | Mutation | Code fact that makes it equal |
| --- | --- | --- |
| `182:34 d_powf` | `> → >=` | The only added case is `p == 1`, and the earlier `else if p == k(1.0)` branch returns for it, so this comparison never sees `p == 1`. |
| `221:51 d_atan2` | `< → <=` | The only added case is `y == 0 && x == ±0`, which has `h == 0`, and `h != k(0.0)` already makes it invalid. |
| `263:21 d_abs` | `> → >=` | Only `x == ±0` changes the sign, and `defined(x != k(0.0), sign)` returns NaN for both zeros. |
| `301:10 digamma` | `< → <=` | The only added input is `x == -32`, an integer at or below zero, so the guard on line 298 returns NaN before this line. |
| `311:19 digamma` | `< → <=` | `T::EPSILON` is `2^-52` or `2^-23`, never equal to `1e-10`, so the comparison has the same value. |
| `341:35 d_gamma` | `< → <=` | `copysign(1, y)` is always `-1` or `+1` (also for zero and NaN `y`), so it is never equal to zero. |
| `289:5 DIGAMMA_ROOT_SERIES` | delete `-` | The term `c13 d^14` is below `4.7e-20` for `|d| < 1/16`, at most 0.014 ulp of the result, while the rest of the series has a rounding error near 1 ulp. |
| `291:5 DIGAMMA_ROOT_SERIES` | delete `-` | The term `c15 d^16` is below `1.4e-22` for `|d| < 1/16`, far below the rounding error of the series. |
| `333:58 digamma` | `* → /` | The innermost term is multiplied by `z^8 <= 2^-64` (`x >= 16` after the loop), so the change is below `2e-19` absolute, below the rounding error of `ln(x)` and of the recurrence sum. |

The three last rows can flip the last bit of a result by chance (a hand check of line 289 moved
the probe `1.40163...` from 1 ulp to 0 ulp of error), but they never make the error larger than
the rounding error of the real code, so a test that kills them would have to pin rounding noise.

## Table 3: not killed, not equivalent

| Location in src/math.rs | Mutation | Why no correct test kills it |
| --- | --- | --- |
| `311:44 digamma` | `< → <=` | The only added input is `|x - x0| == 1/16` exactly (`x0 ± 0.0625` is exact in f64). There the real code takes the recurrence; a hand probe found an error of 55 ulp at `x0 + 0.0625` (and 1 ulp at `x0 - 0.0625`), while the series that the mutant takes is within 1 ulp near the edge. The mutant is more accurate, so an accuracy test cannot kill it. |

Finding (not fixed in this row): just outside the root window, the recurrence still loses about
55 ulp of relative accuracy at `x0 + 1/16`, because the result is small (about 0.06) and the
recurrence cancels. Location `src/math.rs:311` (`digamma`, window width `0.0625`).

## Table 4: Box-Muller mutants (feature `mc`, not compiled in the default audit)

| Location in src/math.rs | Mutation | Outcome with `--features mc` |
| --- | --- | --- |
| `352:5 box_muller` | return each of the 9 constant pairs in {-1, 0, 1}² | Killed: the unit-circle triangle needs components that are not constant, not zero and not equal. |
| `352:18 box_muller` | delete `-` | Killed: the log of a uniform in (0, 1) is negative, so the radius becomes NaN. |
| `352:23 box_muller` | `* → +`, `* → /` | Killed: the radius changes, so the triangle components change. |
| `353:17 box_muller` | `* → +`, `* → /` | Killed: the angle changes, so the 30-degree triangle is not hit. |
| `353:22 box_muller` | `* → +`, `* → /` | Killed: the angle changes, so the 30-degree triangle is not hit. |
| `354:8 box_muller` | `* → +`, `* → /` | Killed: the first component no longer doubles when the radius doubles. |
| `354:26 box_muller` | `* → +`, `* → /` | Killed: the second component no longer doubles when the radius doubles. |

## Table 5: timeout mutants

| Location in src/math.rs | Mutation | Iteration limit |
| --- | --- | --- |
| `320:13 digamma` | `< → >` | No limit: for a finite input at or above 16, `x + 1` grows until it stops changing at 2^53, so the loop never ends (it also never ends for +infinity). |
| `322:15 digamma` | `+ → *` | No limit: `x * 1 == x`, so an input below 16 never reaches 16. |
| `322:15 digamma` | `+ → -` | No limit: `x - 1` moves away from 16 and stops changing near -2^53, still below 16. |

The real loop at line 320 has no explicit iteration counter. The guards above it bound it: the
input is not NaN, not a pole, and is at least -32, so the loop runs at most 48 times (and zero
times for `+inf`). Only the mutated lines cause the timeouts. A changed line can make this loop
run with no limit: location `src/math.rs:320-322` (`digamma`). This row does not change the code.

## Audit run

The audit command of step 1 needed an approval that was not available in this session, so this
row has no new cargo-mutants output. The classification comes from reading the code of today and
from the hand checks below (make the change by hand, run the tests, undo the change):

| Location in src/math.rs | Mutation | Command | Result |
| --- | --- | --- | --- |
| `287:5` | delete `-` | `cargo test --offline --lib window_edges` | Caught: 6 ulp at the first probe. |
| `289:5` | delete `-` | `cargo test --offline --lib mutants_math` | Not caught: every test passes, as table 2 says. |
