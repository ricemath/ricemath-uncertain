# Release checklist 0.1.0 (first publish of the name)

The owner does these steps. No agent publishes, tags or removes the `publish = false` guard.
The state before them: version 0.1.0 in `Cargo.toml`, `publish = false`, the `include` list,
`CHANGELOG.md`, `CITATION.cff` and `docs/validation-report.json` committed, `tools/gate.sh` green.

## 1. Before the publish

1. Merge the development branch into `main` (standing pull request), so the release is cut from
   `main`. Check that the CI gate of `main` is green.
2. Run `tools/gate.sh` in a clean clone of `main`. It must end with `gate: green`. It regenerates
   `docs/validation-report.json` into `target/` and compares it with the committed file.
3. Check the name: `cargo search ricemath-uncertain` and the crates.io page of the name. The name
   must be free, or already belong to your crates.io account.
4. Read `NOTICE` and `PROVENANCE.md` once more: every source that was read has a licence row, and
   the BSD-3-Clause notice of `uncertainties` is quoted in `NOTICE`.
5. Check the README numbers against `docs/validation-report.json` (section "Validation").

## 2. Release commit

1. `Cargo.toml`: remove the line `publish = false` and the comment line above it.
2. `CHANGELOG.md`: give the heading `## 0.1.0` the release date.
3. `CITATION.cff`: add `date-released: "YYYY-MM-DD"` with the same date.
4. `README.md`: remove the sentence "Nothing is published yet."
5. Run `tools/gate.sh` again, then commit these changes on `main`.

## 3. Package and publish

1. `cargo package --list`. Expected: the files of the section `crates.io package` below; the
   gate step `crates.io package: file list and size` checks the list.
2. `cargo package`. Run it only after `ricemath-core` is on crates.io (see below).
3. `cargo publish --dry-run`, then `cargo login` with your own crates.io token (if not done), then
   `cargo publish`.

## 4. After the publish

1. Tag the release commit `v0.1.0` and push the tag.
2. Check the crates.io page and the docs.rs build of 0.1.0 (the README is the crate
   documentation, with its doc tests).
3. Open the next development cycle: a new `## Unreleased` heading in `CHANGELOG.md`.

## crates.io package

- Gate step `crates.io package: file list and size` (`tools/gate.sh`), output on this
  repository: `crates.io package: 78 files, archive 641835 bytes`.
- Extra paths in `include` (`Cargo.toml`) and the `EXTRA` tuple of the gate step, each with the
  test or build that reads it:
  - `benches/batch.rs`: `tests/benchmarks_doc.rs` (`include_str!`) and the bench target `batch`.
  - `docs/benchmarks.md`: `tests/benchmarks_doc.rs`.
  - `docs/core-spec.md`: `tests/core.rs`.
  - `docs/f32.md`: `tests/replay_fixed.rs`.
  - `docs/monte-carlo.md`: `tests/mc.rs`.
  - `docs/mutants/math.md`: the unit tests of `src/math.rs`.
  - `docs/validation/` and `docs/validation-report.json`: `tests/validation_pages.rs`.
  - `tools/oracle/cases_arith.json`: `tests/replay_arith.rs`, `tests/batch.rs`,
    `tests/replay_fixed.rs`, `examples/validation_report.rs`.
  - `tools/oracle/cases_math.json`: `src/math.rs` unit tests, `tests/replay_math.rs`,
    `tests/fixtures_math.rs`, `tests/replay_fixed.rs`, `examples/validation_report.rs`.
  - `tools/check_core_snapshot.py`: `tests/propagate.rs`.
  - `tools/lint/check_fn_docs.py`: `tests/fn_docs_lint.rs`.
- Not packable: `tests/propagate.rs` also reads `vendor/generated/ricemath-core/`. That folder has its
  own `Cargo.toml`, so cargo leaves it out of the package; this test runs in the repository only.
- Trusted publishing, after the first publish by hand:
  1. crates.io, crate settings of `ricemath-uncertain`, Trusted Publishing: add repository
     `ricemath/ricemath-uncertain-rust`, workflow `release.yml`, environment `crates-io`.
  2. GitHub, repository settings: create the environment `crates-io` with required reviewers.
  3. Later versions: push the tag `v<version>`; `.github/workflows/release.yml` runs the gate,
     checks the tag against `Cargo.toml`, and publishes only a version the registry does not already contain.
- Package build: not run in this change (only `cargo package --list`). `Cargo.toml` has a
  `[patch.crates-io]` table for `ricemath-core`, and a package does not use that table. The build
  of the package runs after `ricemath-core` is published on crates.io.
