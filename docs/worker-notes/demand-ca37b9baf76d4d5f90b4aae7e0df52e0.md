I will add tests that compare C API exports with the hand-written header.
I will include a missing-declaration case and readable set differences.
Changes will stay in tests and this required work record; fixtures and API sources stay untouched.
I will run focused C API tests and tools/gate.sh before handing in.
Implemented source/header name extraction, including existing export macros, and positive, missing, extra, and parser edge cases; next run formatting and focused tests.
Focused tests passed (4 tests, 0.21 s). Clippy found two std/core error-trait imports; corrected them and started the full gate.
The corrected test passes workspace clippy with warnings denied; the gate has passed repository lint and C checks and is running the Rust test suite.
Full gate is progressing through workspace Rust tests; formatting, clippy, repository lint, and C checks passed. No API or fixture files changed.
Workspace tests, no-default-features tests, alloc-only checks, and documentation passed; gate is continuing through platform kernels and remaining integration checks.
Rust checks and C integration checks passed, including release Monte Carlo, C smoke, C++ header syntax, and linked examples; waiting for the final Go gate steps.
Gate reached Go staticcheck but its default cache is read-only. Re-running the unchanged gate with XDG_CACHE_HOME under target/ to keep tool caches writable.
Gate rerun with a writable cache has passed workspace tests again and is progressing through feature checks; no source changes were needed for the cache failure.
The cache-adjusted gate has reached Go lint again; all preceding checks passed and the final tools are running.
Go lint passed with zero issues using the writable cache; the gate is running its final race-detector tests and benchmark pass.
Go race-detector tests and benchmarks passed; the gate is finishing its cross-platform Go builds.
Cross-platform Go builds are still running without reported errors; requested header/export tests remain complete and passing.
Go cross-platform builds passed, as did 132 Python ctypes tests. The gate also includes the PyO3 package and is building and testing it now.
Completed: tools/gate.sh is green with XDG_CACHE_HOME under target/. All four new tests pass; unavailable optional tools/targets were skipped by the gate. Only the test file and this work record were changed.
