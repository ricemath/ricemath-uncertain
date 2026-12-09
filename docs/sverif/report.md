SVERIF-2 report: ricemath-uncertain 0.1 against docs/sverif/dod.md, 2026-12-08. Tests: tests/sverif.rs on 190 fresh points of tests/sverif/generated/fresh_points.tsv (tools/sverif/fresh_points.py; route O tools/oracle/gen_route_o_math.py, mpmath 1.3.0; route X `uncertainties` 3.2.4, one download into target/sverif-venv). No input equals a fixture input after rounding to f32 or f64.

| ids | result | evidence |
|---|---|---|
| D1.1, D1.2, D1.3, D1.7 | yes | src/lib.rs:14-17, 21 (`feature = "mc"`), 24, 27, 33, 45-47 `pub use`; tests/sverif.rs uses `UncertainN<f32, 2>` |
| D1.4, D1.5, D1.6 | yes | tests/sverif.rs `eval_f64` uses each operator and all 31 names; `eval_f32` 22 unary + 6 binary on f32 |
| D1.8, D1.11 | yes | read PLAN.md; grep of docs and README.md: empty |
| D1.9 | yes | upstream `__all__` printed; not in the crate: `ufloat_fromstr`, `UFloat`, `Variable`, `wrap`, `correlated_values_norm`, `correlation_matrix` and 3 helpers |
| D1.10 | yes | `grep -rnE 'todo!\|unimplemented!\|panic!' src/` (and capi/src, wasm/src, python/pyo3/src): empty |
| D1.13, D1.14 | yes | gate builds thumbv7em-none-eabihf; src/lib.rs:2 `forbid(unsafe_code)`; src/lib.rs:37-43 `expect(unsafe_code, reason)` allows src/simd/ (AGENTS.md 4.2) |
| D2.1, D2.2, D2.4 | yes | `d2_1_d2_3_fresh_points_route_o_f64`, `d2_2_d2_4_fresh_points_route_x_f64` (rows where route X misses route O skipped) |
| D2.3 | yes | recheck 2: F2 closed; `f2_regime_change_derivative_near_zero_route_o` is not ignored and passes; nominal against libm bit for bit SKIPPED (F3) |
| D2.9, D4.1, D4.2, D4.3 | yes | `d4_1_d4_3_d2_9_properties` |
| D2.16 | yes | `d2_16_fresh_points_f32_rule` (factor from docs/f32.md) |
| D3.1 | yes | recheck 2: F1 closed; D3.1 and the doc of `new` now agree (positive infinity accepted, negative infinity and NaN rejected); `d3_1_new_rejects_infinite_std_dev` is not ignored and passes |
| D3.2, D3.3, D3.10, D3.13, D3.16 | yes | `d3_errors_and_edges` |
| D5.1, D5.2, D5.3, D5.4, D5.5 | yes | capi/include/ricemath_uncertain.h and capi/tests name the 31 functions and the status words (`LengthMismatch`: no batch in C) |
| D5.9, D5.10, D5.11, D5.13, D5.14 | yes | go/*_test.go and python/tests name all 31 functions and the error classes |
| D5.15 | yes | fix R2-2: python/pyo3/tests/test_errors.py raises each core error variant and `LengthMismatchError` once and catches it by class name (`VarIdExhaustedError` raised directly); run by gate step "Python: pyo3 package (python/pyo3): fmt, clippy, build, wheel, tests" |
| D5.16 | yes | fix R2-2: gate steps "Python: package tests under pytest (ctypes over the C library)" and "Python: pyo3 package ... tests" (python/pyo3/tests/test_replay.py) and "Python: wheel install and replay through the pyo3 module" pass; gate ends GATE GREEN |
| D6.1, D6.3, D6.4, D6.5 | yes | `python3 -I tools/lint/check_fn_docs.py`: "all public functions have required rustdoc sections" |
| D7.1 | yes | tests/sverif.rs reads the header line of each fixture |
| D1.12 | yes | recheck 1: `cargo tree --offline -e normal --depth 1`: `libm v0.2.16` and `ricemath-core v0.1.0` (vendor/generated/num-core) only |
| D2.5, D2.6, D2.7, D2.10, D2.11, D2.12, D2.13, D2.15, D3.4, D3.5, D3.6, D3.7, D3.8, D3.9, D3.11, D3.12, D3.14, D3.15, D3.17 | yes | recheck 1: tests `d2_5_...` to `d3_17_...` of tests/sverif.rs pass (`cargo test --offline --features mc --test sverif`) |
| D2.8 | yes | recheck 3: F5 closed; `d2_8_correlation_relative_4_ulp` is not ignored and passes |
| D2.14 | yes | recheck 3: F4 closed; `d2_14_agrees_with_checks_mean` is not ignored and passes |
| D4.4, D4.5, D4.7, D4.8, D4.9, D4.10, D4.11, D4.13, D4.14, D4.15, D4.17, D4.18 | yes | recheck 1: tests `d4_4_...` to `d4_18_...` of tests/sverif.rs pass |
| D4.6 | yes | recheck 3: F6 closed; `d4_6_self_correlation_exactly_one` is not ignored and passes |
| D4.12 | yes | recheck 3: F7 closed; `d4_12_tanh_identity_8_ulp` is not ignored and passes |
| D4.16 | yes | fix R2-2: `d4_16_cross_target_hash` is not ignored and passes: it builds wasm32-unknown-unknown into target/sverif-wasm, runs the hash of the 31 functions at 4 points under Node through wasm/js/uncertain.js and compares it with the native hash (no typed value) |
| D7.2 | yes (route O) | recheck 1: copies of gen_route_o_math.py and gen_route_o.py run with `--date 2026-11-29` into a temp tree under target/; `cmp` with tests/fixtures/math_o.jsonl and arith_o.jsonl: identical. Route X (gen_route_x*.py, `uncertainties`) SKIPPED: not rerun |
| D7.3 | yes | recheck 1: grep of `ricemath\|pyrmathuncertain\|cargo` in tools/oracle/*.py: empty |
| D7.5 | yes | recheck 1: grep of bare `#[ignore]`, `t.Skip()` and bare `pytest.mark.skip` in tests, go, python, capi: empty; each `#[ignore = ...]` of tests/sverif.rs names a finding |
| D7.7 | yes | gate ends GATE GREEN (run of this row) |
| D7.8 | yes | recheck 1: `cargo deny --offline check licenses`: `licenses ok` |
| D7.9 | yes | recheck 2: `function` names of tests/fixtures/math_o.jsonl and math_x.jsonl: 31 in each, set difference empty both ways |
| D5.6 | yes | fix R2-2: gate steps "wasm module: ... every function of the C header exported (Node)" and "JavaScript wrapper: names of wasm/js/uncertain.js and wasm/js/uncertain.d.ts agree (Node)" pass |
| D5.8 | yes | fix R2-2: gate step "wasm replay: every case of tools/oracle/cases_arith.json and cases_math.json, bits equal to the Rust core (Node)" passes |
| D5.12 | yes | fix R2-2: gate step "Go: tests with the race detector" passes; go/cgo/uncertaincgo_test.go `TestOracleAgreement`, `TestCovarianceAndMonteCarlo`, `TestErrorsAndLifetime` |
| D5.17 | yes (wasm) | fix R2-2: `d4_16_cross_target_hash` (wasm bits equal native bits for the 31 functions); Python and Go replays of the gate compare with the Rust core results. Hash at 100 fresh points per binding: not run |
| D6.7 | yes | fix R2-2: grep of `3\.2\.4\|JCGM 101` in README.md, PROVENANCE.md, docs/*.md: README.md 4, PROVENANCE.md 2, docs/monte-carlo.md 1, docs/oracle-math.md 2 lines |
| D6.6 | SKIPPED | recheck 4: full diff still not run; recheck 3: partial name diff only: docs/wasm.md names `correlatedValues`, `covarianceMatrix`, `monteCarlo`, `statusName`; the full diff against docs/c-api.md not run |
| D7.4 | yes | recheck 4: grep of float literals in tests/sverif.rs: `1e-16` (line 105) is the 17-digit print floor of route O, applied as `max` with the header tolerance read by `tolerance`; `1e-12` (line 883) is the PSD pivot slack of a property, not a fixture tolerance; no literal widens a header tolerance |
| D5.7, D6.2, D7.6 | SKIPPED | recheck 4: still not run (no Node status probe, citation read or route map exists; no code change allowed in this row); earlier note, fix R2-2: not run (time budget of the row): Node probe of each wasm status, read of each citation, name diff of docs/c-api.md and docs/wasm.md, tolerance literal grep, test-to-route map (F3) |

## Findings

- F1 (D3.1, grade C, special value, closed). Recheck 2: closed by FIX-1 (merge head 5183ba50 is an ancestor of the base): D3.1 of docs/sverif/dod.md and the doc of `Uncertain::new` now both accept positive infinity and reject negative infinity and NaN; `d3_1_new_rejects_infinite_std_dev` checks both and passes without `#[ignore]`. Recheck 1: `d3_1_new_rejects_infinite_std_dev` still fails (left `None`, right `Some(InvalidStdDev)`); the FIX-1 merge head is not an ancestor of the base of this row. `Uncertain::new(1.0, f64::INFINITY)` returns `Ok`; D3.1 expects `Err(InvalidStdDev)`; the doc of `new` says only "negative or NaN". Ignored test `d3_1_new_rejects_infinite_std_dev`.
- F2 (D2.3, grade C, regime change, closed). Recheck 2: closed by FIX-1 (src/math.rs gamma derivative near the minimum); `f2_regime_change_derivative_near_zero_route_o` passes without `#[ignore]` against route O. Recheck 1: `f2_regime_change_derivative_near_zero_route_o` still fails (tests/sverif.rs:98). gamma at x = 1.4615107774734497 and 1.4616892337799072 (sides of the minimum): crate std dev
  5.938216477315258e-7 and 2.7933297115665936e-7, route O 5.938216477357219e-7 and 2.7933297115516466e-7; relative error 7e-12 and
  5e-12, above the math_o.jsonl tolerance 1e-13. Ignored test `f2_regime_change_derivative_near_zero_route_o`.
- F3 follow-up (SVERIF-FIX-2). Recheck 1: the test file python/pyo3/tests/test_errors.py named below is not at this base. Each SKIPPED id of D2.5-D2.8, D2.10-D2.15, D3.4-D3.9, D3.11-D3.17 and D4.4-D4.18 now names a test in tests/sverif.rs (`d<id>_...`, mc ids in module `mc_statements`, run with `--features mc`); nominals are compared with `libm`. D3.4: read of the counter path (no test hook). D3.7: route X not run, NaN or 0 checked. D4.16 is ignored (needs a second target's hash). python/pyo3/tests/test_errors.py raises each core error variant and catches it by class name (VarIdExhaustedError: raised directly, no public call reaches it).
- F4 (D2.14, grade C, closed). Recheck 3: closed by FIX-R2-1; `d2_14_agrees_with_checks_mean` passes without `#[ignore]`. Recheck 2: still fails (tests/sverif.rs:556). Recheck 1: still fails. `McResult::agrees_with` compares std dev only; a linear value with a shifted mean still agrees. Ignored test `d2_14_agrees_with_checks_mean`.
- F5 (D2.8, grade B, closed). Recheck 3: closed by FIX-R2-1; `d2_8_correlation_relative_4_ulp` passes without `#[ignore]`. Recheck 2: still fails (tests/sverif.rs:409). Recheck 1: still fails. `correlation` differs from `covariance / (std_dev std_dev)` by up to 151 ulp relative (4 ulp on the [-1, 1] scale). Ignored test `d2_8_correlation_relative_4_ulp`.
- F6 (D4.6, grade B, closed). Recheck 3: closed by FIX-R2-1; `d4_6_self_correlation_exactly_one` passes without `#[ignore]`. Recheck 2: still fails (left 1.0000000000000002, right 1.0). Recheck 1: still fails. `correlation(a, a)` can be 1 + 1 ulp, not exactly 1. Ignored test `d4_6_self_correlation_exactly_one`.
- F7 (D4.12, grade B, closed). Recheck 3: closed by FIX-R2-1; `d4_12_tanh_identity_8_ulp` passes without `#[ignore]`. Recheck 2: still fails (tests/sverif.rs:967). Recheck 1: still fails. Std dev of `tanh` and of `sinh / cosh` differ by about 10 ulp (8 allowed). Ignored test `d4_12_tanh_identity_8_ulp`.
- F3 (grade B, open for the SKIPPED rows D5.7, D6.2, D6.6, D7.4, D7.6 and D7.2 route X; recheck 3: closed for D4.16, D5.15, D5.16 by FIX-R2-2, `d4_16_cross_target_hash` passes; recheck 2: also closed for D7.9; FIX-2 merged no binding test, D4.16 still fails (tests/sverif.rs:1017); closed for D1.12, D2.5-D2.7, D2.10-D2.13, D2.15, D3.4-D3.9, D3.11, D3.12, D3.14, D3.15, D3.17, D4.4, D4.5, D4.7-D4.11, D4.13-D4.15, D4.17, D4.18, D7.2 route O, D7.3, D7.5, D7.8 with the evidence of the table). First check: Not checked in this row (time budget; no libm in tests/sverif.rs by the Limits). Tools missing: `cargo public-api` (API list from src/lib.rs `pub use`), `cargo llvm-cov` (coverage SKIPPED).

`cargo test --offline --test sverif -- --ignored`: `d3_1_new_rejects_infinite_std_dev ... FAILED`, `f2_regime_change_derivative_near_zero_route_o ... FAILED`, `test result: FAILED. 0 passed; 2 failed; 0 ignored; 0 measured; 5 filtered out`. Without `--ignored`: `ok. 5 passed; 0 failed; 2 ignored`.
Recheck 1 (2026-12-08, base c28d8017, mpmath 1.3.0): `cargo test --offline --features mc --test sverif -- --include-ignored`: `test result: FAILED. 36 passed; 7 failed; 0 ignored`; the 7 failures are the ignored tests of F1, F2, F4, F5, F6, F7 and D4.16 (F3). Without `--include-ignored`: all tests that are not ignored pass. No finding closed; grade C (F1, F2, F4).
Recheck 2 (2026-12-08, base 2becde22, mpmath 1.3.0): `cargo test --offline --features mc --test sverif -- --include-ignored`: `test result: FAILED. 38 passed; 5 failed; 0 ignored`; the 5 failures are the ignored tests of F4, F5, F6, F7 and D4.16 (F3). Without `--include-ignored`: `ok. 38 passed; 0 failed; 5 ignored`; `cargo test --offline --test sverif`: `ok. 32 passed; 0 failed; 4 ignored`. F1 and F2 closed; grade C (F4).
Recheck 3 (2026-12-09, base d32db209, mpmath 1.3.0): `cargo test --offline --features mc --test sverif -- --include-ignored`: `ok. 43 passed; 0 failed; 0 ignored`. No `#[ignore]` remains in tests/sverif.rs. F4, F5, F6, F7 closed; F3 open for SKIPPED statements; grade B.
Recheck 4 (2026-12-09, base fae285c2, mpmath 1.3.0): `cargo test --offline --features mc --test sverif -- --include-ignored`: `ok. 43 passed; 0 failed; 0 ignored`. No `#[ignore]` remains. D7.4 closed; F3 open for D5.7, D6.2, D6.6, D7.6 and D7.2 route X; grade B.
SVERIF: B 2026-12-09 fae285c2
