"""Gate check: no rounded decimal literal in the files of tools/exact_scope.txt.

An exact number is a fraction of two integers, never rounded decimal text.
Usage: python3 -I tools/check_exact_numbers.py [--self-test]
"""
import re
import sys
from collections.abc import Iterator
from fractions import Fraction
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
MARK = re.compile(r"^(cited|exact-ok)(-begin|-end)?(?::(.*))?$")


def _blank(chunk: str) -> str:
    return "".join("\n" if ch == "\n" else " " for ch in chunk)


def _block_end(text: str, i: int) -> int:
    depth, j, n = 1, i + 2, len(text)
    while j < n and depth:
        if text.startswith("/*", j):
            depth, j = depth + 1, j + 2
        elif text.startswith("*/", j):
            depth, j = depth - 1, j + 2
        else:
            j += 1
    return j


def _raw_end(text: str, i: int) -> int | None:
    """End of a raw string starting at i, or None when none starts there."""
    m = re.match(r'r(#*)"', text[i:])
    if not m or (i > 0 and (text[i - 1].isalnum() or text[i - 1] == "_")):
        return None
    end = '"' + m.group(1)
    j = text.find(end, i + 2 + len(m.group(1)))
    return len(text) if j < 0 else j + len(end)


def _string_end(text: str, i: int) -> int:
    j, n = i + 1, len(text)
    while j < n and text[j] != '"':
        j += 2 if text[j] == "\\" else 1
    return min(j + 1, n)


def _char_end(text: str, i: int) -> int:
    """End of a character literal at i; i + 1 for a lifetime or a label."""
    m = re.match(r"'(\\(x[0-9a-fA-F]{2}|u\{[0-9a-fA-F_]+\}|.)|[^\\'\n])'", text[i:])
    return i + m.end() if m else i + 1


def _skip_end(text: str, i: int) -> tuple[int, bool]:
    """Return (end, blank): the end of the item at i and whether to blank it."""
    c = text[i]
    if text.startswith("/*", i):
        return _block_end(text, i), True
    if c == "r":
        j = _raw_end(text, i)
        return (j, True) if j else (i + 1, False)
    if c == '"':
        return _string_end(text, i), True
    if c == "'":
        j = _char_end(text, i)
        return j, j > i + 1
    return i + 1, False


def lex(text: str) -> tuple[str, dict[int, list[str]]]:
    """Return (code, comments).

    Code has comments, strings and chars blanked (newlines kept); comments maps a line number
    to a list of comment texts.
    """
    out, comments = [], {}
    i, n, line = 0, len(text), 1
    while i < n:
        if text.startswith("//", i):
            j = text.find("\n", i)
            j = n if j < 0 else j
            comments.setdefault(line, []).append(text[i + 2 : j])
            i = j
            continue
        j, blank = _skip_end(text, i)
        chunk = text[i:j]
        out.append(_blank(chunk) if blank else chunk)
        line += chunk.count("\n")
        i = j
    return "".join(out), comments


def _scan_digits(code: str, i: int) -> int:
    while i < len(code) and (code[i].isdigit() or code[i] == "_"):
        i += 1
    return i


def _scan_float(code: str, i: int) -> tuple[int, bool]:
    """Scan the rest of a number after its integer digits; (end, is_float)."""
    is_float = False
    if code.startswith(".", i) and not code.startswith("..", i):
        nxt = code[i + 1 : i + 2]
        if not (nxt.isalpha() or nxt == "_"):
            is_float = True
            i = _scan_digits(code, i + 1)
    m = re.match(r"[eE][+-]?_*\d[\d_]*", code[i:])
    if m:
        is_float, i = True, i + m.end()
    suffix = re.match(r"[A-Za-z_][A-Za-z0-9_]*", code[i:])
    if suffix:
        is_float = is_float or suffix.group(0) in ("f32", "f64")
        i += suffix.end()
    return i, is_float


def _is_tuple_index(code: str, start: int) -> bool:
    prev = code[start - 2] if start > 1 else ""
    return (
        start > 0 and code[start - 1] == "." and prev != "." and (prev.isalnum() or prev in "_)]")
    )


def _word_end(code: str, i: int) -> int:
    while i < len(code) and (code[i].isalnum() or code[i] == "_"):
        i += 1
    return i


def _number(code: str, i: int) -> tuple[int, str | None]:
    """Scan the number at i; return (end, raw text, or None for a non-decimal)."""
    if code.startswith(("0x", "0o", "0b"), i):
        return _word_end(code, i + 2), None
    tuple_index = _is_tuple_index(code, i)
    end = _scan_digits(code, i)
    if tuple_index:
        return end, None
    end, is_float = _scan_float(code, end)
    return end, (code[i:end] if is_float else None)


def decimal_literals(code: str) -> Iterator[tuple[int, str, Fraction]]:
    """Yield (line, source text, Fraction value) for each decimal literal."""
    n, i, line = len(code), 0, 1
    while i < n:
        c = code[i]
        if c.isalpha() or c == "_":
            i = _word_end(code, i)
        elif c.isdigit():
            end, raw = _number(code, i)
            if raw:
                val = re.sub(r"(f32|f64)$", "", raw).replace("_", "").rstrip(".")
                yield line, raw, Fraction(val)
            i = end
        else:
            line += c == "\n"
            i += 1


def is_exact(value: Fraction) -> bool:
    """Return True for a dyadic fraction or a power of ten."""
    d = value.denominator
    if d & (d - 1) == 0:
        return True
    if d == 1 and value > 0:
        k = str(value.numerator)
        return k[0] == "1" and set(k[1:]) <= {"0"}
    return False


def _mark_of(body: str) -> tuple[str, str | None, str | None] | None:
    m = MARK.match(body.strip().lstrip("/!").strip())
    return m.groups() if m else None


def _marks(
    name: str, comments: dict[int, list[str]]
) -> tuple[list[str], set[int], list[tuple[int, int]]]:
    """Return (errors, lines with a mark, region spans) from the comments."""
    errors, line_mark, spans, region = [], set(), [], None
    for ln in sorted(comments):
        for body in comments[ln]:
            mark = _mark_of(body)
            if not mark:
                continue
            kind, part, rest = mark
            if part == "-end":
                if region is None or region[0] != kind:
                    errors.append(f"{name}:{ln}: {kind}-end without begin")
                else:
                    spans.append((region[1], ln))
                region = None
            elif not (rest or "").strip():
                errors.append(f"{name}:{ln}: mark {kind}{part or ''} has no text after the colon")
            elif part == "-begin":
                if region is not None:
                    errors.append(f"{name}:{ln}: nested {kind}-begin")
                region = (kind, ln)
            else:
                line_mark.add(ln)
    if region is not None:
        errors.append(f"{name}:{region[1]}: {region[0]}-begin without end")
    return errors, line_mark, spans


def _cut_tests(text: str) -> str:
    lines = text.split("\n")
    for k, ln in enumerate(lines):
        if ln.strip() == "#[cfg(test)]":
            return "\n".join(lines[:k])
    return text


def check_source(name: str, text: str) -> list[str]:
    """Return a list of error messages for one file."""
    code, comments = lex(_cut_tests(text))
    errors, line_mark, spans = _marks(name, comments)
    for ln, raw, val in decimal_literals(code):
        covered = ln in line_mark or any(a <= ln <= b for a, b in spans)
        if not (is_exact(val) or covered):
            errors.append(f"{name}:{ln}: rounded decimal literal {raw}")
    return errors


def run() -> None:
    """Check every file of tools/exact_scope.txt."""
    scope = ROOT / "tools" / "exact_scope.txt"
    paths = [p.strip() for p in scope.read_text().splitlines() if p.strip()]
    errors = []
    for p in paths:
        f = ROOT / p
        if not f.is_file():
            missing = f"check_exact_numbers: path of tools/exact_scope.txt does not exist: {p}"
            raise SystemExit(missing)
        errors += check_source(p, f.read_text())
    if errors:
        failed = "check_exact_numbers: FAILED\n" + "\n".join(errors)
        raise SystemExit(failed)
    print(f"check_exact_numbers: ok ({len(paths)} files)")


def _lits(src: str) -> list[str]:
    return [raw for _, raw, _ in decimal_literals(lex(src)[0])]


def _self_test_tokens() -> None:
    assert _lits("let a = 1.0;") == ["1.0"]
    assert _lits("let a = 2.5e3 + 1_000.5 + 3f64 + 1e3 + 1.;") == [
        "2.5e3", "1_000.5", "3f64", "1e3", "1."]
    assert _lits("let a = 1 + 0x1e3 + 0b10 + 0o7 + 5u8 + 7i64;") == []
    assert _lits("let a = pair.0 + t.0.1;") == []
    assert _lits("for i in 1..2 {} for j in 0..=3 {}") == []
    assert _lits("let a = 1.max(2);") == []
    assert _lits('let s = "0.3 1.5"; let c = \'1\'; // 0.7\n/* 0.9 /* 0.8 */ */') == []
    assert _lits('let r = r#"0.1"#; fn f<\'a>(x: &\'a f64) {}') == []
    assert _lits("let a = 1.5f32;") == ["1.5f32"]


PASSING = (
    "let a = 2.0 + 0.5 + 1.5 + 0.125 + 1e3 + 1e0 + 1e23;",
    "let a = 1.0 / 3.0;",
    "let a = 0.333; // cited: Smith 2020, eq. 3",
    "// cited-begin: Smith 2020, table 1\nlet a = 0.1;\nlet b = 0.2;\n// cited-end\n",
    "let a = 1e-9; // exact-ok: tolerance of the loop",
    "// exact-ok-begin: table of pi/n\nlet t = [0.7, 0.3];\n// exact-ok-end\n",
    "let a = 0.5;\n#[cfg(test)]\nmod t { let b = 0.3; }\n",
    "let a = 1.0; // a note about 0.3",
)

FAILING = (
    "let a = 0.3333333333333333;",
    "let a = 1e-7;",
    "let a = 0.1f32;",
    "let a = 0.3; // cited:",
    "let a = 0.3; // exact-ok:   ",
    "// cited-begin: x\nlet a = 0.3;\n",
    "let a = 0.3;\n// cited-end\n",
    "// cited: x\nlet a = 0.3;",
    "// exact-ok-begin: t\nlet a = 0.3;\n// cited-end\n",
)


def self_test() -> None:
    """Run the built-in checks."""
    _self_test_tokens()
    for ok in PASSING:
        assert not check_source("t.rs", ok), ok
    for src in FAILING:
        assert check_source("t.rs", src), src
    msg = check_source("t.rs", "fn f() {\n    let a = 0.3333333333333333;\n}")
    assert msg == ["t.rs:2: rounded decimal literal 0.3333333333333333"], msg
    assert not check_source("t.rs", "fn f() {\n    let a = 1.0 / 3.0;\n}")
    print("check_exact_numbers: self-test ok")


if __name__ == "__main__":
    if sys.argv[1:] == ["--self-test"]:
        self_test()
    elif len(sys.argv) == 1:
        run()
    else:
        sys.exit("usage: check_exact_numbers.py [--self-test]")
