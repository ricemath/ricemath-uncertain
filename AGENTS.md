# AGENTS.md: rules for every agent and person working in this repository

`CLAUDE.md` points here. Read `PLAN.md` first (scope and rows).

## 1. Sources (provenance)

1. Read only the code sources in `PROVENANCE.md` (today: the Python package `uncertainties`,
   BSD-3-Clause, at the tag named there). To add one: check its licence, then add a row first.
2. Never read, run or copy code or tests of a library under GPL, LGPL, AGPL or CeCILL, or with
   no licence. Public academic papers, government publications and public documentation may be read.
3. Allowed licences for code you read or port from: MIT, BSD, Apache-2.0, Boost, ISC, public domain.
4. Dependencies of the library: `libm` only (owner decision 2026-11-28). Any other dependency
   needs the owner's approval. Dev-dependencies for tests are allowed (licence check with cargo deny).
   Owner exception 2026-12-02 (all ricemath crates): the library may also depend on the shared number crate (alias `num_core`): the checked copy in `vendor/generated/ricemath-core/`, written only by the factory import step, with `[patch.crates-io]` until its first publish, then its registry version.
5. Code and comments name no build box and no development branch.
6. Owner decision of 2026-12-25. Use only public academic papers, government publications, and open source works whose licence fits MIT OR Apache-2.0. Do not read or use a paid standard (ISO, IEC, ASTM and others), a draft or a copy of one, or code with a licence that conflicts with MIT or Apache-2.0. Trace each formula and number to a source that was read; a number from memory is not a source. A free paper gives us the formula, not the right to copy its text, tables or figures. Write "the formula is published in ..."; never write that a paper makes a work public domain.

## 2. Fixture rule

1. Fixtures (`tests/fixtures/`) are produced by committed generator scripts in `tools/oracle/`.
   Never type a fixture value.
2. Implementation rows may not change the fixtures or the generators. If a fixture looks wrong,
   stop and report it.
3. A validation route must not call the code under test. Route O (an mpmath calculation of the
   derivatives at 50 digits) shares no code with the implementation; route X is the Python
   package `uncertainties`.
4. A fixture file starts with a header line that names the generator, its version, the
   precision and the date.
5. Tolerances are written in a spec or a fixture header, not in the test code.

## 3. Citation rule

1. A citation has a source, a locator and a `read` value (`direct` or `via`).
2. Never write an equation number, page, clause or DOI that you did not read. A missing locator
   is written `missing`.

## 4. Quality rules

1. Rust API Guidelines, `rustfmt`, `clippy` with warnings as errors, standard names and layout.
2. The crate is `no_std` without the default feature `std`; all transcendental math goes
   through `libm`, so results are bit-identical on every platform (owner decisions 2026-11-28).
   The core crate keeps `forbid(unsafe_code)` in the default build; only the opt-in feature `simd` compiles `src/simd/`, each unsafe block with `// SAFETY:`.
3. Every public function has tests against at least two routes of different kinds.
4. `tools/gate.sh` must be green before you hand work in. It runs cargo offline.
5. Keep builds small (`nice -n 10`, `-j 2`). Run no other project's tests.
6. Do not publish, push, or create remote repositories. The owner does the first publish.
7. The Go module `go/` ports the public API with the Go standard library only (no `require`, no `go.sum`); Go rows edit only `go/` (the document row also `docs/go.md` and `README.md`), may add up to 6 new files, keep the Go steps of `tools/gate.sh` green, write a lint exception only as `//nolint:<linter> // reason`, and write `float64(x*y) + z` where a product feeds a sum.
8. The Perl dist `perl/` (Math::RiceMath::Uncertain) is a pure-Perl port with no runtime dependency outside the Perl core (tests use Test2::V0); Perl rows edit only `perl/` (the document row also `docs/perl.md` and `README.md`), add at most 6 new files, keep the Perl steps of `tools/gate.sh` green, and write a lint exception only as `## no critic (Policy::Name) -- reason`.
9. The MATLAB/Octave functions (`ricemath.uncertain`) call the C library through one MEX gateway; `tools/matlab/gen_mex.py` writes `matlab/generated/` (never edit it by hand; a row that changes the C header reruns it); MATLAB rows edit only `matlab/` and that generator (the document row also `docs/matlab.md` and `README.md`), add at most 6 new files, keep the MATLAB steps of `tools/gate.sh` green, and write a lint exception only as `%| pragma Justify(mh_metric, "<metric>", "<reason>");` or `% mh:ignore_style -- <reason>`.
10. The Excel add-in `excel/` holds Office.js custom functions over the wasm wrapper (erasable TypeScript, no runtime dependency, namespace `UNCERTAIN`); Excel rows edit only `excel/` (the document row also `docs/excel.md` and `README.md`), add at most 6 new files, keep every file prettier clean and the Excel steps of `tools/gate.sh` green, never run `npm install` in the gate, and write a lint exception only as `// eslint-disable-next-line <rule> -- <reason>`.
11. The XLL `excel-xll/` is C over the static library of `capi/` with its own Excel C API declarations (`excel-xll/src/xll_abi.h`); never add, read or copy a Microsoft SDK file; XLL rows edit only `excel-xll/` (the document row also `docs/excel-xll.md` and `README.md`), add at most 6 new files, keep the XLL steps of `tools/gate.sh` green, and write a lint exception only as `// NOLINT(<check>): <reason>` or `// cppcheck-suppress <id> ; <reason>`.

12. Ada rows edit only `ada/`; the crate row also edits this file and `tools/gate.sh`, and the document row also edits `docs/ada.md` and `README.md`. Keep the Ada gate steps green. Use `pragma Annotate (GNATcheck, Exempt_On, "rule", "reason");` and matching `Exempt_Off` for a lint exception. Floating-point units use `SPARK_Mode => Off` with a one-line reason; other units use `On`.

13. The Java package `java/` (`com.ricemath.uncertain`) calls the C library through the Foreign Function and Memory API (release 22, no JNI, no third-party package); Java rows edit only `java/` (the document row also `README.md`), keep the Java steps of `tools/gate.sh` green (`javac -Xlint:all -Werror`, plain-`main` tests, `javadoc -Xdoclint:all` with no warning), and write a lint exception only as `@SuppressWarnings("<name>") // reason`.

14. The C# assembly `csharp/` (`RiceMath.Uncertain`, net10.0) calls the C library through source-generated P/Invoke (`LibraryImport`, no third-party package); C# rows edit only `csharp/` (the document row also `README.md` and the user pages), add at most 30 new files, keep the C# steps of `tools/gate.sh` green (`dotnet build` with warnings as errors and no package source, `dotnet format --verify-no-changes --no-restore`, console tests), and never track `obj/` or `bin/`.

15. A new public function comes with its entry in `docs/bibliography/functions.toml` and its method section in `docs/methods/`, or a line in `docs/missing-citations.txt` (and `docs/bibliography/first-gaps.txt` only lists the names of the first run: it only gets shorter). Run `python3 -I tools/bibliography.py --write`, then `--check`; the form is in `docs/bibliography/README.md`. A function whose only named source is a paid standard stays in the gap list with the reason "only a paid standard; closed by the owner's decision of 2026-12-25", with a comment of the same words beside its code.

In the files of tools/exact_scope.txt an exact number is a fraction of two integers, never rounded decimal text; `tools/check_exact_numbers.py` stops the gate on each other decimal literal. A task that adds a source file with new functions adds its path to tools/exact_scope.txt.

16. The folders `kotlin/`, `php/`, `swift/` and `vb/` each hold their package, its tests, its page and its own `gate.sh`; a task of one language changes only its folder and its generator in `tools/`.

## One file for each writer

tools/language_gaps/LANGUAGE.txt: change only the file of your language, with `python3 -I tools/check_language_functions.py --write`. After a merge conflict in tools/language_gaps.txt or in this folder: take the version of the base (when the base does not have the file, `git rm` it), then run the same command. Never join both sides: this brings back lines of finished functions.

Many tasks run side by side, and two tasks never write the same file. The folder NAME.d/ makes the file NAME.EXT:
`python3 -I tools/parts.py --write` joins `_frame.EXT` and the parts. Run it before you read a joined file or run a tool alone.
Never commit a joined file and never change a `_frame` file: write your own part. WRITER is the name of your module or language;
a later task for the same module uses the last part of its own task name. A part that says the same key as the frame replaces it.

| For | Your file |
|---|---|
| a source that was read | `PROVENANCE.d/WRITER.KEY.md` (one table row) and `docs/bibliography/works.d/WRITER.KEY.toml` |
| a remark on the sources | `PROVENANCE.d/WRITER.md` |
| the change log | `CHANGELOG.d/WRITER.md` (lines that start with `- `) |
| the register of the functions | `docs/bibliography/functions.d/WRITER.toml` |
| a function with no source | `docs/missing-citations.d/WRITER.txt` (`name<TAB>reason`; `-name` removes a line of another file) |
| lint exceptions | `tools/lint/baseline.d/WRITER.txt` (`PATH COUNT`; `-PATH` removes a line) |
| a gate step | `tools/gate.d/NN-WRITER.sh` |
| the rules of a language folder | `AGENTS.md` in that folder |

A function cites only works of its own WRITER, of `seed` or of the frame. When another module has the source already, write your
own file with the same KEY; the join keeps one. src/lib.rs, Cargo.toml, Cargo.lock, README.md, the pages in docs/ and this file have no part: only a
task whose text names the file changes it, and two such tasks never run at the same time. A task for a new module needs a task
before it that adds the empty module to src/lib.rs.
After a merge of the base that stops in a joined file or in a `_frame` file: take the side of the base (a joined file is not in
git), and put the lines that your branch added into your own part. In src/MODULE.rs of your module take the side of your branch.

`cargo test --offline` must also pass in a fresh clone where `tools/parts.py --write` never ran. A Rust test that reads a joined file gets
the text at run time from `python3 -I tools/parts.py --show NAME` (std::process::Command, current_dir CARGO_MANIFEST_DIR); it uses no `include_str!`
and no read_to_string of a joined file. A test that reads files outside of the package gets a line `"!/tests/NAME.rs"` in `include` of Cargo.toml
when it cannot pass in the package.

The gate runs `tools/random_check.py`; see `docs/random-input-check.md` for seed replay, input tables, and open findings.
