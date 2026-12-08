"""Route X: uncertainties arithmetic, independent of route O's evaluator."""
from __future__ import annotations

import argparse
import json
import operator
from datetime import date, datetime
from pathlib import Path
from typing import TYPE_CHECKING, cast

import uncertainties as unc

if TYPE_CHECKING:
    from collections.abc import Sequence

ROOT = Path(__file__).resolve().parents[2]
VERSION = "1"
BINARY = {"add": operator.add, "sub": operator.sub,
          "mul": operator.mul, "div": operator.truediv}


def evaluate(node: dict, inputs: Sequence[unc.UFloat]) -> unc.UFloat | float:
    """Evaluate one expression node with uncertainties arithmetic."""
    if "input" in node:
        return inputs[node["input"]]
    if "constant" in node:
        return node["constant"]
    left = evaluate(node["args"][0], inputs)
    if node["op"] == "neg":
        return -left
    right = evaluate(node["args"][1], inputs)
    if node["op"] in BINARY:
        return BINARY[node["op"]](left, right)
    raise ValueError(node["op"])


def main() -> None:
    """Write tests/fixtures/arith_x.jsonl from tools/oracle/cases_arith.json."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", default=datetime.now().astimezone().date().isoformat())
    args = parser.parse_args()
    date.fromisoformat(args.date)
    assert unc.__version__ == "3.2.4"
    cases = json.loads((ROOT / "tools/oracle/cases_arith.json").read_text())["cases"]
    header = {"generator": "gen_route_x.py", "version": VERSION,
              "backend": "uncertainties 3.2.4", "precision": "binary64",
              "date": args.date, "tolerance_rel": 1e-12}
    with (ROOT / "tests/fixtures/arith_x.jsonl").open("w") as stream:
        stream.write(json.dumps(header) + "\n")
        for case in cases:
            inputs = unc.correlated_values(case["nominals"], case["covariance"])
            result = cast("unc.UFloat", evaluate(case["expression"], inputs))
            # Correlated inputs use backend coordinates; a second evaluation exposes
            # partial derivatives with respect to the original independent inputs.
            independent = [unc.ufloat(x, 1) for x in case["nominals"]]
            partials = cast("unc.UFloat",
                            evaluate(case["expression"], independent)).derivatives
            row = {"id": case["id"], "nominal": str(result.nominal_value),
                   "std_dev": str(result.std_dev),
                   "derivatives": [str(partials.get(x, 0.0)) for x in independent]}
            stream.write(json.dumps(row, allow_nan=False) + "\n")


if __name__ == "__main__":
    main()
