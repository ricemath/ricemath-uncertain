I will inspect the Ada math change and the project rules.
I will reduce the author change to the 400-line budget through reuse and concise structure.
I will preserve the math behavior and fixture coverage, then run the Ada tests and project gate.
The existing math port and replay are present; the overage is in repeated declarations, dispatch tables, and test scaffolding. I will consolidate these while keeping fixture and boundary coverage.
The focused build is running. I replaced redundant numeric conversions with the existing Of_64 helper; next I will remove duplicated replay dispatch scaffolding.
- 2026-12-15T05:44:35Z launcher: no commit for 60 s; 181 s elapsed. Files changed so far: ada/src/ricemath_uncertain-float_helpers.adb, ada/src/ricemath_uncertain-math.adb, ada/src/ricemath_uncertain-math.ads, ada/src/ricemath_uncertain-numbers.ads, ada/tests/api_tests.adb, ada/tests/api_tests.ads, ada/tests/gate.mjs, ada/tests/math_operations.adb, ada/tests/math_operations.ads, ada/tests/math_probe.adb, ada/tests/math_replay.mjs, ada/tests/run_tests.adb.
Focused fixture replay passed before consolidation (both oracle routes and 2362 f32 rows). Expression functions now reuse Of_64 and live with their formula declarations; strict compilation is being checked.
