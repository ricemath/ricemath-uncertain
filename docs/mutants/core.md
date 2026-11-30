Previously uncaught: 19; killed by this row: 14; equivalent: 5.

The original locations below refer to the production code, which this row does
not change. Counts exclude the separately reported timeout mutant.
Source: repository code; locators: the file and line columns below; read: direct.

| Location | Mutation | Reason it is equivalent |
|---|---|---|
| `src/fixed.rs:198` (`terms`) | `/` to `*` | Its only caller is `std_dev`, which always passes positive one as `scale`, so multiplication and division give the same bits. |
| `src/uncertain.rs:321` (`combine`) | `+` to `*` | This expression only reserves derivative vector capacity; the subsequent merge pushes the same entries regardless of initial capacity, assuming successful allocation. |
| `src/uncertain.rs:323` (`combine`) | `+` to `*` | This expression only reserves standard-deviation vector capacity; the subsequent merge pushes the same entries regardless of initial capacity, assuming successful allocation. |
| `src/uncertain.rs:375` (`scaled_covariance`) | `+=` to `*=` | After an equal identity the right index advances, so the next comparison is Less and advances the unchanged left index without adding another term, or the loop exits with the same sum. |
| `src/uncertain.rs:376` (`scaled_covariance`) | `+=` to `*=` | After an equal identity the left index advances, so the next comparison is Greater and advances the unchanged right index without adding another term, or the loop exits with the same sum. |

The capacity equivalences describe numerical behavior, not allocation cost or
failure under resource exhaustion.

`tests/mutants_core.rs` checks signed-zero deviations, finite covariance input,
zero and negative tolerance boundaries, an invalid zero pivot, NaN preservation
with infinity, disjoint inputs, and normalization. The private bounded test
checks sparse shared-input covariance.
Its exact expectations follow from independent inputs of deviations 2, 3 and 4
(shared variance 9, two-input variance 13), and zero or diagonal matrices.
For both float types, a singular 3 by 3 covariance matrix also reconstructs the
exact factors of the vectors (2, 0), (1, 3), (0, 4) and all nine covariance entries.
The private `uncertain::mutants_core_tests` module checks Cholesky zero pivots,
nonunit scale, exact tolerance boundaries, and a singular 3 by 3 Gram matrix.
It also checks the next representable value outside each unit-scale tolerance
and distinguishes asymmetric from non-positive-semidefinite input errors.
All numerical comparisons in these new tests are exact; matrix tolerances are
those already documented on the constructors.

The BDD scenario is `Core mutation boundaries remain observable` in
`tests/features/math_replay.feature`, with steps in
`tests/test_bdd_math_replay.py`; it runs both Rust regression targets.

## Timeout and liveness

The reported timeout at `src/uncertain.rs:370`, changing `i += 1` to
`i *= 1`, has **no iteration limit**: when the first left identity is smaller,
`i` stays zero and the while condition never changes. The same problem occurs
for `j *= 1` in the Greater branch at line 371; unlike an Equal branch,
this branch advances no other index.
The private sparse covariance test performs the calculation in a worker thread and
requires a response within one second, so these stalled mutants fail promptly;
the normal computation completes without waiting. Running it in the library
unit-test target catches stalled indices before integration tests can hang.
Production code is unchanged.

## Regression map

| Original location | Mutation | Regression observation |
|---|---|---|
| `src/fixed.rs:35` | `<` to `<=` | Zero-deviation inputs remain valid for both float types. |
| `src/fixed.rs:60` | `<` to `<=` | Infinite covariance is rejected. |
| `src/fixed.rs:68` | `*` to `/` | A scale-four matrix accepts and clamps a small negative pivot. |
| `src/fixed.rs:72` | `>` to `>=` | The zero matrix is accepted at zero tolerance. |
| `src/fixed.rs:83` | `<` to `<=` | The negative pivot exactly at tolerance is accepted. |
| `src/fixed.rs:89` | `>` to `==` | The zero matrix is accepted and an invalid zero pivot is rejected. |
| `src/fixed.rs:89` | `>` to `>=` | A singular zero matrix is accepted. |
| `src/fixed.rs:123` | `\|\|` to `&&` | NaN uncertainty survives an infinite component in either order. |
| `src/fixed.rs:207` | `\|\|` to `&&` | Disjoint inputs have zero covariance despite an infinite derivative. |
| `src/uncertain.rs:371` | `+=` to `*=` | Sparse covariance must finish within the bounded wait. |
| `src/uncertain.rs:371` | `+=` to `-=` | Reversing the operands preserves the exact shared variance. |
| `src/uncertain.rs:454` | `*` to `/` | A scale-four matrix accepts and clamps a small negative pivot. |
| `src/uncertain.rs:457` | `>` to `>=` | Zero and exact-tolerance asymmetry are accepted. |
| `src/uncertain.rs:482` | `>` to `>=` | Zero and exact-tolerance residuals at a zero pivot are accepted. |

The initial full sweep also reports timeouts in `Uncertain::combine` at lines
335 and 342 for `+=` to `*=`. Its merge loop likewise has no iteration limit:
multiplying an index by one leaves it unchanged. These are outside the supplied
19 misses and the separately supplied covariance timeout; no production fix is
made here. The private bounded regression also exercises these merge branches
and rejects their stalled indices before the integration tests run.

## Verification

The final cargo-mutants 27.1.0 sweep used the supplied command with `-j 2`
for the repository build limit: 292 tested, 225 caught, 62 unviable,
five missed (the equivalents above), and zero timeouts. Matching outcomes
against all 19 supplied mutations confirms 14 caught and five equivalent.
The initial sweep had three timeouts; moving the bounded traversal check into
the library target makes all three fail before integration tests can hang.
