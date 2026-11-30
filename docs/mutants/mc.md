Previously uncaught: 56; killed by this row: 55; equivalent: 0; unviable: 1.

The requested command (with two jobs to obey AGENTS.md) reports all 56 as MISSED:
its default features exclude `mc`, so none of those results establishes equivalence.
With `--features mc`, cargo-mutants 27.1.0 reports 55 caught, 1 unviable, 0 missed and 0 timeouts.
All locations are in `src/mc.rs`, using the original production line numbers.
The table groups mutations with the same test; every reported mutation is included.
Stream pins in `mc::tests::present_stream_bits` capture the present implementation,
not independent reference values; the other tests use exact, hand-countable cases.

| Location | Mutation(s) | Check or code fact |
|---|---|---|
| 27:9 | return false; return true | `agreement_at_and_around_exact_boundary` requires both outcomes. |
| 27:27 | `-` to `+`, `/` | Exact agreement at deviations 1 and 3 from MC deviation 2 distinguishes these expressions. |
| 27:49 | `<=` to `>` | Equality at tolerance 0.5 must agree and its predecessor must disagree. |
| 27:60 | `*` to `+`, `/` | The predecessor of tolerance 0.5 must reject deviation 1 from MC deviation 2. |
| 45:5 | return `Default::default()` | With `mc` enabled this is unviable because `McResult` does not implement `Default`; it is not equivalent. |
| 55:16 | `==` to `!=` | `invalid_and_single_sample_boundaries` requires no callback for zero samples and one for one sample. |
| 64:76 | `*` to `+`, `/` | The linear-output stream pins fix the observed spread for input deviation 2. |
| 65:39 | `+` to `*`, `-` | The linear-output stream pins fix the observed nominal shift for input mean 3. |
| 70:42 | `/` to `%`, `*` | `exact_sample_summary_and_evaluation_count` requires mean 1 for samples -1, 1, 3. |
| 73:21, 73:41 | each `-` to `+`, `/` | The exact sample variance of -1, 1, 3 is 4. |
| 73:36 | `*` to `+`, `/` | The exact sample variance test and seeded output pins distinguish the changed accumulation. |
| 75:48, 75:53 | `/` to `%`, `*`; `-` to `+`, `/` | Three exact samples require sample standard deviation 2 and one sample requires NaN. |
| 84:5 | return 0; return 1 | `nearest_rank_boundaries_and_sorted_output` checks several ranks above 1 and single-sample index 0. |
| 84:33, 85:39 | `*` to `+`, `/`; `-` to `+`, `/` | Hand-counted ranks at 39, 40, 41, 79, 80, 81 and 1000 distinguish these index changes. |
| 111:9, 113:22 | return 0; return 1; `<<` to `>>` | Sixteen integer stream pins for each of two seeds expose output and state-transition changes. |
| 114:14, 115:14, 116:14, 117:14, 118:14 | each `^=` to `&=`, `|=` | Successive integer pins expose each state-transition change after the initial output. |
| 125:9, 125:27, 125:34, 125:46, 125:54 | return -1.0, 0.0, 1.0; `>>` to `<<`; `+` to `*`, `-`; `/` to `%`, `*`; `<<` to `>>` | Sixteen uniform bit pins for each seed expose all nine changes. |
| 129:9 | return -1.0; return 0.0; return 1.0 | Eight normal-pair bit pins for each seed distinguish every constant replacement. |
