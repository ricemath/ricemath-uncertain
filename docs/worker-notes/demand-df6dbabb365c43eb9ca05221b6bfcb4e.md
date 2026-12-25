Start: read AGENTS.md, check excel/ for the 32 functions, add missing ones + coverage test.
Plan: add wrappers to excel/src/functions.ts, register.ts, regenerate functions.json via addin.mjs, add excel/tests/coverage.test.ts, docs
Wrote excel/src/functions.ts(25 fns), combine.ts(6), register.ts, functions.json regenerated. Next: replay test, coverage test, docs, changelog
wasm built at target/wasm32-unknown-unknown/release; writing excel/tests/uncertain.test.ts
replay test passes (29). adding add/mul/exp/ln/sin/tan/log/pow/nominal/std_dev/variance/derivative/version for coverage, then coverage.test.ts, docs
Done: all 32 names covered in excel/ (31 functions + line_scatter_at_chi2 = option targetChi2); tests pass except replay.test.ts needs RICEMATH_UNCERTAIN_RESULTS (gate-built).
