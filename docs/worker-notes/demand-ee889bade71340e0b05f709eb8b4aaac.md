# Worker notes: UNCERTAIN-FN-DOCS-5-UNCERTAIN

- Plan: add `# Usage`, `# Errors`, `# Examples`, `# See also` rustdoc to public functions 29 to 41 of src/uncertain.rs. Doc comments only.
- Why: owner goal 2026-12-01. Facts come from spec/*.yaml and the code.
- Next: read the code and the specs.
- Found: the repo has no spec/*.yaml. Ranges and limits come from the code, docs/derivatives.md, docs/core-spec.md, docs/f32.md.
- Added docs to all 13: log, powi, powf, pow, atan2, hypot, covariance, correlation, covariance_matrix, correlated_values, erf, erfc, gamma. Only correlated_values can return an error.
- `cargo` is not on PATH; next: run doctests with ~/.cargo/bin/cargo, then the gate.
