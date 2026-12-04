D58: make SIMD opt-in while preserving scalar arithmetic and batch result bits.
Add feature-specific tests first, then gate dispatch and enforce the unsafe policy.
Update gate and usage documentation; run default, SIMD, no_std and full gate checks.
No fixtures, dependencies, kernels, or Git metadata will be changed.
Added default scalar and process-isolated bit comparison tests; index lacked Rust symbols, so named sources were read directly.
Implemented opt-in module gating, direct scalar reference dispatch, gate coverage and documentation; focused default/SIMD tests are running, lint checker needs formatting corrections.
Unsafe-policy probe: temporarily inserted unsafe {} in scalar batch_kernel(); default cargo build failed under forbid(unsafe_code), then source was restored. Launcher commit message should record this probe.
Focused default tests passed (15), SIMD tests passed (16); cross-process f32/f64 arithmetic/covariance bits agree. Lint self-tests passed with unchanged 77 exceptions; full gate is running.
Reviewed complete patch against task base: 206 added lines before notes updates; SIMD arithmetic and fixture files unchanged. Full gate passed initial clippy, lint/self-test, docs policy and fixture header checks; workspace tests compiling.
Gate found benchmark-document contract requiring the default scalar rerun command. Kept that useful command alongside the new SIMD command in both documentation and generator; rerunning focused contract check then full gate.
Benchmark documentation contract now passes; full gate restarted and workspace batch/edge/documentation tests pass. Existing Monte Carlo statistical tests are still running.
Full gate passed workspace tests, validation report comparison, no_std host tests/clippy and alloc-without-std tests; documentation and SIMD matrix next. No source changes needed.
Gate reached SIMD clippy and flagged assert_is_empty in the new bit-comparison test; replaced assertion with assert_ne! and will recheck SIMD clippy before restarting gate. Microcontroller no_std builds passed.
