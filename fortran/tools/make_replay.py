"""Write the replay file of the Fortran tests from the repository's case files.

Usage: make_replay.py REPO_ROOT OUTPUT_FILE
Each line holds one single-function case: source, id, name, input index 1, input
index 2 (-1 if none), constant (0 if none), n, n nominals, n*n covariances,
expected nominal, expected standard deviation, relative tolerance. Cases with an
undefined derivative, and composed cases, are left out.
"""

import json
import sys
from pathlib import Path

MATH = ("cases_math.json", "math_o.jsonl")
ARITH = ("cases_arith.json", "arith_o.jsonl")


def rows_of(path: Path) -> tuple[dict, dict]:
    """Return the header and the rows by id of a result file."""
    lines = path.read_text().splitlines()
    return json.loads(lines[0]), {r["id"]: r for r in map(json.loads, lines[1:])}


def lines_for(root: Path, cases_name: str, rows_name: str) -> list[str]:
    """Return the replay lines of one case file."""
    cases = json.loads((root / "tools/oracle" / cases_name).read_text())["cases"]
    header, rows = rows_of(root / "tests/fixtures" / rows_name)
    out = []
    for case in cases:
        expr = case["expression"]
        row = rows[case["id"]]
        args = expr["args"]
        if case.get("composed") or row.get("o_outcome", "values") != "values":
            continue
        if not all("input" in a or "constant" in a for a in args):
            continue
        inputs = [a["input"] for a in args if "input" in a]
        consts = [a["constant"] for a in args if "constant" in a]
        tol = header.get("tolerance_rel_by_function", {}).get(
            case.get("function", ""), header["tolerance_rel"]
        )
        cov = [v for r in case["covariance"] for v in r]
        fields = [
            cases_name[6:10],
            case["id"],
            expr["op"],
            inputs[0] + 1,
            inputs[1] + 1 if len(inputs) > 1 else -1,
            repr(float(consts[0])) if consts else "0.0",
            len(case["nominals"]),
            *[repr(float(v)) for v in case["nominals"]],
            *[repr(float(v)) for v in cov],
            row["nominal"],
            row["std_dev"],
            repr(float(tol)),
        ]
        out.append(" ".join(str(f) for f in fields))
    return out


def main() -> None:
    """Write the replay file."""
    root, target = Path(sys.argv[1]), Path(sys.argv[2])
    lines = lines_for(root, *MATH) + lines_for(root, *ARITH)
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_text("\n".join(lines) + "\n")
    print(f"replay file: {len(lines)} cases")


if __name__ == "__main__":
    main()
