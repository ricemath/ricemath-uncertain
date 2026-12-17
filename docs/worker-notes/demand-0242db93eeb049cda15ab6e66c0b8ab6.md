Task refactory 15: fix v1 lint sites in 10 files, lower baseline. Plan: remove #[expect], fix code without changing arithmetic, run clippy + gate.
- turn6: fixed validation_report, capi replay/threads (Result instead of unwrap/index/panic). Next: wasm, small tests.
- 2026-12-17T04:25:31Z launcher: no commit for 60 s; 191 s elapsed. Files changed so far: capi/tests/replay.rs, capi/tests/threads.rs, docs/worker-notes/demand-0242db93eeb049cda15ab6e66c0b8ab6.md, examples/validation_report.rs, tests/edge_inputs.rs, tests/fixtures_math.rs, tests/math_boundary.rs, tests/mutants_core.rs, tests/propagate.rs, tests/replay_fixed.rs, wasm/examples/core_results.rs.
- turn11: all files edited; running clippy.
- turn18: clippy clean, baseline lowered, outputs compared; running check_lints and gate.
