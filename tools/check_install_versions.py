"""Check install-line versions and reject stale registry-availability claims.

The install command always gets the newest release, so a number on the line
goes stale with each release. Run: python3 -I tools/check_install_versions.py
Self-test: python3 -I tools/check_install_versions.py --self-test
"""

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
FILES = [
    "README.md",
    "ada/README.md",
    "csharp/README.md",
    "java/README.md",
    "kotlin/README.md",
    "perl/README.md",
    "python/README.md",
    "vb/README.md",
    "wasm/js/README.md",
    "go/README.md",
]
DIRS = ["docs", "notebooks"]
INSTALL = re.compile(r"\b(?:pip|npm)\s+install\b")
VERSION = re.compile(r"\b\d+\.\d+\.\d+\b")
REGISTRY_ABSENCE = re.compile(
    r"\bnot\s+(?:yet\s+)?(?:on|in)\s+(?:NuGet|Maven\s+Central|npm|CPAN|PyPI|crates\.io)\b",
    re.IGNORECASE,
)


def bad_lines(text: str) -> list[tuple[int, str]]:
    """Return (line number, line) of each install line that names a version."""
    return [
        (number, line)
        for number, line in enumerate(text.splitlines(), 1)
        if INSTALL.search(line) and VERSION.search(line)
    ]


def registry_faults(name: str, text: str) -> list[str]:
    """Return page-qualified stale registry-availability claims."""
    faults: list[str] = []
    for number, line in enumerate(text.splitlines(), 1):
        if REGISTRY_ABSENCE.search(line):
            # These two rows intentionally describe platforms with no ready wheel.
            if (
                name == "python/README.md"
                and "not on PyPI yet" in line
                and line.lstrip().startswith("|")
            ):
                continue
            faults.append(f"{name}:{number}: registry availability claim: {line.strip()}")
    return faults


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
    assert bad_lines("run `npm install @ricemath/uncertain@0.1.1`")
    assert not bad_lines("pip install pyrmathuncertain\n")
    assert not bad_lines("The crate is version 0.1.2.\n")
    assert not bad_lines("go get ricemath.com/uncertain@v0.1.2\n")
    assert registry_faults("csharp/README.md", "The package is not on NuGet yet.\n") == [
        "csharp/README.md:1: registry availability claim: The package is not on NuGet yet."
    ]
    assert not registry_faults("python/README.md", "| source package | not on PyPI yet |\n")
    assert not registry_faults("README.md", "Install with `npm install @ricemath/uncertain`.\n")
    print("check_install_versions: self-test OK")


def main() -> int:
    """Run the check, or its self-test with --self-test."""
    if "--self-test" in sys.argv:
        self_test()
        return 0
    failures = 0
    for path in scanned_files(ROOT):
        relative = path.relative_to(ROOT).as_posix()
        for fault in registry_faults(relative, path.read_text(encoding="utf-8")):
            failures += 1
            print(fault)
        for number, line in bad_lines(path.read_text(encoding="utf-8")):
            failures += 1
            where = f"{path.relative_to(ROOT)}:{number}"
            print(f"{where}: install line names a version: {line.strip()}")
    if failures:
        print(
            f"check_install_versions: {failures} install or registry wording issue(s)",
            file=sys.stderr,
        )
        return 1
    print("check_install_versions: install lines and registry wording are valid")
    return 0


if __name__ == "__main__":
    sys.exit(main())
