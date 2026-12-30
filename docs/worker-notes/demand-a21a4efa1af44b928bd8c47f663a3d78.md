# worker notes demand-a21a4efa1af44b928bd8c47f663a3d78
- Plan: add tools/gate_scope.py (given text), insert SCOPE block in tools/gate.sh after cd line, add tests/gate_scope.rs self-test, CHANGELOG line.
- Gate not run here (too long). Proof: self-test, bash -n, shorten(perl) print.
- Found: tools/gate_scope.py and tests/gate_scope.rs and CHANGELOG.d/gate-scope.md may already exist; checking.
- proofs: self-test ok, bash -n checked, perl shorten 46 left out, cargo test gate_scope run
- ruff format applied to tools/gate_scope.py; self-test ok again. Committing (perl leaves out 46 steps).
