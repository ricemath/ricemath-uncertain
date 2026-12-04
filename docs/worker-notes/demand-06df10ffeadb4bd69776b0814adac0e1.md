Implement the MATLAB gateway, header-driven wrappers, and gate integration within the named paths.
Write Octave tests first, using the existing Rust core_results output for expected bits.
Preserve existing gate steps and generated-file ownership; run focused checks and the complete gate.
Existing implementation is present; inspect and validate it rather than replace the handle-based design.
Added invalid-handle and incompatible-shape tests before gateway changes; the full gate is running.
Focused Octave run is active; miss_hit style, lint and metrics pass with the added edge tests.
Found that broadcasting by addition changes negative zero to positive zero; added a regression before correcting expansion. The timed test command omitted its results environment, so its oracle check could not run.
Signed-zero regression failed before the fix; replaced additive broadcasting with repmat so inputs are copied bit-for-bit.
Generator check passes on clean output and rejects changed and stale files in an isolated temporary directory. Full gate has reached cross-target SIMD tests.
All eight Octave tests now pass, including signed-zero broadcasting; generated files remain unchanged and all MATLAB linters pass.
Measured MATLAB steps: generator 0 s; miss_hit 2 s; C lint 3 s; build and Octave tests 7 s. Simulated absent Octave/mkoctfile/miss_hit prints SKIPPED and GATE GREEN.
Full gate passed Rust feature/no_std/cross-target tests, C checks, and WebAssembly replay (67,254 values, zero differences); now running Go checks.
Full gate stopped at staticcheck because its default cache is read-only; rerun with XDG_CACHE_HOME, GOCACHE and GOLANGCI_LINT_CACHE under target/.
Final change preserves signed-zero bits during scalar and array broadcasting; eight Octave tests, generator drift checks, and lint checks pass. Awaiting full gate with writable caches.
Rerun is progressing through the unchanged Rust and cross-target checks; no new failure. Cache relocation changes only this invocation environment.
