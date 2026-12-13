"""The PyPI readme: its example runs, and its text and metadata are fit for PyPI."""

import re
import runpy
import tomllib
from pathlib import Path

import pytest

PACKAGE = Path(__file__).resolve().parents[1]
README = (PACKAGE / "README.md").read_text(encoding="utf-8")
BLOCK = re.compile(r"^```(\w*)\n(.*?)^```$", re.MULTILINE | re.DOTALL)


def test_readme_examples(tmp_path: Path, capsys: pytest.CaptureFixture[str]) -> None:
    """Given each Python block, it prints the text block that follows it."""
    blocks = BLOCK.findall(README)
    examples = [index for index, (language, _) in enumerate(blocks) if language == "python"]
    assert len(examples) > 45
    for index in examples:
        assert blocks[index + 1][0] == "text"
        example = tmp_path / f"example{index}.py"
        example.write_text(blocks[index][1], encoding="utf-8")
        runpy.run_path(str(example))
        assert capsys.readouterr().out == blocks[index + 1][1]


def test_readme_section_order() -> None:
    """Given the readme, its main sections come in the planned order."""
    titles = re.findall(r"^## (.+)$", README, re.MULTILINE)
    order = ["Install", "Quick start", "Functions", "Errors", "Number types", "Accuracy"]
    order += ["Release notes", "Help"]
    assert titles == order


def test_readme_metadata() -> None:
    """Given pyproject.toml, it names the readme file and the project links."""
    project = tomllib.loads((PACKAGE / "pyproject.toml").read_text(encoding="utf-8"))["project"]
    assert project["readme"] == "README.md"
    assert len(project["description"]) <= 120
    assert {"Homepage", "Documentation", "Repository", "Issues"} <= project["urls"].keys()


def test_readme_text() -> None:
    """Given the readme, links are absolute and no repository work text occurs."""
    inline = re.findall(r"\]\(\s*<?([^)\s>]*)", README)
    reference = re.findall(r"^ {0,3}\[[^\]]+\]:\s*<?([^\s>]+)", README, re.MULTILINE)
    html = re.findall(r"""(?:href|src)=["']([^"']*)""", README)
    links = inline + reference + html
    assert links
    assert [link for link in links if not link.startswith(("https://", "#"))] == []
    for text in ("factory-progress", "dev-0", "owner", "path/to/"):
        assert text not in README
