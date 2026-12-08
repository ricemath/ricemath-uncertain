Not caught before this row: 40; killed by this row: 40 (16 checked by a mutant run, 24 AArch64 ones not checked by a mutant run); equivalent: 0.

# Mutation audit, row 17: `src/numeric.rs`, `src/simd/mod.rs`, `src/simd/aarch64.rs`

## How this was checked

The `cargo mutants` command of the row needed an approval that this run could not
get, so it did not run. The 16 mutants of the first table were made by hand, one at a
time, and `cargo test --test mutants_17_aarch64_src_mod` failed for each on an x86-64
host with AVX2.

The 24 mutants of the second table are in code that only an AArch64 build compiles.
They were not run: each kill follows from an exact assertion of the named test. Those
tests run with `cargo test --features simd --target aarch64-unknown-linux-gnu --lib`
(the qemu step of `tools/gate.sh`), and they pass there with the real code.

The command of the row builds for the host without `--features simd`. On an x86-64
host it compiles no line of the second table, so it is expected to report all 24 as
MISSED. They are not equivalent: an AArch64 build tells them from the real code.

## Killed, checked by a mutant run (16)

Test names without a path are in `tests/mutants_17_aarch64_src_mod.rs`. The test
`kernel_follows_the_environment` is in `src/simd/mod.rs`.

| Location | Mutation | Killing test and reason |
|---|---|---|
| `src/numeric.rs:41` (`Display::fmt`) | replace with `Ok(Default::default())` | `errors_have_a_message_and_a_source`: the exact message of each variant. |
| `src/numeric.rs:63` (`Error::source`) | replace with `None` | `errors_have_a_message_and_a_source`: `Function` has a source. |
| `src/numeric.rs:64` (`Error::source`) | delete arm `Self::Function(e)` | The same assertion. |
| `src/numeric.rs:123` (`propagate_numeric`) | `*` to `/` | `the_default_step_scales_with_the_input`: the points at 1024 are 1024 times the points at 1. |
| `src/numeric.rs:125` (`propagate_numeric`) | `>` to `>=` | `a_bad_step_is_rejected_before_any_call`: a zero step makes no call. |
| `src/numeric.rs:125` (`propagate_numeric`) | `&&` to `\|\|` | The same test: a negative or infinite step makes no call. |
| `src/numeric.rs:145` (`propagate_numeric`) | first `<` to `<=` | `a_step_must_move_the_input_on_both_sides`: at -1, `x - h` rounds to `x`. |
| `src/numeric.rs:145` (`propagate_numeric`) | second `<` to `<=` | The same test: at 1, `x + h` rounds to `x`. |
| `src/simd/mod.rs:30` (`avx2`) | replace with `false`, replace with `true` (2) | `kernel_follows_the_environment`: the kernel with the variable unset and set to `scalar`. |
| `src/simd/mod.rs:36` (`avx2`) | `==` to `!=` | The same test, value `other`. |
| `src/simd/mod.rs:37` (`avx2`) | delete `!`, each `&&` to `\|\|` (3) | The same test, variable unset or `scalar`. |
| `src/simd/mod.rs:48` (`kernel_name`) | replace with `""`, replace with `"xyzzy"` (2) | The same test: the exact name. |

## Killed on AArch64 only, not checked by a mutant run (24)

The tests of `src/simd/aarch64.rs` are in the test module of that file.

| Location | Mutation | Killing test and reason |
|---|---|---|
| `src/simd/mod.rs:13` (`neon`) | replace with `false`, replace with `true` (2) | `kernel_follows_the_environment`: the kernel with the variable unset and set to `scalar`. |
| `src/simd/mod.rs:18` (`neon`) | delete `!`, `==` to `!=` (2) | The same test, variable unset or `other`. |
| `src/simd/aarch64.rs:11` (`split`) | four replacements with leaked empty or one-default slices (4) | `split_keeps_every_element_once`: exact head and tail. |
| `src/simd/aarch64.rs:15` (`split_mut`) | four replacements with leaked empty or one-default slices (4) | `split_mut_keeps_every_element_once`: lengths and elements of both parts. |
| `src/simd/aarch64.rs:16` (`split_mut`) | `<=` to `>` | The same test: a cut at 4 of 5 must give lengths 4 and 1. |
| `src/simd/aarch64.rs` (`tests::Rng::next`) | replace with `0`, replace with `1` (2) | `rng_is_xorshift64_13_7_17`: exact outputs. |
| `src/simd/aarch64.rs` (`tests::Rng::next`) | each `^=` to `&=` and to `\|=` (6) | The same test: every step of the second seed has common bits. |
| `src/simd/aarch64.rs` (`tests::Rng::next`) | each shift reversed (3) | The same test. |

No mutant shows a defect in the real code.
