# UNCERTAIN-EXCEL-2

Add Excel custom functions covariance_matrix, correlated_values, erf, erfc, and gamma over the wasm wrapper, plus a Node replay of result bits.

The gate's results file is core_results JSON, not R-lines. The reader will accept both, compare bound rows by bits, and only count functions that are not bound yet.

Next: confirm case shapes and the wasm module, then write functions.ts, fixtures.ts, and replay.test.ts.
Case files: 64 plain unary rows each for erf, erfc and gamma; composed rows use arithmetic at the root. No wasm binary yet, so the release wasm build and core_results run while the Excel files are written.
The replay compares covariance-matrix bits on every core row and full result bits when the root operation is a bound custom function. Unbound roots are counted and printed.
- 2026-12-04T16:38:49Z launcher: no commit for 60 s; 483 s elapsed. Files changed so far: docs/worker-notes/demand-9a6eecaf4cb44906bf62a8af66a9c9b7.md.
- 2026-12-04T16:39:49Z launcher: no commit for 60 s; 544 s elapsed. Files changed so far: docs/worker-notes/demand-9a6eecaf4cb44906bf62a8af66a9c9b7.md.
- 2026-12-04T16:40:50Z launcher: no commit for 60 s; 604 s elapsed. Files changed so far: docs/worker-notes/demand-9a6eecaf4cb44906bf62a8af66a9c9b7.md.
- 2026-12-04T16:41:50Z launcher: no commit for 60 s; 665 s elapsed. Files changed so far: docs/worker-notes/demand-9a6eecaf4cb44906bf62a8af66a9c9b7.md.
- 2026-12-04T16:42:51Z launcher: no commit for 60 s; 725 s elapsed. Files changed so far: docs/worker-notes/demand-9a6eecaf4cb44906bf62a8af66a9c9b7.md.
- 2026-12-04T16:43:52Z launcher: no commit for 60 s; 786 s elapsed. Files changed so far: docs/worker-notes/demand-9a6eecaf4cb44906bf62a8af66a9c9b7.md.
- 2026-12-04T16:44:52Z launcher: no commit for 60 s; 846 s elapsed. Files changed so far: docs/worker-notes/demand-9a6eecaf4cb44906bf62a8af66a9c9b7.md.
- 2026-12-04T16:45:52Z launcher: no commit for 60 s; 907 s elapsed. Files changed so far: docs/worker-notes/demand-9a6eecaf4cb44906bf62a8af66a9c9b7.md.
- 2026-12-04T16:47:53Z launcher: no commit for 60 s; 1027 s elapsed. Files changed so far: docs/worker-notes/demand-9a6eecaf4cb44906bf62a8af66a9c9b7.md.
- 2026-12-04T16:48:53Z launcher: no commit for 60 s; 1088 s elapsed. Files changed so far: docs/worker-notes/demand-9a6eecaf4cb44906bf62a8af66a9c9b7.md.
