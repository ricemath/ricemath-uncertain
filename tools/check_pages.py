"""Check the user pages: function sections, plain words, Languages line, footer, banned text."""

import re
import sys
import tempfile
from pathlib import Path

BASE = "https://github.com/ricemath/ricemath-uncertain/blob/main/"
UC = "docs/pages/under-construction.md"
_LANGS = (
    ("Rust", "README.md"),
    ("Go", "go/README.md"),
    ("Python", "python/README.md"),
    ("JavaScript and TypeScript", "wasm/js/README.md"),
    ("C", "docs/c-api.md"),
    ("R", "r/README.md"),
    ("Perl", "docs/perl.md"),
    ("Java", "java/README.md"),
    ("Ada", "docs/ada.md"),
    ("Kotlin", "kotlin/README.md"),
    ("Fortran", "fortran/README.md"),
    ("MATLAB and Octave", "docs/matlab.md"),
    ("C# and .NET", "csharp/README.md"),
    ("Excel", "docs/excel.md"),
    ("PHP", "php/README.md"),
    ("Swift", "swift/README.md"),
    ("Visual Basic", "vb/README.md"),
    ("COBOL", "cobol/README.md"),
)
LANGUAGES = "**Languages:** " + " | ".join(f"[{n}]({BASE}{p})" for n, p in _LANGS)
FOOTER = (
    "---\n"
    "**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, "
    "who makes this library.\n\n"
    "Copyright (c) 2026 Kevin J. Rice. Licensed under the "
    f"[MIT licence]({BASE}LICENSE-MIT) or the "
    f"[Apache Licence 2.0]({BASE}LICENSE-APACHE), at your option.\n\n"
    "<!-- user-page -->"
)
MARK = "<!-- user-page -->"
PREP = "<!-- package: in preparation -->"
BANNED = (
    "factory-progress",
    "dev-0",
    "PLAN.md",
    "mutants",
    "lint standard",
    "fixture",
    "route O",
    "route X",
    "not yet published",
    "names no overlap",
)
PAGES = ("README.md", "python/README.md", "wasm/js/README.md", "go/README.md", "fortran/README.md",
         "cobol/README.md", "java/README.md", "csharp/README.md", "r/README.md",
         "kotlin/README.md", "php/README.md", "swift/README.md", "vb/README.md")
PLAIN = re.compile(r"^\*\*In plain words:\*\*[ \t]*(.+(?:\n(?!\n).+)*)", re.MULTILINE)


def norm(name: str) -> str:
    """Compare names without case, underscore, Go New prefix or C rm_uncertain_ prefix."""
    name = name.replace("`", "")
    if name.startswith("UncertainN::"):
        return "uncertainn" + name[12:].replace("_", "").lower()
    name = name.rpartition("::")[2].replace("_", "").lower()
    if name.startswith("rmuncertain") and len(name) > 11:
        name = name[11:]
    return name[3:] if name.startswith("new") and len(name) > 3 else name


def root_functions(lib_text: str) -> list[str]:
    """Return the lower-case names that src/lib.rs re-exports."""
    names: set[str] = set()
    for block in re.findall(r"pub use [^;]*;", lib_text, re.DOTALL):
        body = block[len("pub use") :]
        body = body[body.index("{") + 1 :] if "{" in body else body.rpartition("::")[2]
        names.update(re.findall(r"\b[a-z][a-z0-9_]*\b", body))
    return sorted(names)


STRICT = ("cobol/README.md", "csharp/README.md")
# A function that a strict page has under another name: page, then name in functions.md -> heading.
ALIASES = {
    "csharp/README.md": {
        "Uncertain::new": "NewInput", "Uncertain::derivatives": "Derivative",
        "format_uncertain": "Format", "format_uncertain_f32": "FormatF32",
        "parse_uncertain": "Parse", "work_len_normal": "FitWorkLenNormal",
        "work_len_gls": "FitWorkLenGls", "line_bayes_work_len": "LineBayesWorkLen",
        "work_len_correlated": "CombineWorkLen",
    },
    "cobol/README.md": {"Uncertain::derivatives": "rm_uncertain_derivative"},
}


def doc_functions(text: str) -> list[str]:
    """Return the function names of the sections of docs/pages/functions.md, in page order."""
    return [n for n in re.findall(r"^### (.+)$", text, re.MULTILINE) if n.strip()]


def sections(text: str) -> dict[str, str | None]:
    """Map a normalised header name to its plain-words paragraph (or None)."""
    found: dict[str, str | None] = {}
    for part in re.split(r"^(?=### )", text, flags=re.MULTILINE):
        if part.startswith("### "):
            match = PLAIN.search(part)
            found[norm(part.splitlines()[0][4:])] = match.group(1).strip() if match else None
    return found


def check_functions(
    body: str,
    functions: list[str],
    truth: dict[str, str | None],
    alias: dict[str, str] | None = None,
) -> list[str]:
    """Return faults in the function sections of one page."""
    faults = []
    have = sections(body)
    left_out: set[str] = set()
    for line in re.findall(r"^Not in this language:(.*)$", body, re.MULTILINE):
        left_out.update(norm(n) for n in re.split(r"[,\s]+", line) if n)
    for fn in functions:
        key = norm(fn)
        if alias and fn in alias and norm(alias[fn]) in have:
            if not have[norm(alias[fn])]:
                faults.append(f"{fn}: In plain words paragraph missing")
            elif key in truth and have[norm(alias[fn])] != truth[key]:
                faults.append(f"{fn}: plain words differ from functions.md")
            continue
        if key not in have:
            if key not in left_out:
                faults.append(f"{fn}: no section and not named in 'Not in this language'")
        elif not have[key]:
            faults.append(f"{fn}: In plain words paragraph missing")
        elif key in truth and have[key] != truth[key]:
            faults.append(f"{fn}: plain words differ from functions.md")
    return faults


def check_page(
    path: str, text: str, functions: list[str], truth: dict[str, str | None],
    alias: dict[str, str] | None = None,
) -> list[str]:
    """Return a list of faults for one page. Only a page with the user-page line is checked."""
    if MARK not in text:
        return []
    name = Path(path).name
    faults = []
    if LANGUAGES not in text:
        faults.append("Languages line missing")
    if FOOTER not in text:
        faults.append("footer missing")
    if name not in ("functions.md", "under-construction.md") and "## Release notes" not in text:
        faults.append("## Release notes missing")
    body = text.partition("\n## Technical notes")[0]
    faults += [f"banned text: {word}" for word in BANNED if word in body]
    if name != "under-construction.md" and PREP not in text:
        faults += check_functions(body, functions, {} if name == "functions.md" else truth, alias)
    return faults


def run(root: str) -> int:
    """Check all pages under root. Return the number of faults."""
    base = Path(root)
    functions = root_functions((base / "src/lib.rs").read_text())
    truth = sections((base / "docs/pages/functions.md").read_text())
    names = doc_functions((base / "docs/pages/functions.md").read_text())
    pages = [base / p for p in PAGES] + sorted((base / "docs").glob("*.md"))
    pages += sorted((base / "docs/pages").glob("*.md"))
    bad = 0
    for page in pages:
        if page.is_file():
            rel = page.relative_to(base).as_posix()
            wanted = sorted(set(functions) | set(names)) if rel in STRICT else functions
            for fault in check_page(
                page.name, page.read_text(), wanted, truth, ALIASES.get(rel)
            ):
                print(f"FAIL {page.relative_to(base)}: {fault}")
                bad += 1
    return bad


def self_test() -> None:
    """Check each fault kind on small pages."""
    assert root_functions("pub use a::{Thing, rafter_length};") == ["rafter_length"]
    assert root_functions("pub use mc::{McResult, monte_carlo};") == ["monte_carlo"]
    funcs = ["rafter_length"]
    good = (
        f"{LANGUAGES}\n\n### rafter_length\n\n**In plain words:** Cuts a rafter.\n\n"
        f"## Release notes\n\n{FOOTER}\n"
    )
    truth: dict[str, str | None] = {"rafterlength": "Cuts a rafter."}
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
    left = good.replace("### rafter_length", "### x") + "\nNot in this language: RafterLength\n"
    assert check_page("p.md", left, funcs, truth) == []
    assert check_page("p.md", good + "\n## Technical notes\n\nPLAN.md\n", funcs, truth) == []
    assert check_page("p.md", good.replace("rafter_length", "NewRafterLength"), funcs, truth) == []
    # Strict pages: the function names come from docs/pages/functions.md, not from src/lib.rs.
    sample = "### weighted_mean\n\ntext\n### Uncertain::new\n"
    assert doc_functions(sample) == ["weighted_mean", "Uncertain::new"]
    assert norm("UncertainN::input") != norm("NewInput")
    page = good.replace("rafter_length", "other")
    assert check_page("p.md", page, ["weighted_mean"], {}), "no section for a function"
    listed = page + "\nNot in this language: weighted_mean\n"
    assert not check_page("p.md", listed, ["weighted_mean"], {})
    named = good.replace("rafter_length", "Rafter")
    assert not check_page("p.md", named, ["rafter_length"], truth, {"rafter_length": "Rafter"})
    beam = named.replace("a rafter", "a beam")
    assert check_page("p.md", beam, ["rafter_length"], truth, {"rafter_length": "Rafter"})
    # A page in preparation has no function checks; without the line all checks apply.
    prep = good.replace("### rafter_length", PREP + "\n\n### x")
    assert check_page("kotlin.md", prep, funcs, truth) == []
    assert check_page("kotlin.md", prep.replace(PREP, ""), funcs, truth), "no line, no functions"
    with tempfile.TemporaryDirectory() as tmp:
        (Path(tmp) / "src").mkdir()
        (Path(tmp) / "docs/pages").mkdir(parents=True)
        (Path(tmp) / "src/lib.rs").write_text("pub use a::{rafter_length};")
        page = Path(tmp) / "docs/pages/functions.md"
        page.write_text(good.replace("## Release notes", "## X"))
        assert run(tmp) == 0
        page.write_text(good.replace(FOOTER, MARK))
        assert run(tmp) > 0
    print("self-test ok")


if __name__ == "__main__":
    if "--self-test" in sys.argv:
        self_test()
    else:
        sys.exit(1 if run(".") else 0)
