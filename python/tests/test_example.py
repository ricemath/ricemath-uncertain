"""Check the documented Python example against its output and the C example."""

import os
import subprocess
import sys
from pathlib import Path

import pyrmathuncertain as u

ROOT = Path(__file__).resolve().parents[2]


def _expected(document: str, example: str) -> str:
    text = (ROOT / "docs" / document).read_text()
    after_marker = text.split(f"<!-- expected output of {example} -->", 1)[1]
    # Like the C gate awk step: collect the text block after the marker.
    output = after_marker.split("```text\n", 1)[1].split("```", 1)[0]
    assert output.strip()
    return output


def test_example_matches_document_and_c() -> None:
    """Given the example, when run, then output matches both documented blocks."""
    # Fixed argv contains no external input; executable selects this interpreter.
    result = subprocess.run(
        args=["/usr/bin/python3", "python/examples/example.py"],
        executable=sys.executable,
        cwd=ROOT,
        env=os.environ.copy(),
        shell=False,
        capture_output=True,
        text=True,
        check=True,
        timeout=10,
    )
    assert result.stdout == _expected("python.md", "python/examples/example.py")
    assert (
        result.stdout.splitlines()[:6]
        == _expected("c-api.md", "capi/examples/example.c").splitlines()
    )


def test_document_covers_sections_and_public_names() -> None:
    """Given the public API, when documented, then every export and section appears."""
    document = (ROOT / "docs" / "python.md").read_text()
    sections = (
        "Status",
        "Why ctypes",
        "Setup",
        "API",
        "Ownership",
        "Monte Carlo callbacks",
        "Equal bits",
        "Example",
    )
    for section in sections:
        assert f"\n## {section}\n" in document
    api = document.split("\n## API\n", 1)[1].split("\n## Ownership\n", 1)[0]
    # Inspect runtime exports; the public typing stub does not declare __all__.
    for name in vars(u)["__all__"]:
        assert any(
            line.startswith("|") and name in line for line in api.splitlines()
        ), name
