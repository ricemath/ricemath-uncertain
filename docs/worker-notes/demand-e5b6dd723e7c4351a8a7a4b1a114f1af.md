D58: make SIMD opt-in while preserving scalar arithmetic and batch result bits.
Add feature-specific tests first, then gate dispatch and enforce the unsafe policy.
Update gate and usage documentation; run default, SIMD, no_std and full gate checks.
No fixtures, dependencies, kernels, or Git metadata will be changed.
Added default scalar and process-isolated bit comparison tests; index lacked Rust symbols, so named sources were read directly.
Implemented opt-in module gating, direct scalar reference dispatch, gate coverage and documentation; focused default/SIMD tests are running, lint checker needs formatting corrections.
