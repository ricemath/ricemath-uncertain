KEY_TAIL: SVERIF-FIX-R5-1-ROUTE-O-IMPORT-CYCLE
TITLE: Break the import cycle between gen_route_o_math.py and compare_math_routes.py
STATUS: repaired
TEXT: Finding F8 of docs/sverif/report.md (D7.2): the unchanged evaluator now lives in route_o_math_eval.py, imported by both modules without a cycle. `cargo test --offline --test sverif_repo d7_2_route_o_modules_import_independently` passes; both imports failed before the repair. Scratch copies of gen_route_o_math.py and gen_route_o.py run under target/ with `--date 2026-11-29` and exit 0; `cmp` confirms math_o.jsonl and arith_o.jsonl are identical to the committed fixtures. `cargo test --offline --test sverif` passes (36 tests, none ignored).
CRITERIA:
1. Given tools/oracle/, when `python3 tools/oracle/gen_route_o_math.py --date 2026-11-29` runs into a temp tree under target/, then it exits 0 (D7.2).
2. Given that run and gen_route_o.py with the same date, when `cmp` runs against tests/fixtures/math_o.jsonl and arith_o.jsonl, then the files are identical (D7.2).
3. Given the head, when `cargo test --offline --test sverif` runs, then all tests pass.

KEY_TAIL: SVERIF-FIX-R4-2-CITATION-READ-ROUTE-X
TITLE: Read citation locators (D6.2) and rerun route X (D7.2)
STATUS: cannot be closed in this repository (limit)
REASON: D6.2 needs a person with the cited sources to read each locator; AGENTS.md 3.2 forbids writing a locator that was not read. D7.2 route X needs the Python package `uncertainties` 3.2.4, which is not installed and cannot be downloaded offline. Both stay SKIPPED and keep grade B.
CRITERIA:
1. Given each citation in docs/*.md, when its locator is read against the source, then it is kept as `direct` or `via`, or set to `missing` (D6.2).
2. Given gen_route_x*.py run with `--date 2026-11-29` into a temp tree under target/, when `cmp` runs against tests/fixtures/math_x.jsonl and arith_x.jsonl, then the files are identical (D7.2).
