"""Run notebooks/first_steps.ipynb in plain Python and compare each stored output.

Numbers in the stored text must agree with the fresh run to a relative 1e-12.
Other text must match exactly. A failure names the cell. Jupyter is not needed.
The package is the one of the gate: python/ and target/release/libricemath_uncertain_capi.so.
"""

import json
import math
import pathlib
import re
import sys
from typing import Any

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import gen_notebook

NOTEBOOK = gen_notebook.TARGET
REL_TOL = 1e-12
NUMBER = re.compile(r"[-+]?(?:\d+\.\d*|\.\d+|\d+)(?:[eE][-+]?\d+)?")

# Values that the guide pages state, or that follow from the guide's formulas.
# Each entry: (name in the notebook namespace, expected value, where it comes from).
EXPECTED = [
    ("A.nominal", 30.0, "guide propagate-measurement-uncertainty: area assert"),
    ("A.std_dev", 2.5, "sqrt((3.0*0.5)**2 + (10.0*0.2)**2) = 2.5, first-order GUM"),
    ("self_sd", 0.0, "guide propagate-measurement-uncertainty: (length - length) std dev"),
    ("cov", 0.5, "guide compute-covariance: covariance assert"),
    ("corr", 0.5, "cov / (1.0 * 1.0), unit standard deviations of the matrix"),
    ("r.samples", 200000, "guide check-uncertainty-with-monte-carlo: 200,000 samples"),
    ("room.nominal", 12.0, "4.00 m * 3.00 m, first-order GUM"),
]


def stored_text(cell: dict[str, Any]) -> str:
    """Return the text that the stored outputs show for one code cell."""
    parts = []
    for output in cell.get("outputs", []):
        if output["output_type"] == "stream":
            parts.append("".join(output["text"]))
        elif output["output_type"] == "execute_result":
            parts.append("".join(output["data"]["text/plain"]) + "\n")
    return "".join(parts)


def same_number(a: float, b: float) -> bool:
    """Return True when two numbers agree to REL_TOL relative (or are equal)."""
    if a == b:
        return True
    return abs(a - b) <= REL_TOL * max(abs(a), abs(b))


def texts_agree(stored: str, fresh: str) -> str | None:
    """Return None when the texts agree, else a short reason."""
    if stored == fresh:
        return None
    s_parts = NUMBER.split(stored)
    f_parts = NUMBER.split(fresh)
    s_nums = NUMBER.findall(stored)
    f_nums = NUMBER.findall(fresh)
    if s_parts != f_parts or len(s_nums) != len(f_nums):
        return f"text differs: stored {stored!r}, fresh {fresh!r}"
    for s_num, f_num in zip(s_nums, f_nums, strict=True):
        if not same_number(float(s_num), float(f_num)):
            return f"number differs: stored {s_num}, fresh {f_num}"
    return None


def lookup(namespace: dict[str, Any], dotted: str) -> object:
    """Return the value of a dotted name such as 'r.samples' in the notebook namespace."""
    head, *rest = dotted.split(".")
    value: object = namespace[head]
    for part in rest:
        value = value[part] if isinstance(value, dict) else getattr(value, part)
    return value


def to_float(value: object) -> float:
    """Return a stored value as a float, or NaN when it is not a number."""
    if isinstance(value, bool):
        return math.nan
    if isinstance(value, (int, float)):
        return float(value)
    if isinstance(value, str):
        try:
            return float(value)
        except ValueError:
            return math.nan
    return math.nan


def main() -> int:
    """Run the notebook and compare its stored outputs and the checked values."""
    gen_notebook.prepare_package()
    notebook = json.loads(NOTEBOOK.read_text(encoding="utf-8"))
    namespace = {"__name__": "__main__"}
    failures = []
    for number, cell in enumerate(notebook["cells"], start=1):
        if cell["cell_type"] != "code":
            continue
        source = "".join(cell["source"])
        printed, final = gen_notebook.run_code(source, namespace)
        fresh = printed + ("" if final is None else final + "\n")
        reason = texts_agree(stored_text(cell), fresh)
        if reason is not None:
            failures.append(f"cell {number} ({cell['id']}): {reason}")
    for name, expected, origin in EXPECTED:
        value = lookup(namespace, name)
        as_float = to_float(value)
        if isinstance(expected, int):
            ok = value == expected
        else:
            ok = same_number(as_float, expected) or value == expected == 0.0
        if not ok:
            failures.append(f"{name} = {value!r}, expected {expected!r} ({origin})")
        elif not isinstance(expected, int) and not math.isfinite(as_float):
            failures.append(f"{name} is not finite")
    if failures:
        print("\n".join(failures), file=sys.stderr)
        return 1
    print(f"notebook outputs agree: {len(EXPECTED)} checked values")
    return 0


if __name__ == "__main__":
    sys.exit(main())
