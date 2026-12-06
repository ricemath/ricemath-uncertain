#!/usr/bin/env python3
"""Write the measured math oracle report from committed inputs and outputs."""

import argparse
import io
import json
from collections import Counter
from contextlib import redirect_stdout
from pathlib import Path
from typing import Any

from compare_math_routes import measure, table, tolerances
from gen_cases_math import EDGES
from gen_route_x_math import LIMITED_REASONS, components

JsonRow = dict[str, Any]

ROOT = Path(__file__).resolve().parents[2]
DOMAINS = {
    "exp": "real; finite binary64 outputs below overflow",
    "exp2": "real; finite binary64 outputs below overflow",
    "exp_m1": "real",
    "ln": "x > 0",
    "ln_1p": "x > -1",
    "log10": "x > 0",
    "log2": "x > 0",
    "log": "x > 0; base > 0, base != 1 (constant base)",
    "sqrt": "x >= 0",
    "cbrt": "real",
    "powi": "real base, integer exponent; nonzero base for negative exponent",
    "powf": "positive base, constant real exponent",
    "pow": "positive base, uncertain real exponent",
    "sin": "real",
    "cos": "real",
    "tan": "real except odd multiples of pi/2",
    "asin": "[-1, 1]",
    "acos": "[-1, 1]",
    "atan": "real",
    "atan2": "(y, x) plane; origin singular, branch cut on negative x axis",
    "sinh": "real",
    "cosh": "real",
    "tanh": "real",
    "asinh": "real",
    "acosh": "x >= 1",
    "atanh": "-1 < x < 1",
    "hypot": "real plane; origin singular",
    "abs": "real; cusp at zero",
    "erf": "real",
    "erfc": "real",
    "gamma": "real excluding nonpositive integers (poles)",
}


def write_corrections(
    previous_o: Path | None,
    current_rows: list[JsonRow],
    correction_section: str | None,
) -> None:
    """Print the correction audit, preserving it on later regenerations."""
    if previous_o:
        before = [json.loads(line) for line in previous_o.read_text().splitlines()][1:]
        after = current_rows
        assert len(before) == len(after)
        changes = []
        for old, new in zip(before, after, strict=False):
            assert {k: v for k, v in old.items() if k not in ("derivatives", "std_dev")} == {
                k: v for k, v in new.items() if k not in ("derivatives", "std_dev")
            }
            if old != new:
                changes.append((old, new))
        print(
            f"{len(changes)} value lines changed. A comparison of all rows against "
            "the pre-correction fixture proved that every nominal and every field "
            "other than derivatives/std_dev is unchanged.\n"
        )
        print("| Case | Function | Component | Old value | New value |\n|---|---|---|---|---|")
        for old, new in changes:
            for component, previous, current in (
                ("std_dev", old["std_dev"], new["std_dev"]),
                *(
                    (f"d{i}", a, b)
                    for i, (a, b) in enumerate(
                        zip(old["derivatives"], new["derivatives"], strict=False)
                    )
                ),
            ):
                if previous != current:
                    print(
                        f"| {new['id']} | {new['function']} | {component} | "
                        f"{previous} | {current} |"
                    )
    elif correction_section:
        print(correction_section.strip())
    else:
        message = "First correction report requires --previous-o"
        raise SystemExit(message)


def _write_domains(cases: list[JsonRow]) -> None:
    """Print the domains section in report order."""
    print("# Math oracle fixtures\n")
    print(
        f"{len(cases)} cases; 31 functions, 80 regular cases each "
        "(16 correlated compositions), plus 14 singular endpoints. "
        "No crate math implementation is called.\n"
    )
    print("## Domains and edge probes\n")
    print(
        "Seed 20261129. Interior samples and all four arithmetic compositions "
        "supplement these explicit probes. Dyadic Gram covariance forms include "
        "independent, positive and negative correlation. Powers include "
        "negative, zero and positive integer exponents; real powers use constant "
        "and uncertain half-integer exponents. Binary functions cover all "
        "quadrants through the signed second argument.\n"
    )
    print("| Function | Domain | Explicit probes |\n|---|---|---|")
    for function, points in EDGES.items():
        print(f"| {function} | {DOMAINS[function]} | {', '.join(map(str, points))} |")


def _write_endpoints(cases: list[JsonRow], routes: list[list[JsonRow]]) -> None:
    """Print the endpoints section in report order."""
    print("\n## Raw endpoint outcomes\n")
    print(
        "Revision 2 supersedes the original blanket NaN fixture criterion. "
        "`undefined_derivative` labels mathematical singular probes; it does not "
        "force an oracle answer. Route X exceptions and finite derivatives are "
        "preserved. Endpoint X rows are excluded from crate replay comparisons. "
        "U4 must be checked by later crate tests in `tests/u4_endpoints.rs`. "
        "Route O supplies a nominal only where finite, without inventing "
        "singular derivatives.\n"
    )
    print("| Function | Inputs | X outcome / partials | O outcome / nominal |\n|---|---|---|---|")
    for case, x, o in zip(cases, routes[0][1:], routes[1][1:], strict=False):
        if case.get("undefined_derivative"):
            print(
                f"| {case['function']} | {case['nominals']} | {x['x_outcome']}: "
                f"{x.get('exception', x.get('derivatives'))} | {o['o_outcome']}: "
                f"{o.get('nominal', o.get('exception'))} |"
            )


def _write_contract() -> None:
    """Print the contract section in report order."""
    print("\n## Replay contract\n")
    print(
        "Route X version 3 compares each regular value component not named in "
        "x_skip. Error = abs(O-X)/abs(X) for nonzero X; for zero X use abs(O-X). "
        "A crate replay substitutes its actual value for O. Never skip nominal. "
        "Endpoint and exception outcomes are excluded; nonfinite pairs retain "
        "their raw outcomes. Candidates have error above 1e-10, zero X with "
        "nonzero O, or nonfinite X with finite O. An unexplained candidate "
        "terminates generation with exit code 1 and its case, component, X and O "
        "values.\n"
    )
    print("Closed rules (evaluated in this order):\n")
    print("- tiny_value: std_dev with abs(O) < 1e-150.")
    print("- saturated_zero: X == 0 with abs(O) < 1e-15.")
    print("- overflow_inf: std_dev with infinite X, finite O and abs(O) > 1e150.")
    print(
        "- numerical_derivative_near_pole: gamma d0/std_dev with input less than "
        "1e-6 from zero or a negative integer."
    )
    print("- numerical_derivative: gamma d0/std_dev away from those poles, error <= 1e-6.")
    print("- derivative_cancellation: tanh d0/std_dev, error <= 2**-50 / abs(O.d0).\n")
    print(
        "The first four rules together may affect at most 10 percent of regular "
        "rows per function. The last two use their error bounds without a row "
        "cap. Every regular row has an x_skip object, empty when no component is "
        "excluded.\n"
    )
    print(
        "Cause citations: source = uncertainties 3.2.4; locator = core.py "
        "AffineScalarFunc.error_components and AffineScalarFunc.std_dev (lines "
        "467-528); read = direct. Error components multiply a derivative by its "
        "input deviation; std_dev evaluates sqrt(sum(delta**2 for delta in "
        "self.error_components().values())). Squaring explains tiny_value and "
        "overflow_inf. Source = uncertainties 3.2.4; locator = umath_core.py "
        "fixed_derivatives, tanh (line 214); read = direct. The expression 1 - "
        "math.tanh(x) ** 2 explains saturated_zero and derivative_cancellation. "
        "Source = uncertainties 3.2.4; locator = umath_core.py num_deriv_funcs "
        "and dispatch (lines 61, 250-253), ops.py partial_derivative (lines "
        "596-653); read = direct. Gamma is dispatched to a numerical central "
        "difference (shifted_f_plus - shifted_f_minus) / 2 / step, with step "
        "sqrt(epsilon)*abs(input), or sqrt(epsilon) at zero. This explains "
        "numerical_derivative and numerical_derivative_near_pole.\n"
    )


def _write_skips(routes: list[list[JsonRow]]) -> None:
    """Print the skips section in report order."""
    counts = Counter()
    skipped_rows = Counter()
    limited_rows = Counter()
    for x in routes[0][1:]:
        counts.update(x["x_skip"].values())
        if x["x_skip"]:
            skipped_rows[x["function"]] += 1
        if LIMITED_REASONS.intersection(x["x_skip"].values()):
            limited_rows[x["function"]] += 1
    print(
        "Computed skipped components: "
        + ", ".join(f"{reason} {count}" for reason, count in sorted(counts.items()))
        + ".\n"
    )
    print("| Function | Rows with skips / 80 | Rows subject to 10% cap |\n|---|---:|---:|")
    for function, count in sorted(skipped_rows.items()):
        print(f"| {function} | {count} | {limited_rows[function]} |")
    print("\n## Skipped components\n")
    print("| Case | Function | Component | Reason | X | O |\n|---|---|---|---|---|---|")
    for x, o in zip(routes[0][1:], routes[1][1:], strict=False):
        for component, reason in x["x_skip"].items():
            print(
                f"| {x['id']} | {x['function']} | {component} | {reason} | "
                f"{components(x)[component]} | {components(o)[component]} |"
            )
    print()


def _write_tolerances(measurements: dict[str, Any]) -> None:
    """Print the tolerances section in report order."""
    print("## Measured tolerance table\n")
    print(
        "For expected nonzero values, error = "
        "abs(actual-expected)/abs(expected); expected zero uses absolute error. "
        "X discrepancies use X as expected and exclude x_skip components; math/O "
        "is unchanged. Maximum finite discrepancies are measured across all "
        "regular cases; endpoint outcomes and nonfinite pairs are excluded. The "
        "paired column counts regular value rows, even when a component "
        "overflows; math cases counts finite nominal comparisons. Python math is "
        "evaluated on the function itself before any surrounding arithmetic, "
        "against the corresponding 50-digit function value.\n"
    )
    table(measurements)
    print(
        "\nDefaults: X 1e-12, O 1e-13. X override = 10*a when a > 1e-13, where a "
        "is the largest of the four X/O columns. O override = 8*b when b > "
        "1.25e-14, where b is math/O. Only these rules write overrides.\n"
    )
    print("| Route | Function | Measure | Tolerance | Reason |\n|---|---|---:|---:|---|")
    for route in ("x", "o"):
        for function, tolerance in tolerances(measurements, route).items():
            e = measurements[function]
            value = (
                max(e["nominal"], e["std_dev"], *e["derivatives"]) if route == "x" else e["math"]
            )
            reason = "Measured rounding of the compared components after explicit skips."
            print(
                f"| {route.upper()} | {function} | {float(value):.17g} | "
                f"{tolerance:.17g} | {reason} |"
            )
    print("All X overrides are at most 1e-9; the independent O comparison remains required.\n")


def _write_reproduction() -> None:
    """Print the reproduction section in report order."""
    print(
        "## Reproduction\n\nUse the exact versions in "
        "tools/oracle/requirements.txt. Run gen_route_x_math.py --date "
        "2026-11-29, verify_math_oracles.py, write_math_report.py, pytest "
        "tests/test_bdd_math_x.py, the Rust fixture tests and tools/gate.sh. "
        "Route O is preserved byte for byte.\n"
    )
    print(
        "The verifier regenerates X twice with the same date, checks identical "
        "bytes, checks arithmetic and O remain unchanged, checks measured header "
        "overrides and analytically checks tiny-domain derivatives. Tests use O "
        "as an exact-implementation stand-in for X replay and exercise "
        "unexplained candidates and rule bounds.\n"
    )
    print(
        "Sources: uncertainties 3.2.4 public API; locator = gen_route_x_math.py "
        "function evaluate and generated raw endpoint rows; read = direct (API "
        "execution). mpmath 1.3.0 public API; locator = gen_route_o_math.py "
        "functions evaluate and rows; read = direct (API execution). Python math "
        "public API; locator = compare_math_routes.py function binary64; read = "
        "direct (API execution). Licence provenance is recorded in "
        "PROVENANCE.md.\n"
    )


def main() -> None:
    """Render the math report from the committed cases and oracle rows."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--previous-o", type=Path, help="old O fixture for the correction audit")
    args = parser.parse_args()
    prior_report = (ROOT / "docs/oracle-math.md").read_text()
    correction_section = (
        prior_report.split("## Route O corrections\n", 1)[1].split("\n## ", 1)[0]
        if "## Route O corrections\n" in prior_report
        else None
    )
    cases = json.loads((ROOT / "tools/oracle/cases_math.json").read_text())["cases"]
    routes = [
        [
            json.loads(line)
            for line in (ROOT / f"tests/fixtures/math_{r}.jsonl").read_text().splitlines()
        ]
        for r in ("x", "o")
    ]
    measurements = measure(cases, routes[0][1:], routes[1][1:])
    out = io.StringIO()
    with redirect_stdout(out):
        _write_domains(cases)
        _write_endpoints(cases, routes)
        print("\n## Function formulas and independence\n")
        print(
            "X uses native umath functions where available: expm1 for exp_m1, log1p "
            "for ln_1p, log(x, base) for log, and native erfc and gamma. exp2(x) = "
            "2**x; log2(x) = umath.log(x, 2); cbrt(x) = sign(x)*abs(x)**(1/3), "
            "selecting the sign from the nominal, including package power behavior "
            "at zero. Integer and real powers use the package power operator; abs "
            "uses its absolute-value operator. No custom derivative is supplied to "
            "X.\n"
        )
        print(
            "O independently maps to mpmath functions and differentiates the full "
            "expression in a normalized coordinate x=x0+abs(x0)*t (unit scale at "
            "zero). Version 3 checks each derivative at P and 2P decimal digits, "
            "starting at P=100 and doubling through P=3200 until relative agreement "
            "reaches 40 significant digits. Exact zeros are accepted only at P=3200; "
            "an unstable partial names the case and exits 1. Coordinates absent from "
            "an expression differentiate an exact constant. Stable partials feed the "
            "full covariance quadratic form. Nominals and output strings retain "
            "50-digit precision; neither X nor crate math code is called.\n"
        )
        print("## Route O corrections\n")
        write_corrections(args.previous_o, routes[1][1:], correction_section)
        _write_contract()
        _write_skips(routes)
        _write_tolerances(measurements)
        _write_reproduction()
    (ROOT / "docs/oracle-math.md").write_text(out.getvalue())


if __name__ == "__main__":
    main()
