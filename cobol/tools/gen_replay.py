"""Write the flat case file that cobol/tests/replay.cob reads.

Usage: python3 -I cobol/tools/gen_replay.py core_results.jsonl out.txt

Inputs are tools/oracle/cases_arith.json, tools/oracle/cases_math.json and the
results of the Rust core (one JSON line per case, doubles as hexadecimal bits).
Every double is written as two unsigned 32-bit decimal halves "high low".
A NaN is written as 4294967295 4294967295 and means "any NaN".
"""

import json
import struct
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
CASE_FILES = ("cases_arith.json", "cases_math.json")
NAN_HALF = 4294967295
# Table sizes of cobol/tests/replay.cob.
MAX_INPUTS = 8
MAX_COVARIANCE = 64
MAX_PROGRAM = 64
MAX_STACK = 32


def halves_of_bits(bits: int) -> str:
    """Return "high low" for a 64-bit pattern."""
    return f"{bits >> 32} {bits & 0xFFFFFFFF}"


def halves(value: float) -> str:
    """Return "high low" for a double."""
    return halves_of_bits(struct.unpack(">Q", struct.pack(">d", float(value)))[0])


def halves_hex(text: str) -> str:
    """Return "high low" for a hexadecimal bit string, or for the token nan."""
    if text == "nan":
        return f"{NAN_HALF} {NAN_HALF}"
    return halves_of_bits(int(text, 16))


def flatten(node: dict, out: list[str]) -> int:
    """Append the postfix program of an expression node. Return the stack depth it needs."""
    if "input" in node:
        out.append(f"P I {node['input']}")
        return 1
    if "constant" in node:
        out.append(f"P C {halves(node['constant'])}")
        return 1
    op = node["op"]
    args = node["args"]
    if op == "powi":
        depth = flatten(args[0], out)
        out.append(f"P W {int(args[1]['constant'])}")
        return depth
    depths = []
    for position, arg in enumerate(args):
        depths.append(flatten(arg, out) + position)
    if op in ("log", "powf"):
        out.append("P L" if op == "log" else "P F")
    else:
        out.append(f"P O {op}")
    return max(depths)


def main() -> None:
    """Write the case file."""
    expected = {}
    for line in Path(sys.argv[1]).read_text().splitlines():
        record = json.loads(line)
        if "file" not in record or "matrix" not in record:
            continue
        expected[(record["file"], record["id"])] = record
    lines = []
    for name in CASE_FILES:
        data = json.loads((ROOT / "tools" / "oracle" / name).read_text())
        for case in data["cases"]:
            record = expected[(name, case["id"])]
            count = len(case["nominals"])
            program: list[str] = []
            depth = flatten(case["expression"], program)
            assert count <= MAX_INPUTS, name
            assert count * count <= MAX_COVARIANCE, name
            assert len(program) <= MAX_PROGRAM, name
            assert depth <= MAX_STACK, name
            assert len(record["matrix"]) == (count + 1) ** 2, name
            lines.append(f"CASE {case['id']} {count} {name.split('_')[1].split('.')[0]}")
            lines += [f"N {halves(value)}" for value in case["nominals"]]
            lines += [f"V {halves(value)}" for row in case["covariance"] for value in row]
            lines += program
            lines.append(f"E nom {halves_hex(record['nominal'])}")
            lines.append(f"E sd {halves_hex(record['std_dev'])}")
            lines += [f"M {halves_hex(value)}" for value in record["matrix"]]
            lines.append("END")
    Path(sys.argv[2]).write_text("\n".join(lines) + "\n")
    print(f"cobol replay file: {sum(1 for x in lines if x.startswith('CASE'))} cases")


main()
