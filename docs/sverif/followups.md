KEY_TAIL: SVERIF-FIX-R4-1-DOC-NAME-GAPS
TITLE: Name every C and wasm function in docs/c-api.md and docs/wasm.md
SIZE: m
DEPENDS_ON: none
TEXT: Finding F3 of docs/sverif/report.md (statements D6.6 and D5.7, open at recheck 7). docs/c-api.md names 12 of the 48 header names. docs/wasm.md lacks `version`, 28 method names and the status `NOT_AN_INPUT` (10). No test is ignored; the tests `d6_6_docs_name_every_c_and_wasm_function` and `d5_7_status_table_agrees_in_js_header_and_docs` pin the current counts and must be updated with the docs.
Files it may change: docs/c-api.md, docs/wasm.md, tests/sverif.rs, docs/sverif/report.md, docs/sverif/followups.md.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given docs/c-api.md and the C header, when the function names are diffed, then none is missing (D6.6).
2. Given docs/wasm.md and wasm/js/uncertain.d.ts, when the method names and `version` are diffed, then none is missing (D6.6).
3. Given the status table of docs/wasm.md, when it is read against STATUS in wasm/js/uncertain.js, then `NOT_AN_INPUT` (10) is listed (D5.7).
4. Given the head, when `cargo test --offline --test sverif` runs, then all tests pass and the pinned counts match the docs.

KEY_TAIL: SVERIF-FIX-R4-2-CITATION-READ-ROUTE-X
TITLE: Read citation locators (D6.2) and rerun route X (D7.2)
SIZE: m
DEPENDS_ON: none
TEXT: Finding F3 of docs/sverif/report.md (statements D6.2 and D7.2 route X, open at recheck 7). D6.2 needs a session with the sources to read each citation (source, locator, read) in docs/*.md. D7.2 route X needs the Python package `uncertainties` 3.2.4 in a second Python environment. No test is ignored. Set each unread locator to `missing`; record command output for route X.
Files it may change: docs/*.md, docs/sverif/report.md, docs/sverif/followups.md.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each citation in docs/*.md, when its locator is read against the source, then it is kept as `direct` or `via`, or set to `missing` (D6.2).
2. Given gen_route_x*.py run with `--date 2026-11-29` into a temp tree under target/, when `cmp` runs against tests/fixtures/math_x.jsonl and arith_x.jsonl, then the files are identical (D7.2).
