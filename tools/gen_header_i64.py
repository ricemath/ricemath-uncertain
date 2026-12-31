"""Generate the checked integer constructor declaration from its Rust C export."""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
HEADER = ROOT / "capi/include/ricemath_uncertain.h"
START = "/* BEGIN generated integer constructor: tools/gen_header_i64.py */"
END = "/* END generated integer constructor */"


def main() -> None:
    """Write the declaration and status without changing the handwritten header."""
    source = (ROOT / "capi/src/lib.rs").read_text()
    name = re.search(r'pub unsafe extern "C" fn (rm_uncertain_exact_i64)\(', source)
    if name is None:
        message = "missing exact_i64 export"
        raise ValueError(message)
    section = (
        f"{START}\n#define RM_UNCERTAIN_INEXACT_INTEGER 33\n"
        "/* Exact integer or status 33; failure leaves out unchanged. */\n"
        f"int32_t {name[1]}(int64_t value, rm_uncertain **out);\n{END}"
    )
    text = HEADER.read_text()
    if START in text:
        text = re.sub(
            re.escape(START) + r".*?" + re.escape(END), section, text, flags=re.DOTALL
        )
    else:
        index = text.index("int32_t rm_uncertain_exact(")
        text = text[:index] + section + "\n" + text[index:]
    if "--check" in sys.argv:
        if HEADER.read_text() != text:
            message = "integer header is stale: run tools/gen_header_i64.py"
            raise SystemExit(message)
    else:
        HEADER.write_text(text)


if __name__ == "__main__":
    main()
