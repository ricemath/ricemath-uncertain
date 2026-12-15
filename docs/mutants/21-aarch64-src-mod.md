35 mutants not caught before this row, 29 killed by this row, 6 listed as equivalent.

The counts concern the supplied 35 mutants, including the tests already merged
for this row. Target exclusion is not equivalence: SIMD requires `simd`, Monte
Carlo requires `mc`, and NEON requires an aarch64 target. The default-feature
command can therefore report inactive code as MISSED. Locations below retain
the supplied line numbers; test additions can move them.

| Equivalent location | Mutation | Checkable reason |
|---|---|---|
| src/batch/kernel.rs:67:36 | `/` to `*` | The divisor is positive 1, so division and multiplication preserve the same floating-point value, including signed zero and infinities. |
| src/batch/kernel.rs:67:57 | `/` to `*` | The divisor is positive 1, so division and multiplication preserve the same floating-point value, including signed zero and infinities. |
| src/uncertain.rs:1128:45 | `+` to `*` | This expression only reserves vector capacity; subsequent pushes grow the private vector as needed without changing its elements. |
| src/uncertain.rs:1130:45 | `+` to `*` | This expression only reserves vector capacity; subsequent pushes grow the private vector as needed without changing its elements. |
| src/uncertain.rs:1206:19 | `+=` to `*=` | Multiplying the matched left index by 1 leaves it fixed, but the right index advances and the next sorted-ID comparison advances the left index without counting the match again. |
| src/uncertain.rs:1207:19 | `+=` to `*=` | Multiplying the matched right index by 1 leaves it fixed, but the left index advances and the next sorted-ID comparison advances the right index without counting the match again. |

Capacity equivalence concerns numerical behavior for feasible allocations;
allocator exhaustion and allocation counts are not part of the result contract.
The index mutants do not cause an infinite loop: IDs in each list are unique
and sorted, and at least one index advances on every iteration.

| Killed location | Mutations (count) | Observable check and test |
|---|---|---|
| src/mc.rs:67:34,64, `McResult::agrees_with` | `-` to `+`; `*` to `+` (2) | Nonzero equal means and mean gaps around a scaled tolerance are checked in `tests/mutants_21_aarch64_src_mod.rs`. |
| src/simd/aarch64.rs:11, `split` | Four empty/default leaked-slice bodies (4) | `split_keeps_every_element_once` checks actual elements at zero, interior, equal-length and past-end cuts. |
| src/simd/aarch64.rs:15, `split_mut` | Four empty/default leaked-slice bodies; `<=` to `>` (5) | `split_mut_keeps_every_element_once` checks lengths and elements at each boundary. |
| src/simd/aarch64.rs:176, `tests::Rng::next` | Return 0 or 1; `^=` to `&=` or `\|=`; `<<` to `>>` (5) | `rng_is_xorshift64_13_7_17` checks exact bit sets for seeds with overlapping bits. |
| src/simd/aarch64.rs:177, `tests::Rng::next` | `^=` to `&=` or `\|=`; `>>` to `<<` (3) | The same exact bit-set test distinguishes every changed transition. |
| src/simd/aarch64.rs:178, `tests::Rng::next` | `^=` to `&=` or `\|=`; `<<` to `>>` (3) | The same exact bit-set test checks both the returned bits and stored state. |
| src/simd/mod.rs:13,18, `neon` | Return false or true; delete `!`; `==` to `!=` (4) | `kernel_follows_the_environment` starts fresh processes with unset, scalar and unrelated environment values and checks the selected kernel. |
| src/simd/x86_64.rs:179, `tests::detected` | Return true (1) | `detected_reports_the_cpu` compares the helper with CPU detection; run under `qemu-x86_64 -cpu Nehalem` to exercise absent AVX2. |
| src/simd/x86_64.rs:180, `tests::detected` | Delete `!` (1) | `detected_reports_the_cpu` captures the child output and checks that the skip notice appears exactly when AVX2 is absent. |
| src/simd/x86_64.rs:198, `tests::with_bits` | `\|` to `^` (1) | `with_bits_treats_repeated_positions_as_a_set` checks repeated low and high positions, which XOR would cancel. |

Validation uses cargo-mutants 27.1.0. The default-feature six-file run is
supplemented by enabled-feature runs: `simd,mc` on x86_64, `simd` on aarch64
with `aarch64-linux-gnu-gcc` and `qemu-aarch64 -L /usr/aarch64-linux-gnu`, and
`simd` on x86_64 with the Nehalem QEMU CPU for the detection helpers.
