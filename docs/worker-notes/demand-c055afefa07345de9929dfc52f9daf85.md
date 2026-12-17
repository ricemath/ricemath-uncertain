Plan: find the 8 expect sites in mc, x86_64, fixed, math, uncertain; fix; lower baseline.
- 2026-12-17T04:22:28Z launcher: no commit for 60 s; 211 s elapsed. Files changed so far: docs/worker-notes/demand-c055afefa07345de9929dfc52f9daf85.md, src/fixed.rs, src/math.rs, src/mc.rs, src/simd/x86_64.rs, src/uncertain.rs, tools/lint/baseline.txt.
Cleared all listed sites (get-based helpers, u64_to_f64, f64_to_f32 by bits verified vs as on 12M values); clippy+lint green; gate running.
