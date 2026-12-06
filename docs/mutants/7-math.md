Previously missed: 25; killed: 20; equivalent: 5.

The counts classify the 25 mutants in the packet; the three timeout mutants
are separate. The 20 Box-Muller mutants need the `mc` feature to execute.
The earlier `mutants_math::box_muller_radius_quadrants_and_endpoint` test already
covers them when enabled; this row adds the independent triangle check
`mutants_math::box_muller_unit_circle_geometry`. These are coverage confirmations,
not 20 newly discovered gaps in the current feature-enabled suite.

Locations below name the production lines, which this row does not change.

| Location in src/math.rs | Mutation | Code fact or observable outcome |
| --- | --- | --- |
| `182:34 d_powf` | `> → >=` | Equivalent: the preceding exponent-one branch returns before this comparison can observe equality. |
| `221:51 d_atan2` | `< → <=` | Equivalent: the added case has both coordinates zero and is already rejected by the nonzero-radius guard. |
| `263:21 d_abs` | `> → >=` | Equivalent: only signed zeros change the selected sign, and `defined(x != 0, sign)` discards that sign for both zeros. |
| `280:10 digamma` | `< → <=` | Equivalent: minus 32 is an integer pole returned as NaN before this branch. |
| `307:35 d_gamma` | `< → <=` | Equivalent: `copysign(1, y)` is either minus one or plus one, including for zero and NaN values of y, so it cannot equal zero. |
| `318:5 box_muller` | return `(-1,-1)` | Killed: radii one and two cannot both produce the same constant components. |
| `318:5 box_muller` | return `(-1,0)` | Killed: the first-quadrant triangle requires two positive components. |
| `318:5 box_muller` | return `(-1,1)` | Killed: the first-quadrant triangle requires a positive first component. |
| `318:5 box_muller` | return `(0,-1)` | Killed: the first-quadrant triangle requires two positive components. |
| `318:5 box_muller` | return `(0,0)` | Killed: the interior radial input must give nonzero components. |
| `318:5 box_muller` | return `(0,1)` | Killed: the first component of the triangle is nonzero. |
| `318:5 box_muller` | return `(1,-1)` | Killed: the first-quadrant triangle requires a positive second component. |
| `318:5 box_muller` | return `(1,0)` | Killed: the second component of the triangle is nonzero. |
| `318:5 box_muller` | return `(1,1)` | Killed: the triangle has unequal components. |
| `318:18 box_muller` | delete `-` | Killed: an interior radial input must yield finite components. |
| `318:23 box_muller` | `* → +` | Killed: the triangle's second component must equal half the chosen radius. |
| `318:23 box_muller` | `* → /` | Killed: the triangle's second component must equal half the chosen radius. |
| `319:17 box_muller` | `* → +` | Killed: a one-twelfth-turn uniform must select the 30-degree triangle. |
| `319:17 box_muller` | `* → /` | Killed: a one-twelfth-turn uniform must select the 30-degree triangle. |
| `319:22 box_muller` | `* → +` | Killed: a one-twelfth-turn uniform must select the 30-degree triangle. |
| `319:22 box_muller` | `* → /` | Killed: a one-twelfth-turn uniform must select the 30-degree triangle. |
| `320:8 box_muller` | `* → +` | Killed: scaling the radius from one to two must double the first component. |
| `320:8 box_muller` | `* → /` | Killed: scaling the radius from one to two must double the first component. |
| `320:26 box_muller` | `* → +` | Killed: scaling the radius from one to two must double the second component. |
| `320:26 box_muller` | `* → /` | Killed: scaling the radius from one to two must double the second component. |

The public tests in `tests/mutants_7_math.rs` exercise the masked equality cases
at signed zero and at the reflection threshold, in both supported precisions.
They assert domain outcomes and exact identities; equivalent mutants are
classified by the guards above, not claimed as killed by these tests.
The triangle test uses a 30-60-90 triangle and opposite points on a circle,
not a second implementation of Box-Muller. Its tolerance comes from the
existing `tests/fixtures/math_o.jsonl` header through the unit module's `close`.
No fixture or production expression is changed.

| Timeout location in src/math.rs | Mutation | Iteration limit and consequence |
| --- | --- | --- |
| `286:13 digamma` | `< → >` | No iteration limit: positive infinity stays infinite after adding one, so the changed loop never stops for that input. |
| `288:15 digamma` | `+ → *` | No iteration limit: multiplying by one leaves any admitted input below 16 unchanged. |
| `288:15 digamma` | `+ → -` | No iteration limit: subtracting one moves a finite admitted input away from 16 and eventually stagnates at a negative floating-point value. |

The real loop increments by one from nonpole inputs at least minus 32 until
it reaches 16; more negative inputs use reflection, and positive infinity
skips the loop. The unbounded changed loops are reported without modifying
production code. No defect in the real code was found.

Validation with cargo-mutants 27.1.0 uses two workers and two jobserver tasks
to respect the repository build limit. The isolated command
`cargo mutants -p ricemath-uncertain -f src/math.rs --features mc --re box_muller --no-shuffle -j 2 --jobserver-tasks 2 -o target/mutants-math-triangle -- --lib box_muller_unit_circle_geometry`
(with `CARGO_NET_OFFLINE=true` and `nice -n 10`) reports 20 caught, zero missed,
zero timeouts and zero unviable: the new test alone kills all 20 transform mutants.

`tools/gate.sh` stops at its prerequisite check because the Rust target
`aarch64-unknown-linux-gnu` is not installed; it cannot reach `GATE GREEN`
in this environment. Formatting, mc clippy and no-default-feature clippy pass.

A separate mc-enabled unit-test audit restricted to the five comparison
locations reports five missed, matching precisely the five equivalences above.
The default and mc-enabled Rust test suites pass, including doctests; every
new test completes in under 0.01 seconds.
The no-default-feature Rust suite and the repository lint-standard check pass.
The production prefix of `src/math.rs` is byte-identical to its prior revision;
all changes in that file are inside the existing `#[cfg(test)]` module.

The full default-feature audit completes with 320 generated mutants: 222 caught,
25 missed, 70 unviable and three timeouts. Every MISSED result is in the table:
five equivalent comparisons and 20 transforms excluded from this build by `mc`.
Thus the literal default-feature command cannot kill the transform mutants;
the separate feature-enabled audit above is required to validate them.
The repeat uses `--iterate` to skip the 292 previously caught or unviable cases
and rechecks all 28 survivors with the current tests.
The repeat completes with the same 25 documented misses and three documented
timeouts; no additional MISSED result appears. Its unmutated baseline passes.
The final gate attempt again stops solely at the missing aarch64 target
prerequisite, before running the gate's checks.
