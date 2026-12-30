"""Print the state of the GIL before and after the import of the package, in a fresh process."""

import importlib
import json
import sys


def compare(state: tuple[bool, bool], build: str) -> list[str]:
    """Return the faults of a (before, after) pair; build is "free" or "locked"."""
    out = []
    if state[0] != state[1]:
        out.append(f"the import changed the GIL: {state[0]} -> {state[1]}")
    if build == "free" and any(state):
        out.append("a free-threaded Python has the GIL on")
    return out


def main() -> None:
    """Read the GIL state, import the package, read it again, print both."""
    probe = getattr(sys, "_is_gil_enabled", lambda: True)
    before = bool(probe())
    importlib.import_module("pyrmathuncertain")  # the import is what the probe measures

    print(json.dumps({"before": before, "after": bool(probe())}))


if __name__ == "__main__":
    main()
