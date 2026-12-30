KEY_TAIL: SVERIF-FIX-R4-1-DOC-NAME-GAPS
TITLE: Name every C and wasm function in docs/c-api.md and docs/wasm.md
STATUS: repaired
PROOF: docs/c-api.md names every header call. docs/wasm.md now has the section "Method and function list" (`version` and every name of wasm/js/uncertain.d.ts) and lists `NOT_AN_INPUT` (10). The tests `d6_6_docs_name_every_c_and_wasm_function` and `d5_7_status_table_agrees_in_js_header_and_docs` no longer pin a gap: `cargo test --offline --test sverif_repo` -> 4 passed. The 8 header calls that the wrapper does not export (work-length helpers, `lineScatterAtChi2`, `format`, `formatF32`, `parse`) are C-only and stay outside docs/wasm.md.
TEXT: Finding F3 of docs/sverif/report.md (statements D6.6 and D5.7, open at recheck 7).
CRITERIA:
1. Given docs/c-api.md and the C header, when the function names are diffed, then none is missing (D6.6).
2. Given docs/wasm.md and wasm/js/uncertain.d.ts, when the method names and `version` are diffed, then none is missing (D6.6).
3. Given the status table of docs/wasm.md, when it is read against STATUS in wasm/js/uncertain.js, then `NOT_AN_INPUT` (10) is listed (D5.7).
4. Given the head, when `cargo test --offline --test sverif` runs, then all tests pass and the pinned counts match the docs.

KEY_TAIL: SVERIF-FIX-R4-2-CITATION-READ-ROUTE-X
TITLE: Read citation locators (D6.2) and rerun route X (D7.2)
STATUS: cannot be closed in this repository
REASON: D6.2 needs a person with the cited sources to read each locator; the sources are not in this checkout and AGENTS.md 3.2 forbids writing a locator that was not read. D7.2 route X needs the Python package `uncertainties` 3.2.4 in a second environment; `python3 -I -c 'import uncertainties'` fails offline and a fixture value must not be typed. Both stay SKIPPED in docs/sverif/report.md.
TEXT: Finding F3 of docs/sverif/report.md (statements D6.2 and D7.2 route X, open at recheck 7).
CRITERIA:
1. Given each citation in docs/*.md, when its locator is read against the source, then it is kept as `direct` or `via`, or set to `missing` (D6.2).
2. Given gen_route_x*.py run with `--date 2026-11-29` into a temp tree under target/, when `cmp` runs against tests/fixtures/math_x.jsonl and arith_x.jsonl, then the files are identical (D7.2).
