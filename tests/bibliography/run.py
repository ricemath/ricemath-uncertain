"""Tests of tools/bibliography.py --check on small samples.

Run: python3 -I tests/bibliography/run.py.
"""

import contextlib
import importlib.util
import io
import shutil
import sys
import tempfile
from pathlib import Path
from typing import NamedTuple

ROOT = Path(__file__).resolve().parent.parent.parent
_SPEC = importlib.util.spec_from_file_location("bibliography", ROOT / "tools" / "bibliography.py")
if _SPEC is None or _SPEC.loader is None:
    sys.exit("cannot load tools/bibliography.py")
TOOL = importlib.util.module_from_spec(_SPEC)
_SPEC.loader.exec_module(TOOL)


class Result(NamedTuple):
    """Exit code and error text of one run."""

    returncode: int
    stderr: str


SRC = "pub fn alpha() {}\npub fn beta() {}\n"
WORKS = (
    '[smith2000]\nkind = "paper"\nauthors = ["Smith, A."]\ntitle = "T"\nyear = 2000\n'
    'checked = "no"\n'
)
FUNCS = (
    '["alpha"]\nkind = "definition"\nmethod = "docs/methods/m.md#alpha"\n\n'
    '["beta"]\nkind = "published"\nmethod = "docs/methods/m.md#beta"\n'
    'refs = [{ work = "smith2000", locator = "p. 1", read = "direct", role = "formula" }]\n'
)
METHODS = "# M\n\n## alpha\n\nx\n\n## beta\n\ny\n"


def sample(tmp: Path, **kw: str) -> None:
    """Write a small sample tree and run --write on it."""
    given = {
        "src": SRC, "works": WORKS, "funcs": FUNCS, "methods": METHODS, "gaps": "", "first": "",
    }
    given.update(kw)
    (tmp / "src").mkdir()
    (tmp / "src" / "m.rs").write_text(given["src"])
    for rel, text in {
        "docs/bibliography/works.toml": given["works"],
        "docs/bibliography/functions.toml": given["funcs"],
        "docs/methods/m.md": given["methods"],
        "docs/missing-citations.txt": given["gaps"],
        "docs/bibliography/first-gaps.txt": given["first"],
    }.items():
        path = tmp / rel
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text)
    run(tmp, "--write")


def run(tmp: Path, flag: str) -> Result:
    """Run the tool in this process with one flag on a sample tree."""
    err = io.StringIO()
    with contextlib.redirect_stderr(err), contextlib.redirect_stdout(io.StringIO()):
        code = TOOL.main(["bibliography.py", flag, f"--root={tmp}"])
    return Result(code, err.getvalue())


def case(name: str, needle: str | None, *, expect_ok: bool, **kw: str) -> bool:
    """Run one sample and print ok or FAIL."""
    tmp = Path(tempfile.mkdtemp())
    try:
        sample(tmp, **kw)
        result = run(tmp, "--check")
        ok = (result.returncode == 0) == expect_ok and (needle is None or needle in result.stderr)
        print(("ok   " if ok else "FAIL ") + name)
        if not ok:
            print(result.stderr)
        return ok
    finally:
        shutil.rmtree(tmp)


def main() -> int:
    """Run every case; give the exit code."""
    bad_read = FUNCS.replace('read = "direct"', 'read = "none"').replace('"p. 1"', '"missing"')
    results = [
        case("good sample passes", None, expect_ok=True),
        case("function with no entry fails and is named", "gamma: no entry", expect_ok=False,
             src=SRC + "pub fn gamma() {}\n"),
        case("macro-generated function needs an entry", "UncertainN::sin: no entry",
             expect_ok=False, src=SRC + "impl<T: Float> UncertainN<T, 1> {\n"
             "    unary!(sin => d_sin);\n}\n"),
        case("nested propagation method needs an entry", "Uncertain::propagate: no entry",
             expect_ok=False, src=SRC + "mod dynamic {\n    impl Uncertain {\n"
             "        pub fn propagate(inputs: [&Self; K]) -> Self {}\n    }\n}\n"),
        case("complete function in gap list fails", "alpha: is complete", expect_ok=False,
             gaps="alpha\tr\n", first="alpha\n"),
        case("gap name not in first-gaps fails", "not in docs/bibliography/first-gaps.txt",
             expect_ok=False, funcs=bad_read, gaps="beta\tnobody read it\n", first=""),
        case("ref with read none must be a gap", "beta: is not complete", expect_ok=False,
             funcs=bad_read),
        case("ref with read none passes as a listed gap", None, expect_ok=True,
             funcs=bad_read, gaps="beta\tnobody read it\n", first="beta\n"),
        case("name not in src fails", "delta: not a public function", expect_ok=False,
             funcs=FUNCS + '\n["delta"]\nkind = "same-as"\nof = "alpha"\n'),
        case("ref names no work", "not in works.toml", expect_ok=False,
             funcs=FUNCS.replace("smith2000", "nobody1")),
        case("via without work fails", "needs `via`", expect_ok=False,
             funcs=FUNCS.replace('read = "direct"', 'read = "via"')),
        case("heading missing fails", "heading missing", expect_ok=False,
             methods="# M\n\n## alpha\n\nx\n"),
        case("direct ref without locator fails", "needs a locator", expect_ok=False,
             funcs=FUNCS.replace('"p. 1"', '"missing"')),
    ]
    # works.bib and bibliography.md are not in git: --check writes them and does not compare them
    tmp = Path(tempfile.mkdtemp())
    try:
        sample(tmp)
        (tmp / "docs/bibliography/works.bib").write_text("changed\n")
        (tmp / "docs/pages/bibliography.md").unlink()
        result = run(tmp, "--check")
        ok = (
            result.returncode == 0
            and "smith2000" in (tmp / "docs/bibliography/works.bib").read_text()
            and (tmp / "docs/pages/bibliography.md").is_file()
        )
        print(("ok   " if ok else "FAIL ") + "check writes the two made files and passes")
        results.append(ok)
        # a doc comment of src/ that differs still fails
        documented = "/// A.\npub fn alpha() {}\n/// B.\npub fn beta() {}\n"
        (tmp / "src" / "m.rs").write_text(documented)
        run(tmp, "--write")
        (tmp / "src" / "m.rs").write_text(documented)
        result = run(tmp, "--check")
        ok = result.returncode != 0 and "src/m.rs: differs" in result.stderr
        print(("ok   " if ok else "FAIL ") + "changed doc comment fails")
        results.append(ok)
    finally:
        shutil.rmtree(tmp)
    return 0 if all(results) else 1


if __name__ == "__main__":
    sys.exit(main())
