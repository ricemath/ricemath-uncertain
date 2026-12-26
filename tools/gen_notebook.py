#!/usr/bin/env python3
"""Make notebooks/first_steps.ipynb from notebooks/first_steps.md (standard library only).

The .md file has ordinary paragraphs (markdown cells) and ```python blocks (code cells).
Code cells run one after another in one namespace. Their printed text and the value of a
final expression are stored as outputs. Same input gives the same bytes.

Usage:
  python3 tools/gen_notebook.py          write the notebook
  python3 tools/gen_notebook.py --check  fail when the committed notebook differs
"""

import ast
import contextlib
import hashlib
import io
import json
import os
import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parents[1]
SOURCE = ROOT / "notebooks" / "first_steps.md"
TARGET = ROOT / "notebooks" / "first_steps.ipynb"


def parse_cells(text):
    """Return a list of (kind, source) pairs. kind is 'markdown' or 'code'."""
    cells = []
    lines = text.split("\n")
    i = 0
    while i < len(lines):
        if not lines[i].strip():
            i += 1
            continue
        if lines[i].startswith("```"):
            lang = lines[i][3:].strip()
            if lang != "python":
                raise ValueError(f"line {i + 1}: only ```python blocks are allowed")
            j = i + 1
            body = []
            while j < len(lines) and lines[j] != "```":
                body.append(lines[j])
                j += 1
            if j >= len(lines):
                raise ValueError(f"line {i + 1}: code block is not closed")
            cells.append(("code", "\n".join(body) + "\n"))
            i = j + 1
            continue
        j = i
        para = []
        while j < len(lines) and lines[j].strip() and not lines[j].startswith("```"):
            para.append(lines[j])
            j += 1
        cells.append(("markdown", "\n".join(para) + "\n"))
        i = j
    return cells


def run_code(source, namespace):
    """Run one code cell. Return (printed text, repr of final expression or None)."""
    kept = "\n".join(line for line in source.split("\n") if not line.startswith("%"))
    tree = ast.parse(kept)
    final = None
    if tree.body and isinstance(tree.body[-1], ast.Expr):
        last = tree.body.pop()
        final = ast.Expression(body=last.value)
    out = io.StringIO()
    with contextlib.redirect_stdout(out):
        exec(compile(tree, "<cell>", "exec"), namespace)
        value = None
        if final is not None:
            value = eval(compile(final, "<cell>", "eval"), namespace)
    return out.getvalue(), (None if value is None else repr(value))


def cell_id(index, kind, source):
    digest = hashlib.sha256(f"{index}:{kind}:{source}".encode("utf-8")).hexdigest()
    return digest[:12]


def build_notebook(text):
    """Return the notebook as a dict, with outputs from running every code cell."""
    namespace = {"__name__": "__main__"}
    cells = []
    count = 0
    for index, (kind, source) in enumerate(parse_cells(text)):
        base = {
            "id": cell_id(index, kind, source),
            "metadata": {},
            "source": source.splitlines(keepends=True),
        }
        if kind == "markdown":
            cells.append({"cell_type": "markdown", **base})
            continue
        count += 1
        printed, final = run_code(source, namespace)
        outputs = []
        if printed:
            outputs.append({"name": "stdout", "output_type": "stream",
                            "text": printed.splitlines(keepends=True)})
        if final is not None:
            outputs.append({"data": {"text/plain": [final]}, "execution_count": count,
                            "metadata": {}, "output_type": "execute_result"})
        cells.append({"cell_type": "code", "execution_count": count, "outputs": outputs,
                      **base})
    return {
        "cells": cells,
        "metadata": {
            "kernelspec": {"display_name": "Python 3", "language": "python", "name": "python3"},
            "language_info": {"name": "python"},
        },
        "nbformat": 4,
        "nbformat_minor": 5,
    }


def render(text):
    notebook = build_notebook(text)
    return json.dumps(notebook, indent=1, ensure_ascii=False, sort_keys=True) + "\n"


def prepare_package():
    """Use the package of the gate: python/ on the path and the C library of target/release."""
    sys.path.insert(0, str(ROOT / "python"))
    os.environ.setdefault("RICEMATH_UNCERTAIN_LIB",
                          str(ROOT / "target" / "release" / "libricemath_uncertain_capi.so"))


def main(argv):
    if argv not in ([], ["--check"]):
        print("usage: gen_notebook.py [--check]", file=sys.stderr)
        return 2
    prepare_package()
    rendered = render(SOURCE.read_text(encoding="utf-8"))
    if argv == ["--check"]:
        if not TARGET.exists() or TARGET.read_bytes() != rendered.encode("utf-8"):
            print("notebooks/first_steps.ipynb is not the generated notebook; run gen_notebook.py",
                  file=sys.stderr)
            return 1
        print("notebook matches its source")
        return 0
    TARGET.write_bytes(rendered.encode("utf-8"))
    print(f"wrote {TARGET.relative_to(ROOT)}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
