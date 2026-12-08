# Copyright (c) 2026 Kevin J. Rice
"""Check the three PyPI page documents, their links and the project URLs of the package."""

import re
import runpy
import tomllib
from pathlib import Path
from unittest import TestCase

import pytest

ROOT = Path(__file__).resolve().parents[2]
BASE = "https://github.com/ricemath/ricemath-uncertain/blob/main/"
DOCS = ("docs/python-install.md", "docs/python-wheels.md", "docs/python-notes.md")
RUN_DOCS = ("docs/python-install.md", "docs/python-notes.md")
URL_KEYS = {
    "Install": BASE + "docs/python-install.md",
    "Wheels": BASE + "docs/python-wheels.md",
    "Python notes": BASE + "docs/python-notes.md",
}
FORBIDDEN = ("factory-progress", "dev-0", "owner", "path/to/")
BLOCK = re.compile(r"^```python\n(.*?)^```\n", re.DOTALL | re.MULTILINE)
LINK = re.compile(r"\]\(([^)]*)\)")
verify = TestCase().assertTrue


def text_of(name: str) -> str:
    """Return the text of a repository file."""
    return (ROOT / name).read_text(encoding="utf-8")


@pytest.mark.parametrize("name", DOCS)
def test_document_exists_and_starts_with_a_title(name: str) -> None:
    """Given a page document, when read, then the file exists and starts with a title line."""
    verify((ROOT / name).is_file(), f"missing file: {name}")
    verify(text_of(name).startswith("# "), f"{name} does not start with '# '")


@pytest.mark.parametrize("name", DOCS)
def test_relative_links_point_to_files(name: str) -> None:
    """Given a page document, when its relative links are read, then each target file exists."""
    for link in LINK.findall(text_of(name)):
        if link.startswith(("https://", "http://", "#")):
            continue
        target = (ROOT / name).parent / link.split("#", 1)[0]
        verify(target.exists(), f"{name}: broken link {link}")


@pytest.mark.parametrize("name", DOCS)
def test_no_work_text(name: str) -> None:
    """Given a page document, when read, then no text about the repository work occurs."""
    text = text_of(name)
    for word in FORBIDDEN:
        verify(word not in text, f"forbidden text in {name}: {word}")


def test_pyproject_has_the_page_urls() -> None:
    """Given pyproject.toml, when read, then [project.urls] has the page URLs as https URLs."""
    urls = tomllib.loads(text_of("python/pyproject.toml"))["project"]["urls"]
    for key, expected in URL_KEYS.items():
        verify(urls.get(key) == expected, f"url {key}: {urls.get(key)!r}")
    for key in ("Homepage", "Documentation", "Repository", "Issues"):
        verify(urls.get(key, "").startswith("https://"), f"no url: {key}")
    if (ROOT / "CHANGELOG.md").is_file():
        verify(urls.get("Changelog") == BASE + "CHANGELOG.md", "no Changelog url")


def test_readme_links_the_documents() -> None:
    """Given the package readme, when read, then it links the three documents."""
    links = LINK.findall(text_of("python/README.md"))
    for name in DOCS:
        verify(BASE + name in links, f"the readme has no link to {name}")


def python_blocks(name: str) -> list[str]:
    """Return the python code blocks of a document that the test runs."""
    blocks = BLOCK.findall(text_of(name))
    return [block for block in blocks if not block.startswith("# not run")]


@pytest.mark.parametrize("name", RUN_DOCS)
def test_python_blocks_run(name: str, tmp_path: Path) -> None:
    """Given the python blocks of a document, when each one runs, then it ends without an error."""
    blocks = python_blocks(name)
    verify(blocks, f"{name} has no python block")
    for index, block in enumerate(blocks):
        script = tmp_path / f"block{index}.py"
        script.write_text(block, encoding="utf-8")
        runpy.run_path(str(script), run_name="__main__")
