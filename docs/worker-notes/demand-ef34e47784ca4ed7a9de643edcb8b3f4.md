I will inspect the declared plan and the retained lint refactor before changing code.
I will resolve the reported Ada scope changes while preserving the authorized Rust/C/wasm work.
I will verify exception counts, unchanged fixtures and public API, then run the project gate.
Ada matches b02251f8 already. Removed broad test exceptions; split MC seed tests, extracted replay checks, and isolated the necessary f32 rounding cast. Clippy is guiding the remaining fixes.
Clippy identified the 80-line limit and an unstable pointer helper; extracted summary checks and changed the allocation test to checked aligned slices. Only the value-preserving f32 narrowing exception will remain.
C tests now use typed function-pointer coercions and per-call safety comments; the complex null-contract test is split. Baseline reduced to one exception across the six task files.
Focused workspace tests launched; checking both clippy configurations before the full gate.
Workspace all-feature tests passed, including exact MC pins and both replay routes. The first gate stopped at two local type aliases after statements; moved those aliases to module scope and rerunning.
Both clippy configurations and baseline checker pass. Compared Ada, fixture and generator trees and public API files with b02251f8: unchanged. Full gate is running.
Verified each task-file count decreases (3→0, 2→0, 1→0, 2→1, 1→0, 2→0). Gate has passed Clippy, baseline, C lint and the default Rust tests; continuing the required platform/replay checks.
Gate default, no_std and alloc-only Rust suites passed. Public headers/types and all Ada paths remain unchanged; continuing SIMD and foreign-language replay checks.
- 2026-12-21T08:06:40Z launcher: no commit for 60 s; 364 s elapsed. Files changed so far: capi/src/lib.rs, docs/worker-notes/demand-ef34e47784ca4ed7a9de643edcb8b3f4.md, src/mc.rs, tests/properties.rs, tests/replay_math.rs, tools/lint/baseline.txt, wasm/src/lib.rs.
SIMD host/scalar and AArch64 emulation passed. MC debug tests pass; gate continues with release and language wrappers.
Gate reached wasm/npm documentation tests, then npm failed with EROFS in its default cache. Using npm_config_cache under /tmp (no repository configuration change) and rerunning the gate.
The npm README test uses a temporary cache for this run. Final safety review initializes allocation bytes before aligned slice creation, and uses checked slice access for value writes/reads.
- 2026-12-21T08:08:42Z launcher: no commit for 60 s; 485 s elapsed. Files changed so far: capi/src/lib.rs, docs/worker-notes/demand-ef34e47784ca4ed7a9de643edcb8b3f4.md, src/mc.rs, tests/properties.rs, tests/replay_math.rs, tools/lint/baseline.txt, wasm/src/lib.rs.
Temporary-cache npm README replay passes all four checks. Required gate rerun is progressing; aligned allocation test now initializes bytes and uses safe checked slots.
Gate rerun passed host/no_std/alloc/SIMD stages again and is continuing through MC and wrapper checks. No additional source changes needed.
Wasm replay passed: 2048 arithmetic cases, 2494 math cases, 4 MC cases, 67254 compared values, zero differences. C smoke/header/example and npm package example passed; Go checks are running.
Go race tests passed and gate reached cross builds for arm64, Windows, wasm and big-endian s390x. Waiting for the remaining declared gate steps.
Go cross builds and standalone module passed; Fortran replay: 3179 cases, zero differences. Ada compiler, formatter, proof and AUnit stages passed (optional gnatcheck skipped). Gate reached Python wrappers.
STOP: gate reached Perl, where source snapshot mc.rs.txt must equal refactored src/mc.rs. Updating the protected Perl snapshot is outside this packet. Recorded NEEDS_OWNER.json requesting that exact scope extension; no fixtures changed.
