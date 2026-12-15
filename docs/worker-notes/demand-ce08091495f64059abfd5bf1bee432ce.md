I will port src/math.rs into the existing generic Ada library.
I will first read the project rules and existing replay helpers, then write tests before implementation.
I will preserve Rust checks and operation order and use Ada elementary functions.
I will run focused Ada tests and tools/gate.sh and record the results here.
Read Rust scalar derivatives, Go equivalents, and existing Ada scalar probe/replay. Math has no error records; undefined derivatives use NaN. Next: tests and generic Math package.
Wrote oracle replay and Rust boundary/central-difference/Box-Muller test ports before implementation. Initial test skipped because AUnit was not on the default project path; checking the gate environment next.
- 2026-12-15T05:04:24Z launcher: no commit for 60 s; 182 s elapsed. Files changed so far: ada/tests/gate.mjs, ada/tests/math_replay.mjs, ada/tests/tests.gpr, docs/worker-notes/demand-ce08091495f64059abfd5bf1bee432ce.md.
The gate sets GPR_PROJECT_PATH=/usr/share/gpr; AUnit is installed there. Wrote all scalar derivative functions, Rust digamma constants/series, and Box-Muller in generic Ada Math. Next: compile the probe and run full replay.
Split the probe helpers into a generic test package to keep each subprogram short. Strict compilation initially rejected long lines and ambiguous atan2 argument order; formatting and named arguments fixed those diagnostics. Running oracle replay next.
All 2494 rows of both f64 routes and 2362 in-scope f32 rows now pass. Replay exposed excess f32 hypot rounding in the dependency helper; widened its internal sqrt calculation to round f32 once. Corrected a boundary assertion to treat signed zeros as Rust numeric equality does.
Focused Ada gate tests pass: 7/7, including existing helper callers and both oracle routes. Full tools/gate.sh is running. Adding the Rust harmonic-limit digamma checks to cover the split-root and final Bernoulli terms independently.
Added public Math instances alongside Scalar for Float_Types and Long_Float_Types, with direct AUnit coverage. Independent fixed-point harmonic-limit checks now pass all 12 Rust probes, including exact last-bit cases and both split-root window edges. Full gate continues through existing project checks.
Fixed the AUnit declaration to match its SPARK_Mode body annotation; strict compilation now succeeds. Rechecking all Ada callers after exposing Math through Numbers. Full gate has reached Rust tests with no blocking failure so far.
All three AUnit tests pass. Added f32 subnormal sign checks, adjacent-to-one exponent guards, both exact gamma quotient probe inputs, and full Box-Muller quadrant/opposite-angle checks. The focused tests stay well under one minute.
Final focused replay passes with 14 harmonic-limit probes and all added boundary cases. Formatting and whitespace checks pass. No fixtures, generators, plan, gate script, dependency declarations, or files outside Ada and the required worker note were changed.
Full gate passed default Rust tests and documentation tests, then entered no_std checks. The final Ada source and replay remain unchanged while the gate completes.
The gate has passed no-default-features tests and host no_std checks and is checking alloc without std. Final focused replay runtime is about four seconds; three AUnit tests pass. Waiting for the required full-gate result.
Full-gate verification is still running through Rust feature builds. No source changes are pending; awaiting the remaining language and architecture checks.
