"""Fail when the version of python/pyproject.toml differs from the root Cargo.toml.

Run from the repository root. `--self-test` checks the check on small inputs.
"""

import sys
import tomllib
from pathlib import Path


def check(cargo_text: str, pyproject_text: str) -> str | None:
    """Return an error message, or None when the two versions are equal."""
    crate = tomllib.loads(cargo_text).get("package", {}).get("version")
    python = tomllib.loads(pyproject_text).get("project", {}).get("version")
    if not crate:
        return "Cargo.toml: no [package] version"
    if python != crate:
        return f"python/pyproject.toml version {python!r} differs from Cargo.toml version {crate!r}"
    return None


def self_test() -> None:
    """Check that equal versions pass and that each kind of difference fails."""
    cargo = '[package]\nversion = "1.2.3"\n'
    cases = [
        (cargo, '[project]\nversion = "1.2.3"\n', True),
        (cargo, '[project]\nversion = "1.2.2"\n', False),
        (cargo, '[project]\nversion = "1.2.30"\n', False),
        (cargo, '[project]\ndynamic = ["version"]\n', False),
        ('[package]\nname = "x"\n', "[project]\n", False),
    ]
    for cargo_text, pyproject_text, passes in cases:
        if (check(cargo_text, pyproject_text) is None) != passes:
            message = f"self-test failed for {cargo_text!r} and {pyproject_text!r}"
            raise SystemExit(message)


def main() -> None:
    """Run the check, or the self-test with `--self-test`."""
    if sys.argv[1:] == ["--self-test"]:
        self_test()
        return
    error = check(
        Path("Cargo.toml").read_text(encoding="utf-8"),
        Path("python/pyproject.toml").read_text(encoding="utf-8"),
    )
    if error:
        raise SystemExit(error)


if __name__ == "__main__":
    main()
