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

1. `cargo package --list`. Expected: `src/`, `tests/` (with `tests/fixtures/`), `examples/`,
   `README.md`, `LICENSE-MIT`, `LICENSE-APACHE`, `NOTICE`, `PROVENANCE.md`, `CHANGELOG.md`,
   `Cargo.toml`, and the files that cargo adds itself (`Cargo.toml.orig`, `Cargo.lock`,
   `.cargo_vcs_info.json`). No `tools/`, `docs/`, `.github/` or `target/`.
2. `cargo package`. Cargo builds the library from the packed `.crate` file. The integration
   tests and `examples/validation_report.rs` read `tools/oracle/` and `docs/`, which are not in
   the package: they run in the repository, not from the `.crate` file. Decide before the
   publish whether to keep this, or to add `/tools/oracle/cases_*.json` and the `docs/` files
   that the tests read to the `include` list.
3. `cargo publish --dry-run`, then `cargo login` with your own crates.io token (if not done), then
   `cargo publish`.

## 4. After the publish

1. Tag the release commit `v0.1.0` and push the tag.
2. Check the crates.io page and the docs.rs build of 0.1.0 (the README is the crate
   documentation, with its doc tests).
3. Open the next development cycle: a new `## Unreleased` heading in `CHANGELOG.md`.
