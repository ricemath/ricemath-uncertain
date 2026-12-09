"""Fail when a workflow pins a known-bad action commit or a malformed sha.

Run from the repository root. `--self-test` checks the check on small inputs.
No network: the check only reads the workflow files.
"""

import re
import sys
from pathlib import Path

BAD_PYPI_PIN = "aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b"
USES = re.compile(r"^\s*(?:-\s+)?uses:\s*([^\s#]+@[^\s#]+)")
SHA = re.compile(r"^[0-9a-f]{40}$")


def check(path: str, text: str) -> list[str]:
    """Return one error per bad line, naming the file and line number."""
    errors = []
    for number, line in enumerate(text.splitlines(), start=1):
        if BAD_PYPI_PIN in line:
            message = "pypa/gh-action-pypi-publish pinned to a commit that does not exist"
            errors.append(f"{path}:{number}: {message}")
            continue
        match = USES.match(line)
        if not match:
            continue
        ref = match.group(1)
        if ref.startswith(("./", "docker://")):
            continue
        sha = ref.rsplit("@", 1)[1]
        if not SHA.match(sha):
            message = f"uses {ref!r} is not a 40-character lowercase commit sha"
            errors.append(f"{path}:{number}: {message}")
    return errors


def self_test() -> None:
    """Check that the bad pin, a short sha and a correct file behave as expected."""
    pin = "pypa/gh-action-pypi-publish@7245906fb61fa33a13554f9d5fb856fe61758086"
    good = f"      - uses: {pin} # v1.14.3\n"
    bad_pin = f"        uses: pypa/gh-action-pypi-publish@{BAD_PYPI_PIN} # v1.14.3\n"
    short = "      - uses: actions/checkout@3d3c42e5 # v7\n"
    cases = [
        (good, True),
        (bad_pin, False),
        (short, False),
    ]
    for text, passes in cases:
        if (check("test.yml", text) == []) != passes:
            failure = f"self-test failed for {text!r}"
            sys.exit(failure)


def main() -> None:
    """Run the check on every workflow file, or the self-test with `--self-test`."""
    if sys.argv[1:] == ["--self-test"]:
        self_test()
        return
    errors = []
    for path in sorted(Path(".github/workflows").glob("*.yml")):
        errors += check(str(path), path.read_text(encoding="utf-8"))
    if errors:
        sys.exit("\n".join(errors))


if __name__ == "__main__":
    main()
