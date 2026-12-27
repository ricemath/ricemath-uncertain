Plan: add capi/build.rs SONAME/install_name, Linux readelf test in capi/tests/, two steps in c-release.yml (name check + relocated run).
Why: released macOS/Linux libs name build folder; fix via link args and verify in CI.
Verifying: existing base diff already has all pieces; running soname test + workflow test.
Soname test 3/3 pass. Workflow test run.
Last: all checked tests pass; no code change needed. Stopping.
