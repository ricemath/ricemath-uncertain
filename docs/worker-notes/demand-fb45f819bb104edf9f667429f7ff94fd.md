Fix the reported type-check and refurb findings in the route X math generator.
Preserve arithmetic and fixture bytes; update only the authorized generator hash.
Run focused lint/type checks and the project gate, recording results here.
Applied type-only casts, the existing mpmath annotation pattern, and writelines; no arithmetic changed. This checkout has no fixture MANIFEST or check_fixtures.py.
Focused Rust math fixture and replay tests passed (4 tests); lint standard v1 passed. Ruff passed; refurb requested a tuple, now applied. Pyright cannot resolve the installed oracle dependency with its default interpreter; checking interpreter selection next.
Ruff, refurb, focused Rust replay tests and lint-standard checks pass. The gate is running. Default Python lacks uncertainties, so pyright currently reports only that missing dependency.
Gate has passed clippy, host Rust suites, no_std checks, and SIMD tests so far. Refurb is clean after the tuple adjustment; generator syntax is valid. Fixture files and public API files remain untouched.
