# Worker notes demand-a21a4efa1af44b928bd8c47f663a3d78
- Plan: add tools/gate_scope.py (text from task), wire tools/gate.sh review block, add Rust test in tests/, changelog line.
- Proof: self-test, bash -n, shorten() check for perl. No whole gate run (time limit).
- Existing tools/gate_scope.py, gate.sh block, tests/gate_scope.rs, CHANGELOG line already on branch. Self-test ok, bash -n ok, perl shorten leaves 46 steps. Next: cargo test gate_scope, commit.
- Rust test gate_scope ok (13s). perl/ has no blank-line commit to remove. Committing notes only; code already on branch.
- Format applied; harness snapshot fe1d0bed holds it. Final: self-test ok, ruff clean.
