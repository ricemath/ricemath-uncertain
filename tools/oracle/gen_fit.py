"""Reference values for the fits of src/fit.rs. Shares no code with the crate.

Linear fits: exact rational arithmetic (fractions), solved by Gauss-Jordan.
York line: mpmath 1.3.0 at 50 digits. The sum S(a, b) is minimised with findroot on its
gradient; the covariance is twice the inverse of the Hessian from mpmath.diff.
Inputs are dyadic numbers (exact in binary), so the crate and this script read the same data.
Usage: python3 -I tools/oracle/gen_fit.py [--date YYYY-MM-DD]
"""

import argparse
import json
from fractions import Fraction
from pathlib import Path
from typing import Any

import mpmath

F = Fraction
Matrix = list[list[Fraction]]
MP = Any  # mpmath has no type stubs

mpmath.mp.prec = 170  # about 50 decimal digits
assert mpmath.mp.prec == 170  # noqa: S101 - guards the fixture precision
VERSION = "1"
OUT = Path(__file__).resolve().parents[2] / "tests" / "fixtures" / "fit.json"


def dec(f: Fraction) -> str:
    """Exact decimal string of a dyadic fraction."""
    return str(mpmath.mpf(f.numerator) / f.denominator)


def solve_inv(a: Matrix) -> Matrix:
    """Inverse of a square Fraction matrix by Gauss-Jordan."""
    n = len(a)
    m = [row.copy() + [F(int(i == j)) for j in range(n)] for i, row in enumerate(a)]
    for c in range(n):
        p = next(r for r in range(c, n) if m[r][c] != 0)
        m[c], m[p] = m[p], m[c]
        d = m[c][c]
        m[c] = [v / d for v in m[c]]
        for r in range(n):
            if r != c and m[r][c] != 0:
                f = m[r][c]
                m[r] = [v - f * w for v, w in zip(m[r], m[c], strict=True)]
    return [row[n:] for row in m]


def wls(
    design: Matrix, y: list[Fraction], winv: Matrix
) -> tuple[list[Fraction], Matrix, Fraction, int]:
    """Generalised least squares; winv is the inverse covariance of y (full matrix)."""
    n, p = len(design), len(design[0])
    a = [
        [
            F(
                sum(
                    design[i][j] * winv[i][k] * design[k][m]
                    for i in range(n)
                    for k in range(n)
                )
            )
            for m in range(p)
        ]
        for j in range(p)
    ]
    b = [
        F(sum(design[i][j] * winv[i][k] * y[k] for i in range(n) for k in range(n)))
        for j in range(p)
    ]
    cov = solve_inv(a)
    beta = [F(sum(cov[j][m] * b[m] for m in range(p))) for j in range(p)]
    r = [F(y[i] - sum(design[i][j] * beta[j] for j in range(p))) for i in range(n)]
    chi2 = F(sum(r[i] * winv[i][k] * r[k] for i in range(n) for k in range(n)))
    return beta, cov, chi2, n - p


def diag_inv(sy: list[Fraction]) -> Matrix:
    """Diagonal inverse covariance 1 / sy^2."""
    n = len(sy)
    return [[(1 / sy[i] ** 2 if i == j else F(0)) for j in range(n)] for i in range(n)]


def lin_case(
    name: str,
    kind: str,
    data: tuple[list[Fraction], list[Fraction], list[Fraction] | None],
    design: Matrix,
    opts: dict[str, Any] | None = None,
) -> dict[str, Any]:
    """Build one linear fit case; opts may hold extra, winv and covy."""
    x, y, sy = data
    opts = opts or {}
    extra, covy = opts.get("extra"), opts.get("covy")
    winv = opts.get("winv")
    if not winv:
        if sy is None:
            msg = "sy or winv is required"
            raise ValueError(msg)
        winv = diag_inv(sy)
    beta, cov, chi2, dof = wls(design, y, winv)
    case = {
        "name": name,
        "kind": kind,
        "x": [dec(v) for v in x],
        "y": [dec(v) for v in y],
        "dof": dof,
        "params": [dec(v) for v in beta],
        "cov": [dec(v) for row in cov for v in row],
        "chi2": dec(chi2),
    }
    if covy is None and sy is not None:
        case["sy"] = [dec(v) for v in sy]
    elif covy is not None:
        case["covy"] = [dec(v) for row in covy for v in row]
    if kind in ("linear_model", "gls"):
        case["design"] = [dec(v) for row in design for v in row]
        case["p"] = len(design[0])
    if extra:
        case.update(extra)
    return case


def mp(v: Fraction) -> MP:
    """Exact mpmath value of a fraction."""
    return mpmath.mpf(v.numerator) / v.denominator


def york_case(name: str, data: tuple[list[Fraction], ...]) -> dict[str, Any]:
    """Build one York line case from (x, y, sx, sy, rho); minimise S(a, b) with mpmath."""
    x, y, sx, sy, rho = data
    X, Y = [mp(v) for v in x], [mp(v) for v in y]
    SX, SY, R = [mp(v) for v in sx], [mp(v) for v in sy], [mp(v) for v in rho]
    n = len(X)

    def total(a: MP, b: MP) -> MP:
        t = 0
        for i in range(n):
            v = SY[i] ** 2 + b * b * SX[i] ** 2 - 2 * b * R[i] * SX[i] * SY[i]
            t += (Y[i] - a - b * X[i]) ** 2 / v
        return t

    # Start from an unweighted straight line.
    mx, my = sum(X) / n, sum(Y) / n
    b0 = sum((X[i] - mx) * (Y[i] - my) for i in range(n)) / sum(
        (v - mx) ** 2 for v in X
    )
    a0 = my - b0 * mx
    sol = mpmath.findroot(
        lambda a, b: [
            mpmath.diff(total, (a, b), (1, 0)),
            mpmath.diff(total, (a, b), (0, 1)),
        ],
        (a0, b0),
        tol=mpmath.mpf(10) ** -40,
        maxsteps=100,
    )
    a, b = sol[0], sol[1]
    h01 = mpmath.diff(total, (a, b), (1, 1))
    h = mpmath.matrix(
        [
            [mpmath.diff(total, (a, b), (2, 0)), h01],
            [h01, mpmath.diff(total, (a, b), (0, 2))],
        ]
    )
    cov = 2 * h**-1

    def s(v: MP) -> str:
        return str(mpmath.nstr(v, 45))

    return {
        "name": name,
        "kind": "york",
        "x": [dec(v) for v in x],
        "y": [dec(v) for v in y],
        "sx": [dec(v) for v in sx],
        "sy": [dec(v) for v in sy],
        "rho": [dec(v) for v in rho],
        "dof": n - 2,
        "params": [s(a), s(b)],
        "cov": [s(cov[0, 0]), s(cov[0, 1]), s(cov[1, 0]), s(cov[1, 1])],
        "chi2": s(total(a, b)),
    }


def main() -> None:
    """Write tests/fixtures/fit.json."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--date", default="2026-12-24")
    date = ap.parse_args().date
    f = F
    cases = []
    x = [f(i, 2) for i in range(8)]
    y = [f(3, 1) + f(5, 4) * v + f((-1) ** i * (i + 1), 16) for i, v in enumerate(x)]
    sy = [f(1, 4) + f(i, 16) for i in range(8)]
    cases.append(
        lin_case("weighted_line", "weighted_line", (x, y, sy), [[f(1), v] for v in x])
    )
    y2 = [
        f(1) - f(1, 2) * v + f(1, 4) * v * v + f((-1) ** i, 8) * (1 + f(i % 3, 4))
        for i, v in enumerate(x)
    ]
    cases.extend(
        (
            lin_case(
                "poly3",
                "polynomial",
                (x, y2, sy),
                [[v**k for k in range(4)] for v in x],
                {"extra": {"degree": 3}},
            ),
            lin_case(
                "poly2",
                "polynomial",
                (x, y2, sy),
                [[v**k for k in range(3)] for v in x],
                {"extra": {"degree": 2}},
            ),
        )
    )
    d = [[f(1), v, f(1) / (1 + v), v * v] for v in x]
    cases.append(lin_case("linear_model", "linear_model", (x, y2, sy), d))
    # GLS: the covariance of y is a dyadic Gram matrix plus a diagonal.
    n = 6
    xs = x[:n]
    g = [[f((i * 3 + j * 5) % 7 - 3, 8) for j in range(2)] for i in range(n)]
    cov_y = [
        [
            f(sum(g[i][k] * g[j][k] for k in range(2)))
            + (f(1, 4) + f(i, 16) if i == j else f(0))
            for j in range(n)
        ]
        for i in range(n)
    ]
    design = [[f(1), v] for v in xs]
    cases.append(
        lin_case(
            "gls",
            "gls",
            (xs, y[:n], None),
            design,
            {"winv": solve_inv(cov_y), "covy": cov_y},
        )
    )
    # York line: x and y uncertain, without and with correlation.
    base = [f(2, 1) + f(7, 4) * v for v in x[:7]]
    yy = [base[i] + f((-1) ** i * (i % 4 + 1), 8) for i in range(7)]
    xx = [x[i] + f((-1) ** (i + 1) * (i % 3 + 1), 16) for i in range(7)]
    sx = [f(1, 4) + f(i % 3, 16) for i in range(7)]
    sy7 = [f(1, 2) + f(i % 2, 8) for i in range(7)]
    cases.append(york_case("york", (xx, yy, sx, sy7, [f(0)] * 7)))
    rho = [f(((i % 3) - 1) * 3, 16) for i in range(7)]
    cases.append(york_case("york_corr", (xx, yy, sx, sy7, rho)))
    header = {
        "generator": "gen_fit.py",
        "version": VERSION,
        "backend": "fractions; mpmath " + mpmath.__version__,
        "precision": "exact rational; 50 decimal digits",
        "date": date,
        "tolerance_rel": 1e-9,
        "note": "tolerance_rel is relative to the largest absolute entry of each compared group",
    }
    OUT.write_text(json.dumps({"header": header, "cases": cases}, indent=1) + "\n")


main()
