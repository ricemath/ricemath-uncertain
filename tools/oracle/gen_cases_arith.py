"""Generate deterministic arithmetic inputs, never oracle answers."""
import json
import random
from pathlib import Path

VERSION = "1"
SEED = 20261129
ROOT = Path(__file__).resolve().parents[2]


class SeededInputs(random.Random):
    """Seeded Mersenne Twister for reproducible test inputs; it is not used for security."""


def op(name: str, *args: dict) -> dict:
    """Return an expression node that applies operation ``name`` to ``args``."""
    return {"op": name, "args": args}


def main() -> None:
    """Write tools/oracle/cases_arith.json from the fixed seed."""
    rng = SeededInputs(SEED)
    cases = []
    for index in range(2048):
        n = 2 + index % 2
        nominals = [rng.randint(8, 96) / 8 for _ in range(n)]
        # Dyadic Gram matrices give exact binary inputs and moderate conditioning.
        lower = [[(rng.randint(1, 8) / 16 if i == j else
                   rng.randint(-4, 4) / 16 if j < i and index % 3 else 0)
                  for j in range(n)] for i in range(n)]
        covariance = [[sum(a * b for a, b in zip(x, y, strict=True)) for y in lower]
                      for x in lower]
        a, b = {"input": 0}, {"input": 1}
        c = {"input": 2} if n == 3 else {"constant": 1.5}
        expressions = [op("add", a, b), op("sub", a, b), op("mul", a, b),
                       op("div", a, b), op("neg", a),
                       op("div", op("add", a, b), c),
                       op("mul", op("sub", a, c), op("add", b, c)),
                       op("add", op("div", c, a), op("neg", b)),
                       op("sub", a, a), op("div", a, a),
                       op("mul", op("neg", c), op("add", a, b)),
                       op("div", op("mul", a, b), op("add", c, a))]
        cases.append({"id": index, "nominals": nominals,
                      "covariance": covariance,
                      "expression": expressions[index % len(expressions)]})
    output = {"generator": "gen_cases_arith.py", "version": VERSION,
              "seed": SEED, "cases": cases}
    (ROOT / "tools/oracle/cases_arith.json").write_text(
        json.dumps(output, indent=2, allow_nan=False) + "\n")


if __name__ == "__main__":
    main()
