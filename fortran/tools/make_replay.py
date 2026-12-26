"""Write the replay file of the Fortran tests from the repository's case files.

Usage: make_replay.py REPO_ROOT OUTPUT_FILE
Each line holds one single-function case: source, id, name, input index 1, input
index 2 (-1 if none), constant (0 if none), n, n nominals, n*n covariances,
expected nominal, expected standard deviation, relative tolerance. Cases with an
undefined derivative, and composed cases, are left out.
"""

import json
import sys
from itertools import chain
from pathlib import Path

MATH = ("cases_math.json", "math_o.jsonl")
ARITH = ("cases_arith.json", "arith_o.jsonl")


def rows_of(path: Path) -> tuple[dict, dict]:
    """Return the header and the rows by id of a result file."""
    lines = path.read_text().splitlines()
    return json.loads(lines[0]), {r["id"]: r for r in map(json.loads, lines[1:])}


def lines_for(root: Path, cases_name: str, rows_name: str) -> list[str]:
    """Return the replay lines of one case file."""
    cases = json.loads((root / "tools/oracle" / cases_name).read_text())["cases"]
    header, rows = rows_of(root / "tests/fixtures" / rows_name)
    out = []
    for case in cases:
        expr = case["expression"]
        row = rows[case["id"]]
        args = expr["args"]
        if case.get("composed") or row.get("o_outcome", "values") != "values":
            continue
        if not all("input" in a or "constant" in a for a in args):
            continue
        inputs = [a["input"] for a in args if "input" in a]
        consts = [a["constant"] for a in args if "constant" in a]
        tol = header.get("tolerance_rel_by_function", {}).get(
            case.get("function", ""), header["tolerance_rel"]
        )
        cov = [v for r in case["covariance"] for v in r]
        fields = [
            cases_name[6:10],
            case["id"],
            expr["op"],
            inputs[0] + 1,
            inputs[1] + 1 if len(inputs) > 1 else -1,
            repr(float(consts[0])) if consts else "0.0",
            len(case["nominals"]),
            *[repr(float(v)) for v in case["nominals"]],
            *[repr(float(v)) for v in cov],
            row["nominal"],
            row["std_dev"],
            repr(float(tol)),
        ]
        out.append(" ".join(str(f) for f in fields))
    return out


def record(tag: str, inputs: list, expected: list, tol: float) -> str:
    """Return one stats line: tag, input count, expected count, the numbers, the tolerance."""
    flat_in = [float(v) for v in inputs]
    flat_ex = [float(v) for v in expected]
    numbers = " ".join(repr(v) for v in flat_in + flat_ex)
    return f"{tag} {len(flat_in)} {len(flat_ex)} {numbers} {tol!r}"


def stats_lines(root: Path) -> list[str]:
    """Return the replay lines of the fit, weighted-mean and line-fit fixtures."""
    fixtures = root / "tests/fixtures"
    out = []
    combine = json.loads((fixtures / "combine.json").read_text())
    tol = combine["header"]["tolerance_rel"]
    for c in combine["cases"]:
        n = len(c["x"])
        head = [c["mean"], c["u_internal"], c["chi2"], c["dof"], c["birge_ratio"], c["u_external"]]
        if c["kind"] == "plain":
            out.append(record("plain", [n, *c["x"], *c["u"]],
                              [*head, c["u_scaled"], *c["weights"]], tol))
        else:
            out.append(record("corr", [n, *c["x"], *c["cov"]], head, tol))
    fit = json.loads((fixtures / "fit.json").read_text())
    tol = fit["header"]["tolerance_rel"]
    tags = {"weighted_line": "wline", "york": "york", "polynomial": "poly",
            "linear_model": "lmodel", "gls": "gls"}
    for c in fit["cases"]:
        n, kind = len(c["x"]), c["kind"]
        if kind == "weighted_line":
            extra = [*c["x"], *c["y"], *c["sy"]]
        elif kind == "york":
            extra = [*c["x"], *c["y"], *c["sx"], *c["sy"], *c["rho"]]
        elif kind == "polynomial":
            extra = [c["degree"], *c["x"], *c["y"], *c["sy"]]
        elif kind == "linear_model":
            extra = [c["p"], *c["x"], *c["y"], *c["sy"], *c["design"]]
        else:
            extra = [c["p"], *c["x"], *c["y"], *c["covy"], *c["design"]]
        out.append(record(tags[kind], [n, *extra],
                          [*c["params"], *c["cov"], c["chi2"], c["dof"]], tol))
    scatter = json.loads((fixtures / "line_scatter.json").read_text())
    tol = scatter["header"]["tolerance_rel"]
    for c in scatter["cases"]:
        rho = c["rho"]
        data = [
            len(c["x"]), 0 if rho is None else 1,
            *c["x"], *c["y"], *c["sx"], *c["sy"], *(rho or []),
        ]
        bces = []
        for name in ("YOnX", "XOnY", "Bisector", "Orthogonal"):
            b = c["bces"][name]
            bces += [*b["params"], *b["cov"], b["intrinsic_variance"]]
        out.append(record("bces", data, bces, tol))
        e = c["eval"]
        out.append(
            record("eval", [*data, e["a"], e["b"], e["eps"]],
                   [e["chi2"], e["ln_likelihood"]], 1e-12)
        )
        m = c["ml"]
        out.append(record("ml", data, [m["a"], m["b"], m["s"], m["ln_likelihood"]], tol))
    bayes = json.loads((fixtures / "line_bayes.json").read_text())
    c = bayes["chain"]
    upper = [1 if u else 0 for u in c["upper"]]
    rows = list(chain.from_iterable(c["chain"]))
    out.append(record("chain", [len(c["x"]), c["seed"], c["components"], *c["x"], *c["y"], *c["sx"],
                                *c["sy"], *c["rho"], *upper], rows, bayes["tolerance_chain_rel"]))
    return out + ratio_lines(root)


KINDS = {"Bounded": 0, "Outside": 1, "AtMost": 2, "AtLeast": 3, "Unlimited": 4}


def ratio_lines(root: Path) -> list[str]:
    """Return one stats line per ratio interval case: six inputs, then kind, low and high.

    An absent limit is written as nan. The tolerance is the f64 value of the fixture header.
    """
    fixture = json.loads((root / "tests/fixtures/ratio.json").read_text())
    tol = fixture["header"]["tolerance_rel_f64"]
    out = []
    for c in fixture["cases"]:
        nan = float("nan")
        kind = c["kind"]
        if kind == "Bounded":
            low, high = float(c["lower"]), float(c["upper"])
        elif kind == "Outside":
            low, high = float(c["at_most"]), float(c["at_least"])
        elif kind == "AtMost":
            low, high = nan, float(c["x"])
        elif kind == "AtLeast":
            low, high = float(c["x"]), nan
        else:
            low, high = nan, nan
        inputs = [c[k] for k in ("a", "u_a", "b", "u_b", "correlation", "k")]
        out.append(record("ratio", inputs, [KINDS[kind], low, high], tol))
    return out


def main() -> None:
    """Write the replay file and, next to it, replay_stats.txt."""
    root, target = Path(sys.argv[1]), Path(sys.argv[2])
    lines = lines_for(root, *MATH) + lines_for(root, *ARITH)
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_text("\n".join(lines) + "\n")
    stats = stats_lines(root)
    target.with_name("replay_stats.txt").write_text("\n".join(stats) + "\n")
    print(f"replay file: {len(lines)} cases, {len(stats)} stats cases")


if __name__ == "__main__":
    main()
