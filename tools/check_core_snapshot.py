"""Check the vendored number core against its SNAPSHOT file (standard library only).

Usage: check_core_snapshot.py [folder] | --self-test
"""

import hashlib
import re
import shutil
import sys
from pathlib import Path

DEFAULT = "vendor/generated/ricemath-core"


def _read_snapshot(root: Path, snapshot: Path) -> tuple[list[str], set[str], str | None]:
    """Check each file line of SNAPSHOT; return problems, listed names and the version."""
    problems: list[str] = []
    listed: set[str] = set()
    version = None
    for line in snapshot.read_text().splitlines():
        parts = line.split(" ")
        if parts[0] == "file" and len(parts) >= 3:
            digest, rel = parts[1], " ".join(parts[2:])
            listed.add(rel)
            path = root / rel
            if path.is_symlink() or not path.is_file():
                problems.append(f"missing or linked file: {rel}")
            elif hashlib.sha256(path.read_bytes()).hexdigest() != digest:
                problems.append(f"changed file: {rel}")
        elif parts[0] == "version" and len(parts) == 2:
            version = parts[1]
    return problems, listed, version


def _check_version(root: Path, version: str | None) -> list[str]:
    """Compare the version line with Cargo.toml."""
    if version is None:
        return ["no version line"]
    manifest = root / "Cargo.toml"
    text = manifest.read_text() if manifest.is_file() else ""
    found = re.search(r'^version\s*=\s*"([^"]+)"', text, re.MULTILINE)
    if not found or found.group(1) != version:
        return ["version line differs from Cargo.toml"]
    return []


def check(folder: str | Path) -> list[str]:
    """Return a list of problems; an empty list means the folder matches SNAPSHOT."""
    root = Path(folder)
    snapshot = root / "SNAPSHOT"
    if snapshot.is_symlink() or not snapshot.is_file():
        return ["SNAPSHOT is missing or a link"]
    problems, listed, version = _read_snapshot(root, snapshot)
    problems += _check_version(root, version)
    for path in sorted(root.rglob("*")):
        rel = path.relative_to(root).as_posix()
        if path.is_symlink():
            problems.append(f"linked file: {rel}")
        elif path.is_file() and rel != "SNAPSHOT" and rel not in listed:
            problems.append(f"extra file: {rel}")
    return problems


def self_test() -> list[str]:
    """Copy the folder under target/, change the copies, and expect each check to fail."""
    scratch = Path("target/check_core_snapshot_selftest")
    shutil.rmtree(scratch, ignore_errors=True)
    scratch.mkdir(parents=True)
    failures = []

    def fresh(name: str) -> Path:
        copy = scratch / name
        shutil.copytree(DEFAULT, copy)
        return copy

    if check(fresh("clean")):
        failures.append("clean copy was refused")
    changed = fresh("changed")
    with (changed / "README.md").open("a") as handle:
        handle.write("x")
    missing = fresh("missing")
    (missing / "NOTICE").unlink()
    extra = fresh("extra")
    (extra / "extra.txt").write_text("x")
    linked = fresh("linked")
    (linked / "NOTICE").unlink()
    (linked / "NOTICE").symlink_to("README.md")
    version = fresh("version")
    snap = version / "SNAPSHOT"
    snap.write_text(re.sub(r"^version .*$", "version 9.9.9", snap.read_text(), flags=re.MULTILINE))
    failures.extend(
        f"{name} copy was accepted"
        for name in ("changed", "missing", "extra", "linked", "version")
        if not check(scratch / name)
    )
    shutil.rmtree(scratch, ignore_errors=True)
    return failures


def main(argv: list[str]) -> int:
    """Run the check or the self-test; return the exit code."""
    if argv[1:] == ["--self-test"]:
        problems = self_test()
    else:
        problems = check(argv[1] if len(argv) > 1 else DEFAULT)
    for problem in problems:
        print(f"check_core_snapshot: {problem}", file=sys.stderr)
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
