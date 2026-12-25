"""Reference texts for src/format.rs. Shares no code with the crate.

Python `decimal`: the exact decimal value of a float is `Decimal(float)`; rounding is exact
(ROUND_HALF_EVEN, a context with enough digits for every double). The uncertainty is rounded to
`digits` significant digits; a carry keeps `digits` digits; the value is rounded to the same
place; both share one exponent.
Usage: python3 -I tools/oracle/gen_format.py [--date YYYY-MM-DD]
Writes tests/fixtures/format.json: a header line, then one JSON case per line.
"""

import argparse
import json
import math
import random
from decimal import ROUND_HALF_EVEN, Context, Decimal, setcontext
from pathlib import Path

VERSION = "1"
OUT = Path(__file__).resolve().parents[2] / "tests" / "fixtures" / "format.json"
setcontext(Context(prec=4000, rounding=ROUND_HALF_EVEN))
ONE = Decimal(1)
SEEDED = random.Random  # a seeded generator for a reproducible fixture, not for security


def quant(x: Decimal, place: int) -> Decimal:
    """Round the exact decimal x to a multiple of 10**place (half to even)."""
    return x.quantize(ONE.scaleb(place), rounding=ROUND_HALF_EVEN)


def fixed(x: Decimal) -> str:
    """Plain digits of a Decimal, no exponent."""
    return format(x, "f")


def exp_suffix(style: str, e: int) -> str:
    """Return the exponent suffix of the given style."""
    if style == "Latex":
        return f" \\times 10^{{{e}}}"
    return f"e{'-' if e < 0 else '+'}{abs(e):02d}"


def round_pair(v: float, u: float, digits: int) -> tuple[Decimal, Decimal, int]:
    """Return (rv, ru, place) as non-negative Decimals at the common place."""
    du = Decimal(u)
    lu = du.adjusted()
    place = lu - (digits - 1)
    ru = quant(du, place)
    if ru.adjusted() > lu:
        place += 1
        ru = quant(du, place)
    return quant(Decimal(abs(v)), place), ru, place


def pick_exp(rv: Decimal, ru: Decimal, exponent: str) -> int | None:
    """Return the decimal exponent for the mode, or None for no exponent."""
    m = ru.adjusted()
    if rv != 0:
        m = max(m, rv.adjusted())
    if exponent == "Never":
        return None
    if exponent == "Always":
        return m
    if exponent == "Auto":
        return m if (m < -5 or m > 15) else None
    return (m // 3) * 3


def render(case: tuple[float, float, int, str, str, bool]) -> str:
    """Return the expected text of one case (v, u, digits, style, exponent, always_sign)."""
    v, u, digits, style, exponent, always_sign = case
    rv, ru, place = round_pair(v, u, digits)
    e = pick_exp(rv, ru, exponent)
    shift = e or 0
    sign = "-" if math.copysign(1.0, v) < 0 else ("+" if always_sign else "")
    vs = fixed(rv.scaleb(-shift).quantize(ONE.scaleb(place - shift)))
    uq = ru.scaleb(-shift).quantize(ONE.scaleb(place - shift))
    group = e is not None and style in ("PlusMinus", "PlusMinusSign", "Latex")
    pre, post = ("(", ")") if group else ("", "")
    suffix = exp_suffix(style, e) if e is not None else ""
    if style == "Parenthesis":
        coef = str(int(ru.scaleb(-place)))
        us = coef if place - shift < 0 and len(coef) <= -(place - shift) else fixed(uq)
        return sign + vs + "(" + us + ")" + suffix
    if style == "Percent":
        if v == 0:
            return sign + vs + suffix + " ± inf %"
        rel = float(u) / abs(v) * 100.0
        if math.isinf(rel):
            return sign + vs + suffix + " ± inf %"
        d = Decimal(rel)
        p = d.adjusted() - 1
        r = quant(d, p)
        if r.adjusted() > d.adjusted():
            r = quant(d, p + 1)
        return sign + vs + suffix + " ± " + fixed(r) + " %"
    sep = {"PlusMinus": "+/-", "PlusMinusSign": " ± ", "Latex": " \\pm "}[style]
    return pre + sign + vs + sep + fixed(uq) + post + suffix


def signed(v: float, x: Decimal) -> str:
    """Return x with the sign of v, also for negative zero."""
    return ("-" if math.copysign(1.0, v) < 0 else "") + str(x)


def cases(rng: random.Random) -> list[tuple[float, float, int, str, str, bool]]:
    """Return the list of (v, u, digits, style, exponent, always_sign) cases."""
    out = []
    vals = [
        (0.2, 0.01),
        (0.125, 0.01),
        (0.135, 0.0125),
        (1.234, 0.056),
        (123400.0, 5600.0),
        (0.5, 0.0996),
        (0.5, 0.0995),
        (1.0, 0.95),
        (1.0, 0.995),
        (1.0, 9.96),
        (12.3, 1.5),
        (0.0, 0.5),
        (-0.0, 0.5),
        (1e-300, 1e-301),
        (1e300, 3e298),
        (5e-324, 5e-324),
        (1.7976931348623157e308, 1e290),
        (0.001, 5.0),
        (9.96, 0.04),
        (0.125, 0.125),
        (2.5, 0.125),
        (3.5, 0.375),
        (1.0, 0.0625),
        (-4.5e-9, 1.25e-10),
    ]
    for v, u in vals:
        for digits in (1, 2, 3):
            for style in ("PlusMinus", "PlusMinusSign", "Parenthesis", "Latex", "Percent"):
                exponent = rng.choice(["Auto", "Never", "Always", "Engineering"])
                out.append((v, u, digits, style, exponent, rng.random() < 0.3))
    while len(out) < 700:
        sgn = rng.choice([-1.0, 1.0])
        v = sgn * 10 ** rng.uniform(-300, 300)
        u = abs(v) * 10 ** rng.uniform(-8, 1.5)
        if u == 0 or not math.isfinite(u):
            continue
        out.append(
            (
                v,
                u,
                rng.choice([1, 2, 3]),
                rng.choice(["PlusMinus", "PlusMinusSign", "Parenthesis", "Latex", "Percent"]),
                rng.choice(["Auto", "Never", "Always", "Engineering"]),
                rng.random() < 0.3,
            )
        )
    return out


def main() -> None:
    """Write tests/fixtures/format.json."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--date", default="2026-12-25")
    args = ap.parse_args()
    rng = SEEDED(20261225)  # fixed seed: the fixture must be reproducible
    head = {
        "generator": "gen_format.py",
        "version": VERSION,
        "backend": "python decimal",
        "precision": "exact (4000 digits, ROUND_HALF_EVEN)",
        "date": args.date,
        "tolerance": "exact text equality",
    }
    lines = [json.dumps(head)]
    for case in cases(rng):
        v, u, digits, style, exponent, sign = case
        rv, ru, _ = round_pair(v, u, digits)
        lines.append(
            json.dumps(
                {
                    "v": v,
                    "u": u,
                    "digits": digits,
                    "style": style,
                    "exponent": exponent,
                    "always_sign": sign,
                    "text": render(case),
                    "rv": signed(v, rv),
                    "ru": str(ru),
                },
                ensure_ascii=False,
            )
        )
    OUT.write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
