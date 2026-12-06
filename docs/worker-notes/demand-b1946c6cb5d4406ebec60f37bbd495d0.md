I will inspect the repository rules and the named math functions.
I will add focused tests for observable mutant differences and document equivalent cases.
I will inspect timeout loops without changing production code, then run focused tests and the project gate.
The five comparison mutants have masking guards; existing mc-only unit tests already cover Box-Muller. Started the default mutation audit with two workers to obey repository build limits; next add boundary and independent transform checks.
Added public equality-boundary tests and a private Box-Muller triangle test; documented five equivalent comparisons and all three unbounded mutant loops. The initial audit needed its target output directory created and is now running.
All three public boundary tests passed immediately. Fixed an unnecessary qualification in the private test; running its isolated 20-mutant audit, clippy, and the mandatory project gate. Timeout mutations have no iteration cap; production code remains untouched.
The triangle test passes in under 0.01 seconds. The project gate stops at prerequisites because aarch64-unknown-linux-gnu is not installed; no toolchain installation or gate changes are authorized. Continue available Rust tests and mutation verification.
The focused mc test and mc clippy pass; formatting is clean. The full default audit is progressing through 320 generated mutants, and the isolated triangle audit is progressing through the requested 20 transform mutants.
Mutation audits remain active; full Rust test suites and no-default-features clippy are queued/running. No production changes or fixture edits have been made.
The default cargo test suite passed, including all doctests; the mc and no-default-feature suites follow. Eleven of twenty transform mutants are caught so far with the new test alone. Started a precise audit of the five equivalent comparisons as a separate confirmation.
