Previously uncaught: 19; killed by this row: 16; equivalent: 3.

The original locations below refer to the production code, which this row does
not change. Counts exclude the separately reported timeout mutant.

| Location | Mutation | Reason it is equivalent |
|---|---|---|
| `src/fixed.rs:198` (`terms`) | `/` to `*` | Its only caller is `std_dev`, which always passes positive one as `scale`, so multiplication and division give the same bits. |
| `src/uncertain.rs:321` (`combine`) | `+` to `*` | This expression only reserves derivative vector capacity; the subsequent merge pushes the same entries regardless of initial capacity, assuming successful allocation. |
| `src/uncertain.rs:323` (`combine`) | `+` to `*` | This expression only reserves standard-deviation vector capacity; the subsequent merge pushes the same entries regardless of initial capacity, assuming successful allocation. |

The capacity equivalences describe numerical behavior, not allocation cost or
failure under resource exhaustion.

`tests/mutants_core.rs` checks signed-zero deviations, finite covariance input,
zero and negative tolerance boundaries, an invalid zero pivot, NaN preservation
with infinity, disjoint inputs, normalization, and sparse shared-input covariance.
Its exact expectations follow from independent inputs of deviations 2, 3 and 4
(shared variance 9, two-input variance 13), and zero or diagonal matrices.
The private `uncertain::mutants_core_tests` module checks Cholesky zero pivots,
nonunit scale, exact tolerance boundaries, and a singular 3 by 3 Gram matrix.
All numerical comparisons in these new tests are exact; matrix tolerances are
those already documented on the constructors.

The BDD scenario is `Core mutation boundaries remain observable` in
`tests/features/math_replay.feature`, with steps in
`tests/test_bdd_math_replay.py`; it runs both Rust regression targets.

## Timeout and liveness

The reported timeout at `src/uncertain.rs:370`, changing `i += 1` to
`i *= 1`, has **no iteration limit**: when the first left identity is smaller,
`i` stays zero and the while condition never changes. The same problem occurs
for `j *= 1` at lines 371/376 and `i *= 1` at line 375 when their branches run.
The new sparse covariance test performs the calculation in a worker thread and
requires a response within one second, so these stalled mutants fail promptly;
the normal computation completes without waiting. Production code is unchanged.
