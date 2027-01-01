"""Propagation oracle: values, gradients, standard deviations and covariances.

Route O1: hand-written analytic derivatives at 50 decimal digits (mpmath).
Route O2: an independent 50-digit central-difference gradient (mpmath); the
generator fails when the two routes disagree.
Route X (Python package `uncertainties`) is not installed on the build hosts
and was not run. Inputs are f64 or f32 values (f32 cases start from f32-rounded inputs).
Run: python -I tools/oracle/gen_propagation.py
"""

import json
import struct
from collections.abc import Callable
from datetime import UTC, datetime
from pathlib import Path
from typing import Any

import mpmath as mp

ROOT = Path(__file__).resolve().parents[2]
VERSION = "1"
DIGITS = 50
RULE = (
    "pass when |computed - saved| <= rel_tol * scale; scale is abs_scale for a value "
    "and std_scale for a standard deviation; rel_tol = 16 * eps * (1 + number of inputs), "
    "eps = 2^-23 (f32) or 2^-52 (f64); gradients use |gradient| as scale"
)

Num = Any  # an mpmath mpf value (mp.mpf is an instance factory, not a type)
Vec = list[Num]
Func = Callable[[Vec], Num]


def f32(x: float) -> float:
    """Round a float to the nearest f32 value."""
    return struct.unpack("f", struct.pack("f", x))[0]


def s(x: Num) -> str:
    """Format a number with the working digits."""
    return str(mp.nstr(x, DIGITS, strip_zeros=False)) if x != 0 else "0.0"


def one_over(d: Num, dd: list) -> list:
    """Return the derivatives of 1/D given the derivatives of D."""
    return [-v / d**2 for v in dd]


def void(x: Num, rl: Num, rg: Num, slip: Num) -> Num:
    """Void fraction with slip."""
    r = (1 - x) / x * rg / rl
    return 1 / (1 + slip * r)


def void_grad(x: Num, rl: Num, rg: Num, slip: Num) -> list:
    """Gradient of the void fraction with respect to x, rl, rg and slip."""
    r = (1 - x) / x * rg / rl
    q = (1 + slip * r) ** 2
    dr = [-rg / rl / x**2, -(1 - x) / x * rg / rl**2, (1 - x) / x / rl]
    return [-slip * dr[0] / q, -slip * dr[1] / q, -slip * dr[2] / q, -r / q]


def _hv(v: Vec) -> Num:
    return void(v[0], v[1], v[2], 1)


def _hv_g(v: Vec) -> list:
    g = void_grad(v[0], v[1], v[2], 1)
    return [g[0], g[1], g[2], 0, 0, 0]


def _dens(v: Vec) -> Num:
    return 1 / (v[0] / v[2] + (1 - v[0]) / v[1])


def _dens_g(v: Vec) -> list:
    d = v[0] / v[2] + (1 - v[0]) / v[1]
    dd = [1 / v[2] - 1 / v[1], -(1 - v[0]) / v[1] ** 2, -v[0] / v[2] ** 2, 0, 0, 0]
    return one_over(d, dd)


def _mca(v: Vec) -> Num:
    return 1 / (v[0] / v[4] + (1 - v[0]) / v[3])


def _mca_g(v: Vec) -> list:
    d = v[0] / v[4] + (1 - v[0]) / v[3]
    dd = [1 / v[4] - 1 / v[3], 0, 0, -(1 - v[0]) / v[3] ** 2, -v[0] / v[4] ** 2, 0]
    return one_over(d, dd)


def _lm(v: Vec) -> Num:
    return (
        ((1 - v[0]) / v[0]) ** mp.mpf("0.9")
        * (v[2] / v[1]) ** mp.mpf("0.5")
        * (v[3] / v[4]) ** mp.mpf("0.1")
    )


def _lm_g(v: Vec) -> list:
    f = _lm(v)
    dl = [
        mp.mpf("0.9") * (-1 / (1 - v[0]) - 1 / v[0]),
        -mp.mpf("0.5") / v[1],
        mp.mpf("0.5") / v[2],
        mp.mpf("0.1") / v[3],
        -mp.mpf("0.1") / v[4],
        0,
    ]
    return [f * d for d in dl]


def _slipv(v: Vec) -> Num:
    return void(v[0], v[1], v[2], v[5])


def _slipv_g(v: Vec) -> list:
    return [*void_grad(v[0], v[1], v[2], v[5])[:3], 0, 0, void_grad(*v[:3], v[5])[3]]


def steam() -> dict:
    """Build the steam-water case."""
    x, rl, rg, ml, mg, sl = (
        mp.mpf(v) for v in ("0.23", "958.35", "0.5975", "2.82e-4", "1.227e-5", "1.7")
    )
    names = ["x", "rho_liquid", "rho_gas", "mu_liquid", "mu_gas", "slip"]
    inputs = list(
        zip(
            names,
            [x, rl, rg, ml, mg, sl],
            map(mp.mpf, ["0.01", "2.0", "0.02", "5e-6", "0", "0.1"]),
            strict=True,
        )
    )
    outs = [
        ("homogeneous_void_fraction", _hv, _hv_g),
        ("homogeneous_density", _dens, _dens_g),
        ("mcadams_viscosity", _mca, _mca_g),
        ("lockhart_martinelli", _lm, _lm_g),
        ("void_fraction_with_slip", _slipv, _slipv_g),
    ]
    return {
        "name": "steam_water",
        "dtype": "f64",
        "inputs": inputs,
        "corr": [(1, 2, "0.35")],
        "outputs": outs,
    }


def _case_basic(m: Callable) -> list:
    """Build the first cases: products, repeated inputs, correlations."""
    return [
        {
            "name": "product_quotient",
            "dtype": "f64",
            "inputs": [("x", m(3), m("0.1")), ("y", m(4), m("0.2"))],
            "corr": [],
            "outputs": [
                ("x_times_y", lambda v: v[0] * v[1], lambda v: [v[1], v[0]]),
                ("x_over_y", lambda v: v[0] / v[1], lambda v: [1 / v[1], -v[0] / v[1] ** 2]),
            ],
        },
        {
            "name": "input_passed_twice",
            "dtype": "f64",
            "inputs": [("x", m("2.5"), m("0.05"))],
            "corr": [],
            "outputs": [
                ("x_times_x", lambda v: v[0] * v[0], lambda v: [2 * v[0]]),
                ("x_minus_x", lambda v: v[0] - v[0], lambda _v: [m(0)]),
                ("x_over_x", lambda v: v[0] / v[0], lambda _v: [m(0)]),
            ],
        },
        {
            "name": "independent_and_correlated",
            "dtype": "f64",
            "inputs": [
                ("x", m("1.5"), m("0.1")),
                ("y", m("-2.25"), m("0.3")),
                ("z", m("0.75"), m("0.05")),
            ],
            "corr": [(0, 1, "0.5")],
            "outputs": [
                ("x_plus_y", lambda v: v[0] + v[1], lambda _v: [1, 1, 0]),
                (
                    "x_times_y_times_z",
                    lambda v: v[0] * v[1] * v[2],
                    lambda v: [v[1] * v[2], v[0] * v[2], v[0] * v[1]],
                ),
            ],
        },
        {
            "name": "chained_functions",
            "dtype": "f64",
            "inputs": [("x", m("0.6"), m("0.02")), ("y", m("1.3"), m("0.04"))],
            "corr": [(0, 1, "-0.25")],
            "outputs": [
                (
                    "exp_sin_x_times_y",
                    lambda v: mp.exp(mp.sin(v[0])) * v[1],
                    lambda v: [mp.exp(mp.sin(v[0])) * mp.cos(v[0]) * v[1], mp.exp(mp.sin(v[0]))],
                ),
                (
                    "log_of_1_plus_xy_squared",
                    lambda v: mp.log(1 + (v[0] * v[1]) ** 2),
                    lambda v: [
                        2 * v[0] * v[1] ** 2 / (1 + (v[0] * v[1]) ** 2),
                        2 * v[1] * v[0] ** 2 / (1 + (v[0] * v[1]) ** 2),
                    ],
                ),
            ],
        },
    ]


def _case_edge(m: Callable) -> list:
    """Build the edge cases: exact inputs, zero and undefined derivatives, limits."""
    sqrt_out = ("sqrt_p", lambda v: mp.sqrt(v[0]), lambda v: [1 / (2 * mp.sqrt(v[0]))])
    return [
        {
            "name": "exact_input",
            "dtype": "f64",
            "inputs": [("x", m("2.0"), m("0.1")), ("c", m("3.0"), m(0))],
            "corr": [],
            "outputs": [("x_times_c", lambda v: v[0] * v[1], lambda v: [v[1], v[0]])],
        },
        {
            "name": "zero_derivative",
            "dtype": "f64",
            "inputs": [("x", m(0), m("0.1")), ("y", m("2.0"), m("0.1"))],
            "corr": [],
            "outputs": [
                ("cos_x", lambda v: mp.cos(v[0]), lambda v: [-mp.sin(v[0]), 0]),
                ("x_squared_plus_y", lambda v: v[0] ** 2 + v[1], lambda v: [2 * v[0], 1]),
            ],
        },
        {
            "name": "undefined_derivative",
            "dtype": "f64",
            "inputs": [("p", m(0), m("0.02"))],
            "corr": [],
            "outputs": [sqrt_out],
        },
        {
            "name": "sqrt_p_shared_with_slip",
            "dtype": "f64",
            "inputs": [
                ("p", m(4), m("0.02")),
                ("x", m("0.23"), m("0.01")),
                ("rho_liquid", m("958.35"), m("2.0")),
                ("rho_gas", m("0.5975"), m("0.02")),
            ],
            "corr": [(2, 3, "0.35")],
            "outputs": [
                (
                    "sqrt_p",
                    lambda v: mp.sqrt(v[0]),
                    lambda v: [1 / (2 * mp.sqrt(v[0])), 0, 0, 0],
                ),
                (
                    "void_fraction_slip_p",
                    lambda v: void(v[1], v[2], v[3], v[0]),
                    lambda v: [
                        void_grad(v[1], v[2], v[3], v[0])[3],
                        *void_grad(v[1], v[2], v[3], v[0])[:3],
                    ],
                ),
            ],
        },
        {
            "name": "scale_near_f64_limit",
            "dtype": "f64",
            "inputs": [("x", m("1e150"), m("1e148")), ("y", m("2e150"), m("1e148"))],
            "corr": [(0, 1, "0.5")],
            "outputs": [("x_times_y", lambda v: v[0] * v[1], lambda v: [v[1], v[0]])],
        },
        {
            "name": "scale_near_f32_limit",
            "dtype": "f32",
            "inputs": [("x", m("1e19"), m("1e17")), ("y", m("2e19"), m("1e17"))],
            "corr": [],
            "outputs": [("x_times_y", lambda v: v[0] * v[1], lambda v: [v[1], v[0]])],
        },
        {
            "name": "product_quotient_f32",
            "dtype": "f32",
            "inputs": [("x", m("3.3"), m("0.11")), ("y", m("4.7"), m("0.21"))],
            "corr": [(0, 1, "0.2")],
            "outputs": [
                ("x_over_y", lambda v: v[0] / v[1], lambda v: [1 / v[1], -v[0] / v[1] ** 2]),
                ("x_times_y", lambda v: v[0] * v[1], lambda v: [v[1], v[0]]),
            ],
        },
    ]


def build_cases() -> list:
    """Build all cases in fixture order."""
    return [*_case_basic(mp.mpf), *_case_edge(mp.mpf), steam()]


def central(f: Func, v: Vec, i: int) -> Num:
    """Central-difference derivative of f with respect to input i."""
    h = mp.mpf("1e-12") * (abs(v[i]) if v[i] != 0 else 1)
    hi = v.copy()
    lo = v.copy()
    hi[i] += h
    lo[i] -= h
    return (f(hi) - f(lo)) / (2 * h)


def _check_routes(label: str, names: list, f: Func, gr: list, v: Vec) -> None:
    """Fail when the analytic and the central-difference gradients disagree."""
    for i in range(len(v)):
        d = central(f, v, i)
        if abs(d - gr[i]) > mp.mpf("1e-18") * (abs(d) + abs(gr[i])) + mp.mpf("1e-40"):
            msg = f"routes disagree: {label} input {names[i]}: {gr[i]} vs {d}"
            raise SystemExit(msg)


def _quad(gr_a: list, cov: list, gr_b: list, n: int) -> Num:
    """Return gr_a * cov * gr_b."""
    return sum(gr_a[i] * cov[i][j] * gr_b[j] for i in range(n) for j in range(n))


def _result(name: str, f: Func, gr: list, state: tuple) -> dict:
    """Build the result entry of one defined output; state is (v, sg, cov)."""
    v, sg, cov = state
    n = len(v)
    rel_f64, rel_f32 = 16 * mp.mpf(2) ** -52 * (1 + n), 16 * mp.mpf(2) ** -23 * (1 + n)
    val = f(v)
    sd = mp.sqrt(_quad(gr, cov, gr, n))
    return {
        "name": name,
        "value": s(val),
        "undefined": False,
        "gradient": [s(q) for q in gr],
        "std_dev": s(sd),
        "tolerance": {
            "abs_scale": s(abs(val) + sum(abs(gr[i] * v[i]) for i in range(n))),
            "std_scale": s(sum(abs(gr[i]) * sg[i] for i in range(n))),
            "rel_tol_f32": s(rel_f32),
            "rel_tol_f64": s(rel_f64),
        },
    }


def run_case(case: dict) -> dict:
    """Compute one case with both routes and return its fixture entry."""
    r32 = case["dtype"] == "f32"

    def cv(q: str | float) -> Num:  # raw fixture literal
        return mp.mpf(f32(float(q))) if r32 else mp.mpf(float(q))

    names = [n for n, _, _ in case["inputs"]]
    v = [cv(q) for _, q, _ in case["inputs"]]
    sg = [cv(q) for _, _, q in case["inputs"]]
    n = len(v)
    cov = [[sg[i] * sg[i] if i == j else mp.mpf(0) for j in range(n)] for i in range(n)]
    for i, j, r in case["corr"]:
        cov[i][j] = cov[j][i] = mp.mpf(r) * sg[i] * sg[j]
    results, grads, undefined = [], [], False
    for name, f, g in case["outputs"]:
        try:
            gr = [mp.mpf(q) for q in g(v)]
        except ZeroDivisionError:
            results.append({"name": name, "value": s(f(v)), "undefined": True, "gradient": None})
            grads.append(None)
            undefined = True
            continue
        _check_routes(f"{case['name']} {name}", names, f, gr, v)
        results.append(_result(name, f, gr, (v, sg, cov)))
        grads.append(gr)
    m = len(results)
    covm = None
    if not undefined:
        covm = [[s(_quad(grads[a], cov, grads[b], n)) for b in range(m)] for a in range(m)]
    return {
        "name": case["name"],
        "input_type": case["dtype"],
        "inputs": [
            {"name": names[i], "nominal": repr(float(v[i])), "std_dev": repr(float(sg[i]))}
            for i in range(n)
        ],
        "input_covariance": [[s(c) for c in row] for row in cov],
        "results": results,
        "result_covariance": covm,
    }


def main() -> None:
    """Write tests/fixtures/propagation.json."""
    mp.mp.dps = DIGITS
    header = {
        "generator": "gen_propagation.py",
        "version": VERSION,
        "precision": f"{DIGITS} decimal digits",
        "date": datetime.now(tz=UTC).date().isoformat(),
        "routes": ["O1: analytic derivatives, mpmath", "O2: central-difference gradient, mpmath"],
        "package_versions": {
            "mpmath": mp.__version__,
            "uncertainties": "not installed on the build hosts; not run",
        },
        "input_types": ["f32", "f64"],
        "tolerance_rule": RULE,
    }
    doc = {"header": header, "cases": [run_case(c) for c in build_cases()]}
    out = ROOT / "tests/fixtures/propagation.json"
    out.write_text(json.dumps(doc, indent=1) + "\n")


if __name__ == "__main__":
    main()
