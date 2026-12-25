"""Public typing, version, loader failures, and complete native declarations."""

import ast
import inspect
import os
import re
import subprocess
import sys
from pathlib import Path

import pyrmathuncertain as u
from pyrmathuncertain._native import lib


def test_stubs_and_version() -> None:
    """Given the stub, public names and callable parameter names match runtime."""
    tree = ast.parse(Path("python/pyrmathuncertain/__init__.pyi").read_text())
    nodes = {
        node.name: node
        for node in tree.body
        if isinstance(node, (ast.ClassDef, ast.FunctionDef))
    }
    for name in vars(u)["__all__"]:
        if name == "__version__":
            assert any(
                isinstance(n, ast.AnnAssign) and n.target.id == name for n in tree.body
            )
            continue
        assert name in nodes
        node, obj = nodes[name], getattr(u, name)
        if isinstance(node, ast.ClassDef):
            methods = {n.name: n for n in node.body if isinstance(n, ast.FunctionDef)}
            for method, declaration in methods.items():
                member = getattr(obj, method)
                if isinstance(member, property):
                    member = member.fget
                assert list(inspect.signature(member).parameters) == [
                    a.arg for a in declaration.args.args if a.arg != "cls"
                ]
        else:
            assert list(inspect.signature(obj).parameters) == [
                a.arg for a in node.args.args
            ]
    assert (
        u.__version__
        == re.search(
            r'^version = "([^"]+)"', Path("Cargo.toml").read_text(), re.MULTILINE
        )[1]
    )


def test_missing_library() -> None:
    """Given a missing explicit library, importing fails with both search locations."""
    missing = str(Path("target/python/missing-library").resolve())
    result = subprocess.run(
        [sys.executable, "-c", "import pyrmathuncertain"],
        env={**os.environ, "RICEMATH_UNCERTAIN_LIB": missing},
        capture_output=True,
        text=True,
        check=False,
    )
    assert result.returncode != 0
    assert "LibraryNotFoundError" in result.stderr
    assert missing in result.stderr
    assert "repository default:" in result.stderr


def test_all_prototypes() -> None:
    """Given every header export, its ctypes prototype is declared."""
    header = Path("capi/include/ricemath_uncertain.h").read_text()
    for name in re.findall(r"\b(rm_uncertain_\w+)\([^;]*\);", header):
        assert getattr(lib, name).argtypes is not None
    assert lib.rm_uncertain_free.restype is None
