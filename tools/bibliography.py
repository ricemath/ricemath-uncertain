"""Source register of the public functions: `--check` and `--write`.

Reads docs/bibliography/{works,functions}.toml, docs/methods/*.md,
docs/missing-citations.txt and docs/bibliography/first-gaps.txt. See docs/bibliography/README.md.
Python standard library only. Run it as `python3 -I tools/bibliography.py --check`.
"""

import re
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
KINDS = {"published", "textbook", "derived", "definition", "algorithm", "constants", "same-as"}
NO_REF_KINDS = {"definition", "derived"}
READS = {"direct", "via", "none"}
ROLES = {"formula", "algorithm", "constants", "range", "see-also"}
README_MARK = "<!-- bibliography -->"
BASE = "https://github.com/ricemath/ricemath-uncertain/blob/main/"
GAP_FILE = "docs/missing-citations.txt"
FIRST_FILE = "docs/bibliography/first-gaps.txt"


def scan(root: Path) -> list[tuple[str, str, int]]:
    """Public functions of src/**/*.rs as a list of (file, name, line number)."""
    out = []
    for path in sorted((root / "src").rglob("*.rs")):
        current = None
        rel = path.relative_to(root).as_posix()
        for number, line in enumerate(path.read_text().splitlines(), 1):
            if line.startswith("#[cfg(test)]"):
                break
            if re.match(r"impl\b", line):
                if re.match(r"impl(?:<.*?>)?\s+[\w:]+(?:<.*?>)?\s+for\s", line):
                    current = "~trait"
                else:
                    m = re.match(r"impl(?:<[^>]*(?:<[^>]*>[^>]*)*>)?\s+([A-Za-z_]\w*)", line)
                    current = m.group(1) if m else None
                continue
            m = re.match(r"( {0,4})pub (?:const )?fn (\w+)", line)
            if not m:
                continue
            if not m.group(1):
                out.append((rel, m.group(2), number))
            elif current and current != "~trait":
                out.append((rel, current + "::" + m.group(2), number))
    return out


def slug(heading: str) -> str:
    """Anchor of a heading text."""
    return re.sub(r"[^\w\- ]", "", heading.strip().lower()).replace(" ", "-")


def headings(root: Path, ref: str) -> set[str] | None:
    """Anchors of a `docs/methods/<module>.md#<heading>` ref; None when the file is missing."""
    path = root / ref.split("#", 1)[0]
    if not path.is_file():
        return None
    return {slug(m.group(1)) for m in re.finditer(r"^#{1,6} (.+)$", path.read_text(), re.MULTILINE)}


def load(root: Path) -> tuple[dict, dict, dict[str, str], set[str]]:
    """Read works, functions, the gap list and the first-gaps list."""
    works = tomllib.loads((root / "docs/bibliography/works.toml").read_text())
    funcs = tomllib.loads((root / "docs/bibliography/functions.toml").read_text())
    gaps = {}
    gap_path = root / GAP_FILE
    for line in gap_path.read_text().splitlines() if gap_path.is_file() else []:
        if line.strip():
            name, _, reason = line.partition("\t")
            gaps[name] = reason
    first_path = root / FIRST_FILE
    first = set(first_path.read_text().split("\n")) if first_path.is_file() else set()
    return works, funcs, gaps, first


def ref_ok(ref: dict) -> bool:
    """Tell whether a ref has a read value and a locator."""
    located = ref.get("locator", "missing") not in ("", "missing")
    return ref.get("read") in ("direct", "via") and located


def complete(root: Path, name: str, funcs: dict, seen: tuple[str, ...] = ()) -> bool:
    """Tell whether the entry of a function is complete."""
    entry = funcs.get(name)
    if entry is None or name in seen:
        return False
    kind = entry.get("kind")
    if kind == "same-as":
        return complete(root, entry.get("of", ""), funcs, (*seen, name))
    if kind in NO_REF_KINDS:
        anchors = headings(root, entry.get("method", ""))
        return anchors is not None and slug(entry["method"].split("#", 1)[-1]) in anchors
    return any(ref_ok(r) for r in entry.get("refs", []))


def ref_faults(name: str, ref: dict, works: dict) -> list[str]:
    """Faults of one ref."""
    faults = []
    read = ref.get("read")
    if ref.get("work") not in works:
        faults.append(f"{name}: ref names work '{ref.get('work')}' that is not in works.toml")
    if read not in READS:
        faults.append(f"{name}: read must be direct, via or none")
    if ref.get("role") not in ROLES:
        faults.append(f"{name}: role must be one of {sorted(ROLES)}")
    if read == "via" and ref.get("via") not in works:
        faults.append(f"{name}: read = via needs `via` = the key of the work that was read")
    if read in ("direct", "via") and ref.get("locator", "missing") in ("", "missing"):
        faults.append(
            f"{name}: a {read} ref needs a locator, or read = none with locator = missing",
        )
    return faults


def method_faults(root: Path, name: str, entry: dict) -> list[str]:
    """Faults of the method line of an entry."""
    if "method" not in entry:
        if entry.get("kind") == "same-as":
            return []
        return [f'{name}: write method = "docs/methods/<module>.md#<heading>"']
    anchors = headings(root, entry["method"])
    if anchors is None or slug(entry["method"].split("#", 1)[-1]) not in anchors:
        return [f"{name}: heading missing for {entry['method']}. Write the section"]
    return []


def entry_faults(root: Path, name: str, entry: dict, works: dict, funcs: dict) -> list[str]:
    """Faults of one entry."""
    faults = []
    if entry.get("kind") not in KINDS:
        faults.append(f"{name}: kind must be one of {sorted(KINDS)}")
    faults += method_faults(root, name, entry)
    if entry.get("kind") == "same-as" and entry.get("of") not in funcs:
        faults.append(f"{name}: same-as names '{entry.get('of')}', which has no entry")
    for ref in entry.get("refs", []):
        faults += ref_faults(name, ref, works)
    return faults


def gap_faults(
    root: Path, name: str, names: set[str], funcs: dict, gaps: dict[str, str],
) -> list[str]:
    """Faults of the gap list for one function."""
    if name not in names:
        return []
    done = complete(root, name, funcs)
    if name in gaps and done:
        return [f"{name}: is complete. Remove it from {GAP_FILE}"]
    if name not in gaps and not done:
        return [f"{name}: is not complete. Add `{name}<TAB>reason` to {GAP_FILE}"]
    return []


def check(root: Path) -> list[str]:
    """Give every fault of the register."""
    works, funcs, gaps, first = load(root)
    names = {n for _, n, _ in scan(root)}
    wild = {n.split("::")[0] for n in funcs if n.endswith("::*")}
    faults = [
        f"{name}: no entry. Add it to docs/bibliography/functions.toml "
        f"or a line to {GAP_FILE}"
        for name in sorted(names)
        if name not in funcs and name.split("::")[0] + "::*" not in funcs and name not in gaps
    ]
    for name, entry in sorted(funcs.items()):
        if name not in names and name.split("::")[0] not in wild:
            faults.append(f"{name}: not a public function of src/. Remove it from functions.toml")
        faults += entry_faults(root, name, entry, works, funcs)
        faults += gap_faults(root, name, names, funcs, gaps)
    for name in sorted(gaps):
        if name not in first:
            faults.append(
                f"{name}: in {GAP_FILE} but not in {FIRST_FILE}. The gap list may only get shorter",
            )
        if name not in names:
            faults.append(f"{name}: in {GAP_FILE} but not a public function of src/")
    return faults + stale(root)


def work_text(work: dict) -> str:
    """Text line of a work."""
    who = "; ".join(work.get("authors", []))
    parts = [f"{who} ({work.get('year', '')}). {work.get('title', '')}."]
    parts.extend(
        f"{k}: {work[k]}."
        for k in ("container", "volume", "issue", "pages", "publisher", "edition")
        if k in work
    )
    if "doi" in work:
        parts.append(f"DOI {work['doi']}.")
    if "url" in work:
        parts.append(work["url"])
    return " ".join(parts)


def bib(works: dict) -> str:
    """Text of works.bib."""
    kinds = {"paper": "article", "book": "book", "report": "techreport", "standard": "misc",
             "dataset": "misc", "web": "misc", "code": "misc"}
    out = ["% Written by tools/bibliography.py --write. Do not edit by hand.\n"]
    for key in sorted(works):
        w = works[key]
        out.extend((
            f"@{kinds.get(w.get('kind'), 'misc')}{{{key},",
            f"  author = {{{' and '.join(w.get('authors', []))}}},",
        ))
        out.append(f"  title = {{{w.get('title', '')}}},")
        out.append(f"  year = {{{w.get('year', '')}}},")
        out.extend(
            f"  {'journal' if k == 'container' else k} = {{{w[k]}}},"
            for k in ("container", "volume", "pages", "publisher", "doi", "url")
            if k in w
        )
        out.append("}\n")
    return "\n".join(out)


READ_WORDS = {"direct": "read directly", "via": "read through another work", "none": "not read"}


def ref_line(works: dict, ref: dict) -> str:
    """Text line of a ref."""
    work = works.get(ref["work"], {})
    who = (work.get("authors") or ["?"])[0]
    text = f"{ref['role']}: {who}, {work.get('title', ref['work'])} ({work.get('year', '')})"
    loc = ref.get("locator", "missing")
    text += f", locator {loc}, {READ_WORDS.get(ref['read'], ref['read'])}"
    if ref["read"] == "via":
        text += f" ({ref.get('via')})"
    return text


def bibliography_page(works: dict, funcs: dict) -> str:
    """Text of the bibliography page."""
    out = ["# Sources of the methods", "",
           "Written by `tools/bibliography.py --write`. Each work, the functions that use it and",
           "whether its text was read.", ""]
    for key in sorted(works):
        w = works[key]
        out += [f"## {key}", "", work_text(w), "", f"Checked: {w.get('checked', 'no')}", ""]
        for name in sorted(funcs):
            for ref in funcs[name].get("refs", []):
                if ref["work"] == key:
                    out.append(f"- `{name}`: {ref_line(works, ref)}")
        out.append("")
    return "\n".join(out)


def references_block(works: dict, entry: dict) -> list[str]:
    """Lines of the References block of an entry."""
    kind = entry.get("kind")
    if kind == "same-as":
        return ["# References", f"Same method and sources as [`{entry['of']}`]."]
    lines = ["# References", f"Method: `{entry['method']}` (kind: {kind})."]
    lines += [f"- {ref_line(works, r)}." for r in entry.get("refs", [])]
    if kind in NO_REF_KINDS and not entry.get("refs"):
        lines.append("- No outside source: the section gives the definition or the derivation.")
    return lines


def doc_edit(text: str, number: int, block: list[str]) -> str:
    """Replace the `# References` part at the end of the doc block of the item at line `number`."""
    lines = text.split("\n")
    end = number - 2
    while end >= 0 and lines[end].lstrip().startswith("#["):
        end -= 1
    start = end
    while start >= 0 and lines[start].lstrip().startswith("///"):
        start -= 1
    start += 1
    if end < start:
        return text
    indent = lines[end][: len(lines[end]) - len(lines[end].lstrip())]
    doc = lines[start:end + 1]
    for i, line in enumerate(doc):
        if line.strip() == "/// # References":
            doc = doc[:i]
            while doc and doc[-1].strip() == "///":
                doc.pop()
            break
    doc += [indent + "///"] + [indent + "/// " + b for b in block]
    return "\n".join(lines[:start] + doc + lines[end + 1:])


def functions_page(text: str, works: dict, funcs: dict) -> str:
    """Text of the functions page with the Sources lines."""
    out = [line for line in text.split("\n") if not line.startswith("**Sources:** ")]
    result = out
    sections = []
    cur = None
    for line in result:
        if line.startswith("#"):
            if cur is not None:
                sections.append(cur)
            cur = [line]
        elif cur is None:
            sections.append([line])
        else:
            cur.append(line)
    if cur is not None:
        sections.append(cur)
    final = []
    for sec in sections:
        m = re.match(r"### (\S+)$", sec[0])
        if m and m.group(1) in funcs:
            entry = funcs[m.group(1)]
            body = sec.copy()
            while body and body[-1].strip() == "":
                body.pop()
            text_line = "**Sources:** " + sources_text(works, entry)
            final += [*body, "", text_line, ""]
        else:
            final += sec
    return "\n".join(final)


def sources_text(works: dict, entry: dict) -> str:
    """Give the Sources text of an entry."""
    if entry.get("kind") == "same-as":
        return f"same method as `{entry['of']}`."
    refs = "; ".join(ref_line(works, r) for r in entry.get("refs", []))
    base = f"method in `{entry['method'].split('#')[0]}` (kind: {entry.get('kind')})"
    return base + ("; " + refs if refs else "; no outside source") + "."


def readme_text(text: str, done: int, total: int) -> str:
    """Text of the README with the count line."""
    line = (f"Sources and methods: {done} of {total} public functions have a complete entry "
            f"(see [the bibliography]({BASE}docs/pages/bibliography.md)). {README_MARK}")
    lines = text.split("\n")
    for i, old in enumerate(lines):
        if README_MARK in old:
            lines[i] = line
            return "\n".join(lines)
    for i, old in enumerate(lines):
        if old.startswith("**Languages:**"):
            return "\n".join([*lines[:i + 1], "", line, *lines[i + 1:]])
    return text


def outputs(root: Path) -> dict[str, str]:
    """Give the files that `--write` writes: path -> text."""
    works, funcs, _, _ = load(root)
    result = {
        "docs/bibliography/works.bib": bib(works),
        "docs/pages/bibliography.md": bibliography_page(works, funcs),
    }
    items = scan(root)
    by_file = {}
    for rel, name, number in items:
        entry = funcs.get(name) or funcs.get(name.split("::")[0] + "::*")
        if entry is not None and entry.get("kind") in KINDS:
            by_file.setdefault(rel, []).append((number, name, entry))
    for rel, found in by_file.items():
        text = (root / rel).read_text()
        for number, _name, entry in sorted(found, reverse=True):
            text = doc_edit(text, number, references_block(works, entry))
        result[rel] = text
    page = root / "docs/pages/functions.md"
    if page.is_file():
        result["docs/pages/functions.md"] = functions_page(page.read_text(), works, funcs)
    readme = root / "README.md"
    if readme.is_file():
        done = sum(1 for _, n, _ in items if complete(root, n, funcs))
        result["README.md"] = readme_text(readme.read_text(), done, len(items))
    return result


def stale(root: Path) -> list[str]:
    """Faults for each written file that differs from what --write gives."""
    faults = []
    try:
        wanted = outputs(root)
    except (OSError, KeyError, tomllib.TOMLDecodeError) as exc:
        return [f"cannot build the written files: {exc!r}"]
    for rel, text in wanted.items():
        path = root / rel
        if not path.is_file() or path.read_text() != text:
            faults.append(
                f"{rel}: differs from what --write gives. "
                "Run python3 -I tools/bibliography.py --write",
            )
    return faults


def main(argv: list[str]) -> int:
    """Run the tool; give the exit code."""
    root = ROOT
    args = [a for a in argv[1:] if not a.startswith("--root=")]
    for a in argv[1:]:
        if a.startswith("--root="):
            root = Path(a[7:]).resolve()
    if args == ["--write"]:
        for rel, text in outputs(root).items():
            path = root / rel
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text)
        return 0
    if args == ["--check"]:
        faults = check(root)
        for f in faults:
            print("bibliography: " + f, file=sys.stderr)
        if not faults:
            print("bibliography: ok")
        return 1 if faults else 0
    print("usage: bibliography.py --check | --write [--root=DIR]", file=sys.stderr)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv))
