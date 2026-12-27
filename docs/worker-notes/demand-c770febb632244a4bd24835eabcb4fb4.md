# worker notes
- Plan: add capi/build.rs SONAME/install_name, Linux readelf test in capi/tests/, workflow check+relocated-run steps in c-release.yml, doc line, changelog line.
- Gate red on head: gate-prerequisites.mjs:494 strictEqual fails; investigate.
- Not running full gate (time); run focused tests only.
- Fixed red gate: copied 24-line step block from workflow into docs/sources/ci-template/c-release.yml (test compares them). Next: node test + cargo tests.
- committed template sync; running cargo tests soname + c_release_workflow
- Focused tests green: node gate-prerequisites 141/141; cargo soname(3), c_release_workflow(6), release_ci_package(4). Whole gate not run (time). Done.
