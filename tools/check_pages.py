"""Check the user pages: function sections, plain words, Languages line, footer, banned text."""
import re
import sys
import tempfile
from pathlib import Path

LANGUAGES = (
    '**Languages:** [Rust](https://github.com/ricemath/ricemath-uncertain/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-uncertain/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-uncertain/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-uncertain/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-uncertain/blob/main/docs/pages/under-construction.md#vb)'
)
FOOTER = (
    '---\n**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.\n\nCopyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-uncertain/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-uncertain/blob/main/LICENSE-APACHE), at your option.\n\n<!-- user-page -->'
)
MARK = "<!-- user-page -->"
BANNED = ("factory-progress", "dev-0", "PLAN.md", "mutants", "lint standard", "fixture",
          "route O", "route X", "not yet published", "names no overlap")
PAGES = ("README.md", "python/README.md", "wasm/js/README.md", "go/README.md")
PLAIN = re.compile(r"^\*\*In plain words:\*\*[ \t]*(.+(?:\n(?!\n).+)*)", re.MULTILINE)


def norm(name):
    name = name.replace("`", "").split("::")[-1].replace("_", "").lower()
    return name[3:] if name.startswith("new") and len(name) > 3 else name


def root_functions(lib_text):
    names = set()
    for block in re.findall(r"pub use [^;]*;", lib_text, re.DOTALL):
        body = block[len("pub use"):]
        if "{" in body:
            body = body[body.index("{") + 1:]
        else:
            body = body.rsplit("::", 1)[-1]
        names.update(n for n in re.findall(r"\b[a-z][a-z0-9_]*\b", body))
    return sorted(names)


def sections(text):
    """Map a normalised header name to its plain-words paragraph (or None)."""
    found = {}
    for part in re.split(r"^(?=### )", text, flags=re.MULTILINE):
        if part.startswith("### "):
            title = part.splitlines()[0][4:].strip()
            match = PLAIN.search(part)
            found[norm(title)] = match.group(1).strip() if match else None
    return found


def check_page(path, text, functions, truth):
    """Return a list of faults for one page. `truth` maps names to paragraphs."""
    faults = []
    if MARK not in text:
        return faults
    name = Path(path).name
    if LANGUAGES not in text:
        faults.append("Languages line missing")
    if FOOTER not in text:
        faults.append("footer missing")
    if name not in ("functions.md", "under-construction.md") and "## Release notes" not in text:
        faults.append("## Release notes missing")
    body = text.split("\n## Technical notes")[0]
    faults += [f"banned text: {word}" for word in BANNED if word in body]
    if name == "under-construction.md":
        return faults
    have = sections(body)
    left_out = set()
    for line in re.findall(r"^Not in this language:(.*)$", body, re.MULTILINE):
        left_out.update(norm(n) for n in re.split(r"[,\s]+", line.replace("`", "")) if n)
    for fn in functions:
        key = norm(fn)
        if key in have:
            if not have[key]:
                faults.append(f"{fn}: In plain words paragraph missing")
            elif key in truth and have[key] != truth[key]:
                faults.append(f"{fn}: plain words differ from functions.md")
        elif key not in left_out:
            faults.append(f"{fn}: no section and not named in 'Not in this language'")
    return faults


def run(root):
    root = Path(root)
    functions = root_functions((root / "src/lib.rs").read_text())
    truth_text = (root / "docs/pages/functions.md").read_text()
    truth = sections(truth_text)
    pages = [root / p for p in PAGES] + sorted((root / "docs").glob("*.md"))
    pages += sorted((root / "docs/pages").glob("*.md"))
    bad = 0
    for page in pages:
        if not page.is_file():
            continue
        text = page.read_text()
        for fault in check_page(page, text, functions, truth if page.name != "functions.md" else {}):
            print(f"FAIL {page.relative_to(root)}: {fault}")
            bad += 1
    return bad


def self_test():
    lib = "pub use a::{Thing, rafter_length, other_fn};"
    one = "pub use mc::{McResult, monte_carlo};"
    assert root_functions(one) == ["monte_carlo"]
    assert root_functions(lib) == ["other_fn", "rafter_length"]
    funcs = ["rafter_length"]
    good = f"{LANGUAGES}\n\n### rafter_length\n\n**In plain words:** Cuts a rafter.\n\n## Release notes\n\n{FOOTER}\n"
    truth = {"rafterlength": "Cuts a rafter."}
    assert check_page("p.md", good, funcs, truth) == []
    assert check_page("p.md", "no marker", funcs, truth) == []
    cases = {
        "missing function": good.replace("### rafter_length", "### other"),
        "changed words": good.replace("Cuts a rafter.", "Cuts a beam."),
        "missing footer": good.replace(FOOTER, MARK),
        "missing languages": good.replace(LANGUAGES, ""),
        "banned text": good.replace("## Release notes", "## Release notes\n\nsee PLAN.md"),
        "no release notes": good.replace("## Release notes", "## Other"),
    }
    for label, text in cases.items():
        assert check_page("p.md", text, funcs, truth), label
    allowed = good.replace("### rafter_length", "### x") + "\nNot in this language: RafterLength\n"
    assert check_page("p.md", allowed, funcs, truth) == []
    tech = good + "\n## Technical notes\n\nPLAN.md\n"
    assert check_page("p.md", tech, funcs, truth) == []
    go_page = good.replace("### rafter_length", "### NewRafterLength")
    assert check_page("p.md", go_page, funcs, truth) == []
    with tempfile.TemporaryDirectory() as tmp:
        (Path(tmp) / "src").mkdir()
        (Path(tmp) / "docs/pages").mkdir(parents=True)
        (Path(tmp) / "src/lib.rs").write_text("pub use a::{rafter_length};")
        (Path(tmp) / "docs/pages/functions.md").write_text(good.replace("## Release notes", "## X"))
        assert run(tmp) == 0
        (Path(tmp) / "docs/pages/functions.md").write_text(good.replace(FOOTER, MARK))
        assert run(tmp) > 0
    print("self-test ok")


if __name__ == "__main__":
    if "--self-test" in sys.argv:
        self_test()
    else:
        sys.exit(1 if run(".") else 0)
