Plan: remove lint expects file by file, run clippy, fix with no value change, keep those that would change values/API/unsafe layout with reason.
Go revive nolint stays: renaming UncertainError would change the public API.
- 2026-12-20T22:00:58Z launcher: no commit for 60 s; 211 s elapsed. Files changed so far: capi/src/lib.rs, docs/worker-notes/demand-a29bdefc16e24befbc5759df83b007fb.md, src/math.rs, src/mc.rs, tests/core.rs, tests/propagate.rs, tests/properties.rs, tests/replay_arith.rs, tests/replay_math.rs, tools/lint/baseline.txt, wasm/src/lib.rs.
