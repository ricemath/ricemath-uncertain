"""Check that each wheel in FOLDER holds the licence files in its *.dist-info/licenses/ folder.

Each of LICENSE-MIT, LICENSE-APACHE and NOTICE in the repository root must be present in the
wheel and equal to the root file. Line ends are made the same first (Windows can change them).
Standard library only. Exit 1 at the first wheel that lacks a file or differs from the root.

Usage: python3 -I tools/python/check_wheel_licences.py FOLDER
"""

import pathlib
import re
import sys
import zipfile

ROOT = pathlib.Path(__file__).resolve().parents[2]
NAMES = ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE")
LICENCE_ENTRY = re.compile(r"^[^/]+\.dist-info/licenses/([^/]+)$")


def normal(data: bytes) -> bytes:
    """Return the bytes with every CRLF or CR line end written as LF."""
    return data.replace(b"\r\n", b"\n").replace(b"\r", b"\n")


def check_wheel(wheel: pathlib.Path) -> list[str]:
    """Return the problems of one wheel; an empty list means it holds every licence file."""
    problems = []
    with zipfile.ZipFile(wheel) as archive:
        held = {}
        for entry in archive.namelist():
            match = LICENCE_ENTRY.match(entry)
            if match:
                held[match.group(1)] = entry
        for name in NAMES:
            entry = held.get(name)
            if entry is None:
                problems.append(f"{wheel.name}: no *.dist-info/licenses/{name}")
                continue
            if normal(archive.read(entry)) != normal((ROOT / name).read_bytes()):
                problems.append(f"{wheel.name}: {entry} differs from the root {name}")
    return problems


def main(argv: list[str]) -> int:
    """Check every wheel in the folder argv[1]; return 0 when all hold the licence files."""
    if len(argv) != 2:
        print("usage: check_wheel_licences.py FOLDER", file=sys.stderr)
        return 2
    folder = pathlib.Path(argv[1])
    wheels = sorted(folder.glob("*.whl"))
    if not wheels:
        print(f"check_wheel_licences: no .whl file in {folder}", file=sys.stderr)
        return 1
    problems = [problem for wheel in wheels for problem in check_wheel(wheel)]
    for problem in problems:
        print(f"check_wheel_licences: {problem}", file=sys.stderr)
    if problems:
        return 1
    print(f"check_wheel_licences: {len(wheels)} wheel(s) hold the licence files")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
