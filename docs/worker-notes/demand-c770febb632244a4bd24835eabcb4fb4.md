Plan: add capi/build.rs SONAME/install_name, capi test for SONAME, workflow check steps, docs line. Gate: run only focused tests.
Wrote capi/build.rs, capi/tests/soname.rs, workflow 2 steps. Running soname test now.
soname tests run; fixed as-needed. next: docs line, CHANGELOG, fmt check
docs+changelog done. next: fmt + clippy on capi test, commit
- tests green, committing
