# UNCERTAIN-EXCEL-2

Add Excel custom functions covariance_matrix, correlated_values, erf, erfc, and gamma over the wasm wrapper, plus a Node replay of result bits.

The gate's results file is core_results JSON, not R-lines. The reader will accept both, compare bound rows by bits, and only count functions that are not bound yet.

Next: confirm case shapes and the wasm module, then write functions.ts, fixtures.ts, and replay.test.ts.
