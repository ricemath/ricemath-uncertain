# UNCERTAIN-EXCEL-3 functions.json, manifest, runtime, build

Intent: generate functions.json from JSDoc, add the Office manifest and shared-runtime page, and build the add-in from one Node script. Excel rows stay in Node tests under excel/tests/.

Plan: read AGENTS.md, PLAN.md, excel/src custom functions and the gate steps (a)(d)(f), then write addin.test.ts, addin.mjs, register.ts, functions.html, manifest.xml, and functions.json.

Constraint: at most 400 lines outside excel/generated/; do not edit tools/gate.sh, wasm/, or files outside excel/.
