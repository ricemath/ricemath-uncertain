"""Tests of tools/bibliography.py --check on small samples. Run: python3 -I tests/bibliography/run.py"""

import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
TOOL = ROOT / "tools" / "bibliography.py"

SRC = "pub fn alpha() {}\npub fn beta() {}\n"
WORKS = '[smith2000]\nkind = "paper"\nauthors = ["Smith, A."]\ntitle = "T"\nyear = 2000\nchecked = "no"\n'
FUNCS = (
    '["alpha"]\nkind = "definition"\nmethod = "docs/methods/m.md#alpha"\n\n'
    '["beta"]\nkind = "published"\nmethod = "docs/methods/m.md#beta"\n'
    'refs = [{ work = "smith2000", locator = "p. 1", read = "direct", role = "formula" }]\n'
)
METHODS = "# M\n\n## alpha\n\nx\n\n## beta\n\ny\n"


def sample(tmp, src=SRC, works=WORKS, funcs=FUNCS, methods=METHODS, gaps="", first=""):
    (tmp / "src").mkdir()
    (tmp / "src" / "m.rs").write_text(src)
    for rel, text in {
        "docs/bibliography/works.toml": works,
        "docs/bibliography/functions.toml": funcs,
        "docs/methods/m.md": methods,
        "docs/missing-citations.txt": gaps,
        "docs/bibliography/first-gaps.txt": first,
    }.items():
        path = tmp / rel
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text)
    run(tmp, "--write")


def run(tmp, flag):
    return subprocess.run([sys.executable, "-I", str(TOOL), flag, f"--root={tmp}"], capture_output=True, text=True)


def case(name, expect_ok, needle=None, **kw):
    tmp = Path(tempfile.mkdtemp())
    try:
        sample(tmp, **kw)
        after = kw.pop("after", None)
        result = run(tmp, "--check")
        ok = (result.returncode == 0) == expect_ok and (needle is None or needle in result.stderr)
        print(("ok   " if ok else "FAIL ") + name)
        if not ok:
            print(result.stderr)
        return ok
    finally:
        shutil.rmtree(tmp)


def main():
    results = [
        case("good sample passes", True),
        case("function with no entry fails and is named", False, "gamma: no entry", src=SRC + "pub fn gamma() {}\n"),
        case("complete function in gap list fails", False, "alpha: is complete", gaps="alpha\tr\n", first="alpha\n"),
        case("gap name not in first-gaps fails", False, "not in docs/bibliography/first-gaps.txt",
             funcs=FUNCS.replace('read = "direct"', 'read = "none"').replace('"p. 1"', '"missing"'),
             gaps="beta\tnobody read it\n", first=""),
        case("ref with read none must be a gap", False, "beta: is not complete",
             funcs=FUNCS.replace('read = "direct"', 'read = "none"').replace('"p. 1"', '"missing"')),
        case("ref with read none passes as a listed gap", True,
             funcs=FUNCS.replace('read = "direct"', 'read = "none"').replace('"p. 1"', '"missing"'),
             gaps="beta\tnobody read it\n", first="beta\n"),
        case("name not in src fails", False, "delta: not a public function",
             funcs=FUNCS + '\n["delta"]\nkind = "same-as"\nof = "alpha"\n'),
        case("ref names no work", False, "not in works.toml", funcs=FUNCS.replace("smith2000", "nobody1")),
        case("via without work fails", False, "needs `via`",
             funcs=FUNCS.replace('read = "direct"', 'read = "via"')),
        case("heading missing fails", False, "heading missing", methods="# M\n\n## alpha\n\nx\n"),
        case("direct ref without locator fails", False, "needs a locator", funcs=FUNCS.replace('"p. 1"', '"missing"')),
    ]
    # a written file that differs: edit the bib after --write
    tmp = Path(tempfile.mkdtemp())
    try:
        sample(tmp)
        (tmp / "docs/bibliography/works.bib").write_text("changed\n")
        result = run(tmp, "--check")
        ok = result.returncode != 0 and "works.bib: differs" in result.stderr
        print(("ok   " if ok else "FAIL ") + "changed written file fails")
        results.append(ok)
    finally:
        shutil.rmtree(tmp)
    return 0 if all(results) else 1


if __name__ == "__main__":
    sys.exit(main())
