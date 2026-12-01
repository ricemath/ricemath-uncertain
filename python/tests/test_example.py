"""Check the documented Python example against its output and the C example."""

import os
import subprocess
import sys
from pathlib import Path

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
    result = subprocess.run(
        args=["python3", "python/examples/example.py"],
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
