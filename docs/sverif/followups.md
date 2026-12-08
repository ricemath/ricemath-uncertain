KEY_TAIL: SVERIF-FIX-1-CORE-STD-DEV-AND-GAMMA
TITLE: Core: infinite std dev in Uncertain::new and gamma derivative near its minimum
SIZE: m
DEPENDS_ON: none
TEXT: Findings F1 and F2 of docs/sverif/report.md. Turn on the ignored tests
d3_1_new_rejects_infinite_std_dev and f2_regime_change_derivative_near_zero_route_o in
tests/sverif.rs. May change src/uncertain.rs, src/math.rs and tests/sverif.rs. For F1 the owner
decides whether D3.1 or the doc of `new` holds; change the code or the dod.md line to match.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given `Uncertain::new(1.0, f64::INFINITY)`, when it runs, then the result matches D3.1 and the doc of `new` (test d3_1_new_rejects_infinite_std_dev in tests/sverif.rs).
2. Given the gamma rows of tests/sverif/generated/fresh_points.tsv, when the crate computes the std dev, then it matches route O within the math_o.jsonl tolerance (test f2_regime_change_derivative_near_zero_route_o).
3. Given the head, when `cargo test --offline --test sverif` runs, then no test is ignored and all pass.

KEY_TAIL: SVERIF-FIX-2-BINDING-AND-SKIPPED-CHECKS
TITLE: Tests for the SKIPPED statements and the binding error variants
SIZE: m
DEPENDS_ON: none
TEXT: Finding F3 of docs/sverif/report.md. Add tests for the SKIPPED statements of the report
(D2.5-D2.8, D2.10-D2.15, D3.4-D3.9, D3.11-D3.17, D4.4-D4.18) and for the error variants that
python/pyo3/tests do not name. May change tests/sverif.rs and python/pyo3/tests/. Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given python/pyo3/tests, when they run, then each core error variant is raised once and caught by its class name.
2. Given tests/sverif.rs, when it runs, then each SKIPPED statement id of the report names a test that passes or an ignored test with a finding.
3. Given the head, when `tools/gate.sh` runs, then its last line is GATE GREEN.
