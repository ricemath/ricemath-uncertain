"""Reference values for src/combine.rs. Shares no code with the crate.

Mean, chi2 and u^2 are exact rational numbers (fractions); square roots are mpmath 1.3.0 at
50 digits. Inputs are dyadic numbers (exact in binary), so the crate and this script read the
same data. 40 plain cases (n = 1 to 50, uncertainties over 6 decades, equal values, one strong
outlier) and 20 correlated cases (V = B B' + positive diagonal from integer B, solved exactly).
The p-value is not made: the crate has no chi-square distribution function.
Usage: python3 -I tools/oracle/gen_combine.py [--date YYYY-MM-DD]
"""
import argparse
import json
from collections.abc import Sequence
from fractions import Fraction
from pathlib import Path

import mpmath

F = Fraction

PREC_BITS = 170  # about 50 decimal digits
VERSION = "1"
OUT = Path(__file__).resolve().parents[2] / "tests" / "fixtures" / "combine.json"


def dec(f: Fraction | int) -> str:
    """Decimal string of a fraction at 50 digits."""
    return str(mpmath.mpf(f.numerator) / f.denominator)


def msqrt(f: Fraction) -> str:
    """Square root of a fraction as a decimal string at 50 digits."""
    return str(mpmath.sqrt(mpmath.mpf(f.numerator) / f.denominator))


def solve(a: Sequence[Sequence[Fraction | int]], b: Sequence[Fraction | float]) -> list[Fraction]:
    """Solve a x = b exactly (Gauss-Jordan on Fractions)."""
    n = len(a)
    m = [[F(v) for v in (*row, b[i])] for i, row in enumerate(a)]
    for c in range(n):
        p = next(r for r in range(c, n) if m[r][c] != 0)
        m[c], m[p] = m[p], m[c]
        d = m[c][c]
        m[c] = [v / d for v in m[c]]
        for r in range(n):
            if r != c and m[r][c] != 0:
                f = m[r][c]
                m[r] = [v - f * w for v, w in zip(m[r], m[c], strict=True)]
    return [m[i][n] for i in range(n)]


def result(mean: Fraction, u2: Fraction, chi2: Fraction, n: int) -> dict:
    """Return the result fields shared by the plain and the correlated cases."""
    dof = n - 1
    birge2 = chi2 / dof if dof else F(1)
    return {"mean": dec(mean), "u_internal": msqrt(u2), "chi2": dec(chi2), "dof": dof,
            "birge_ratio": msqrt(birge2), "u_external": msqrt(u2 * birge2),
            "u_scaled": msqrt(u2 * max(F(1), birge2))}


def plain_case(name: str, x: list[Fraction], u: list[Fraction]) -> dict:
    """One case with independent values."""
    w = [1 / (s * s) for s in u]
    sw = sum(w)
    mean = sum(wi * xi for wi, xi in zip(w, x, strict=True)) / sw
    chi2 = sum(wi * (xi - mean) ** 2 for wi, xi in zip(w, x, strict=True))
    case = {"name": name, "kind": "plain", "x": [dec(v) for v in x], "u": [dec(v) for v in u],
            "weights": [dec(v / sw) for v in w]}
    case.update(result(F(mean), F(1 / sw), F(chi2), len(x)))
    return case


def corr_case(name: str, x: Sequence[Fraction], v: Sequence[Sequence[Fraction | int]]) -> dict:
    """One case with a full covariance matrix."""
    n = len(x)
    y = solve(v, [F(1)] * n)
    z = solve(v, x)
    sy = sum(y)
    mean = sum(z) / sy
    r = [xi - mean for xi in x]
    vr = solve(v, r)
    chi2 = sum(a * b for a, b in zip(r, vr, strict=True))
    case = {"name": name, "kind": "correlated", "x": [dec(a) for a in x],
            "cov": [dec(c) for row in v for c in row]}
    case.update(result(F(mean), F(1 / sy), F(chi2), n))
    return case


def main() -> None:
    """Write tests/fixtures/combine.json."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--date", default="2026-12-24")
    date = ap.parse_args().date
    cases = []
    sizes = [1, 2, 2, 3, 3, 4, 5, 6, 7, 8, 9, 10, 12, 14, 16, 18, 20, 23, 26, 30, 34, 38, 42, 46,
             50]
    for k, n in enumerate(sizes):
        # uncertainties k2 * 2^e with e in -10..9: about six decades
        u = [F(1 + (i * 3 + k) % 7) * F(2) ** (((i * 5 + k * 3) % 20) - 10) for i in range(n)]
        x = [F(100 + (i * 7 + k) % 13 - 6, 4) + u[i] * F((i * 11 + k) % 5 - 2, 4) for i in range(n)]
        cases.append(plain_case(f"spread_{k}_n{n}", x, u))
    for k, n in enumerate([2, 5, 9, 20, 50]):
        u = [F(1 + i % 4, 8) for i in range(n)]
        cases.append(plain_case(f"equal_{k}_n{n}", [F(37, 8)] * n, u))
    for k, n in enumerate([3, 6, 10, 20, 30]):
        u = [F(1 + (i + k) % 3, 16) * F(2) ** (i % 4) for i in range(n)]
        x = [F(20) + F((i % 3) - 1, 16) for i in range(n)]
        x[n // 2] += F(50 + k)
        cases.append(plain_case(f"outlier_{k}_n{n}", x, u))
    for k in range(5):  # 25 + 5 + 5 + 5 = 40; wide weights
        n = 4 + k
        u = [F(1, 2 ** (3 * i + 1)) * (1 + k) for i in range(n)]
        x = [F(5 * k + i, 2) for i in range(n)]
        cases.append(plain_case(f"decades_{k}_n{n}", x, u))
    for k in range(20):
        n = 2 + k % 5
        m = 1 + k % 3
        b = [[F((i * 5 + j * 3 + k * 7) % 7 - 3) for j in range(m)] for i in range(n)]
        v = [[sum(b[i][t] * b[j][t] for t in range(m)) + (F(1 + (i + k) % 5) if i == j else 0)
              for j in range(n)] for i in range(n)]
        x = [F(10 + (i * 3 + k) % 9 - 4, 2) for i in range(n)]
        cases.append(corr_case(f"corr_{k}_n{n}", x, v))
    header = {"generator": "gen_combine.py", "version": VERSION,
              "backend": "fractions; mpmath " + mpmath.__version__,
              "precision": "exact rational; 50 decimal digits", "date": date,
              "tolerance_rel": 1e-13,
              "note": ("tolerance_rel is relative to each value; a reference 0 must come out "
                       "within tolerance_rel of 0 in absolute terms (rounding of the mean "
                       "leaves about 1e-28 in chi2)")}
    OUT.write_text(json.dumps({"header": header, "cases": cases}, indent=1) + "\n")


if __name__ == "__main__":
    with mpmath.workprec(PREC_BITS):
        main()
