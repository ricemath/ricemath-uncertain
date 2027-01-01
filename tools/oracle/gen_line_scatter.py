"""Reference values for src/line_scatter.rs (route O: mpmath, 50 digits, no Rust code).

Writes tests/fixtures/line_scatter.json. Version 1. Seed 20261224.
Each case has the inputs (exact dyadic numbers) and the answers as decimal strings.
The BCES lines follow Akritas & Bershady 1996 (arXiv:astro-ph/9605002) Eq. 9-14, 22-31; the
likelihood maximum is found with mpmath findroot on the numerical derivatives of the
log-likelihood, so it shares no equation with the Rust gradient.
"""
import json
import random
from functools import partial
from pathlib import Path
from typing import Any

from mpmath import diff, findroot, log, mp, mpf, pi, sqrt

mp.dps = 50  # 50 digits
assert mp.dps == 50
MP = Any  # an mpmath number
SEEDED = random.Random  # a seeded generator for a reproducible fixture, not for security
rng = SEEDED(20261224)


def dy(k: int, d: int) -> float:
    """Return a dyadic number."""
    return rng.randint(-k, k) / d


def make(
    n: int, scatter: float, *, with_rho: bool
) -> tuple[list[float], list[float], list[float], list[float], list[float] | None]:
    """Return x, y, sx, sy and rho of one case."""
    x = [i * 0.5 + dy(3, 8) for i in range(n)]
    sx = [0.25 + rng.randint(0, 4) / 8 for _ in range(n)]
    sy = [0.25 + rng.randint(0, 4) / 8 for _ in range(n)]
    y = [1.0 + 0.75 * x[i] + scatter * dy(8, 8) + sy[i] * dy(4, 8) for i in range(n)]
    rho = [rng.randint(-3, 3) / 8 for _ in range(n)] if with_rho else None
    return x, y, sx, sy, rho


def bces(
    x: list[float], y: list[float], sx: list[float], sy: list[float], rho: list[float] | None
) -> dict:
    """Return the four BCES lines with their covariances."""
    n = len(x)
    X = [mpf(v) for v in x]
    Y = [mpf(v) for v in y]
    V11 = [mpf(v) ** 2 for v in sx]
    V22 = [mpf(v) ** 2 for v in sy]
    V12 = [mpf(rho[i]) * mpf(sx[i]) * mpf(sy[i]) if rho else mpf(0) for i in range(n)]
    m1 = sum(X) / n
    m2 = sum(Y) / n
    S11 = sum((a - m1) ** 2 for a in X) - sum(V11)
    S22 = sum((b - m2) ** 2 for b in Y) - sum(V22)
    S12 = sum((X[i] - m1) * (Y[i] - m2) for i in range(n)) - sum(V12)
    b1 = S12 / S11
    b2 = S22 / S12
    b3 = (b1 * b2 - 1 + sqrt((1 + b1 ** 2) * (1 + b2 ** 2))) / (b1 + b2)
    d = b2 - 1 / b1
    g = 1 if b1 > 0 else -1
    b4 = (d + g * sqrt(4 + d * d)) / 2
    a1 = m2 - b1 * m1
    a2 = m2 - b2 * m1
    xi1 = [((X[i] - m1) * (Y[i] - b1 * X[i] - a1) + b1 * V11[i] - V12[i]) / (S11 / n)
           for i in range(n)]
    xi2 = [((Y[i] - m2) * (Y[i] - b2 * X[i] - a2) + b2 * V12[i] - V22[i]) / (S12 / n)
           for i in range(n)]
    D = (b1 + b2) * sqrt((1 + b1 ** 2) * (1 + b2 ** 2))
    R = sqrt(4 + d * d)
    out = {}
    bisector_xi = [(1 + b2 ** 2) * b3 / D * xi1[i] + (1 + b1 ** 2) * b3 / D * xi2[i]
                   for i in range(n)]
    orthogonal_xi = [abs(b4) / (b1 ** 2 * R) * xi1[i] + abs(b4) / R * xi2[i] for i in range(n)]
    for name, b, xi in (
        ("YOnX", b1, xi1), ("XOnY", b2, xi2),
        ("Bisector", b3, bisector_xi),
        ("Orthogonal", b4, orthogonal_xi),
    ):
        a = m2 - b * m1
        ze = [Y[i] - b * X[i] - m1 * xi[i] for i in range(n)]
        mx = sum(xi) / n
        mz = sum(ze) / n
        vb = sum((v - mx) ** 2 for v in xi) / n ** 2
        va = sum((v - mz) ** 2 for v in ze) / n ** 2
        cab = sum((xi[i] - mx) * (ze[i] - mz) for i in range(n)) / n ** 2
        known = sum(V22[i] + b * b * V11[i] - 2 * b * V12[i] for i in range(n)) / n
        rss = sum((Y[i] - a - b * X[i]) ** 2 for i in range(n)) / n
        out[name] = {"params": [str(a), str(b)], "cov": [str(va), str(cab), str(cab), str(vb)],
                     "intrinsic_variance": str(rss - known)}
    return out


Data = tuple[list[float], list[float], list[float], list[float], list[float] | None]


def lnl(data: Data, a: MP, b: MP, s: MP) -> MP:
    """Return the log-likelihood at (a, b, s) for data = (x, y, sx, sy, rho)."""
    x, y, sx, sy, rho = data
    tot = mpf(0)
    for i in range(len(x)):
        c = mpf(rho[i]) * mpf(sx[i]) * mpf(sy[i]) if rho else 0
        v = mpf(sy[i]) ** 2 + b * b * mpf(sx[i]) ** 2 - 2 * b * c + s
        r = mpf(y[i]) - a - b * mpf(x[i])
        tot += log(2 * pi * v) + r * r / v
    return -tot / 2


def chi2(data: Data, a: MP, b: MP, s: MP) -> MP:
    """Return the chi-square at (a, b, s) for data = (x, y, sx, sy, rho)."""
    x, y, sx, sy, rho = data
    tot = mpf(0)
    for i in range(len(x)):
        c = mpf(rho[i]) * mpf(sx[i]) * mpf(sy[i]) if rho else 0
        v = mpf(sy[i]) ** 2 + b * b * mpf(sx[i]) ** 2 - 2 * b * c + s
        r = mpf(y[i]) - a - b * mpf(x[i])
        tot += r * r / v
    return tot


def ml(
    x: list[float], y: list[float], sx: list[float], sy: list[float], rho: list[float] | None
) -> MP:
    """Return the maximum-likelihood point (a, b, s) found by findroot."""
    f = partial(lnl, (x, y, sx, sy, rho))

    return findroot([lambda a, b, s: diff(f, (a, b, s), (1, 0, 0)),
                     lambda a, b, s: diff(f, (a, b, s), (0, 1, 0)),
                     lambda a, b, s: diff(f, (a, b, s), (0, 0, 1))],
                    (mpf(1), mpf(3) / 4, mpf(1) / 4), tol=mpf(10) ** -16, maxsteps=200,
                    verify=False)


def main() -> None:
    """Write the stored table in tests/fixtures/."""
    cases = []
    setups = [(12, False, 3.0), (15, True, 2.5), (20, True, 3.5)]
    for k, (n, with_rho, scatter) in enumerate(setups):
        x, y, sx, sy, rho = make(n, scatter, with_rho=with_rho)
        data = (x, y, sx, sy, rho)
        case = {"id": k, "x": x, "y": y, "sx": sx, "sy": sy, "rho": rho,
                "bces": bces(x, y, sx, sy, rho)}
        a, b, s = mpf(1), mpf(3) / 4, mpf(1) / 8
        case["eval"] = {"a": 1.0, "b": 0.75, "eps": float(sqrt(s)),
                        "eps_exact": "0.35355339059327376220042218105242451964241796884424",
                        "chi2": str(chi2(data, a, b, mpf(sqrt(s)) ** 2)),
                        "ln_likelihood": str(lnl(data, a, b, mpf(sqrt(s)) ** 2))}
        case["eval"]["eps"] = float(sqrt(s))
        sol = ml(x, y, sx, sy, rho)
        case["ml"] = {"a": str(sol[0]), "b": str(sol[1]), "s": str(sol[2]),
                      "ln_likelihood": str(lnl(data, sol[0], sol[1], sol[2]))}
        cases.append(case)
    header = {"generator": "tools/oracle/gen_line_scatter.py", "version": 1,
              "backend": "mpmath 1.3.0", "precision": 50, "date": "2026-12-24",
              "tolerance_rel": 1e-7}
    with Path("tests/fixtures/line_scatter.json").open("w") as fh:
        json.dump({"header": header, "cases": cases}, fh, indent=1)


if __name__ == "__main__":
    main()
