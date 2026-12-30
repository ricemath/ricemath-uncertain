"""Print the state of the GIL before and after the import of the package, in a fresh process."""

import json
import sys


def compare(before: bool, after: bool, free_threaded: bool) -> list[str]:
    """Return the faults: the import must not change the lock, and a free-threaded build has none."""
    out = []
    if before != after:
        out.append(f"the import changed the GIL: {before} -> {after}")
    if free_threaded and (before or after):
        out.append("a free-threaded Python has the GIL on")
    return out


def main() -> None:
    """Read the GIL state, import the package, read it again, print both."""
    probe = getattr(sys, "_is_gil_enabled", lambda: True)
    before = bool(probe())
    import pyrmathuncertain  # noqa: F401, PLC0415 - the import is what the probe measures

    print(json.dumps({"before": before, "after": bool(probe())}))


if __name__ == "__main__":
    main()
