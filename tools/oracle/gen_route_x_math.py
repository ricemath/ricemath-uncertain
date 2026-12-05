"""Route X: raw uncertainties behavior, including endpoint exceptions."""

from __future__ import annotations

import argparse
import json
import math
import operator
from collections import Counter
from datetime import date, datetime
from pathlib import Path
from typing import TYPE_CHECKING, Any, NamedTuple, cast

import mpmath as mp
import uncertainties as unc
from compare_math_routes import measure, relative, tolerances
from uncertainties import umath

if TYPE_CHECKING:
    from collections.abc import Iterator, Sequence

ROOT = Path(__file__).resolve().parents[2]
VERSION = "3"


# JSON cases and rows contain heterogeneous expression and result fields.
JsonRow = dict[str, Any]
Scalar = float | unc.core.AffineScalarFunc
MpValue = Any  # mp.mpf is an instance factory, not a type.
BINARY_OPERATIONS = {
    "add": operator.add,
    "sub": operator.sub,
    "mul": operator.mul,
    "div": operator.truediv,
    "powi": operator.pow,
    "powf": operator.pow,
    "pow": operator.pow,
}


def evaluate(node: JsonRow, inputs: Sequence[Scalar]) -> Scalar:
    """Evaluate a case expression with the uncertainties package."""
    if "input" in node:
        return inputs[node["input"]]
    if "constant" in node:
        return node["constant"]
    args = [evaluate(arg, inputs) for arg in node["args"]]
    return _operation(node["op"], args)


def _operation(op: str, args: list[Scalar]) -> Scalar:
    """Apply one operation without changing its arithmetic order."""
    a = args[0]
    if op in BINARY_OPERATIONS:
        return BINARY_OPERATIONS[op](a, args[1])
    if op == "exp2":
        return 2**a
    if op == "cbrt":
        # Real root on both signs; zero follows the package power behavior.
        nominal = cast("unc.core.AffineScalarFunc", a).nominal_value
        return -((-a) ** (1 / 3)) if nominal < 0 else a ** (1 / 3)
    if op == "log2":
        args = [a, 2]
        op = "ln"
    if op == "log":
        return umath.log(a, args[1])
    if op == "abs":
        return abs(a)
    name = {"ln": "log", "ln_1p": "log1p", "exp_m1": "expm1"}.get(op, op)
    return getattr(umath, name)(*args)


def encode(value: float) -> str:
    """Encode a binary64 result using the fixture NaN spelling."""
    if math.isnan(value):
        return "NaN"
    return str(value)


def rows(cases: list[JsonRow]) -> Iterator[JsonRow]:
    """Yield route X values or the package exception for each case."""
    for case in cases:
        row = {"id": case["id"], "function": case["function"]}
        try:
            inputs = unc.correlated_values(case["nominals"], case["covariance"])
            result = cast("unc.core.AffineScalarFunc", evaluate(case["expression"], inputs))
            independent = [unc.ufloat(x, 1) for x in case["nominals"]]
            partials = cast(
                "unc.core.AffineScalarFunc", evaluate(case["expression"], independent)
            ).derivatives
            row.update(
                x_outcome="values",
                nominal=encode(result.nominal_value),
                std_dev=encode(result.std_dev),
                derivatives=[encode(partials.get(x, 0.0)) for x in independent],
            )
        except (ValueError, ZeroDivisionError, OverflowError) as exc:
            row.update(x_outcome="raises", exception=type(exc).__name__)
        yield row


# The four exceptional-value rules share a row cap; bounded derivative rules do not.
LIMITED_REASONS = frozenset(
    ("tiny_value", "saturated_zero", "overflow_inf", "numerical_derivative_near_pole")
)
REASONS = LIMITED_REASONS | {"numerical_derivative", "derivative_cancellation"}
COMPARISON = "abs(O - X) / abs(X) when X != 0; abs(O - X) when X == 0"


def components(row: JsonRow) -> dict[str, str]:
    """Collect the nominal, deviation and derivative components of a row."""
    return {
        "nominal": row["nominal"],
        "std_dev": row["std_dev"],
        **{f"d{i}": value for i, value in enumerate(row["derivatives"])},
    }


class Comparison(NamedTuple):
    """Carry the values and error used by the closed skip rules."""

    x: MpValue
    o: MpValue
    error: MpValue | None
    o_d0: MpValue


def skip_reason(case: JsonRow, component: str, comparison: Comparison) -> str | None:
    """Apply closed, source-explained rules; always compare nominal values."""
    x, o, _, _ = comparison
    if component == "nominal":
        return None
    if component == "std_dev" and abs(o) < mp.mpf("1e-150"):
        return "tiny_value"
    if x == 0 and abs(o) < mp.mpf("1e-15"):
        return "saturated_zero"
    if component == "std_dev" and mp.isinf(x) and mp.isfinite(o) and abs(o) > mp.mpf("1e150"):
        return "overflow_inf"
    return _derivative_skip_reason(case, component, comparison)


def _derivative_skip_reason(
    case: JsonRow,
    component: str,
    comparison: Comparison,
) -> str | None:
    """Apply the bounded derivative rules for gamma and tanh."""
    _, _, error, o_d0 = comparison
    if case["function"] == "gamma" and component in ("d0", "std_dev"):
        value = mp.mpf(case["nominals"][0])
        near_pole = value < mp.mpf("1e-6") and abs(value - mp.nint(value)) < mp.mpf("1e-6")
        if near_pole:
            return "numerical_derivative_near_pole"
        if error is not None and error <= mp.mpf("1e-6"):
            return "numerical_derivative"
    if (
        case["function"] == "tanh"
        and component in ("d0", "std_dev")
        and error is not None
        and o_d0 != 0
        and error <= mp.mpf(2) ** -50 / abs(o_d0)
    ):
        return "derivative_cancellation"
    return None


def annotate_skips(
    cases: list[JsonRow],
    answers: list[JsonRow],
    references: list[JsonRow],
) -> None:
    """Annotate fresh X values, rejecting unexplained discrepancies before writing."""
    mp.mp.dps = 50
    regular, limited = Counter(), Counter()
    assert len(cases) == len(answers) == len(references)
    for case, x_row, o_row in zip(cases, answers, references, strict=False):
        assert case["id"] == x_row["id"] == o_row["id"]
        x_row["x_skip"] = {}
        if case.get("undefined_derivative"):
            continue
        function = case["function"]
        regular[function] += 1
        if x_row["x_outcome"] != "values" or o_row["o_outcome"] != "values":
            continue
        expected, reference = components(x_row), components(o_row)
        for component, value in expected.items():
            x, o = mp.mpf(value), mp.mpf(reference[component])
            error = relative(o, x)
            candidate = (
                (error is not None and error > mp.mpf("1e-10"))
                or (x == 0 and o != 0)
                or (not mp.isfinite(x) and mp.isfinite(o))
            )
            if not candidate:
                continue
            reason = skip_reason(
                case,
                component,
                Comparison(x, o, error, mp.mpf(reference["d0"])),
            )
            if reason is None:
                msg = (
                    f"Unmatched case {case['id']} {component}: X={value}, O={reference[component]}"
                )
                raise SystemExit(msg)
            x_row["x_skip"][component] = reason
        if LIMITED_REASONS.intersection(x_row["x_skip"].values()):
            limited[function] += 1
    for function, count in limited.items():
        if count * 10 > regular[function]:
            msg = f"Skip row limit exceeded for {function}: {count}/{regular[function]}"
            raise SystemExit(msg)


def main() -> None:
    """Generate route X only after validating discrepancies and tolerances."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", default=datetime.now().astimezone().date().isoformat())
    args = parser.parse_args()
    date.fromisoformat(args.date)
    assert unc.__version__ == "3.2.4"
    cases = json.loads((ROOT / "tools/oracle/cases_math.json").read_text())["cases"]
    answers = list(rows(cases))
    # Comparison computes tolerances from these fresh answers and independent O.
    references = [
        json.loads(line) for line in (ROOT / "tests/fixtures/math_o.jsonl").read_text().splitlines()
    ][1:]
    annotate_skips(cases, answers, references)
    measurements = measure(cases, answers, references)
    overrides = tolerances(measurements, "x")
    if any(value > 1e-9 for value in overrides.values()):
        msg = f"Route X tolerance exceeds 1e-9: {overrides}"
        raise SystemExit(msg)
    header = {
        "generator": "gen_route_x_math.py",
        "version": VERSION,
        "backend": "uncertainties 3.2.4",
        "precision": "binary64",
        "date": args.date,
        "tolerance_rel": 1e-12,
        "comparison": COMPARISON,
        "tolerance_rel_by_function": overrides,
    }
    with (ROOT / "tests/fixtures/math_x.jsonl").open("w") as stream:
        stream.writelines(json.dumps(row, allow_nan=False) + "\n" for row in [header, *answers])


if __name__ == "__main__":
    main()
