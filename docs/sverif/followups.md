KEY_TAIL: SVERIF-FIX-R4-2-CITATION-READ-ROUTE-X
TITLE: Resolve the D6.2 citation-reading and D7.2 route X limits
STATUS: open limits, grade B
REASON: D6.2 requires authorized human reading of the cited locators; this offline check cannot establish that reading, and AGENTS.md 3.2 forbids inventing it. D7.2 route X requires uncertainties 3.2.4; the current isolated Python import gives ModuleNotFoundError. Keep both statements SKIPPED until their prerequisites are available.
CRITERIA:
1. Given each citation and an authorized source, when a person reads its locator against that source, then its direct/via status is supported or the locator is set to missing (D6.2).
2. Given uncertainties 3.2.4 and scratch copies of gen_route_x*.py with their case files, when both generators run with --date 2026-11-29, then cmp against tests/fixtures/math_x.jsonl and arith_x.jsonl exits 0 (D7.2).

KEY_TAIL: SVERIF-D5-17-ALL-BINDINGS-FRESH-POINTS
TITLE: Demonstrate D5.17 at 100 fresh seeded points for every binding
STATUS: open verification gap, grade B (F9)
REASON: The current d4_16_cross_target_hash passes for native Rust and wasm at four fixed points. It does not prove the full D5.17 statement. This recheck corrects the previous yes label to partial and preserves the existing passing evidence.
CRITERIA:
1. Given 100 fresh seeded points per function and every binding named by D5, when the 31 math functions run through each binding and the native Rust core, then their result bits agree, with explicit reporting of any nonfinite outcomes and unavailable binding (D5.17).

Closed in this recheck: F8. Both route O generators exited 0 and regenerated math_o.jsonl and arith_o.jsonl byte for byte; there is no remaining import-cycle repair row.
