Not caught before this row: 30; killed by this row: 3; listed as equivalent: 6.

# Mutants of src/math.rs (row 16)

The other 21 mutants of the 30 are not equivalent and not killed by this row: `311:44` (table 3)
and 20 `box_muller` mutants that the default build does not compile (table 4).

The new test is `math::mutants_math::digamma_last_bit_against_harmonic_limit`. `digamma` is
private, so the test is in the `#[cfg(test)]` module of `src/math.rs`, and this row adds no file
`tests/mutants_16_math.rs`. Its reference is `harmonic_reference`, the harmonic limit in
double-double arithmetic, which does not use the root series or the Bernoulli series.

## Table 1: killed by this row

`docs/mutants/14-math.md` lists these three as equivalent, because each changes a result by much
less than one ulp. They can still change the rounding of the last bit. The test uses inputs where
the real result is the correctly rounded value and the changed result is not.

| Location in src/math.rs | Mutation | Input where the last bit changes |
| --- | --- | --- |
| `289:5 DIGAMMA_ROOT_SERIES` | delete `-` | `x = 1.4971242353683623`, in the root window. |
| `291:5 DIGAMMA_ROOT_SERIES` | delete `-` | `x = 1.5189858881683622`, in the root window. |
| `333:58 digamma` | `* → /` | `x = 16.00535774230957`, which needs no recurrence step. |

## Table 2: equivalent mutants

| Location in src/math.rs | Mutation | Code fact that makes it equal |
| --- | --- | --- |
| `182:34 d_powf` | `> → >=` | The only added case is `p == 1`, and the earlier `else if p == k(1.0)` branch takes it. |
| `221:51 d_atan2` | `< → <=` | The only added case is `y == 0 && x == 0`, where `h != k(0.0)` is already false. |
| `263:21 d_abs` | `> → >=` | Only `x == ±0` gets another sign, and `defined(x != k(0.0), sign)` returns NaN for it. |
| `301:10 digamma` | `< → <=` | The only added input is `x == -32`, a pole for which the first guard of `digamma` already returned NaN. |
| `311:19 digamma` | `< → <=` | `T::EPSILON` is `2^-52` or `2^-23`, never equal to `1e-10`. |
| `341:35 d_gamma` | `< → <=` | `copysign(1, y)` is `-1` or `+1`, never zero. |

## Table 3: not killed, not equivalent

| Location in src/math.rs | Mutation | Why this row has no test for it |
| --- | --- | --- |
| `311:44 digamma` | `< → <=` | It changes only `|x - x0| == 1/16`: at `x0 - 1/16` both paths give the same bits, and at `x0 + 1/16` the changed code is more accurate (1 ulp against 55 ulp), so a test would have to require the worse value. |

Finding (code not changed): `src/math.rs:311` (`digamma`). The root window `0.0625` is narrow
enough that the recurrence at `x0 + 1/16` is still about 55 ulp from the harmonic limit.

## Table 4: not compiled in the default build

`box_muller` is `#[cfg(feature = "mc")]` and `mc` is not a default feature. The command of this row
therefore reports its mutants as MISSED, and no test can change that. With `--features mc`
(which `tools/gate.sh` runs) the existing tests `box_muller_unit_circle_geometry` and
`box_muller_radius_quadrants_and_endpoint` are the ones that check it.

| Location in src/math.rs | Mutation | Reason it is reported as MISSED |
| --- | --- | --- |
| `352:5 box_muller` | return `(0,0)`, `(0,1)`, `(0,-1)`, `(1,0)`, `(1,1)`, `(1,-1)`, `(-1,0)`, `(-1,1)`, `(-1,-1)` | The function is not compiled without `mc`. |
| `352:18 box_muller` | delete `-` | The function is not compiled without `mc`. |
| `352:23 box_muller` | `* → +`, `* → /` | The function is not compiled without `mc`. |
| `353:17 box_muller` | `* → +`, `* → /` | The function is not compiled without `mc`. |
| `353:22 box_muller` | `* → +`, `* → /` | The function is not compiled without `mc`. |
| `354:8 box_muller` | `* → +`, `* → /` | The function is not compiled without `mc`. |
| `354:26 box_muller` | `* → +`, `* → /` | The function is not compiled without `mc`. |

## Table 5: timeout mutants

| Location in src/math.rs | Mutation | Iteration limit |
| --- | --- | --- |
| `320:13 digamma` | `< → >` | No limit: an input above 16 keeps `x > 16` true for ever, because `x + 1` stops changing at 2^53. |
| `322:15 digamma` | `+ → *` | No limit: `x * 1 == x`, so an input below 16 never reaches 16. |
| `322:15 digamma` | `+ → -` | No limit: `x - 1` moves away from 16. |

The real loop has no iteration counter. The guards above it bound it to at most 48 steps. A changed
line can make it run with no limit: `src/math.rs:320-322`.
