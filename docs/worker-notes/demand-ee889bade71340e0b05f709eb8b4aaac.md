# Worker notes: UNCERTAIN-FN-DOCS-5-UNCERTAIN

- Plan: add `# Usage`, `# Errors`, `# Examples`, `# See also` rustdoc to public functions 29 to 41 of src/uncertain.rs. Doc comments only.
- Why: owner goal 2026-12-01. Facts come from spec/*.yaml and the code.
- Next: read the code and the specs.
- Found: the repo has no spec/*.yaml. Ranges and limits come from the code, docs/derivatives.md, docs/core-spec.md, docs/f32.md.
- Added docs to all 13: log, powi, powf, pow, atan2, hypot, covariance, correlation, covariance_matrix, correlated_values, erf, erfc, gamma. Only correlated_values can return an error.
- `cargo` is not on PATH; used ~/.cargo/bin/cargo. Doctests passed.
- Failed once: tests/math_boundary.rs forbids `.log(`, `.ln(`, `.hypot(` and similar in src/, comments included. Doctests now use `Uncertain::log(&x, 10.0)` style and core::f64::consts.
- Passed: cargo fmt --check; cargo test --workspace; cargo test --no-default-features --features alloc. cargo clippy --workspace --all-targets -D warnings passed (before the doctest rewrite, which changed comments only).
- NOT run (needed approval): tools/gate.sh and cargo doc. Intra-doc links were checked by reading the code only.
- Last: stop here; the review should run tools/gate.sh.
