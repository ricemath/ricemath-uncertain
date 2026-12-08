Not caught before this row: 25; killed by this row: 0; listed as equivalent: 5.

# Mutants of src/math.rs (row 13)

The 25 MISSED mutants and the 3 TIMEOUT mutants of this row are the same mutants that
`docs/mutants/7-math.md`, `docs/mutants/9-math.md` and `docs/mutants/11-math.md` classify. This
row checked each claim again against the code of today: the line numbers, columns and operators
of the list are the same as in `src/math.rs` of today. They are in two groups:

- 5 comparison mutants are equivalent: no input can tell them from the real code (table 1).
- 20 `box_muller` mutants are reported as MISSED only because the audit command builds with
  the default features. `box_muller` is `#[cfg(feature = "mc")]`, and `mc` is not a default
  feature, so the mutated function is not compiled and no test of the default build can call
  it. With `--features mc` (which `tools/gate.sh` also runs), the unit tests
  `math::mutants_math::box_muller_unit_circle_geometry` and
  `math::mutants_math::box_muller_radius_quadrants_and_endpoint` kill them (table 2). They are
  not killed "by this row" and they are not equivalent, so neither count holds them.

No test of the default build can kill a `box_muller` mutant: the mutated text is not compiled.
A test that reads the source text would only compare text, not behaviour, so this row adds
none. To make the default audit count these 20 as caught, the audit needs `--features mc` (or
`additional_cargo_args = ["--features", "mc"]` in a cargo-mutants configuration file). That
file and the audit command are outside the file set of this row, so this row does not change
them. The equivalent mutants cannot be killed. For these reasons this row adds no test file,
and the count killed by this row is 0. Through the public API, `tests/mutants_11_math.rs`
already checks the behaviour next to each equivalent guard and each timeout guard.

## Table 1: equivalent mutants

| Location in src/math.rs | Mutation | Code fact that makes it equal |
| --- | --- | --- |
| `182:34 d_powf` | `> → >=` | The only added case is `p == 1`, and the earlier `else if p == k(1.0)` branch returns for it, so this comparison never sees `p == 1`. |
| `221:51 d_atan2` | `< → <=` | The only added case is `y == 0 && x == ±0`, which has `h == 0`, and `h != k(0.0)` already makes it invalid. |
| `263:21 d_abs` | `> → >=` | Only `x == ±0` changes the sign, and `defined(x != k(0.0), sign)` returns NaN for both zeros. |
| `280:10 digamma` | `< → <=` | The only added input is `x == -32`, an integer at or below zero, so the first guard on line 277 returns NaN before this line. |
| `307:35 d_gamma` | `< → <=` | `copysign(1, y)` is always `-1` or `+1` (also for zero and NaN `y`), so it is never equal to zero. |

## Table 2: Box-Muller mutants (feature `mc`, not compiled in the default audit)

| Location in src/math.rs | Mutation | Outcome with `--features mc` |
| --- | --- | --- |
| `318:5 box_muller` | return each of the 9 constant pairs in {-1, 0, 1}² | Killed: the unit-circle triangle needs components that are not constant, not zero and not equal. |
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

The real loop at line 286 has no explicit iteration counter. The guards above it bound it: the
input is not NaN, not a pole, and is at least -32, so the loop runs at most 48 times (and zero
times for `+inf`). Only the mutated lines cause the timeouts. A changed line can make this loop
run with no limit: location `src/math.rs:286-288` (`digamma`). This row does not change the
code. This row found no defect in the real code.

## Audit run

In this session, the environment did not allow the audit command of step 1 to run (the command
needed an approval that was not available), so this row has no new cargo-mutants output. The
classification above comes from reading the code of today and from the hand checks below. The
restricted audit that `docs/mutants/11-math.md` records ("54 mutants tested: 25 missed,
25 caught, 1 unviable, 3 timeouts"; with `--features mc` on lines 318-320: "20 caught") matches
the list of this row mutant for mutant.

Hand checks of this row (make the change by hand, run the tests, undo the change):

| Location in src/math.rs | Mutation | Command | Result |
| --- | --- | --- | --- |
| `320:8 box_muller` | `* → +` | `cargo test --offline --features mc --lib box_muller` | Caught: both box_muller unit tests fail. |
| `318:5 box_muller` | return `(0.0, 0.0)` | `cargo test --offline --features mc --lib box_muller` | Caught: both box_muller unit tests fail. |
| `318:18 box_muller` | delete `-` | `cargo test --offline --features mc --lib box_muller` | Caught: both tests fail with a NaN component. |
| `263:21 d_abs` | `> → >=` | `cargo test --offline --features mc` | Not caught: every test passes, as table 1 says. |
