I will document the Excel add-in, add its checked formula example, and link it from README.
I will read the declared repository sources and preserve the four task paths plus this required note.
I will compare example output and source with the document using Node tests, then run tools/gate.sh.
The launcher handles commits; I will leave the completed changes on disk without git writes.
Read the rules, wasm document and Excel dispatch/runtime/build/tests; the add-in currently registers seven functions over wrapper-owned uncertain values.
The example will show covariance/correlation and special functions, and label its synthetic internal status error so it does not imply an ordinary formula raises it.
Wrote the example and document tests, added the single README bullet, and drafted the full document including current worksheet limitations and owner-only sideload steps.
Started the offline wasm release build to generate the checked output from execution rather than typing numerical results.
Generated the example output from the compiled wasm and embedded both output and formatted source in docs/excel.md.
The first focused run caught an invalid TypeScript for-of annotation; replaced it with a typed unknown array before rerunning the checks.
Six focused document checks passed; comparing README against a moving snapshot HEAD was unstable, so its permanent test checks the single bullet and bindings section.
The gate stops at its required-target preflight because aarch64-unknown-linux-gnu is not installed; I will run all available focused checks and investigate available targets without changing protected paths.
Corrected the Rust special-function names from the actual C dispatch; lint and strict TypeScript checks now pass for the example and all Excel tests.
All 29 Excel Node tests passed over the compiled wasm, including seven new documentation checks; the complete run took about six seconds.
Metadata, strict compilation, strict lint, formatting, manifest and local build checks are being completed separately because the full gate cannot pass the missing-target preflight.
Final review: all 29 Excel Node tests and every available Excel gate check pass; TypeScript additions total 187 lines, and README differs by exactly one added bullet.
Confirmed docs/excel.md is absent on the task base and whitespace checks pass; changed paths are the four named task files plus this mandatory note.
Completed the documentation, checked example and tests. Full tools/gate.sh remains unverified beyond preflight because the required aarch64-unknown-linux-gnu Rust target is unavailable; no protected paths or environment prerequisites were changed.
