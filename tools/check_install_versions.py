"""Refuse a version number on a pip or npm install line of the user pages.

The install command always gets the newest release, so a number on the line
goes stale with each release. Run: python3 -I tools/check_install_versions.py
Self-test: python3 -I tools/check_install_versions.py --self-test
"""

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
FILES = ["README.md", "python/README.md", "wasm/js/README.md", "go/README.md", "perl/README.md"]
DIRS = ["docs", "notebooks"]
INSTALL = re.compile(r"\b(?:pip|npm)\s+install\b")
VERSION = re.compile(r"\b\d+\.\d+\.\d+\b")


def bad_lines(text: str) -> list[tuple[int, str]]:
    """Return (line number, line) of each install line that names a version."""
    return [
        (number, line)
        for number, line in enumerate(text.splitlines(), 1)
        if INSTALL.search(line) and VERSION.search(line)
    ]


def scanned_files(root: pathlib.Path) -> list[pathlib.Path]:
    """Return the user pages that the check reads."""
    files = [root / name for name in FILES]
    for name in DIRS:
        folder = root / name
        if folder.is_dir():
            files.extend(sorted(folder.rglob("*.md")))
    return [path for path in files if path.is_file()]


def self_test() -> None:
    """Check the rule on known good and bad lines."""
    assert bad_lines("pip install pyrmathuncertain==0.1.2\n") == [
        (1, "pip install pyrmathuncertain==0.1.2")
    ]
    assert bad_lines("run `npm install @ricemath/uncertain@0.1.1`") != []
    assert bad_lines("pip install pyrmathuncertain\n") == []
    assert bad_lines("The crate is version 0.1.2.\n") == []
    assert bad_lines("go get ricemath.com/uncertain@v0.1.2\n") == []
    print("check_install_versions: self-test OK")


def main() -> int:
    """Run the check, or its self-test with --self-test."""
    if "--self-test" in sys.argv:
        self_test()
        return 0
    failures = 0
    for path in scanned_files(ROOT):
        for number, line in bad_lines(path.read_text(encoding="utf-8")):
            failures += 1
            where = f"{path.relative_to(ROOT)}:{number}"
            print(f"{where}: install line names a version: {line.strip()}")
    if failures:
        print(f"check_install_versions: {failures} install line(s) name a version", file=sys.stderr)
        return 1
    print("check_install_versions: no pip or npm install line names a version")
    return 0


if __name__ == "__main__":
    sys.exit(main())
