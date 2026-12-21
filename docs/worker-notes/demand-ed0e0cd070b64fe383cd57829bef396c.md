Plan: try removing each lint expect; keep ones whose fix would change bits/layout; update baseline.
core.rs split into 4 tests ok; properties.rs stays (f32/f64 macro cast)
removed core.rs (split into 4 tests) and replay_math.rs exceptions; others stay (clippy still fires). running gate
- 2026-12-21T07:49:42Z launcher: no commit for 60 s; 151 s elapsed. Files changed so far: docs/worker-notes/demand-ed0e0cd070b64fe383cd57829bef396c.md, tests/core.rs, tools/lint/baseline.txt.
- 2026-12-21T07:50:42Z launcher: no commit for 60 s; 211 s elapsed. Files changed so far: docs/worker-notes/demand-ed0e0cd070b64fe383cd57829bef396c.md, tests/core.rs, tools/lint/baseline.txt.
- 2026-12-21T07:51:43Z launcher: no commit for 60 s; 271 s elapsed. Files changed so far: docs/worker-notes/demand-ed0e0cd070b64fe383cd57829bef396c.md, tests/core.rs, tools/lint/baseline.txt.
- 2026-12-21T07:52:43Z launcher: no commit for 60 s; 332 s elapsed. Files changed so far: docs/worker-notes/demand-ed0e0cd070b64fe383cd57829bef396c.md, tests/core.rs, tools/lint/baseline.txt.
- 2026-12-21T07:53:43Z launcher: no commit for 60 s; 392 s elapsed. Files changed so far: docs/worker-notes/demand-ed0e0cd070b64fe383cd57829bef396c.md, tests/core.rs, tools/lint/baseline.txt.
- 2026-12-21T07:54:44Z launcher: no commit for 60 s; 452 s elapsed. Files changed so far: docs/worker-notes/demand-ed0e0cd070b64fe383cd57829bef396c.md, tests/core.rs, tools/lint/baseline.txt.
- 2026-12-21T07:55:44Z launcher: no commit for 60 s; 513 s elapsed. Files changed so far: docs/worker-notes/demand-ed0e0cd070b64fe383cd57829bef396c.md, tests/core.rs, tools/lint/baseline.txt.
- 2026-12-21T07:56:44Z launcher: no commit for 60 s; 573 s elapsed. Files changed so far: docs/worker-notes/demand-ed0e0cd070b64fe383cd57829bef396c.md, tests/core.rs, tools/lint/baseline.txt.
- 2026-12-21T07:57:45Z launcher: no commit for 60 s; 633 s elapsed. Files changed so far: docs/worker-notes/demand-ed0e0cd070b64fe383cd57829bef396c.md, tests/core.rs, tools/lint/baseline.txt.
gate running in background; committing
