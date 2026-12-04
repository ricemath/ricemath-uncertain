# UNCERTAIN-EXCEL-3 functions.json, manifest, runtime, build

Intent: generate functions.json from JSDoc, add the Office manifest and shared-runtime page, and build the add-in from one Node script. Excel rows stay in Node tests under excel/tests/.

Plan: read AGENTS.md, PLAN.md, excel/src custom functions and the gate steps (a)(d)(f), then write addin.test.ts, addin.mjs, register.ts, functions.html, manifest.xml, and functions.json.

Constraint: at most 400 lines outside excel/generated/; do not edit tools/gate.sh, wasm/, or files outside excel/.

Found 7 `@customfunction` blocks in excel/src/functions.ts. Gate steps: (a) functions-json --check, (d) check-manifest, (f) build. tsc on PATH is a stub; the real compiler is TypeScript 5.9.3 under ricemath-js-tools. Writing tests, then addin.mjs, register.ts, functions.html, and manifest.xml.
- 2026-12-04T17:23:35Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-4ca0d60f3801428f83dffa8cfe5529dd.md.
- 2026-12-04T17:24:35Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: docs/worker-notes/demand-4ca0d60f3801428f83dffa8cfe5529dd.md.
- 2026-12-04T17:25:36Z launcher: no commit for 60 s; 212 s elapsed. Files changed so far: docs/worker-notes/demand-4ca0d60f3801428f83dffa8cfe5529dd.md.
- 2026-12-04T17:26:37Z launcher: no commit for 60 s; 272 s elapsed. Files changed so far: docs/worker-notes/demand-4ca0d60f3801428f83dffa8cfe5529dd.md.
- 2026-12-04T17:27:38Z launcher: no commit for 60 s; 333 s elapsed. Files changed so far: docs/worker-notes/demand-4ca0d60f3801428f83dffa8cfe5529dd.md.
- 2026-12-04T17:28:38Z launcher: no commit for 60 s; 394 s elapsed. Files changed so far: docs/worker-notes/demand-4ca0d60f3801428f83dffa8cfe5529dd.md.
- 2026-12-04T17:29:38Z launcher: no commit for 60 s; 454 s elapsed. Files changed so far: docs/worker-notes/demand-4ca0d60f3801428f83dffa8cfe5529dd.md.
- 2026-12-04T17:30:39Z launcher: no commit for 60 s; 514 s elapsed. Files changed so far: docs/worker-notes/demand-4ca0d60f3801428f83dffa8cfe5529dd.md.
- 2026-12-04T17:31:40Z launcher: no commit for 60 s; 576 s elapsed. Files changed so far: docs/worker-notes/demand-4ca0d60f3801428f83dffa8cfe5529dd.md.
- 2026-12-04T17:32:41Z launcher: no commit for 60 s; 636 s elapsed. Files changed so far: docs/worker-notes/demand-4ca0d60f3801428f83dffa8cfe5529dd.md.
- 2026-12-04T17:33:41Z launcher: no commit for 60 s; 697 s elapsed. Files changed so far: docs/worker-notes/demand-4ca0d60f3801428f83dffa8cfe5529dd.md.
- 2026-12-04T17:34:42Z launcher: no commit for 60 s; 757 s elapsed. Files changed so far: docs/worker-notes/demand-4ca0d60f3801428f83dffa8cfe5529dd.md.
- 2026-12-04T17:35:42Z launcher: no commit for 60 s; 818 s elapsed. Files changed so far: docs/worker-notes/demand-4ca0d60f3801428f83dffa8cfe5529dd.md.
- 2026-12-04T17:36:44Z launcher: no commit for 60 s; 879 s elapsed. Files changed so far: docs/worker-notes/demand-4ca0d60f3801428f83dffa8cfe5529dd.md.
- 2026-12-04T17:37:44Z launcher: no commit for 60 s; 940 s elapsed. Files changed so far: docs/worker-notes/demand-4ca0d60f3801428f83dffa8cfe5529dd.md.
- 2026-12-04T17:38:45Z launcher: no commit for 60 s; 1000 s elapsed. Files changed so far: docs/worker-notes/demand-4ca0d60f3801428f83dffa8cfe5529dd.md.
