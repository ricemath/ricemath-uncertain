I will port the Monte Carlo and uncertain modules to the existing Ada generic library.
I will first inspect the plan, source contracts, fixture routes, and Ada test layout.
I will add Ada tests before implementation, preserve Rust operation order, and run the declared gate.
All edits will stay in Ada plus this required progress record; fixtures and plans stay unchanged.
- 2026-12-15T06:32:26Z launcher: no commit for 62 s; 124 s elapsed. Files changed so far: docs/worker-notes/demand-64aa9204cd6e43fb88ff2ec39b5bdf73.md.
Added fixture replay tests first; implementing the missing uncertainty API and Monte Carlo next.
- 2026-12-15T06:34:13Z launcher: no commit for 64 s; 230 s elapsed. Files changed so far: ada/tests/gate.mjs, ada/tests/tests.gpr, ada/tests/value_probe.adb, ada/tests/value_replay.mjs, docs/worker-notes/demand-64aa9204cd6e43fb88ff2ec39b5bdf73.md.
Implemented constructors, sorted chain-rule terms, covariance checks and Cholesky, and deterministic Monte Carlo. Starting compile and replay.
Compile exposed Ada container freezing and style requirements; adjusted type declarations and helper specs. No fixture changes.
Fixture replay builds are running; fixed the dynamic Ada error record aggregate. Next add direct AUnit structural and Monte Carlo checks.
- 2026-12-15T06:39:07Z launcher: no commit for 60 s; 525 s elapsed. Files changed so far: ada/src/ricemath_uncertain-numbers-mc.adb, ada/src/ricemath_uncertain-numbers-mc.ads, ada/src/ricemath_uncertain-numbers.adb, ada/src/ricemath_uncertain-numbers.ads, ada/tests/gate.mjs, ada/tests/tests.gpr, ada/tests/value_probe.adb, ada/tests/value_replay.mjs, docs/worker-notes/demand-64aa9204cd6e43fb88ff2ec39b5bdf73.md.
Added AUnit ports of the core and Monte Carlo behaviors for both real types, with tolerances read from the repository specs.
Compilation is progressing with warnings as errors. The new replay covers every arithmetic and math oracle row in both precisions; numerical checks are next.
Compiler warnings caught the RNG initialization loop; switched to explicit indexed state updates. Checking replay and AUnit outcomes before the full gate.
Full gate started offline. Extending replay to propagation.json and sensitivity outputs while it checks the other language ports.
AUnit passes both precisions. Extended replay now checks oracle gradients and all propagation fixture expressions; aligned f32 Cholesky tolerance and IEEE sorting with the documented contracts.
The replay exposed f32 domain changes. Applying the existing normal-range and rounded-input baseline scope, with no changes to saved fixtures.
Fixture replay passed all 36,383 evaluations, including both routes, both precisions in their documented scope, gradients, and propagation.json. Splitting the direct tests into short procedures.
Direct tests are split into short generic procedures. Added exact sample-count, mean, sample-deviation, and nearest-rank checks; continuing the full gate.
Final focused replay now also checks f32 oracle derivatives, using the same documented rounded-input error bound as values.
Both AUnit and formatting checks pass. The offline gate has passed Rust std tests and is progressing through alloc/no_std configurations. No fixtures or Rust sources changed.
Added f32 derivative checks. One erfc composition reaches subnormal intermediate values, so I am checking its documented f32 replay scope before finalizing.
The derivative scope check now includes nominal value, deviation, and covariance, as docs/f32.md requires. No numeric bound was loosened. Full gate is at SIMD verification.
Final replay passed 54,551 evaluations, now including f32 gradients. All three AUnit cases pass, including both precision instances and exact sample summaries. Awaiting the full project gate.
The final source and test formatting checks are clean. Rust SIMD checks passed; the gate is now on the aarch64 execution route.
No remaining focused-test failures. The full gate has reached aarch64 qemu tests; final code is frozen while that run continues.
Added the independent central-difference core test route for arithmetic, covariance, and correlation, with all tolerances and steps read from the specifications.
The full gate passed the C smoke checks and has reached WebAssembly. The Ada implementation and fixture replay remain unchanged; the added numerical route is compiling.
Full gate stopped at npm pack because the default cache is read-only. Rerunning unchanged gate with npm_config_cache under target/, a writable build directory.
- 2026-12-15T06:54:36Z launcher: no commit for 60 s; 1454 s elapsed. Files changed so far: ada/src/ricemath_uncertain-numbers-mc.adb, ada/src/ricemath_uncertain-numbers-mc.ads, ada/src/ricemath_uncertain-numbers.adb, ada/src/ricemath_uncertain-numbers.ads, ada/tests/api_tests.adb, ada/tests/api_tests.ads, ada/tests/gate.mjs, ada/tests/propagation_checks.adb, ada/tests/propagation_checks.ads, ada/tests/run_tests.adb, ada/tests/tests.gpr, ada/tests/value_probe.adb.
The independent central-difference AUnit route passes. The gate rerun uses only a writable npm cache override; no gate command or project source outside Ada was changed.
All eight Ada Node checks pass (one optional AUnit discovery skip in the standalone invocation); direct AUnit execution passes all cases. The full gate supplies the AUnit project path and will exercise that route too.
The cache-adjusted gate rerun is green through host no_std and SIMD checks. All requested Ada code and tests are written; only completion of the full gate remains.
- 2026-12-15T06:57:12Z launcher: no commit for 61 s; 1609 s elapsed. Files changed so far: ada/src/ricemath_uncertain-numbers-mc.adb, ada/src/ricemath_uncertain-numbers-mc.ads, ada/src/ricemath_uncertain-numbers.adb, ada/src/ricemath_uncertain-numbers.ads, ada/tests/api_tests.adb, ada/tests/api_tests.ads, ada/tests/gate.mjs, ada/tests/propagation_checks.adb, ada/tests/propagation_checks.ads, ada/tests/run_tests.adb, ada/tests/tests.gpr, ada/tests/value_probe.adb.
The npm cache adjustment worked: the rerun has reached the package example without the read-only-cache error. No implementation changes are pending.
The rerun passed npm packing, all 67,254 WebAssembly comparisons, Go formatting, and Go static analysis. It is now running Go race tests.
Go race tests passed (44.4 seconds for the main module). The full gate is cross-compiling Go before its Ada steps.
Full Ada gate is green: all 8 Node checks with no skips, all AUnit cases, strict compilation, formatting, and 26 SPARK checks proved. The full gate is now on Python tests.
Review found a check-order issue: Ada elaborated draw arrays before rejecting bad covariance. Moved draw storage after validation and added a Natural_Last sample-count regression without allocating draws.
- 2026-12-15T07:03:21Z launcher: no commit for 60 s; 1978 s elapsed. Files changed so far: ada/src/ricemath_uncertain-numbers-mc.adb, ada/src/ricemath_uncertain-numbers-mc.ads, ada/src/ricemath_uncertain-numbers.adb, ada/src/ricemath_uncertain-numbers.ads, ada/tests/api_tests.adb, ada/tests/api_tests.ads, ada/tests/gate.mjs, ada/tests/propagation_checks.adb, ada/tests/propagation_checks.ads, ada/tests/run_tests.adb, ada/tests/tests.gpr, ada/tests/value_probe.adb.
The final Monte Carlo validation-order fix passes its large-sample-count regression and both-precision replays. Perl source tests passed; the full gate is testing the standalone distribution.
The guarded-allocation regression and all 54,551 replay evaluations pass. Re-running the exact Ada gate block after that final fix while the full gate finishes other ports.
Full gate reached Wine, which failed because /run/user/1000 is read-only. I will use a writable XDG_RUNTIME_DIR and replay the remaining gate steps. All earlier gate sections passed.
About five minutes remain. Applied the same checked-allocation rule to correlated input construction: dimensions are rejected before allocating the factor. Added a large-means/small-matrix regression and reran all Ada tests.
- 2026-12-15T07:06:26Z launcher: no commit for 61 s; 2164 s elapsed. Files changed so far: ada/src/ricemath_uncertain-numbers-mc.adb, ada/src/ricemath_uncertain-numbers-mc.ads, ada/src/ricemath_uncertain-numbers.adb, ada/src/ricemath_uncertain-numbers.ads, ada/tests/api_tests.adb, ada/tests/api_tests.ads, ada/tests/gate.mjs, ada/tests/propagation_checks.adb, ada/tests/propagation_checks.ads, ada/tests/run_tests.adb, ada/tests/tests.gpr, ada/tests/value_probe.adb.
Final Ada gate block passed after both allocation-order fixes. Full project gate is blocked only by the XLL Wine harness: wineserver requires read-only /run/user/1000 even with a writable XDG_RUNTIME_DIR override. All task code and tests are complete.
