"""Require standard rustdoc sections on public functions in src/**/*.rs.

This source check includes macro templates, even when their function name is a
metavariable. It does not expand macros or interpret conditional compilation.
"""

import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
TOKENS = re.compile(
    r'///(?!/)[^\n]*|//[^\n]*|/\*.*?\*/|'
    r'(?:br|r)(?P<hashes>\#*)".*?"(?P=hashes)|'
    r'"(?:\\.|[^"\\])*"|\'(?:\\.|[^\'\\])\'|'
    r'->|[A-Za-z_][A-Za-z_0-9]*|[^\s]',
    re.DOTALL,
)
REQUIRED = ("Usage", "Examples", "See also")


def sections(docs: list[str]) -> set[str]:
    """Read level-one headings outside fenced examples."""
    headings = set()
    fence = ""
    for doc in docs:
        line = doc.removeprefix("///").strip()
        if line.startswith(("```", "~~~")):
            marker = line[:3]
            fence = "" if fence == marker else marker
        elif not fence and line.startswith("# "):
            headings.add(line[2:].rstrip("# ").strip())
    return headings


def attribute_end(tokens: list[re.Match[str]], start: int) -> int:
    """Skip a balanced outer attribute without detaching preceding docs."""
    depth = 0
    for index in range(start + 1, len(tokens)):
        value = tokens[index].group()
        if value == "[":
            depth += 1
        elif value == "]":
            depth -= 1
            if depth == 0:
                return index + 1
    return len(tokens)


def missing_sections(source: str) -> list[tuple[int, list[str]]]:
    """Return function line numbers and missing sections, ignoring source literals."""
    tokens = list(TOKENS.finditer(source))
    faults = []
    docs: list[str] = []
    index = 0
    while index < len(tokens):
        value = tokens[index].group()
        if value.startswith("///") and not value.startswith("////"):
            docs.append(value)
        elif value.startswith(("//", "/*")):
            pass
        elif value == "#" and index + 1 < len(tokens) and tokens[index + 1].group() == "[":
            index = attribute_end(tokens, index)
            continue
        elif value == "pub":
            fault = function_fault(tokens, index, sections(docs))
            if fault:
                line = source.count("\n", 0, tokens[index].start()) + 1
                faults.append((line, fault))
            docs = []
        else:
            docs = []
        index += 1
    return faults


def function_fault(tokens: list[re.Match[str]], start: int, headings: set[str]) -> list[str]:
    """Check unrestricted public functions, including qualified declarations."""
    index = start + 1
    while index < len(tokens) and tokens[index].group() in {"async", "const", "unsafe", "extern"}:
        index += 1
        if index < len(tokens) and tokens[index].group().startswith('"'):
            index += 1
    if index >= len(tokens) or tokens[index].group() != "fn":
        return []
    returns = []
    depth = 0
    in_return = False
    for token in tokens[index + 1:]:
        value = token.group()
        if value in {"{", ";", "where"} and depth == 0:
            break
        if value in {"(", "[", "<"}:
            depth += 1
        elif value in {")", "]", ">"}:
            depth -= 1
        if value == "->" and depth == 0:
            in_return = True
        elif in_return:
            returns.append(value)
    returns_result = "Result" in returns
    required = (*REQUIRED, "Errors") if returns_result else REQUIRED
    return [heading for heading in required if heading not in headings]


def main() -> int:
    """Check the crate and print stable file:line diagnostics."""
    count = 0
    for path in sorted((ROOT / "src").rglob("*.rs")):
        for line, missing in missing_sections(path.read_text(encoding="utf-8")):
            print(f"{path.relative_to(ROOT)}:{line}: missing " + ", ".join(missing))
            count += 1
    if not count:
        print("check_fn_docs: all public functions have required rustdoc sections")
    return int(count > 0)


if __name__ == "__main__":
    raise SystemExit(main())
