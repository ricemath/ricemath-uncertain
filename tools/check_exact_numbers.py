#!/usr/bin/env python3
"""Gate check: no rounded decimal literal in the files of tools/exact_scope.txt.

An exact number is a fraction of two integers, never rounded decimal text.
Usage: python3 -I tools/check_exact_numbers.py [--self-test]
"""
import re
import sys
from fractions import Fraction
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
MARK = re.compile(r"^(cited|exact-ok)(-begin|-end)?(?::(.*))?$")


class CheckError(Exception):
    pass


def lex(text):
    """Return (code, marks): code has comments, strings and chars blanked
    (newlines kept); marks maps a line number to a list of comment texts."""
    out = []
    comments = {}
    i, n, line = 0, len(text), 1
    while i < n:
        c = text[i]
        if text.startswith("//", i):
            j = text.find("\n", i)
            j = n if j < 0 else j
            comments.setdefault(line, []).append(text[i + 2 : j])
            i = j
        elif text.startswith("/*", i):
            depth, j = 1, i + 2
            while j < n and depth:
                if text.startswith("/*", j):
                    depth, j = depth + 1, j + 2
                elif text.startswith("*/", j):
                    depth, j = depth - 1, j + 2
                else:
                    j += 1
            out.append("".join("\n" if ch == "\n" else " " for ch in text[i:j]))
            line += text.count("\n", i, j)
            i = j
        elif c == "r" and re.match(r'r#*"', text[i:]) and (i == 0 or not (text[i - 1].isalnum() or text[i - 1] == "_")):
            hashes = len(re.match(r"r(#*)", text[i:]).group(1))
            end = '"' + "#" * hashes
            j = text.find(end, i + 2 + hashes)
            j = n if j < 0 else j + len(end)
            out.append("".join("\n" if ch == "\n" else " " for ch in text[i:j]))
            line += text.count("\n", i, j)
            i = j
        elif c == '"':
            j = i + 1
            while j < n and text[j] != '"':
                j += 2 if text[j] == "\\" else 1
            j = min(j + 1, n)
            out.append("".join("\n" if ch == "\n" else " " for ch in text[i:j]))
            line += text.count("\n", i, j)
            i = j
        elif c == "'":
            m = re.match(r"'(\\(x[0-9a-fA-F]{2}|u\{[0-9a-fA-F_]+\}|.)|[^\\'\n])'", text[i:])
            if m:
                out.append(" " * len(m.group(0)))
                i += len(m.group(0))
            else:
                out.append(c)  # a lifetime or a label
                i += 1
        else:
            out.append(c)
            if c == "\n":
                line += 1
            i += 1
    return "".join(out), comments


def decimal_literals(code):
    """Yield (line, source text, Fraction value) for each decimal literal."""
    n, i = len(code), 0
    line = 1
    while i < n:
        c = code[i]
        if c == "\n":
            line += 1
            i += 1
            continue
        if c.isalpha() or c == "_":
            while i < n and (code[i].isalnum() or code[i] == "_"):
                i += 1
            continue
        if not c.isdigit():
            i += 1
            continue
        start = i
        after_dot = start > 0 and code[start - 1] == "."
        prev = code[start - 2] if start > 1 else ""
        tuple_index = after_dot and prev != "."  and (prev.isalnum() or prev in "_)]")
        if code.startswith(("0x", "0o", "0b"), i):
            i += 2
            while i < n and (code[i].isalnum() or code[i] == "_"):
                i += 1
            continue
        while i < n and (code[i].isdigit() or code[i] == "_"):
            i += 1
        if tuple_index:
            continue
        is_float = False
        if i < n and code[i] == "." and not code.startswith("..", i):
            nxt = code[i + 1] if i + 1 < n else ""
            if not (nxt.isalpha() or nxt == "_"):
                is_float = True
                i += 1
                while i < n and (code[i].isdigit() or code[i] == "_"):
                    i += 1
        m = re.match(r"[eE][+-]?_*\d[\d_]*", code[i:])
        if m:
            is_float = True
            i += m.end()
        suffix = re.match(r"[A-Za-z_][A-Za-z0-9_]*", code[i:])
        if suffix:
            if suffix.group(0) in ("f32", "f64"):
                is_float = True
            i += suffix.end()
        if is_float:
            raw = code[start:i]
            val = re.sub(r"(f32|f64)$", "", raw).replace("_", "")
            yield line, raw, Fraction(val.rstrip(".") if val.endswith(".") else val)


def is_exact(value):
    d = value.denominator
    if d & (d - 1) == 0:
        return True
    if value.denominator == 1 and value > 0:
        k = str(value.numerator)
        return k[0] == "1" and set(k[1:]) <= {"0"}
    return False


def check_source(name, text):
    """Return a list of error messages for one file."""
    lines = text.split("\n")
    for k, ln in enumerate(lines):
        if ln.strip() == "#[cfg(test)]":
            text = "\n".join(lines[:k])
            break
    code, comments = lex(text)
    errors = []
    line_mark = {}
    region = None  # (kind, begin line)
    in_region = {}
    for ln in sorted(comments):
        for body in comments[ln]:
            m = MARK.match(body.strip().lstrip("/!").strip())
            if not m:
                continue
            kind, part, rest = m.group(1), m.group(2), m.group(3)
            if part == "-end":
                if region is None or region[0] != kind:
                    errors.append(f"{name}:{ln}: {kind}-end without begin")
                region = None
                continue
            if rest is None or not rest.strip():
                errors.append(f"{name}:{ln}: mark {kind}{part or ''} has no text after the colon")
                continue
            if part == "-begin":
                if region is not None:
                    errors.append(f"{name}:{ln}: nested {kind}-begin")
                region = (kind, ln)
            else:
                line_mark[ln] = kind
        if region is not None:
            in_region[ln] = region[0]
    if region is not None:
        errors.append(f"{name}:{region[1]}: {region[0]}-begin without end")
    # lines between begin and end (inclusive of lines without comments)
    spans = []
    cur = None
    for ln in range(1, len(lines) + 1):
        for body in comments.get(ln, []):
            m = MARK.match(body.strip().lstrip("/!").strip())
            if m and m.group(2) == "-begin" and m.group(3) and m.group(3).strip():
                cur = (m.group(1), ln)
            elif m and m.group(2) == "-end" and cur:
                spans.append((cur[0], cur[1], ln))
                cur = None
    for ln, raw, val in decimal_literals(code):
        if is_exact(val):
            continue
        if ln in line_mark:
            continue
        if any(a <= ln <= b for _, a, b in spans):
            continue
        errors.append(f"{name}:{ln}: rounded decimal literal {raw}")
    return errors


def run():
    scope = ROOT / "tools" / "exact_scope.txt"
    paths = [p.strip() for p in scope.read_text().splitlines() if p.strip()]
    errors = []
    for p in paths:
        f = ROOT / p
        if not f.is_file():
            raise SystemExit(f"check_exact_numbers: path of tools/exact_scope.txt does not exist: {p}")
        errors += check_source(p, f.read_text())
    if errors:
        raise SystemExit("check_exact_numbers: FAILED\n" + "\n".join(errors))
    print(f"check_exact_numbers: ok ({len(paths)} files)")


def self_test():
    def lits(src):
        return [raw for _, raw, _ in decimal_literals(lex(src)[0])]

    def bad(src):
        return check_source("t.rs", src)

    # token forms
    assert lits("let a = 1.0;") == ["1.0"]
    assert lits("let a = 2.5e3 + 1_000.5 + 3f64 + 1e3 + 1.;") == ["2.5e3", "1_000.5", "3f64", "1e3", "1."]
    assert lits("let a = 1 + 0x1e3 + 0b10 + 0o7 + 5u8 + 7i64;") == []
    assert lits("let a = pair.0 + t.0.1;") == []
    assert lits("for i in 1..2 {} for j in 0..=3 {}") == []
    assert lits("let a = 1.max(2);") == []
    assert lits('let s = "0.3 1.5"; let c = \'1\'; // 0.7\n/* 0.9 /* 0.8 */ */') == []
    assert lits('let r = r#"0.1"#; fn f<\'a>(x: &\'a f64) {}') == []
    assert lits("let a = 1.5f32;") == ["1.5f32"]
    # passes
    for ok in (
        "let a = 2.0 + 0.5 + 1.5 + 0.125 + 1e3 + 1e0 + 1e23;",
        "let a = 1.0 / 3.0;",
        "let a = 0.333; // cited: Smith 2020, eq. 3",
        "// cited-begin: Smith 2020, table 1\nlet a = 0.1;\nlet b = 0.2;\n// cited-end\n",
        "let a = 1e-9; // exact-ok: tolerance of the loop",
        "// exact-ok-begin: table of pi/n\nlet t = [0.7, 0.3];\n// exact-ok-end\n",
        "let a = 0.5;\n#[cfg(test)]\nmod t { let b = 0.3; }\n",
        "let a = 1.0; // a note about 0.3",
    ):
        assert not bad(ok), (ok, bad(ok))
    # failures
    for src in (
        "let a = 0.3333333333333333;",
        "let a = 1e-7;",
        "let a = 0.1f32;",
        "let a = 0.3; // cited:",
        "let a = 0.3; // exact-ok:   ",
        "// cited-begin: x\nlet a = 0.3;\n",
        "let a = 0.3;\n// cited-end\n",
        "// cited: x\nlet a = 0.3;",
        "// exact-ok-begin: t\nlet a = 0.3;\n// cited-end\n",
    ):
        assert bad(src), src
    msg = bad("fn f() {\n    let a = 0.3333333333333333;\n}")
    assert msg == ["t.rs:2: rounded decimal literal 0.3333333333333333"], msg
    assert not bad("fn f() {\n    let a = 1.0 / 3.0;\n}")
    print("check_exact_numbers: self-test ok")


if __name__ == "__main__":
    if sys.argv[1:] == ["--self-test"]:
        self_test()
    elif len(sys.argv) == 1:
        run()
    else:
        raise SystemExit("usage: check_exact_numbers.py [--self-test]")
