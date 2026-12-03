"""Given an installed wheel, verify its public names, signatures and lock."""

import ast
import inspect
import subprocess
import tomllib
from pathlib import Path

import pytest
import ricemath_uncertain_pyo3 as native

PACKAGE = Path(__file__).resolve().parents[1]


def test_public_stubs() -> None:
    """When public API is inspected, then its stub names every parameter."""
    tree = ast.parse((PACKAGE / "ricemath_uncertain_pyo3.pyi").read_text())
    definitions = {node.name: node for node in tree.body if hasattr(node, "name")}
    public = set(native.__all__) - {"__version__"}
    assert public == set(definitions)
    classes = {"Uncertain", "McResult", "LengthMismatchError"}
    errors = {name for name in public if name.endswith("Error")} - {"LengthMismatchError"}
    functions = public - classes - errors
    for name in functions | {"Uncertain", "McResult"}:
        node = definitions[name]
        if name in classes:
            node = next(child for child in node.body if child.name == "__init__")
        expected = [arg.arg for arg in node.args.args if arg.arg != "self"]
        assert list(inspect.signature(getattr(native, name)).parameters) == expected
    for node in definitions["Uncertain"].body:
        if isinstance(node, ast.FunctionDef) and node.name != "__init__":
            attr = getattr(native.Uncertain, node.name)
            if callable(attr):
                assert list(inspect.signature(attr).parameters) == [
                    arg.arg for arg in node.args.args
                ]
    for name in errors:
        assert issubclass(getattr(native, name), native.UncertainError)
    assert issubclass(native.LengthMismatchError, ValueError)
    assert "__version__" in {
        node.target.id for node in tree.body if isinstance(node, ast.AnnAssign)
    }


def test_package_lock() -> None:
    """When manifests are read, then version, exclusion and registry set agree."""
    manifest = tomllib.loads((PACKAGE / "Cargo.toml").read_text())
    assert native.__version__ == manifest["package"]["version"]
    lock = tomllib.loads((PACKAGE / "Cargo.lock").read_text())
    allowed = (
        "libm heck libc once_cell portable-atomic proc-macro2 pyo3",
        "pyo3-build-config pyo3-ffi pyo3-macros pyo3-macros-backend quote syn",
        "target-lexicon unicode-ident",
    )
    assert {p["name"] for p in lock["package"] if "source" in p} == set(" ".join(allowed).split())
    root = tomllib.loads((PACKAGE.parents[1] / "Cargo.toml").read_text())
    assert root["workspace"]["exclude"] == ["python/pyo3"]


@pytest.mark.parametrize("missing", ["python3", "Python.h", "maturin"])
def test_gate_skip(missing: str, tmp_path: Path) -> None:
    """Given missing tools, when the new step runs, then it skips once and stays green."""
    gate = (PACKAGE.parents[1] / "tools/gate.sh").read_text()
    start = gate.index('step "Python: pyo3 package')
    # Stop at the next step: later Perl steps run real tools and are not this step.
    step = gate[start : gate.index("\nPATH=", start)] + "\nprintf '\\ngate: green\\n'\n"
    if missing != "Python.h":
        (tmp_path / "Python.h").touch()
    prefix = (
        "set -eu; step() { :; }; "
        f'have() {{ test "$1" != "{missing}"; }}; '
        f'python3() {{ printf "%s\\n" "{tmp_path}"; }}; '
        'podchecker() { printf "%s\\n" '
        '"perl/lib/Math/RiceMath/Uncertain/Error.pm pod syntax OK."; }; '
    )
    result = subprocess.run(
        ["/bin/bash"], input=prefix + step, capture_output=True, text=True, check=True
    )
    assert result.stdout.count("SKIPPED:") == 1
    assert f"SKIPPED: {missing}" in result.stdout
    assert result.stdout.splitlines()[-1] == "gate: green"
