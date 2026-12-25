# Sources and methods of the public functions

Every public function shows where its method comes from and how it works inside. A gap stays
visible until it is closed. The website reads these files.

Files:

- `works.toml`: one table for each work, `[brent1973]` (first author and year). Keys: `kind`
  (paper, book, standard, report, dataset, web, code), `authors` (list), `title`, `year`, and when
  they exist `container`, `volume`, `issue`, `pages`, `publisher`, `edition`, `doi`, `url`;
  `checked` is where the data were checked and the date, or "no".
- `functions.toml`: one table for each public function, `["name"]` or `["Type::method"]`
  (`["Type::*"]` covers the plain accessors of a type). Keys: `kind`; `method` =
  `docs/methods/<module>.md#<heading>`; `refs`, a list of `{work, locator, read, via, role}`; `note`.
  `read` is `direct`, `via` (then `via` is the key of the work that was read) or `none`. `role` is
  formula, algorithm, constants, range or see-also. A work that nobody read has `read = "none"` and
  `locator = "missing"`.
- `kind` is published, textbook, derived (this repository derives it), definition (a definition
  or a simple helper), algorithm, constants or same-as (a bulk, `_u`, `_into` or typed form;
  `of` is the plain function; no refs).
- `docs/methods/<module>.md`: one section for each function that is not same-as: what it
  calculates, the equation with symbols and units, the steps the code does, the valid range and
  errors, and the derivation or the source.
- `docs/missing-citations.txt`: `name<TAB>reason`, one line for each function that is not
  complete. `first-gaps.txt` holds the names at the start; it only gets shorter.

A function is complete when it is: definition or derived, with the definition or a full derivation
from stated starting equations in its section; or another kind with one ref that has a locator and
`read` direct or via; or same-as a complete function. Fitted coefficients cannot be derived.
The tool cannot judge a derivation: a derived or definition entry with an unfinished section
uses another kind and no ref, so that it stays in the gap list.

Run `python3 -I tools/bibliography.py --write` to make `works.bib`, `docs/pages/bibliography.md`,
the `# References` part of each rustdoc, the Sources line of each function in
`docs/pages/functions.md` and the line of `README.md`. Run `--check` to test: it fails, with the
name and what to write, for a function with no entry, a complete function in the gap list, a gap
name not in `first-gaps.txt`, an unknown name, a ref to an unknown work, a missing `via` or heading,
a direct or via ref with no locator, and a written file that differs from the `--write` result.
