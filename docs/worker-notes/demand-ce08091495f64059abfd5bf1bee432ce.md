I will inspect the Ada math change and the project rules.
I will reduce the author change to the 400-line budget through reuse and concise structure.
I will preserve the math behavior and fixture coverage, then run the Ada tests and project gate.
The existing math port and replay are present; the overage is in repeated declarations, dispatch tables, and test scaffolding. I will consolidate these while keeping fixture and boundary coverage.
The focused build is running. I replaced redundant numeric conversions with the existing Of_64 helper; next I will remove duplicated replay dispatch scaffolding.
- 2026-12-15T05:44:35Z launcher: no commit for 60 s; 181 s elapsed. Files changed so far: ada/src/ricemath_uncertain-float_helpers.adb, ada/src/ricemath_uncertain-math.adb, ada/src/ricemath_uncertain-math.ads, ada/src/ricemath_uncertain-numbers.ads, ada/tests/api_tests.adb, ada/tests/api_tests.ads, ada/tests/gate.mjs, ada/tests/math_operations.adb, ada/tests/math_operations.ads, ada/tests/math_probe.adb, ada/tests/math_replay.mjs, ada/tests/run_tests.adb.
Focused fixture replay passed before consolidation (both oracle routes and 2362 f32 rows). Expression functions now reuse Of_64 and live with their formula declarations; strict compilation is being checked.
The duplicated Ada replay units have been replaced by a generated adapter driven by the API declarations. The new adapter is built only in target/; the full gate is running with writable cache paths.
The library compiles after moving expression functions beside their declarations. I am validating the generated adapter and measuring the remaining source footprint against the requested budget.
The generated replay adapter now compiles; focused gate checks are running. The requested 400-line aggregate budget is not met yet; numerical coverage has been retained.
The adapter now handles GNAT nonfinite output and preserves the strict compiler warnings, validity checks, and disabled contraction. I have kept the harmonic-limit and boundary tests rather than remove coverage to meet the line count.
All seven Ada Node regression checks and all three AUnit tests pass. The math replay still covers 2494 rows per f64 route and 2362 in-scope f32 rows. The full gate remains in progress; the aggregate line budget remains open.
Enabling warnings as errors exposed the atan2 argument-name warning in the generated adapter. I fixed it with named associations and reran the full Ada regression entry point.
The strict generated-adapter build and all seven Ada Node checks now pass, including both oracle routes and harmonic checks. The first full gate stopped on the now-fixed atan2 warning; a complete rerun is in progress. The Ada diff is about 576 added lines, down from the reported 710, so the 400-line finding remains unresolved.
The corrected strict adapter passes. Formatting and whitespace checks pass. I have not changed fixtures, generators, the plan, or gate controls; the remaining issue is the aggregate source budget.
