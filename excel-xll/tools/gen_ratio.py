"""Write the case file that the XLL harness replays for the ratio interval.

Usage: python3 -I excel-xll/tools/gen_ratio.py out.txt

Input is tests/fixtures/ratio.json. The first line is the f64 tolerance. Each case is one line:
kind a u_a b u_b correlation k low high. Each double is its 16 hexadecimal digits of IEEE bits; a
limit that does not exist is the bits of a NaN (7ff8000000000000).
"""

import json
import struct
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
KINDS = {"Bounded": 0, "Outside": 1, "AtMost": 2, "AtLeast": 3, "Unlimited": 4}


def hexed(text: str | None) -> str:
    """Return the bits of a double as 16 hexadecimal digits; None is a NaN."""
    value = float("nan") if text is None else float(text)
    return f"{struct.unpack('>Q', struct.pack('>d', value))[0]:016x}"


def main() -> None:
    """Write the case file."""
    data = json.loads((ROOT / "tests/fixtures/ratio.json").read_text())
    lines = [hexed(str(data["header"]["tolerance_rel_f64"]))]
    for case in data["cases"]:
        low, high = {
            "Bounded": (case.get("lower"), case.get("upper")),
            "Outside": (case.get("at_most"), case.get("at_least")),
            "AtMost": (None, case.get("x")),
            "AtLeast": (case.get("x"), None),
        }.get(case["kind"], (None, None))
        fields = [str(KINDS[case["kind"]])]
        fields += [hexed(case[k]) for k in ("a", "u_a", "b", "u_b", "correlation", "k")]
        lines.append(" ".join([*fields, hexed(low), hexed(high)]))
    Path(sys.argv[1]).write_text("\n".join(lines) + "\n")
    print(f"xll ratio file: {len(data['cases'])} cases")


main()
