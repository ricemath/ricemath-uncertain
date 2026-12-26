"""Check the PyPI page, its executable examples and its public API reference."""

import ast
import re
import runpy
import tomllib
from pathlib import Path

import pytest

PACKAGE = Path(__file__).resolve().parents[1]
ROOT = PACKAGE.parent
README = (PACKAGE / "README.md").read_text(encoding="utf-8")
BLOCK = re.compile(r"^```(\w*)\n(.*?)^```$", re.MULTILINE | re.DOTALL)
BLOCKS = BLOCK.findall(README)
EXAMPLES = [
    (index, code)
    for index, (language, code) in enumerate(BLOCKS)
    if language == "python"
]
SECTIONS = {
    name.strip("`"): body
    for name, body in re.findall(
        r"^### ([^\n]+)\n(.*?)(?=^##|\Z)", README, re.MULTILINE | re.DOTALL
    )
}
LABELS = (
    "In plain words",
    "Call",
    "Inputs",
    "Result",
    "Errors",
    "Example",
    "Method",
)


@pytest.mark.parametrize(("index", "code"), EXAMPLES)
def test_readme_example(
    index: int, code: str, tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    """Given each Python block, when it runs, then its output matches the next text block."""
    assert index + 1 < len(BLOCKS), "Python example needs a following output block"
    language, expected = BLOCKS[index + 1]
    assert language == "text", "Python example needs a text output block"
    example = tmp_path / "example.py"
    example.write_text(code, encoding="utf-8")
    runpy.run_path(str(example), run_name="__main__")
    assert capsys.readouterr().out == expected


def test_readme_sections() -> None:
    """Given the page, when read in order, then installation and first results precede the API."""
    headings = re.findall(r"^## (.+)$", README, re.MULTILINE)
    assert headings == [
        "Install",
        "Quick start",
        "Functions",
        "Errors",
        "Number types",
        "Accuracy",
        "Release notes",
        "Help",
    ]
    assert README.startswith("# pyrmathuncertain\n\n**Languages:**")
    quick = README.split("## Quick start\n", 1)[1].split("\n## Functions", 1)[0]
    assert len(re.findall(r"^```python$", quick, re.MULTILINE)) == 2
    assert "except InvalidStdDevError as error:" in quick
    assert len(EXAMPLES) >= len(SECTIONS)


def test_readme_public_functions() -> None:
    """Given the public stubs, when compared with the page, then each API has a full section."""
    tree = ast.parse(
        (PACKAGE / "pyrmathuncertain/__init__.pyi").read_text(encoding="utf-8")
    )
    names = {node.name for node in tree.body if isinstance(node, ast.FunctionDef)}
    names.add("Uncertain")
    for node in tree.body:
        if isinstance(node, ast.ClassDef) and node.name in {"Uncertain", "McResult"}:
            names.update(
                method.name
                for method in node.body
                if isinstance(method, ast.FunctionDef)
                and not method.name.startswith("_")
            )
    assert names <= SECTIONS.keys()
    for name in names:
        body = SECTIONS[name]
        for label in LABELS:
            assert f"**{label}:**" in body, (name, label)
        assert "| Name | Type | Unit | Meaning | Limits |" in body, name
        assert "```python\n" in body, name
        assert f"](#{name.lower()})" in README, name
    assert "`mean` | `float`" in SECTIONS["monte_carlo"]
    for field in ("std_dev", "low", "high", "samples"):
        assert f"`{field}` |" in SECTIONS["monte_carlo"]


def test_readme_shared_page_rules() -> None:
    """Given the marked page, when the page checker runs, then wording and footer agree."""
    checker = runpy.run_path(str(ROOT / "tools/check_pages.py"))
    functions = checker["root_functions"]((ROOT / "src/lib.rs").read_text())
    truth = checker["sections"]((ROOT / "docs/pages/functions.md").read_text())
    assert checker["check_page"]("python/README.md", README, functions, truth) == []
    assert README.rstrip().endswith(checker["FOOTER"])
    shared = (ROOT / "docs/pages/functions.md").read_text()
    for name, body in SECTIONS.items():
        if name in {
            "copy",
            "derivative",
            "format",
            "Arithmetic operators",
        } or name.startswith("0."):
            continue
        source = (
            "Uncertain::new"
            if name == "Uncertain"
            else "McResult::agrees_with"
            if name == "agrees_with"
            else name
            if name
            in {
                "erf",
                "erfc",
                "gamma",
                "covariance",
                "correlation",
                "covariance_matrix",
                "correlated_values",
                "monte_carlo",
                "ratio_interval",
                "ratio_interval_of",
            }
            else "Uncertain::" + name
        )
        original = shared.split("### " + source + "\n", 1)[1].split("\n### ", 1)[0]
        plain = re.search(r"^\*\*In plain words:\*\* (.+)$", original, re.MULTILINE)
        assert plain is not None
        assert "**In plain words:** " + plain[1] in body, name
    assert "### 0.1.2 (2026-12-14)" in README
    assert "### 0.1.1 (2026-12-11)" in README
    assert "CHANGELOG.md)" in README


def test_readme_metadata() -> None:
    """Given pyproject.toml, when read, then metadata describes the package and its links."""
    project = tomllib.loads((PACKAGE / "pyproject.toml").read_text(encoding="utf-8"))[
        "project"
    ]
    assert project["readme"] == "README.md"
    assert 0 < len(project["description"]) <= 120
    assert project["description"].endswith(".")
    assert {"measurement", "uncertainty", "correlation"} <= set(project["keywords"])
    base = "https://github.com/ricemath/ricemath-uncertain"
    assert (
        project["urls"].items()
        >= {
            "Homepage": base,
            "Documentation": base + "/blob/main/docs/python.md",
            "Repository": base,
            "Issues": base + "/issues",
            "Changelog": base + "/blob/main/CHANGELOG.md",
        }.items()
    )
    for version in ("3.11", "3.12", "3.13", "3.14"):
        assert f"Programming Language :: Python :: {version}" in project["classifiers"]
    assert not any(item.startswith("License ::") for item in project["classifiers"])


def test_readme_text() -> None:
    """Given page links, when checked, then each is absolute or resolves to a page heading."""
    inline = re.findall(r"\]\(\s*<?([^)\s>]*)", README)
    reference = re.findall(r"^ {0,3}\[[^\]]+\]:\s*<?([^\s>]+)", README, re.MULTILINE)
    html = re.findall(r"""(?:href|src)=["']([^"']*)""", README)
    links = inline + reference + html
    assert links
    headings = re.findall(r"^#{1,6} (.+)$", README, re.MULTILINE)
    anchors = {
        re.sub(r"[^\w -]", "", title.lower()).replace(" ", "-") for title in headings
    }
    for link in links:
        assert link.startswith(("https://", "#")), link
        if link.startswith("#"):
            assert link[1:] in anchors, link
    for text in ("factory-progress", "dev-0", "owner", "path/to/", "ctypes", "pyo3"):
        assert text not in README
