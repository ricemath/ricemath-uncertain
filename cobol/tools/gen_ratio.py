"""Write the flat case file that cobol/tests/ratio.cob reads.

Usage: python3 -I cobol/tools/gen_ratio.py out.txt

Input is tests/fixtures/ratio.json. Every double is written as two unsigned 32-bit decimal
halves "high low". A limit that does not exist is written "N 0 0"; a limit that exists is
"Y high low". The first line "T high low" holds the f64 tolerance of the fixture header.
"""

import json
import struct
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
KINDS = {"Bounded": 0, "Outside": 1, "AtMost": 2, "AtLeast": 3, "Unlimited": 4}


def halves(value: float) -> str:
    """Return "high low" for a double."""
    bits = struct.unpack(">Q", struct.pack(">d", float(value)))[0]
    return f"{bits >> 32} {bits & 0xFFFFFFFF}"


def limit(text: str | None) -> str:
    """Return the limit field: absent, or present with its halves."""
    return "N 0 0" if text is None else f"Y {halves(float(text))}"


def main() -> None:
    """Write the case file."""
    data = json.loads((ROOT / "tests/fixtures/ratio.json").read_text())
    lines = [f"T {halves(data['header']['tolerance_rel_f64'])}"]
    for case in data["cases"]:
        kind = case["kind"]
        low, high = {
            "Bounded": (case.get("lower"), case.get("upper")),
            "Outside": (case.get("at_most"), case.get("at_least")),
            "AtMost": (None, case.get("x")),
            "AtLeast": (case.get("x"), None),
        }.get(kind, (None, None))
        lines.append(f"CASE {KINDS[kind]}")
        lines += [f"N {halves(float(case[key]))}"
                  for key in ("a", "u_a", "b", "u_b", "correlation", "k")]
        lines += [f"L {limit(low)}", f"H {limit(high)}", "END"]
    Path(sys.argv[1]).write_text("\n".join(lines) + "\n")
    print(f"cobol ratio file: {len(data['cases'])} cases")


main()
