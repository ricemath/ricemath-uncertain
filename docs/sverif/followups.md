KEY_TAIL: SVERIF-FIX-R2-1-CORE-STD-DEV-AND-GAMMA
TITLE: Core: infinite std dev in Uncertain::new and gamma std dev near its minimum (recheck 1)
SIZE: m
DEPENDS_ON: none
TEXT: Findings F1 and F2 of docs/sverif/report.md, still open at recheck 1. Turn on the ignored tests
d3_1_new_rejects_infinite_std_dev and f2_regime_change_derivative_near_zero_route_o in
tests/sverif.rs. If the fix of UNCERTAIN-SVERIF-FIX-1-CORE-STD-DEV-AND-GAMMA is merged into the base,
only remove the two `#[ignore]` lines. For F1 the owner decides whether D3.1 or the doc of `new` holds.
Files it may change: src/uncertain.rs, src/math.rs, tests/sverif.rs.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given `Uncertain::new(1.0, f64::INFINITY)`, when it runs, then the result matches D3.1 and the doc of `new` (test d3_1_new_rejects_infinite_std_dev in tests/sverif.rs).
2. Given the gamma rows of tests/sverif/generated/fresh_points.tsv, when the crate computes the std dev, then it matches route O within the math_o.jsonl tolerance (test f2_regime_change_derivative_near_zero_route_o).
3. Given the head, when `cargo test --offline --test sverif` runs, then the two tests are not ignored and pass.

KEY_TAIL: SVERIF-FIX-R2-2-CORRELATION-TANH-AND-MC-AGREES
TITLE: Correlation rounding, tanh std dev and McResult::agrees_with mean check
SIZE: m
DEPENDS_ON: none
TEXT: Findings F4, F5, F6 and F7 of docs/sverif/report.md. Turn on the ignored tests
d2_14_agrees_with_checks_mean (module mc_statements, `--features mc`), d2_8_correlation_relative_4_ulp,
d4_6_self_correlation_exactly_one and d4_12_tanh_identity_8_ulp in tests/sverif.rs. Where the owner
decides that a dod.md bound is too tight, change the dod.md line and the test bound to match.
Files it may change: src/propagate.rs, src/math.rs, src/mc.rs, docs/sverif/dod.md, tests/sverif.rs.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given a linear value whose Monte Carlo mean is shifted, when `McResult::agrees_with` runs, then it returns false (test d2_14_agrees_with_checks_mean).
2. Given seeded inputs, when `correlation` and `covariance / (std_dev std_dev)` are computed, then they differ by at most 4 ulp relative (test d2_8_correlation_relative_4_ulp).
3. Given a value `a`, when `correlation(a, a)` runs, then the result is exactly 1.0 (test d4_6_self_correlation_exactly_one).
4. Given seeded inputs, when the std dev of `tanh` and of `sinh / cosh` are computed, then they differ by at most 8 ulp (test d4_12_tanh_identity_8_ulp).
5. Given the head, when `cargo test --offline --features mc --test sverif` runs, then the four tests are not ignored and pass.

KEY_TAIL: SVERIF-FIX-R2-3-BINDING-ERRORS-AND-CROSS-TARGET
TITLE: Tests for pyo3 error classes, cross-target hash and the SKIPPED binding statements
SIZE: m
DEPENDS_ON: none
TEXT: Finding F3 of docs/sverif/report.md (D4.16, D5.15, D5.16 and the SKIPPED rows of recheck 1:
D5.6, D5.7, D5.8, D5.12, D5.17, D6.2, D6.6, D6.7, D7.4, D7.6, D7.9). Turn on the ignored test
d4_16_cross_target_hash in tests/sverif.rs by a hash of a second target (wasm under Node) that the
test reads without a typed value. Add python/pyo3/tests/test_errors.py that raises each core error
variant and catches it by class name.
Files it may change: tests/sverif.rs, python/pyo3/tests/, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given python/pyo3/tests, when they run, then each core error variant and `LengthMismatchError` is raised once and caught by its class name.
2. Given the native and the wasm build, when the output hash of the 31 functions at the fixed points is computed, then the two hashes are equal (test d4_16_cross_target_hash).
3. Given each SKIPPED id of recheck 1, when docs/sverif/report.md is read, then it names a command and its output or a test that passes.
4. Given the head, when `tools/gate.sh` runs, then its last line is GATE GREEN.
