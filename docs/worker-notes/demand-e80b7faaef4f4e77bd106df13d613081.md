Implement the Go batch API using scalar methods so every lane preserves scalar bits.
Read project rules and existing Go replay tests, then write failing batch tests first.
Cover seeded inputs, oracle replay, length errors without writes, and examples.
Run focused Go tests and tools/gate.sh; keep implementation edits in the two requested Go files.
Read scalar Fixed methods, Rust batch length errors, replay helpers, and Go lint configuration; wrote seeded, replay, mismatch, and example tests first and started the expected failing run.
Confirmed missing-symbol failure before implementation. Batch package tests now pass; all-package run initially lacks the C static library, which the running project gate builds. Go lint and full gate are running.
Lint found only the deliberate seeded PRNG; added the required explained gosec exception. Strengthened the first seeded lane to guarantee an undefined derivative/NaN even for length one; gate built the C library, and all-package Go tests are rerunning.
Go test ./... passes including cgo; golangci-lint reports zero issues. Full gate is progressing through Rust workspace tests; no additional implementation changes are needed.
Full Go suite and lint remain green; whitespace check passes. Gate passed workspace tests and docs, and is now checking no_std and feature combinations.
Gate passed no_std, alloc-only, documentation, forced scalar batch tests, and aarch64 lint/build; aarch64 tests under QEMU are running next.
- 2026-12-02T06:48:27Z launcher: no commit for 60 s; 332 s elapsed. Files changed so far: docs/worker-notes/demand-e80b7faaef4f4e77bd106df13d613081.md, go/batch.go, go/batch_test.go.
Gate passed Rust/C/wasm and Go build/format checks, then stopped because staticcheck tried a read-only home cache. Rerunning unchanged gate with XDG and golangci caches directed to writable /tmp.
Gate baseline rejects new lint exceptions even when explained. Reused the existing Monte Carlo seeded generator for test inputs instead, removing the exception and dependency on math/rand/v2; rerunning tests and the gate with writable lint caches.
Updated Go tests pass (6.824 seconds for package tests); gate rerun is validating the exception-free test implementation with cached builds.
Exception-free tests pass the repository lint baseline. Gate has repeated host checks successfully and is finishing QEMU before final Go lint, race tests, and benchmarks.
- 2026-12-02T06:51:30Z launcher: no commit for 60 s; 515 s elapsed. Files changed so far: docs/worker-notes/demand-e80b7faaef4f4e77bd106df13d613081.md, go/batch.go, go/batch_test.go.
Gate passed all architecture/C/wasm checks and Go formatting/staticcheck/golangci-lint (zero issues); final race tests and one-iteration benchmarks are running. Final whitespace check is clean.
Race tests pass (Go package 43.560 seconds), and benchmarks pass. Gate is performing its final Go cross-build checks; implementation and fixtures remain unchanged.
Go cross-builds passed. Gate continues with existing Python binding checks: ctypes tests passed (92 tests); pyo3 lint/build/tests are compiling.
COMPLETE: full tools/gate.sh exited 0 with its existing final line "gate: green", including Go lint, race tests, benchmarks, cross-builds, and all binding checks. Added only go/batch.go, go/batch_test.go, and this required worker record; fixtures and generators were untouched.
