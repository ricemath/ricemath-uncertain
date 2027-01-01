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
| D2.3 | yes | recheck 11: `f2_regime_change_derivative_near_zero_route_o` and the new `d2_3_fresh_points_nominal_matches_libm_bits` pass; the latter covers all 31 math names at the committed fresh points, compares nominal bits with libm (NaNs compared by classification), and reads no new fixture values |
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
| D1.12 | yes | recheck 1: `cargo tree --offline -e normal --depth 1`: `libm v0.2.16` and `ricemath-core v0.1.3` (vendor/generated/ricemath-core) only |
| D2.5, D2.6, D2.7, D2.10, D2.11, D2.12, D2.13, D2.15, D3.4, D3.5, D3.6, D3.7, D3.8, D3.9, D3.11, D3.12, D3.14, D3.15, D3.17 | yes | recheck 1: tests `d2_5_...` to `d3_17_...` of tests/sverif.rs pass (`cargo test --offline --features mc --test sverif`) |
| D2.8 | yes | recheck 3: F5 closed; `d2_8_correlation_relative_4_ulp` is not ignored and passes |
| D2.14 | yes | recheck 3: F4 closed; `d2_14_agrees_with_checks_mean` is not ignored and passes |
| D4.4, D4.5, D4.7, D4.8, D4.9, D4.10, D4.11, D4.13, D4.14, D4.15, D4.17, D4.18 | yes | recheck 1: tests `d4_4_...` to `d4_18_...` of tests/sverif.rs pass |
| D4.6 | yes | recheck 3: F6 closed; `d4_6_self_correlation_exactly_one` is not ignored and passes |
| D4.12 | yes | recheck 3: F7 closed; `d4_12_tanh_identity_8_ulp` is not ignored and passes |
| D4.16 | yes | fix R2-2: `d4_16_cross_target_hash` is not ignored and passes: it builds wasm32-unknown-unknown into target/sverif-wasm, runs the hash of the 31 functions at 4 points under Node through wasm/js/uncertain.js and compares it with the native hash (no typed value) |
| D7.2 | route O math/arithmetic yes (F8 closed); route X SKIPPED | recheck 11: `d7_2_route_o_modules_import_independently` passes. Scratch copies of `gen_route_o_math.py` and `gen_route_o.py`, with their local imports and case files, run with `--date 2026-11-29` and exit 0; `cmp` against `tests/fixtures/math_o.jsonl` and `arith_o.jsonl` exits 0 for both. This reruns those two generators, not every oracle generator. Route X import fails with ModuleNotFoundError; offline limit |
| D7.3 | yes | recheck 1: grep of `ricemath\|pyrmathuncertain\|cargo` in tools/oracle/*.py: empty |
| D7.5 | yes | recheck 1: grep of bare `#[ignore]`, `t.Skip()` and bare `pytest.mark.skip` in tests, go, python, capi: empty; each `#[ignore = ...]` of tests/sverif.rs names a finding |
| D7.7 | pending factory gate | recheck 11: the whole gate is explicitly excluded from this session. Focused Rust verification, repository checks, formatting and document checks are recorded below; no current whole-gate exit or final line is claimed |
| D7.8 | yes | recheck 1: `cargo deny --offline check licenses`: `licenses ok` |
| D7.9 | yes | recheck 2: `function` names of tests/fixtures/math_o.jsonl and math_x.jsonl: 31 in each, set difference empty both ways |
| D5.6 | yes | fix R2-2: gate steps "wasm module: ... every function of the C header exported (Node)" and "JavaScript wrapper: names of wasm/js/uncertain.js and wasm/js/uncertain.d.ts agree (Node)" pass |
| D5.8 | yes | fix R2-2: gate step "wasm replay: every case of tools/oracle/cases_arith.json and cases_math.json, bits equal to the Rust core (Node)" passes |
| D5.12 | yes | fix R2-2: gate step "Go: tests with the race detector" passes; go/cgo/uncertaincgo_test.go `TestOracleAgreement`, `TestCovarianceAndMonteCarlo`, `TestErrorsAndLifetime` |
| D5.17 | partial (F9) | recheck 11: `d4_16_cross_target_hash` passes for the 31 functions at its four fixed points under native Rust and wasm/Node. This is not the required 100 fresh seeded points for every binding; that broader comparison remains unverified |
| D6.7 | yes | fix R2-2: grep of `3\.2\.4\|JCGM 101` in README.md, PROVENANCE.md, docs/*.md: README.md 4, PROVENANCE.md 2, docs/monte-carlo.md 1, docs/oracle-math.md 2 lines |
| D6.6 | yes (F3 documentation part closed) | recheck 11: `d6_6_docs_name_every_c_and_wasm_function` passes against the current C header, wasm declarations and both documents, including `api.version()` |
| D7.4 | yes | recheck 4: grep of float literals in tests/sverif.rs: `1e-16` (line 105) is the 17-digit print floor of route O, applied as `max` with the header tolerance read by `tolerance`; `1e-12` (line 883) is the PSD pivot slack of a property, not a fixture tolerance; no literal widens a header tolerance |
| D5.7 | yes (F3 documentation/status part closed) | recheck 11: `d5_7_status_table_agrees_in_js_header_and_docs` passes for codes 0–10. The repository Node test returned early because its default release wasm file was absent; running `tests/sverif/status_probe.mjs` explicitly against the wasm built by `d4_16_cross_target_hash` prints six OK lines for codes 1, 2, 3, 4, 8, 10. Codes 5, 6, 7, 9 cannot be triggered by the JS API (PANIC traps) |
| D7.6 | yes | fix R3-1: `d7_6_each_of_31_functions_has_two_routes`: each of the 31 names is in the route O fixtures (math_o, arith_o) and in the libm route of tests/sverif.rs |
| D6.2 | SKIPPED (F3 limit, grade B) | recheck 11: a process cannot prove that a person read a citation locator. The required sources and authorized human reading are unavailable in this offline check; AGENTS.md 3.2 forbids inventing a read locator. Kept as a limit, as directed by this task |

## Findings

- F9 (D5.17, grade B, open verification gap). The required hash comparison at 100 fresh seeded points for every binding has not been demonstrated. The current test proves native/wasm agreement at four fixed points only; this bounded result must not be described as full D5.17 coverage. Follow-up work must run the broader comparison, without replacing the existing checks.

Current recheck scope (2026-12-31, base e450fd148a63f0c09eadab46d5183fa3d939fcb6):
rerun the evidence for F1–F8, the failed or partial statement rows, and the two named limits.
Historical recheck results below describe their own bases; they are not proof of the current base.
The final SVERIF line records the current result.

- F1 (D3.1, grade C, special value, closed). Recheck 2: closed by FIX-1 (merge head 5183ba50 is an ancestor of the base): D3.1 of docs/sverif/dod.md and the doc of `Uncertain::new` now both accept positive infinity and reject negative infinity and NaN; `d3_1_new_rejects_infinite_std_dev` checks both and passes without `#[ignore]`. Recheck 1: `d3_1_new_rejects_infinite_std_dev` still fails (left `None`, right `Some(InvalidStdDev)`); the FIX-1 merge head is not an ancestor of the base of this row. `Uncertain::new(1.0, f64::INFINITY)` returns `Ok`; D3.1 expects `Err(InvalidStdDev)`; the doc of `new` says only "negative or NaN". Ignored test `d3_1_new_rejects_infinite_std_dev`.
- F2 (D2.3, grade C, regime change, closed). Recheck 2: closed by FIX-1 (src/math.rs gamma derivative near the minimum); `f2_regime_change_derivative_near_zero_route_o` passes without `#[ignore]` against route O. Recheck 1: `f2_regime_change_derivative_near_zero_route_o` still fails (tests/sverif.rs:98). gamma at x = 1.4615107774734497 and 1.4616892337799072 (sides of the minimum): crate std dev
  5.938216477315258e-7 and 2.7933297115665936e-7, route O 5.938216477357219e-7 and 2.7933297115516466e-7; relative error 7e-12 and
  5e-12, above the math_o.jsonl tolerance 1e-13. Ignored test `f2_regime_change_derivative_near_zero_route_o`.
- F3 follow-up (SVERIF-FIX-2). Recheck 1: the test file python/pyo3/tests/test_errors.py named below is not at this base. Each SKIPPED id of D2.5-D2.8, D2.10-D2.15, D3.4-D3.9, D3.11-D3.17 and D4.4-D4.18 now names a test in tests/sverif.rs (`d<id>_...`, mc ids in module `mc_statements`, run with `--features mc`); nominals are compared with `libm`. D3.4: read of the counter path (no test hook). D3.7: route X not run, NaN or 0 checked. D4.16 is ignored (needs a second target's hash). python/pyo3/tests/test_errors.py raises each core error variant and catches it by class name (VarIdExhaustedError: raised directly, no public call reaches it).
- F4 (D2.14, grade C, closed). Recheck 3: closed by FIX-R2-1; `d2_14_agrees_with_checks_mean` passes without `#[ignore]`. Recheck 2: still fails (tests/sverif.rs:556). Recheck 1: still fails. `McResult::agrees_with` compares std dev only; a linear value with a shifted mean still agrees. Ignored test `d2_14_agrees_with_checks_mean`.
- F5 (D2.8, grade B, closed). Recheck 3: closed by FIX-R2-1; `d2_8_correlation_relative_4_ulp` passes without `#[ignore]`. Recheck 2: still fails (tests/sverif.rs:409). Recheck 1: still fails. `correlation` differs from `covariance / (std_dev std_dev)` by up to 151 ulp relative (4 ulp on the [-1, 1] scale). Ignored test `d2_8_correlation_relative_4_ulp`.
- F6 (D4.6, grade B, closed). Recheck 3: closed by FIX-R2-1; `d4_6_self_correlation_exactly_one` passes without `#[ignore]`. Recheck 2: still fails (left 1.0000000000000002, right 1.0). Recheck 1: still fails. `correlation(a, a)` can be 1 + 1 ulp, not exactly 1. Ignored test `d4_6_self_correlation_exactly_one`.
- F7 (D4.12, grade B, closed). Recheck 3: closed by FIX-R2-1; `d4_12_tanh_identity_8_ulp` passes without `#[ignore]`. Recheck 2: still fails (tests/sverif.rs:967). Recheck 1: still fails. Std dev of `tanh` and of `sinh / cosh` differ by about 10 ulp (8 allowed). Ignored test `d4_12_tanh_identity_8_ulp`.
- F3 (grade B, open limits only: D6.2 and D7.2 route X). Recheck 11: D6.2 still requires authorized reading of the cited sources; route X still requires the unavailable `uncertainties` 3.2.4 package (`python3 -I -c 'import uncertainties'` gives ModuleNotFoundError). Neither limit is closed or promoted. D5.7 and D6.6 are closed by the current name/status checks and explicit Node probe; D7.4 and D7.6 were already closed. Historical broader F3 scope is described in the dated rechecks below.

`cargo test --offline --test sverif -- --ignored`: `d3_1_new_rejects_infinite_std_dev ... FAILED`, `f2_regime_change_derivative_near_zero_route_o ... FAILED`, `test result: FAILED. 0 passed; 2 failed; 0 ignored; 0 measured; 5 filtered out`. Without `--ignored`: `ok. 5 passed; 0 failed; 2 ignored`.
Recheck 1 (2026-12-08, base c28d8017, mpmath 1.3.0): `cargo test --offline --features mc --test sverif -- --include-ignored`: `test result: FAILED. 36 passed; 7 failed; 0 ignored`; the 7 failures are the ignored tests of F1, F2, F4, F5, F6, F7 and D4.16 (F3). Without `--include-ignored`: all tests that are not ignored pass. No finding closed; grade C (F1, F2, F4).
Recheck 2 (2026-12-08, base 2becde22, mpmath 1.3.0): `cargo test --offline --features mc --test sverif -- --include-ignored`: `test result: FAILED. 38 passed; 5 failed; 0 ignored`; the 5 failures are the ignored tests of F4, F5, F6, F7 and D4.16 (F3). Without `--include-ignored`: `ok. 38 passed; 0 failed; 5 ignored`; `cargo test --offline --test sverif`: `ok. 32 passed; 0 failed; 4 ignored`. F1 and F2 closed; grade C (F4).
Recheck 3 (2026-12-09, base d32db209, mpmath 1.3.0): `cargo test --offline --features mc --test sverif -- --include-ignored`: `ok. 43 passed; 0 failed; 0 ignored`. No `#[ignore]` remains in tests/sverif.rs. F4, F5, F6, F7 closed; F3 open for SKIPPED statements; grade B.
Recheck 4 (2026-12-09, base fae285c2, mpmath 1.3.0): `cargo test --offline --features mc --test sverif -- --include-ignored`: `ok. 43 passed; 0 failed; 0 ignored`. No `#[ignore]` remains. D7.4 closed; F3 open for D5.7, D6.2, D6.6, D7.6 and D7.2 route X; grade B.
Recheck 5 (2026-12-09, base cd0f1a18, mpmath 1.3.0): `cargo test --offline --features mc --test sverif`: `ok. 43 passed; 0 failed; 0 ignored`. No `#[ignore]` remains; no open finding has a test. Retry of the SKIPPED statements D5.7, D6.2, D6.6, D7.6 and D7.2 route X: still SKIPPED (the tool run for the name diff of docs/c-api.md and docs/wasm.md, the second Python environment and route X was refused in this session; no Node status probe, citation read or route map exists; no code change allowed in this row). F3 stays open; grade B.

Recheck 6 (fix R3-1, 2026-12-09): `cargo test --offline --test sverif`: `ok. 40 passed; 0 failed; 0 ignored`. D7.6 closed; D5.7 and D6.6 checked with findings (docs gaps above); D6.2 still SKIPPED. D7.2 route X: not rerun (needs the second Python environment). F3 stays open.
Recheck 7 (2026-12-09, base 0ee57517, mpmath 1.3.0): `cargo test --offline --test sverif`: `ok. 40 passed; 0 failed; 0 ignored`. No `#[ignore]` remains; F1, F2, F4, F5, F6, F7 stay closed; no open finding has an ignored test. Retry of the SKIPPED statements: D7.2 route X still SKIPPED (`python3 -I -c 'import uncertainties'`: ModuleNotFoundError; the run is offline, no download); D6.2 still SKIPPED (sources not in the checkout, no machine check of a read locator). D6.6 stays FAIL and D5.7 stays partly (docs gaps; docs may not change in this row, the code is not fixed here). F3 stays open; grade B.
Recheck 8 (2026-12-09, base f46c6d41, mpmath 1.3.0): `cargo test --offline --test sverif`: `ok. 40 passed; 0 failed; 0 ignored`. No `#[ignore]` remains; F1, F2, F4, F5, F6, F7 stay closed. Retry of the SKIPPED statements: D7.2 route X still SKIPPED (`python3 -I -c 'import uncertainties'`: ModuleNotFoundError; the second Python environment was not usable in this session); D6.2 still SKIPPED (sources not in the checkout). D6.6 stays FAIL and D5.7 stays partly (docs gaps; no code or doc change in this row). F3 stays open; grade B.
SVERIF: B 2026-12-09 f46c6d41
Recheck 9 (fix open findings): `cargo test --offline --test sverif_repo`: `ok. 4 passed`. D6.6 and D5.7 closed: docs/wasm.md names `version`, every name of wasm/js/uncertain.d.ts and `NOT_AN_INPUT` (10). D6.2 and D7.2 route X stay SKIPPED (sources and the `uncertainties` package are not available offline; see followups). F3 stays open for those two.

- F8 (D7.2 route O math/arithmetic, grade B, closed). Recheck 11 independently reran `d7_2_route_o_modules_import_independently` (both import orders in fresh interpreters) and both repaired generators in a scratch tree with `--date 2026-11-29`. Each generator exited 0, and both `cmp` commands exited 0: `math_o.jsonl` and `arith_o.jsonl` match the committed fixtures byte for byte. The old import-cycle failure is recorded in Recheck 10; the repair label in followups was not used as proof.
Recheck 10 (2026-12-30, base da36219a, mpmath 1.3.0 under `python3 -I`): `cargo test --offline --features mc --test sverif --test sverif_repo`: `ok. 43 passed; 0 failed` and `ok. 4 passed; 0 failed`; no `#[ignore]` in tests. Closed findings F1, F2, F4, F5, F6, F7 re-checked by these tests: they stay closed. D6.6 and D5.7 (finding F3 part, repaired in Recheck 9): `grep -c NOT_AN_INPUT docs/wasm.md` -> 1, `grep -c 'Method and function list' docs/wasm.md` -> 1, `d6_6_docs_name_every_c_and_wasm_function` and `d5_7_status_table_agrees_in_js_header_and_docs` pass: closed. Limits (named, grade kept): D6.2 needs the cited sources, which AGENTS.md 1 does not let us read here; D7.2 route X needs `uncertainties` 3.2.4: `python3 -I -c 'import uncertainties'` and the same with the second environment both give ModuleNotFoundError, the run is offline. F3 stays open for these two limits (grade B). F8 is new (grade B). Lowest open grade: B.
SVERIF: B 2026-12-30 da36219a

## Recheck 11: independent result after R5

2026-12-31, base e450fd148a63f0c09eadab46d5183fa3d939fcb6, mpmath 1.3.0 under
`python3 -I`. No implementation, fixture or generator was changed. The new test
`d2_3_fresh_points_nominal_matches_libm_bits` closes the table's stale nominal-comparison
SKIPPED note. It uses the existing generated fresh points and libm reference helper.
Route X replay tests use existing generated values; they do not regenerate route X.

Current finding status (historical failures above retain their original context):

| finding | grade | status | current evidence |
|---|---|---|---|
| F1 | C | closed | `d3_1_new_rejects_infinite_std_dev` |
| F2 | C | closed | `f2_regime_change_derivative_near_zero_route_o` |
| F3 | B | limit | D6.2 requires authorized human source reading; D7.2 route X import raises ModuleNotFoundError offline |
| F4 | C | closed | `mc_statements::d2_14_agrees_with_checks_mean` |
| F5 | B | closed | `d2_8_correlation_relative_4_ulp` |
| F6 | B | closed | `d4_6_self_correlation_exactly_one` |
| F7 | B | closed | `d4_12_tanh_identity_8_ulp` |
| F8 | B | closed | `d7_2_route_o_modules_import_independently`; both generators exit 0 and both cmp checks exit 0 |
| F9 | B | open | D5.17 test covers four fixed native/wasm points, rather than 100 fresh points for every binding |

The named Rust tests run in
`nice -n 10 cargo test --offline -j 2 --features mc --test sverif --test sverif_repo -- --nocapture`:
**44 passed, 0 failed, 0 ignored** in sverif; **5 passed, 0 failed, 0 ignored** in
sverif_repo. The Node test in sverif_repo returned early because its default wasm build
was absent. The explicit Node probe below ran all six checks successfully against the
wasm artifact built by `d4_16_cross_target_hash`.

Reproduce the isolated route O regeneration from the repository root:

```sh
python3 -I - <<'PY'
from pathlib import Path
import shutil, subprocess, sys, tempfile
root = Path.cwd()
scratch = Path(tempfile.mkdtemp(prefix='sverif-r6-', dir=root/'target'))
(scratch/'tools/oracle').mkdir(parents=True)
(scratch/'tests/fixtures').mkdir(parents=True)
for name in ['gen_route_o_math.py', 'gen_route_o.py', 'route_o_math_eval.py',
             'compare_math_routes.py', 'cases_math.json', 'cases_arith.json']:
    shutil.copyfile(root/'tools/oracle'/name, scratch/'tools/oracle'/name)
for name in ['gen_route_o_math.py', 'gen_route_o.py']:
    subprocess.run([sys.executable, '-B', str(scratch/'tools/oracle'/name),
                    '--date', '2026-11-29'], check=True)
    print(name, 'exit 0')
for name in ['math_o.jsonl', 'arith_o.jsonl']:
    subprocess.run(['cmp', str(scratch/'tests/fixtures'/name),
                    str(root/'tests/fixtures'/name)], check=True)
    print('cmp', name, 'identical')
PY
```

Observed: both generators `exit 0`; `cmp math_o.jsonl identical` and
`cmp arith_o.jsonl identical`. Committed fixtures were not overwritten.

Reproduce the explicit status probe after the cross-target Rust test:

```sh
python3 -I - <<'PY'
from pathlib import Path
import subprocess
script = Path('tests/sverif/status_probe.mjs').read_text()
wasm = 'target/sverif-wasm/wasm32-unknown-unknown/release/ricemath_uncertain_wasm.wasm'
result = subprocess.run(['node', '--input-type=module', '-e', script, wasm],
                        capture_output=True, text=True, check=True)
print(result.stdout, end='')
lines = result.stdout.splitlines()
assert len(lines) == 6 and all(line.startswith('OK ') for line in lines)
PY
```

Observed: `OK 1 invalid_std_dev`, `OK 2 dimension_mismatch`,
`OK 3 non_finite_covariance`, `OK 4 not_symmetric`,
`OK 8 not_positive_semidefinite`, `OK 10 not an input`.

Focused gate checks: `cargo fmt --all -- --check`,
`cargo clippy --offline -j 2 --features mc --test sverif --test sverif_repo -- -D warnings`,
`python3 -I tools/parts.py --check`, `python3 -I tools/lint/check_fn_docs.py`,
and `python3 -I tools/check_pages.py` all exit 0.
The requested `mw-test tests/sverif.rs tests/sverif_repo.rs` wrapper selected no files
and then passed unsupported `--collect-only` to cargo; the direct focused cargo run
above supplies the test evidence. The whole gate was not run, as required by the
session instructions; its exit 0 and final `GATE GREEN` remain for factory validation.

Lowest grade of the open findings, including limits: **B** (F3 and F9).

SVERIF: B 2026-12-31 e450fd148a63f0c09eadab46d5183fa3d939fcb6
