Implement the random C input checker, deterministic replay, form comparisons, and table output.
Inspect the generated header and number-form examples before choosing input ranges.
Add the gate part and focused stand-in tests; preserve fixtures and public APIs.
Run the affected gate steps and lints; the factory will run the full gate.
Header inspection found opaque uncertainty handles and status/out scalar functions; number-form tables have no example column. Implementing a handle adapter plus explicit input ranges and exhaustive exclusions.
- 2027-01-01T16:45:16Z launcher: no commit for 60 s; 121 s elapsed. Files changed so far: docs/worker-notes/demand-cc9bbc84fb1e4bc9aae0413682c49486.md.
Wrote the first checker implementation with ctypes ownership, header discovery, deterministic draws, bounded retries, comparisons, diagnostics, and self-tests. Next generate explicit header exclusions and run focused checks.
Discovered 80 C prototypes: 50 supported scalar/handle functions and 30 explicit exclusions. Stand-in self-test passed. Building the shared C library and resolving strict Python lint before full-size random runs.
- 2027-01-01T16:49:20Z launcher: no commit for 60 s; 365 s elapsed. Files changed so far: docs/worker-notes/demand-cc9bbc84fb1e4bc9aae0413682c49486.md, tools/random_check.py, tools/random_inputs.d/findings.tsv, tools/random_inputs.d/not-drawn.tsv, tools/random_inputs.d/ranges.tsv.
- 2027-01-01T16:50:21Z launcher: no commit for 60 s; 426 s elapsed. Files changed so far: docs/worker-notes/demand-cc9bbc84fb1e4bc9aae0413682c49486.md, tools/random_check.py, tools/random_inputs.d/findings.tsv, tools/random_inputs.d/not-drawn.tsv, tools/random_inputs.d/ranges.tsv.
A 200-case run passed all 50 functions (10,000 cases). Added the required gate part, Node CLI and prerequisite regressions, documentation, and changelog part. Next run the new gate step and required lints.
CLI tests passed fresh seeds, byte-for-byte replay, typed table cells, missing library/tool/Python, empty table rejection, and header inventory. Ruff, exact-number checks, and lint inventory passed. Strengthened wrong-result self-test to assert a real subprocess exit status.
Workspace cargo fmt and cargo clippy --workspace --all-targets -- -D warnings passed. The actual C run remains green. Reviewing form edge cases and the final gate integration before the last validation pass.
Expanded form tests exposed Python integers being mistaken for ratios through their numerator/denominator attributes. Restricted ratio handling to C structures and added integer/double cell regressions. No C or Rust fault was found.
Focused gate part passed with a fresh seed and 10,000 cases; all seven Node regressions passed. Final parts, lint inventory/self-test, exact-number, Ruff, shell syntax, and Node syntax checks passed. Full gate remains reserved for the factory as instructed.
Complete: 50 supported functions, 30 audited exclusions, no open C/Rust findings, 10,000 fresh cases passed at seed 7055972329274040705. All focused tests and required lints passed; no fixtures, Rust APIs, or C APIs changed. Full gate execution is left to the factory.
