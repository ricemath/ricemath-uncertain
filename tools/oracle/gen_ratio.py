"""Reference values for src/ratio.rs. Shares no code with the crate.

The interval of a ratio a / b is every r with A r^2 - 2 B r + C <= 0 (A, B, C and the sign of
D = B^2 - A C are exact Fractions of dyadic inputs, so the kind is exact); the limits are the
roots, with the square root from mpmath 1.3.0 at 50 digits. Cases: all five kinds, correlation
-1, 0, 1/2 and 1, very small uncertainties, scales near 1e200 and 1e-200 (f64 only), and a
near A = 0. An input is dyadic, so the crate and this script read the same number. A case is
marked f32 when every input is exact in f32 and the scale is inside the f32 range.
Usage: python3 -I tools/oracle/gen_ratio.py [--date YYYY-MM-DD]
"""
import argparse
import json
import struct
from fractions import Fraction
from pathlib import Path

import mpmath

F = Fraction
PREC_BITS = 170  # about 50 decimal digits
VERSION = "1"
OUT = Path(__file__).resolve().parents[2] / "tests" / "fixtures" / "ratio.json"

# (a, u_a, b, u_b): ordinary, large-uncertainty-of-b, tiny-uncertainty and sign-change cases.
BASES = [
    (F(10), F(1, 2), F(4), F(13, 16)),
    (F(10), F(1, 2), F(4), F(5, 2)),
    (F(1), F(1), F(1), F(1)),
    (F(3), F(1, 4), F(-5), F(1, 2)),
    (F(-7), F(1, 2), F(2), F(1, 8)),
    (F(0), F(1, 2), F(3), F(1)),
    (F(5), F(0), F(4), F(1, 2)),
    (F(5), F(1, 2), F(0), F(1, 2)),
    (F(5), F(1, 2), F(1, 2), F(1, 2)),
    (F(2), F(1, 4), F(1), F(3, 4)),
    (F(12), F(1, 2 ** 30), F(7), F(1, 2 ** 30)),
    (F(12), F(3, 2 ** 20), F(-7), F(5, 2 ** 24)),
    (F(9), F(0), F(3), F(0)),
]
CORRS = [F(-1), F(0), F(1, 2), F(1)]
KS = [F(2), F(3, 2), F(251, 128)]
SCALES = [(0, 0), (40, 40), (-40, -40), (30, -30), (664, 664), (-664, -664)]


def dec(f: object) -> str:
    """Decimal string at 50 digits."""
    val = mpmath.mpf(f.numerator) / f.denominator if isinstance(f, Fraction) else f
    return str(mpmath.nstr(val, 50, min_fixed=1, max_fixed=0))


def exact_f32(x: Fraction) -> bool:
    """Tell whether x is exactly an f32 number (and in the normal range)."""
    if x == 0:
        return True
    try:
        y = struct.unpack("f", struct.pack("f", float(x)))[0]
    except (OverflowError, struct.error):
        return False
    return F(y) == x and abs(x) > F(1, 2 ** 100) and abs(x) < F(2 ** 100)


def solve(row: tuple, corr: Fraction, k: Fraction) -> tuple:
    """Return (kind, fields) of the interval, exact classification, mpmath roots."""
    a, ua, b, ub = row
    c = corr * ua * ub
    big_a = b * b - k * k * ub * ub
    big_b = a * b - k * k * c
    big_c = a * a - k * k * ua * ua
    d = big_b * big_b - big_a * big_c
    if big_a == 0:
        if big_b == 0:
            return "Unlimited", {}
        x = (mpmath.mpf(big_c.numerator) / big_c.denominator
             / (2 * big_b.numerator) * big_b.denominator)
        return ("AtLeast" if big_b > 0 else "AtMost"), {"x": dec(x)}
    if big_a < 0 and d <= 0:
        return "Unlimited", {}
    root = mpmath.sqrt(mpmath.mpf(d.numerator) / d.denominator) if d > 0 else mpmath.mpf(0)
    bm = mpmath.mpf(big_b.numerator) / big_b.denominator
    am = mpmath.mpf(big_a.numerator) / big_a.denominator
    cm = mpmath.mpf(big_c.numerator) / big_c.denominator
    t = bm + (-root if big_b < 0 else root)
    r1 = t / am
    r2 = cm / t if t != 0 else mpmath.mpf(0)
    lo, hi = min(r1, r2), max(r1, r2)
    if big_a > 0:
        return "Bounded", {"lower": dec(lo), "upper": dec(hi)}
    return "Outside", {"at_most": dec(lo), "at_least": dec(hi)}


def scaled(v: Fraction, s: int) -> Fraction:
    """Multiply v by 2^s exactly."""
    return Fraction(v * (F(2) ** s))


def scale_fields(fields: dict, e: int) -> dict:
    """Scale the limits of a case: the oracle roots were found for scale 0, so multiply by 2^e."""
    return {key: dec(mpmath.mpf(val) * mpmath.mpf(2) ** e) for key, val in fields.items()}


def build_rows() -> list:
    """Named (a, u_a, b, u_b) rows: the bases, then A = 0 and near A = 0."""
    rows = [(f"base{i}", *base) for i, base in enumerate(BASES)]
    for k in KS:
        for sgn, tag in ((1, "pos"), (-1, "neg")):
            ub = F(1, 2)
            rows.extend((
                (f"a_zero_{tag}_k{k.numerator}", F(6), F(1, 4), sgn * k * ub, ub),
                (f"a_near_zero_{tag}_k{k.numerator}", F(6), F(1, 4),
                 sgn * k * ub * (1 + F(1, 2 ** 6)), ub)))
    return rows


def skip(corr: Fraction, k: Fraction, st: tuple, *, a_zero_u: bool, b_zero: bool) -> bool:
    """Tell whether a combination of correlation, k and scales is left out."""
    s, t = st
    if (s, t) != (0, 0) and (corr != F(1, 2) or k != F(2)):
        return True  # scales: one correlation and one k only
    return b_zero or (corr in (F(1), F(-1)) and a_zero_u)


def make_case(name: str, row: tuple, corr: Fraction, k: Fraction, st: tuple) -> dict | None:
    """Build one fixture case, or None for a skipped combination."""
    s, t = st
    a, ua, b, ub = row
    aa, uua, bb, uub = scaled(a, s), scaled(ua, s), scaled(b, t), scaled(ub, t)
    if skip(corr, k, st, a_zero_u=0 in (ua, ub), b_zero=bb == uub == 0):
        return None
    kind, fields = solve((a, ua, b, ub), corr, k)
    f32 = all(exact_f32(x) for x in (aa, uua, bb, uub)) and abs(s) <= 40
    head = {"name": f"{name}_c{corr}_k{k}_s{s}_{t}", "a": dec(aa),
            "u_a": dec(uua), "b": dec(bb), "u_b": dec(uub),
            "correlation": dec(corr), "k": dec(k), "kind": kind,
            "scale_exp": s - t, "f32": f32}
    return head | scale_fields(fields, s - t)


def main() -> None:
    """Write the fixture file."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", default="2026-12-25")
    date = parser.parse_args().date
    made = [make_case(name, tuple(row), corr, k, st)
            for name, *row in build_rows()
            for corr in CORRS for k in KS for st in SCALES]
    cases = [c for c in made if c is not None]
    assert {c["kind"] for c in cases} == {"Bounded", "Outside", "AtMost", "AtLeast", "Unlimited"}
    header = {"generator": "gen_ratio.py", "version": VERSION,
              "backend": "fractions; mpmath " + mpmath.__version__,
              "precision": "exact classification; limits at 50 decimal digits", "date": date,
              "tolerance_rel_f64": 1e-9, "tolerance_rel_f32": 2e-2,
              "note": ("tolerance is relative to the larger of the two limits in absolute value; "
                       "f32 only for cases marked f32; the f32 value of a limit near a pole "
                       "(a case named a_near_zero) is the least accurate")}
    OUT.write_text(json.dumps({"header": header, "cases": cases}, indent=1) + "\n")


if __name__ == "__main__":
    with mpmath.workprec(PREC_BITS):
        main()
