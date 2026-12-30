KEY_TAIL: SVERIF-FIX-R5-1-ROUTE-O-IMPORT-CYCLE
TITLE: Break the import cycle between gen_route_o_math.py and compare_math_routes.py
STATUS: open
TEXT: Finding F8 of docs/sverif/report.md (D7.2, grade B). The route O generator cannot run: gen_route_o_math.py and compare_math_routes.py import each other at module level.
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
