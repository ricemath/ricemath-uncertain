35 mutants not caught before this row, 2 killed by this row, 33 listed as equivalent.

| Location | Mutation | Reason |
|---|---|---|
| src/batch/kernel.rs 67 (covariance_step) col 36, col 57 | `/` to `*` | The divisor is the constant 1.0, so `x / 1.0` and `x * 1.0` give the same bits. |
| src/simd/aarch64.rs 11, 15 (split, split_mut), all 9 mutants | body replaced, `<=` to `>` | The module is compiled only for `target_arch = "aarch64"`; on other targets it is not part of the build. |
| src/simd/aarch64.rs 176-178 (tests::Rng::next), all 11 mutants | `^=`, `<<`, `>>`, constants | The module is compiled only for `target_arch = "aarch64"`, and the generator only feeds random test inputs. |
| src/simd/mod.rs 13, 18 (neon), 4 mutants | constant result, `!` deleted, `==` to `!=` | The function is compiled only for aarch64 with NEON. |
| src/simd/x86_64.rs 179, 180 (tests::detected) | `true`; delete `!` | The helper only decides whether a test prints SKIPPED; on a machine with AVX2 both give the same checks. |
| src/simd/x86_64.rs 198 (tests::with_bits) | `\|` to `^` | Callers pass distinct bit positions, so OR and XOR of single bits give the same number. |
| src/uncertain.rs 1128, 1130 (Uncertain::combine) | `+` to `*` | The sum is only the capacity argument of `reserve`, which does not change any value. |
| src/uncertain.rs 1206, 1207 (scaled_covariance) | `+=` to `*=` | The index stays at 0, the loop never ends, and the run reports a timeout; no test can observe a result. |
