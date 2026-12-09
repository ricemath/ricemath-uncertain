KEY_TAIL: SVERIF-FIX-R3-1-SKIPPED-STATEMENT-CHECKS
TITLE: Check the SKIPPED statements D5.7, D6.2, D6.6, D7.4, D7.6 and D7.2 route X
SIZE: m
DEPENDS_ON: none
TEXT: Finding F3 of docs/sverif/report.md, still open at recheck 3 for the SKIPPED statements D5.7, D6.2, D6.6, D7.4, D7.6 and D7.2 route X. No ignored test remains. Add tests or recorded command output for each statement; do not change code.
Files it may change: tests/sverif.rs, docs/sverif/report.md, docs/sverif/followups.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the wasm module, when each C status code is triggered under Node, then `UncertainError` carries the status and name of `STATUS` (D5.7).
2. Given docs/c-api.md and docs/wasm.md, when the function names of D5.1-D5.7 are diffed, then none is missing (D6.6).
3. Given tests/sverif.rs, when float tolerance literals are compared with the fixture header tolerances, then none is wider (D7.4).
4. Given the 31 public functions, when tests are mapped to routes, then each has two routes of different kinds (D7.6).
5. Given docs, when each citation locator is read against its source, then no locator is unread (D6.2).
