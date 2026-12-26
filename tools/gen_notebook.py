"""Make notebooks/first_steps.ipynb from notebooks/first_steps.md (standard library only).

The .md file has ordinary paragraphs (markdown cells) and ```python blocks (code cells).
Code cells run one after another in one namespace. Their printed text and the value of a
final expression are stored as outputs. Same input gives the same bytes.

Usage:
  python3 tools/gen_notebook.py          write the notebook
  python3 tools/gen_notebook.py --check  fail when the committed notebook differs
"""

import ast
import code
import contextlib
import hashlib
import io
import json
import os
import pathlib
import sys
from typing import Any

ROOT = pathlib.Path(__file__).resolve().parents[1]
SOURCE = ROOT / "notebooks" / "first_steps.md"
TARGET = ROOT / "notebooks" / "first_steps.ipynb"


class NotebookSourceError(ValueError):
    """The .md file uses syntax that the generator does not accept."""


def parse_cells(text: str) -> list[tuple[str, str]]:
    """Return a list of (kind, source) pairs. kind is 'markdown' or 'code'."""
    cells: list[tuple[str, str]] = []
    lines = text.split("\n")
    i = 0
    while i < len(lines):
        if not lines[i].strip():
            i += 1
            continue
        if lines[i].startswith("```"):
            lang = lines[i][3:].strip()
            if lang != "python":
                msg = f"line {i + 1}: only ```python blocks are allowed"
                raise NotebookSourceError(msg)
            j = i + 1
            body = []
            while j < len(lines) and lines[j] != "```":
                body.append(lines[j])
                j += 1
            if j >= len(lines):
                msg = f"line {i + 1}: code block is not closed"
                raise NotebookSourceError(msg)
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


class _CellRunner(code.InteractiveInterpreter):
    """Run cells the way a notebook kernel does, so an error stops the generator."""

    def showtraceback(self) -> None:
        """Re-raise the error of the cell instead of printing a traceback."""
        error = sys.exception()  # runcode calls this from its except clause
        if error is None:
            msg = "no error to show"
            raise RuntimeError(msg)
        raise error


def run_code(source: str, namespace: dict[str, Any]) -> tuple[str, str | None]:
    """Run one code cell. Return (printed text, repr of final expression or None).

    The statements run as a module. A final expression runs in 'single' mode, so its
    value goes through sys.displayhook, as it does in a notebook kernel.
    """
    kept = "\n".join(line for line in source.split("\n") if not line.startswith("%"))
    tree = ast.parse(kept)
    last = None
    if tree.body and isinstance(tree.body[-1], ast.Expr):
        last = tree.body.pop()
    shown: list[str] = []

    def show(value: object) -> None:
        if value is not None:
            shown.append(repr(value))

    runner = _CellRunner(locals=namespace)
    out = io.StringIO()
    previous = sys.displayhook
    sys.displayhook = show
    try:
        with contextlib.redirect_stdout(out):
            runner.runcode(compile(ast.Module(body=tree.body, type_ignores=[]), "<cell>", "exec"))
            if last is not None:
                runner.runcode(compile(ast.Interactive(body=[last]), "<cell>", "single"))
    finally:
        sys.displayhook = previous
    return out.getvalue(), (shown[0] if shown else None)


def cell_id(index: int, kind: str, source: str) -> str:
    """Return a stable 12-digit id for a cell."""
    digest = hashlib.sha256(f"{index}:{kind}:{source}".encode()).hexdigest()
    return digest[:12]


def build_notebook(text: str) -> dict[str, Any]:
    """Return the notebook as a dict, with outputs from running every code cell."""
    namespace: dict[str, Any] = {"__name__": "__main__"}
    cells: list[dict[str, Any]] = []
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
            outputs.append(
                {
                    "name": "stdout",
                    "output_type": "stream",
                    "text": printed.splitlines(keepends=True),
                }
            )
        if final is not None:
            outputs.append(
                {
                    "data": {"text/plain": [final]},
                    "execution_count": count,
                    "metadata": {},
                    "output_type": "execute_result",
                }
            )
        cells.append({"cell_type": "code", "execution_count": count, "outputs": outputs, **base})
    return {
        "cells": cells,
        "metadata": {
            "kernelspec": {"display_name": "Python 3", "language": "python", "name": "python3"},
            "language_info": {"name": "python"},
        },
        "nbformat": 4,
        "nbformat_minor": 5,
    }


def render(text: str) -> str:
    """Return the notebook file text for the given source text."""
    notebook = build_notebook(text)
    return json.dumps(notebook, indent=1, ensure_ascii=False, sort_keys=True) + "\n"


def prepare_package() -> None:
    """Use the package of the gate: python/ on the path and the C library of target/release."""
    sys.path.insert(0, str(ROOT / "python"))
    os.environ.setdefault(
        "RICEMATH_UNCERTAIN_LIB", str(ROOT / "target" / "release" / "libricemath_uncertain_capi.so")
    )


def main(argv: list[str]) -> int:
    """Write the notebook, or with --check compare it with the committed file."""
    if argv not in ([], ["--check"]):
        print("usage: gen_notebook.py [--check]", file=sys.stderr)
        return 2
    prepare_package()
    rendered = render(SOURCE.read_text(encoding="utf-8"))
    if argv == ["--check"]:
        if not TARGET.exists() or TARGET.read_bytes() != rendered.encode("utf-8"):
            print(
                "notebooks/first_steps.ipynb is not the generated notebook; run gen_notebook.py",
                file=sys.stderr,
            )
            return 1
        print("notebook matches its source")
        return 0
    TARGET.write_bytes(rendered.encode("utf-8"))
    print(f"wrote {TARGET.relative_to(ROOT)}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
