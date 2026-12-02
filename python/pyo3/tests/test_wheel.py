"""Given the wheel built by the gate step, it holds the module, the stub and py.typed."""

import re
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]


def wheel() -> Path:
    """Return the one wheel of target/pyo3/wheels."""
    wheels = sorted((ROOT / "target" / "pyo3" / "wheels").glob("*.whl"))
    assert len(wheels) == 1, f"expected one wheel, found {wheels}"
    return wheels[0]


def cargo_version() -> str:
    """Read the package version from the Cargo.toml of the pyo3 package."""
    text = (ROOT / "python" / "pyo3" / "Cargo.toml").read_text()
    match = re.search(r'^version = "([^"]+)"', text, re.MULTILINE)
    assert match
    return match.group(1)


def test_wheel_tag() -> None:
    """Given the wheel, when its name is read, then it has the cp311-abi3 tag."""
    assert "-cp311-abi3-" in wheel().name


def test_wheel_content() -> None:
    """Given the wheel, when listed, then it holds the module, the stub and py.typed."""
    with zipfile.ZipFile(wheel()) as archive:
        names = archive.namelist()
    assert any(re.fullmatch(r"ricemath_uncertain_pyo3(/__init__)?\..*(so|pyd)", n) or
               re.fullmatch(r"ricemath_uncertain_pyo3/.*\.(so|pyd)", n) for n in names), names
    assert any(n.endswith(("ricemath_uncertain_pyo3.pyi", "ricemath_uncertain_pyo3/__init__.pyi"))
               for n in names), names
    assert any(n.endswith("py.typed") for n in names), names


def test_wheel_version() -> None:
    """Given the wheel, when its name is read, then its version equals Cargo.toml."""
    assert wheel().name.split("-")[1] == cargo_version()
