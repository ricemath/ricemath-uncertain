"""Seeded math domains and correlated compositions; no oracle answers."""
import json
import random
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SEED = 20261129
FUNCTIONS = [
    "exp", "exp2", "exp_m1", "ln", "ln_1p", "log10", "log2", "log", "sqrt", "cbrt", "powi",
    "powf", "pow", "sin", "cos", "tan", "asin", "acos", "atan", "atan2", "sinh", "cosh", "tanh",
    "asinh", "acosh", "atanh", "hypot", "abs", "erf", "erfc", "gamma",
]
# Explicit probes supplement seeded interior samples, including binary64 neighbours.
EDGES = {
    "exp": [-700, -100, -1e-12, 0, 1e-12, 100, 700],
    "exp2": [-1000, -100, -1e-12, 0, 1e-12, 100, 1000],
    "exp_m1": [-700, -1e-12, 0, 1e-12, 100, 700],
    "ln": [1e-300, 1e-12, 0.9999999999999999, 1, 1.0000000000000002, 1e300],
    "ln_1p": [-0.9999999999999999, -1e-12, 0, 1e-12, 1e100],
    "log10": [1e-300, 1e-12, 1, 10, 1e300],
    "log2": [1e-300, 1e-12, 1, 2, 1e300],
    "log": [1e-200, 1e-12, 1, 2, 1e200],
    "sqrt": [1e-300, 1e-12, 1, 1e300],
    "cbrt": [-1e300, -1e-12, 1e-300, 1e-12, 1e300],
    "powi": [-100, -1e-12, 0, 1e-12, 100],
    "powf": [1e-100, 1e-12, 1, 1e100],
    "pow": [1e-100, 1e-12, 1, 1e100],
    "sin": [-1e12, -3.141592653589793, -1e-12, 0, 1e-12, 3.141592653589793, 1e12],
    "cos": [-1e12, -1.5707963267948966, 0, 1.5707963267948966, 1e12],
    "tan": [-1.5707963267948963, -1e-12, 0, 1e-12, 1.5707963267948963],
    "asin": [-0.9999999999999999, -1e-12, 0, 1e-12, 0.9999999999999999],
    "acos": [-0.9999999999999999, -1e-12, 0, 1e-12, 0.9999999999999999],
    "atan": [-1e150, -1e-12, 0, 1e-12, 1e150],
    "atan2": [-100, -1e-12, 0, 1e-12, 100],
    "sinh": [-700, -1e-12, 0, 1e-12, 700],
    "cosh": [-700, -1e-12, 0, 1e-12, 700],
    "tanh": [-100, -1e-12, 0, 1e-12, 100],
    "asinh": [-1e150, -1e-12, 0, 1e-12, 1e150],
    "acosh": [1.0000000000000002, 2, 1e150],
    "atanh": [-0.9999999999999999, -1e-12, 0, 1e-12, 0.9999999999999999],
    "hypot": [-1e150, -1e-150, 0, 1e-150, 1e150],
    "abs": [-1e150, -1e-150, 1e-150, 1e150],
    "erf": [-26, -6, -1e-12, 0, 1e-12, 6, 26],
    "erfc": [-26, -6, -1e-12, 0, 1e-12, 6, 26],
    "gamma": [-10.00000001, -9.99999999, -0.00000001, 0.00000001, 0.5, 1, 2, 100, 170],
}
ENDPOINTS = {"sqrt": [0], "abs": [0], "asin": [-1, 1], "acos": [-1, 1],
             "ln": [0], "ln_1p": [-1], "acosh": [1], "atanh": [-1, 1],
             "cbrt": [0], "hypot": [0], "atan2": [0]}


class SeededInputs(random.Random):
    """Seeded Mersenne Twister for reproducible test inputs; it is not used for security."""


def sample(rng: random.Random, function: str) -> float:
    """Draw one seeded interior sample from the domain of ``function``."""
    if function in ("asin", "acos", "atanh"):
        return rng.uniform(-0.99, 0.99)
    if function == "acosh":
        return rng.uniform(1.01, 16)
    if function in ("ln", "log10", "log2", "log", "sqrt", "powf", "pow", "gamma"):
        return rng.uniform(0.125, 16)
    if function == "ln_1p":
        return rng.uniform(-0.99, 16)
    if function == "tan":
        return rng.uniform(-1.4, 1.4)
    return rng.uniform(-16, 16)


def first_input(rng: random.Random, function: str, index: int) -> float:
    """Return the first nominal: an endpoint, an explicit probe or a seeded sample."""
    if index >= 80:
        return ENDPOINTS[function][index - 80]
    if index < len(EDGES[function]):
        return EDGES[function][index]
    return sample(rng, function)


def second_input(function: str, index: int, value: float) -> float:
    """Return the second nominal (a constant argument or the second input)."""
    second = 0.0 if index >= 80 else ([-2.0, -0.5, 0.5, 2.0][index % 4])
    if function in ("pow", "powf"):
        second = [0.5, 1.5, -0.5, 2.5][index % 4]
    if function == "powi":
        second = ([2, 3, 4, 5][index % 4] if value == 0 else [-3, -2, 0, 3][index % 4])
    if function == "log":
        second = [0.5, 2.0, 10.0, 1.0000000000000002][index % 4]
    return second


def main() -> None:
    """Write tools/oracle/cases_math.json from the fixed seed."""
    rng = SeededInputs(SEED)
    cases = []
    for function in FUNCTIONS:
        for index in range(80 + len(ENDPOINTS.get(function, []))):
            endpoint = index >= 80
            value = first_input(rng, function, index)
            second = second_input(function, index, value)
            a: dict[str, object] = {"input": 0}
            b: dict[str, object] = {"input": 1}
            args: list[dict[str, object]] = [a]
            if function in ("atan2", "hypot", "pow"):
                args.append(b)
            elif function in ("log", "powi", "powf"):
                args.append({"constant": second})
            expression = {"op": function, "args": args}
            composed = 64 <= index < 80
            if composed:
                # Every operation contains repeated/correlated inputs; function input
                # remains in its domain because arithmetic wraps the function result.
                expression = {"op": ["add", "sub", "mul", "div"][index % 4],
                              "args": [expression, {"op": "add", "args": [a, {"constant": 32.0}]}]}
            # Dyadic Gram forms, as in the arithmetic list; both signs and independence.
            off = [0.0, 0.125, -0.125][index % 3]
            case = {"id": len(cases), "function": function, "nominals": [value, second],
                    "covariance": [[0.0625, 0.25 * off], [0.25 * off, off * off + 0.0625]],
                    "expression": expression, "composed": composed}
            if endpoint:
                case["undefined_derivative"] = True
            cases.append(case)
    (ROOT / "tools/oracle/cases_math.json").write_text(json.dumps(
        {"generator": "gen_cases_math.py", "version": "2", "seed": SEED, "cases": cases},
        indent=2, allow_nan=False) + "\n")


if __name__ == "__main__":
    main()
