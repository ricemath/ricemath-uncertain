"""Oracle rows of the ratio interval (tests/fixtures/ratio.json) for any binding form."""

import json
import math
from pathlib import Path
from types import ModuleType

ROOT = Path(__file__).resolve().parents[2]


def load() -> dict:
    """Return the fixture: header and cases."""
    return json.loads((ROOT / "tests" / "fixtures" / "ratio.json").read_text())


def want(case: dict) -> tuple[float | None, float | None]:
    """Return the expected (low, high) of a row; None for a limit that does not exist."""
    f = float
    kind = case["kind"]
    if kind == "Bounded":
        return f(case["lower"]), f(case["upper"])
    if kind == "Outside":
        return f(case["at_most"]), f(case["at_least"])
    if kind == "AtMost":
        return None, f(case["x"])
    if kind == "AtLeast":
        return f(case["x"]), None
    return None, None


def replay(module: ModuleType) -> int:
    """Replay every row through `module.ratio_interval`; return the row count."""
    fixture = load()
    tol = fixture["header"]["tolerance_rel_f64"]
    for case in fixture["cases"]:
        got = module.ratio_interval(
            *(float(case[key]) for key in ("a", "u_a", "b", "u_b", "correlation", "k"))
        )
        assert got.kind == case["kind"], case["name"]
        low, high = want(case)
        present = [v for v in (low, high) if v is not None]
        scale = max((abs(v) for v in present), default=0.0)
        for g, w in ((got.low, low), (got.high, high)):
            if w is None:
                assert g is None, case["name"]
            else:
                assert g is not None
                assert math.isclose(g, w, rel_tol=0.0, abs_tol=tol * scale), case[
                    "name"
                ]
    return len(fixture["cases"])
