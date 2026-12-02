"""Given an installed wheel, verify its public names, signatures and lock."""

import ast
import inspect
import tomllib
from pathlib import Path

import ricemath_uncertain_pyo3 as native

PACKAGE = Path(__file__).resolve().parents[1]


def test_public_stubs() -> None:
    """When public API is inspected, then its stub names every parameter."""
    tree = ast.parse((PACKAGE / "ricemath_uncertain_pyo3.pyi").read_text())
    definitions = {node.name: node for node in tree.body if hasattr(node, "name")}
    public = {name for name in dir(native) if not name.startswith("_")}
    assert public == set(definitions)
    for name in ("Uncertain", "covariance", "correlation"):
        node = definitions[name]
        if name == "Uncertain":
            node = next(child for child in node.body if child.name == "__init__")
        expected = [arg.arg for arg in node.args.args if arg.arg != "self"]
        assert list(inspect.signature(getattr(native, name)).parameters) == expected
    for node in definitions["Uncertain"].body:
        if isinstance(node, ast.FunctionDef) and node.name != "__init__":
            attr = getattr(native.Uncertain, node.name)
            if not isinstance(attr, property):
                assert list(inspect.signature(attr).parameters) == [
                    arg.arg for arg in node.args.args
                ]
    for name in public - {"Uncertain", "covariance", "correlation"}:
        assert issubclass(getattr(native, name), native.UncertainError)
    assert "__version__" in {
        node.target.id for node in tree.body if isinstance(node, ast.AnnAssign)
    }


def test_package_lock() -> None:
    """When manifests are read, then version, exclusion and registry set agree."""
    manifest = tomllib.loads((PACKAGE / "Cargo.toml").read_text())
    assert native.__version__ == manifest["package"]["version"]
    lock = tomllib.loads((PACKAGE / "Cargo.lock").read_text())
    assert {p["name"] for p in lock["package"] if "source" in p} == {
        "libm",
        "heck",
        "libc",
        "once_cell",
        "portable-atomic",
        "proc-macro2",
        "pyo3",
        "pyo3-build-config",
        "pyo3-ffi",
        "pyo3-macros",
        "pyo3-macros-backend",
        "quote",
        "syn",
        "target-lexicon",
        "unicode-ident",
    }
    root = tomllib.loads((PACKAGE.parents[1] / "Cargo.toml").read_text())
    assert root["workspace"]["exclude"] == ["python/pyo3"]
