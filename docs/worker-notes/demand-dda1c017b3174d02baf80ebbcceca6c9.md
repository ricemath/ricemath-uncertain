Implement lint standard v1 within the existing checkout and preserve computed results.
Inspect the plan, provenance, current lint configuration, and gate before editing.
Add strict configuration, auditable exception baselines, and checker self-tests.
Run focused lint checks and the complete project gate; record outcomes here.
The base already contains lint standard v1; added only the owner-specified edge_inputs attribute and six-name baseline entry before focused verification.
Checker and mutation self-tests passed. Workspace Clippy found panic unfulfilled in edge_inputs; removed that name as authorized and reduced its baseline count to five (74 total). Running the full gate next.
Formatted the file-level attribute; workspace Clippy, lint inventory (74), and checker self-tests pass in the gate. C lint release build is in progress; no assertions or values changed.
All five new lint gate steps passed; clang-tidy and cppcheck reported not installed. Fixture header checks passed and workspace tests are compiling. Cargo.lock, fixture files, generators, and validation report remain unchanged.
Workspace tests, fixture replays, and byte-for-byte validation report comparison passed. no_std and alloc-without-std checks also passed; the gate is checking mc and platform bindings next.
Release mc tests, wasm no_std build, C smoke (272 checks), C/C++ headers, documented C examples, and wasm release/Clippy passed. Waiting for the remaining wasm replay and Go gate steps.
Wasm replay passed: 67,254 values, zero differences. Gate stopped at Go because the default build cache is read-only; rerunning with GOCACHE and GOLANGCI_LINT_CACHE under target/ (no source workaround).
Go build, vet, and formatters passed with the writable build cache. Staticcheck then hit its own read-only default cache; setting XDG_CACHE_HOME as well and repeating the gate.
With all caches redirected, staticcheck and golangci-lint passed (0 issues). The full gate is now running Go race tests, benchmarks, and cross builds; all earlier checks passed again.
- 2026-12-01T11:23:35Z launcher: no commit for 60 s; 300 s elapsed. Files changed so far: docs/worker-notes/demand-dda1c017b3174d02baf80ebbcceca6c9.md, tests/edge_inputs.rs, tools/lint/baseline.txt.
Go race tests and benchmark invocation passed. Cross builds are in progress; no further implementation changes are needed.
Cross-platform Go builds continue without errors; waiting for the gate result. Final source scope is the edge_inputs expectation and its matching five-name inventory entry.
Finished: full tools/gate.sh exited 0 with gate: green, using writable GOCACHE, GOLANGCI_LINT_CACHE, and XDG_CACHE_HOME under target/. Baseline total: 74 exceptions. clang-tidy and cppcheck skipped because unavailable; all remaining checks, including cross builds, passed.
