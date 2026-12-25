"""Write python/pyo3/src/keep.rs from the C header; with --check, compare only.

The module file must export every C function, so the linker has to keep them.
The list comes from the header and is never written by hand.
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
HEADER = ROOT / "capi" / "include" / "ricemath_uncertain.h"
OUTPUT = ROOT / "python" / "pyo3" / "src" / "keep.rs"
DECLARATION = re.compile(r"^(?!\s*(?:typedef|#))[^()]*?\b(rm_uncertain_[a-z0-9_]+)\(")


def names(header_text: str) -> list[str]:
    """Return the sorted names of the functions that the header declares."""
    found = {m.group(1) for line in header_text.splitlines() if (m := DECLARATION.match(line))}
    return sorted(found)


def render(functions: list[str]) -> str:
    """Return the text of keep.rs for these function names."""
    lines = [
        "//! Keeps every exported C function in the module file (written by `tools/gen_keep.py`).",
        "use core::sync::atomic::AtomicPtr;",
        "",
        "/// Pointers to the exported C functions; the linker keeps what they name.",
        "#[used]",
        f"pub(crate) static KEEP: [AtomicPtr<()>; {len(functions)}] = [",
    ]
    lines += [
        f"    AtomicPtr::new(ricemath_uncertain_capi::{name} as *mut ())," for name in functions
    ]
    lines += ["];", ""]
    return "\n".join(lines)


def main(argv: list[str]) -> int:
    """Write keep.rs, or with --check fail when it differs from the header."""
    functions = names(HEADER.read_text())
    if not functions:
        sys.stderr.write(f"gen_keep: no function found in {HEADER}\n")
        return 1
    text = render(functions)
    if "--check" in argv:
        if not OUTPUT.is_file() or OUTPUT.read_text() != text:
            sys.stderr.write(f"gen_keep: {OUTPUT} is out of date; run tools/gen_keep.py\n")
            return 1
        return 0
    OUTPUT.write_text(text)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
