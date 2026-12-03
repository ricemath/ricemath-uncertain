Previously uncaught: 56; killed by this row: 56; equivalent: 0.

No mutant of `src/mc.rs` is equivalent, so the table of equivalent mutants is empty.
Not run here: `cargo mutants` needs approval in this session, so a new mutation run was not done.
The mutants are killed by `tests/mutants_4_mc.rs` (public API) and by the `#[cfg(test)]`
module of `src/mc.rs` (`Rng`, `rank`, stream pins). `docs/mutants/mc.md` maps each mutant to its test.
The tests need `--features mc`; the default features exclude `mc`, so a run without it reports all as MISSED.

| Location | Mutation | Reason it is equal |
|---|---|---|
| none | none | No equivalent mutant. |
