Plan: add src/simd (AVX2 kernels via macro + dispatch), Float hooks in math.rs, batch.rs calls hooks, lint R1 + baseline, tests/batch_kernels.rs.
Why: SIMD part 2, bit-identical to scalar kernels, one unsafe module.
gate green; AVX2 kernels, dispatch, lint R1, tests done. Final commit.
