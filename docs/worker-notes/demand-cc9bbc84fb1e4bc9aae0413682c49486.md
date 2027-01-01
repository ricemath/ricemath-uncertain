Fix the reported random-check typing and complexity findings without changing its checks.
Read repository instructions and inspect the existing tool and focused tests.
Run focused random-check tests and declared lint steps; leave the full gate to the factory.
The existing tool and Node regressions cover the requested behavior; the CodeGraph index contains no symbols.
I will narrow supported value types and simplify redundant checks, preserving numerical comparisons and retry limits.
Narrowed supported values, reused nominal conversion for structures, fixed ctypes field indexing, and made retry diagnostics initialized.
The self-test passes; focused Node tests and pyright/refurb/ruff checks are running.
All seven Node regression checks passed in about one second, including replay and prerequisite failures.
Removed a redundant wrapper and unused self-test bookkeeping; added coverage for supported ctypes number structures.
The focused gate part passed with seed 6223592533387644270: 10000 cases, 50 functions, zero failures.
Rust formatting and workspace clippy passed; final Python lint checks are being verified. Full gate is reserved for factory checks.
Final checks passed: pyright, refurb, ruff, lint-standard checks and self-test, cargo fmt, workspace clippy, exact-number checks, and focused Node regressions.
Completed the post-check fixes and structure/nonfinite regression coverage; no full gate run, as required by the session budget.
