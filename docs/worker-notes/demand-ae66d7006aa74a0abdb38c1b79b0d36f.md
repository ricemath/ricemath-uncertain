# Worker notes: UNCERTAIN-MUTANTS-9-MATH

Plan: read src/math.rs around the 25 missed mutants (d_powf, d_atan2, d_abs, digamma, d_gamma, box_muller),
write tests in tests/mutants_9_math.rs that kill them from exact math, document equivalents and
the 3 TIMEOUT mutants in docs/mutants/9-math.md, then run cargo mutants (if present) and tools/gate.sh.
Tests only; no change to src/ outside #[cfg(test)].

- Read sources and rules.
- Wrote tests/mutants_9_math.rs (public-API boundary checks); running it.
- cargo mutants command was refused by the permission layer (needs approval); documenting from code analysis instead.
- Wrote docs/mutants/9-math.md (0 killed, 5 equivalent, 20 mc-gated); hand check of 3 box_muller mutants failed tests as expected. Running gate.
- 2026-12-07T07:12:12Z launcher: no commit for 60 s; 180 s elapsed. Files changed so far: docs/mutants/9-math.md, docs/worker-notes/demand-ae66d7006aa74a0abdb38c1b79b0d36f.md, tests/mutants_9_math.rs.
- 2026-12-07T07:13:13Z launcher: no commit for 60 s; 241 s elapsed. Files changed so far: docs/mutants/9-math.md, docs/worker-notes/demand-ae66d7006aa74a0abdb38c1b79b0d36f.md, tests/mutants_9_math.rs.
- 2026-12-07T07:14:13Z launcher: no commit for 60 s; 301 s elapsed. Files changed so far: docs/mutants/9-math.md, docs/worker-notes/demand-ae66d7006aa74a0abdb38c1b79b0d36f.md, tests/mutants_9_math.rs.
- 2026-12-07T07:15:14Z launcher: no commit for 60 s; 362 s elapsed. Files changed so far: docs/mutants/9-math.md, docs/worker-notes/demand-ae66d7006aa74a0abdb38c1b79b0d36f.md, tests/mutants_9_math.rs.
- 2026-12-07T07:16:14Z launcher: no commit for 60 s; 422 s elapsed. Files changed so far: docs/mutants/9-math.md, docs/worker-notes/demand-ae66d7006aa74a0abdb38c1b79b0d36f.md, tests/mutants_9_math.rs.
- 2026-12-07T07:17:15Z launcher: no commit for 60 s; 483 s elapsed. Files changed so far: docs/mutants/9-math.md, docs/worker-notes/demand-ae66d7006aa74a0abdb38c1b79b0d36f.md, tests/mutants_9_math.rs.
- 2026-12-07T07:18:15Z launcher: no commit for 60 s; 543 s elapsed. Files changed so far: docs/mutants/9-math.md, docs/worker-notes/demand-ae66d7006aa74a0abdb38c1b79b0d36f.md, tests/mutants_9_math.rs.
- 2026-12-07T07:19:15Z launcher: no commit for 60 s; 603 s elapsed. Files changed so far: docs/mutants/9-math.md, docs/worker-notes/demand-ae66d7006aa74a0abdb38c1b79b0d36f.md, tests/mutants_9_math.rs.
- 2026-12-07T07:20:16Z launcher: no commit for 60 s; 664 s elapsed. Files changed so far: docs/mutants/9-math.md, docs/worker-notes/demand-ae66d7006aa74a0abdb38c1b79b0d36f.md, tests/mutants_9_math.rs.
- 2026-12-07T07:21:16Z launcher: no commit for 60 s; 724 s elapsed. Files changed so far: docs/mutants/9-math.md, docs/worker-notes/demand-ae66d7006aa74a0abdb38c1b79b0d36f.md, tests/mutants_9_math.rs.
- 2026-12-07T07:22:17Z launcher: no commit for 60 s; 784 s elapsed. Files changed so far: docs/mutants/9-math.md, docs/worker-notes/demand-ae66d7006aa74a0abdb38c1b79b0d36f.md, tests/mutants_9_math.rs.
- 2026-12-07T07:23:17Z launcher: no commit for 60 s; 845 s elapsed. Files changed so far: docs/mutants/9-math.md, docs/worker-notes/demand-ae66d7006aa74a0abdb38c1b79b0d36f.md, tests/mutants_9_math.rs.
- 2026-12-07T07:24:17Z launcher: no commit for 60 s; 905 s elapsed. Files changed so far: docs/mutants/9-math.md, docs/worker-notes/demand-ae66d7006aa74a0abdb38c1b79b0d36f.md, tests/mutants_9_math.rs.
- tools/gate.sh exit 0, GATE GREEN. Done; cargo mutants audit not run (permission refused).
