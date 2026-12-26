"""Given an installed wheel, verify its public names, signatures and lock."""

import ast
import inspect
import subprocess
import tomllib
from pathlib import Path

import pytest
from pyrmathuncertain import _native_pyo3 as native  # pyright: ignore[reportMissingModuleSource]

PACKAGE = Path(__file__).resolve().parents[1]


def test_public_stubs() -> None:
    """When public API is inspected, then its stub names every parameter."""
    tree = ast.parse(
        (PACKAGE.parent / "pyrmathuncertain" / "_native_pyo3.pyi").read_text()
    )
    definitions = {node.name: node for node in tree.body if hasattr(node, "name")}
    public = set(vars(native)["__all__"]) - {"__version__"}
    assert public == set(definitions)
    classes = {"Uncertain", "McResult", "RatioInterval", "LengthMismatchError"}
    errors = {name for name in public if name.endswith("Error")} - {
        "LengthMismatchError"
    }
    functions = public - classes - errors
    for name in functions | {"Uncertain", "McResult", "RatioInterval"}:
        node = definitions[name]
        if name in classes:
            node = next(
                child for child in node.body if getattr(child, "name", "") == "__init__"
            )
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
    assert {p["name"] for p in lock["package"] if "source" in p} == set(
        " ".join(allowed).split()
    )
    root = tomllib.loads((PACKAGE.parents[1] / "Cargo.toml").read_text())
    assert root["workspace"]["exclude"] == ["python/pyo3"]


@pytest.mark.parametrize("missing", ["python3", "Python.h", "maturin"])
def test_gate_skip(missing: str, tmp_path: Path) -> None:
    """Given a missing prerequisite, when the gate checks, then it fails clearly and never skips."""
    gate = (PACKAGE.parents[1] / "tools/gate.sh").read_text()
    # Only the prerequisite block: later package and Perl steps run real tools.
    checks = gate[: gate.index("python3 -c 'import pytest'")]
    if missing != "Python.h":
        (tmp_path / "Python.h").touch()
    prefix = (
        "set -eu; "
        f'command() {{ [ "$2" != "{missing}" ]; }}; '
        'rustup() { printf "%s\\n" thumbv7em-none-eabihf aarch64-unknown-linux-gnu '
        "wasm32-unknown-unknown; }; "
        '[() { if builtin [ "$1" = -d ]; then return 0; fi; builtin [ "$@"; }; '
        f'python3() {{ printf "%s\\n" "{tmp_path}"; }}; '
        'podchecker() { printf "%s\\n" '
        '"perl/lib/Math/RiceMath/Uncertain/Error.pm pod syntax OK."; }; '
    )
    result = subprocess.run(
        ["/bin/bash"],
        input=prefix + checks,
        capture_output=True,
        text=True,
        check=False,
        timeout=5,
    )
    output = result.stdout + result.stderr
    assert result.returncode == 1
    assert "SKIPPED" not in output
    expected = (
        f"required Python header {tmp_path}/Python.h is missing"
        if missing == "Python.h"
        else f"required tool {missing} is not installed"
    )
    assert f"gate: ERROR: {expected}" in output
