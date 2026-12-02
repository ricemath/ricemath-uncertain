Implement the Go batch API using scalar methods so every lane preserves scalar bits.
Read project rules and existing Go replay tests, then write failing batch tests first.
Cover seeded inputs, oracle replay, length errors without writes, and examples.
Run focused Go tests and tools/gate.sh; keep implementation edits in the two requested Go files.
Read scalar Fixed methods, Rust batch length errors, replay helpers, and Go lint configuration; wrote seeded, replay, mismatch, and example tests first and started the expected failing run.
Confirmed missing-symbol failure before implementation. Batch package tests now pass; all-package run initially lacks the C static library, which the running project gate builds. Go lint and full gate are running.
