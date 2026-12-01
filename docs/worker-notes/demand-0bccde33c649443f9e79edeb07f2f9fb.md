Implement the requested standard-library ctypes package over the existing C API.
Read the repository plan, provenance, header, errors, and lint configuration before implementation.
Add arithmetic, ownership, typed errors, stubs, and focused tests in the assigned Python paths.
Run Python lint/tests and the complete offline gate; leave git writes to the launcher.
- 2026-12-01T16:50:38Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-0bccde33c649443f9e79edeb07f2f9fb.md.
Read the C ABI and core Display texts; implemented loading, all prototypes, owned arithmetic, error mapping, and the two gate steps. Resolving strict ruff rules and adding tests/stubs next.
The first focused run passed 25/26 tests; corrected the stub test to inspect property getters. All requested source and test files are now written; running clean lint, focused tests, then the full gate.
Strict ruff check and format now pass. Focused arithmetic, error, ownership, loader, stub, and version tests pass; the complete gate is running with two build jobs.
Expanded scalar comparisons to integer and float operands in both orders; all 42 Python tests pass and strict lint/format pass. The full gate reported existing lint-baseline mismatches in untouched Go/Rust files and continued into workspace tests; no out-of-scope edits made.
The gate passed the workspace's Rust, C ABI, replay, thread, and documentation tests and regenerated the matching validation report. Cargo.lock has no diff and the Python tree contains no noqa directives; waiting for the remaining platform and Go steps.
Reviewed all declared C prototypes, platform loader names, Python 3.10-compatible syntax, public stub signatures, and finalizer lifetime handling. No additional implementation changes are needed; the gate has also passed no_std/alloc checks and warning-free Rust documentation.
Added an independent analytic derivative route with exactly representable inputs for all four operators, variance, cloning, covariance, and correlation. Focused Python checks remain green; aarch64 unit tests passed and cross-target replay tests are progressing.
All 43 Python tests pass in under one second. The full gate reached Go, then failed because the default Go build cache is read-only; rerunning unchanged gate with GOCACHE inside target/ to resolve the environment restriction.
The rerun uses only a writable Go cache override, preserving every existing gate step. All implementation and focused verification are complete; waiting for the full gate to reach the new Python steps.
