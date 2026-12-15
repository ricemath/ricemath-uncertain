I will inspect the Ada math port and its existing tests.
I will reduce the reported line count through reuse while preserving public behavior.
I will keep changes within the Ada task and run focused checks plus tools/gate.sh.
The replay was skipping without AUnit although its standalone probe does not use it; removed that unnecessary prerequisite before consolidation.
The standalone replay passed 2,494 rows per route and 2,362 f32 rows. A trial moving composition to JavaScript added complexity, so I restored the Ada composition path and will consolidate the checks instead.
The first consolidation derives dispatch from public declarations and shares boundary predicates; focused replay remains the regression check. The remaining reduction must preserve independent digamma and geometry tests.
- 2026-12-15T05:56:14Z launcher: no commit for 60 s; 301 s elapsed. Files changed so far: ada/src/ricemath_uncertain-float_helpers.adb, ada/src/ricemath_uncertain-math.adb, ada/src/ricemath_uncertain-math.ads, ada/src/ricemath_uncertain-numbers.ads, ada/tests/api_tests.adb, ada/tests/api_tests.ads, ada/tests/gate.mjs, ada/tests/math_replay.mjs, ada/tests/run_tests.adb, docs/worker-notes/demand-ce08091495f64059abfd5bf1bee432ce.md.
I replaced the duplicated Node ports of Rust unit tests with a generated Rust adapter that runs those same tests against Ada. This reuses all independent references and boundary cases instead of maintaining a second copy.
The reused Rust test adapter is now in place. I removed duplicate AUnit identity checks that the shared test suite covers and am validating the compact replay before the final gate run.
The full gate reached wasm documentation tests but npm could not write its default cache. I restarted the gate with an npm cache under /tmp; no repository configuration changed.
The compact suite passes all fixture checks and all reused Rust tests in under ten seconds. Final reduction uses expression functions and wide f32 hypot squares; compiler and formatting checks pass.
All seven Ada Node checks and both baseline AUnit checks pass. The full gate has passed the Rust and wasm checks and is now running Go checks; I am waiting for its final result.
- 2026-12-15T06:03:51Z launcher: no commit for 60 s; 759 s elapsed. Files changed so far: ada/src/ricemath_uncertain-float_helpers.adb, ada/src/ricemath_uncertain-math.adb, ada/src/ricemath_uncertain-math.ads, ada/src/ricemath_uncertain-numbers.ads, ada/tests/gate.mjs, ada/tests/math_replay.mjs, docs/worker-notes/demand-ce08091495f64059abfd5bf1bee432ce.md.
The full gate passed Ada strict compilation, formatting, replay, AUnit, and 26 proof checks; gnatcheck is unavailable. Python package tests also pass, and the gate continues through its remaining steps.
