"""Generate the MATLAB bindings from the public C header."""

import argparse
import difflib
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
DEST = ROOT / "matlab/generated"
COPYRIGHT = "% Copyright (c) 2026 Kevin J. Rice\n"


# Data-array functions: name -> MATLAB argument names.
# mex_stats.h implements them by hand.
STATS = {
    "format": ["value", "uncertainty", "digits", "style", "exponent", "always_sign"],
    "parse": ["text", "implied_last_digit"],
    "fit_line_weighted": ["x", "y", "sy", "scale"],
    "fit_line_york": ["x", "y", "sx", "sy", "rho", "scale"],
    "fit_polynomial": ["x", "y", "sy", "degree", "scale"],
    "fit_linear_model": ["design", "y", "sy", "scale"],
    "fit_gls": ["design", "y", "cov_y", "scale"],
    "line_predict": ["params", "cov", "x"],
    "fit_line_bces": ["x", "y", "sx", "sy", "rho", "line"],
    "line_chi2": ["x", "y", "sx", "sy", "rho", "params", "intrinsic_sd"],
    "line_ln_likelihood": ["x", "y", "sx", "sy", "rho", "params", "intrinsic_sd"],
    "fit_line_scatter": ["x", "y", "sx", "sy", "rho"],
    "line_scatter_at_chi2": ["x", "y", "sx", "sy", "rho", "target_chi2"],
    "fit_line_scatter_ml": ["x", "y", "sx", "sy", "rho"],
    "fit_line_bayes": ["x", "y", "sx", "sy", "rho", "upper_limit", "options"],
    "weighted_mean": ["values", "u"],
    "weighted_mean_scaled": ["values", "u"],
    "weighted_mean_correlated": ["values", "cov"],
    "weights_of_mean": ["u"],
    "weighted_mean_of": ["values"],
    "ratio_interval": ["a", "u_a", "b", "u_b", "correlation", "k"],
    "ratio_interval_of": ["a", "b", "k"],
}


def adapter(name: str, params: list[str]) -> str:
    """Emit a typed C adapter; opaque handles never cross the MEX boundary."""
    output = params[-1]
    inputs = params[:-1]
    handle = "rm_uncertain **out" in output
    expressions = []
    for index, param in enumerate(inputs):
        value = f"args[{index}]"
        if "rm_uncertain *" in param:
            value = f"lookup({value})->value"
        elif "int32_t" in param:
            value = f"integer_arg({value})"
        expressions.append(value)
    expressions.append("&value")
    flag = "int32_t *" in output
    decl = "rm_uncertain *value = NULL" if handle else (
        "int32_t value = 0" if flag else "double value = 0.0"
    )
    shown = "retain(value)" if handle else ("(double)value" if flag else "value")
    return (
        f"static int32_t call_{name}(const double *args, double *out) {{\n"
        f"    {decl};\n"
        f"    int32_t status = rm_uncertain_{name}({', '.join(expressions)});\n"
        f"    if (status == 0) {{ *out = {shown}; }}\n"
        "    return status;\n}\n"
    )


def generate() -> tuple[dict[str, str], list[str], list[str]]:
    """Parse supported header signatures and produce the complete output set."""
    header = (ROOT / "capi/include/ricemath_uncertain.h").read_text()
    pattern = r"(?:int32_t|void|const char \*)\s*rm_uncertain_(\w+)\(([^;]+)\);"
    declarations = re.findall(pattern, header)
    files = {"miss_hit.cfg": "enable: false\n"}
    names, skipped, adapters, rows = [], [], [], []
    for name, signature in declarations:
        vector_args = (
            {
                "correlated_values": ["nominals", "cov"],
                "covariance_matrix": ["values"],
                "monte_carlo": ["inputs", "f", "samples", "seed"],
            }
            | STATS
        ).get(name)
        if not vector_args and any(
            token in signature
            for token in (
                "size_t", "mc_fn", "const double *", "rm_uncertain_ratio_result",
                "int64_t",
            )
        ):
            skipped.append(name)
            continue
        params = signature.split(", ")
        special = name in {"free", "version", "status_name"}
        inputs = ([] if signature == "void" else params) if special else params[:-1]
        names.append(name)
        args = vector_args or [re.search(r"(\w+)$", param)[1] for param in inputs]
        help_inputs = "".join(
            f"%   {arg}: "
            + ("opaque handle ID (unitless).\n" if "rm_uncertain" in param
               else "real array (caller units; angles in radians).\n")
            for arg, param in zip(args, inputs[:len(args)], strict=False)
        )
        output_help = ("text" if name in {"version", "status_name"}
                       else "double array; value operations return owned handle IDs")
        if name in STATS:
            help_inputs = ("%   Data vectors are real columns of one length n; "
                           "rho (and upper) may be []; "
                           "matrices are MATLAB matrices.\n"
                           "%   scale: 0 or 1. Names follow the C header.\n")
            output_help = ("a struct (fit and mean results: params, cov, chi2, dof, ...), "
                           "a number, or a column of weights; "
                           "values are never handles except "
                           "the field value of weighted_mean_of, which is owned")
        if name.startswith("ratio_interval"):
            help_inputs = ("%   Real scalars; ratio_interval_of takes two handle IDs, whose shared "
                           "inputs set the correlation. k is the coverage factor.\n")
            output_help = ("a struct with kind (text: Bounded, Outside, AtMost, AtLeast or "
                           "Unlimited), low and high; a limit that does not exist is NaN")
        elif vector_args and name not in STATS:
            help_inputs = ("% Slice inputs: full real vectors; "
                           "covariance is flattened row-major.\n")
            output_help = ("column [mean; std_dev; low; high; samples]; "
                           "f receives a column vector; seed accepts uint64"
                           if name == "monte_carlo" else
                           "column vector; covariance entries are row-major, "
                           "handles are owned")
        if name == "format":
            help_inputs = ("%   value, uncertainty: double scalars in caller units.\n"
                           "%   digits: 1..3; style: 0..4; exponent: 0..3; always_sign: 0 or 1.\n")
            output_help = "UTF-8 character text; negative uncertainty or invalid options fail"
        elif name == "parse":
            help_inputs = ("%   text: one character row; implied_last_digit: 0 or 1.\n")
            output_help = "row [value, uncertainty], in the units of the text; bad text fails"
        files[f"+ricemath/+uncertain/{name}.m"] = (
            f"function varargout = {name}({', '.join(args)})\n"
            f"% {name.upper()} Call the C library {name} operation.\n"
            f"% Usage: [result, err] = ricemath.uncertain.{name}({', '.join(args)}).\n"
            "% With one output a C status throws; "
            "with two, err holds the status, no throw.\n"
            f"{help_inputs}% Output: {output_help}.\n"
            "% Free owned IDs with ricemath.uncertain.free; "
            "clones retain correlations.\n"
            "% Errors: ricemath:uncertain:<C status name>, or invalid_argument.\n"
            f"{COPYRIGHT}    [varargout{{1:max(nargout, 1)}}] = "
            f"ricemath_uncertain_call('{name}'"
            f"{''.join(', ' + arg for arg in args)});\nend\n"
        )
        if not special and not vector_args:
            adapters.append(adapter(name, params))
            rows.append(f'    {{"{name}", {len(inputs)}, call_{name}}},\n')
    files["ricemath_uncertain_mex_table.h"] = (
        "/* Generated by tools/matlab/gen_mex.py; do not edit. */\n"
        + "".join(adapters) + "static const binding bindings[] = {\n"
        + "".join(rows) + "};\n"
        + "static const char *const function_names[] = {\n"
        + "".join(f'    "{name}",\n' for name in names) + "};\n"
    )
    return files, names, skipped


def main() -> int:
    """Write bindings, check exact contents including stale files, or list names."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--list", action="store_true")
    parser.add_argument("--list-skipped", action="store_true")
    options = parser.parse_args()
    files, names, skipped = generate()
    if options.list or options.list_skipped:
        selected = skipped if options.list_skipped else names
        if selected:
            print("\n".join(selected))
        return 0
    existing = {
        str(path.relative_to(DEST)) for path in DEST.rglob("*") if path.is_file()
    }
    failed = False
    for name in sorted(existing | files.keys()):
        path = DEST / name
        before = path.read_text() if path.exists() else ""
        after = files.get(name, "")
        if options.check and (before != after or name not in files):
            print("".join(difflib.unified_diff(
                before.splitlines(keepends=True), after.splitlines(keepends=True),
                fromfile=name, tofile=name + " (generated)")))
            print(f"Generated file mismatch: {name}")
            failed = True
        elif not options.check:
            if name not in files:
                path.unlink()
            else:
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text(after)
    return int(failed)


if __name__ == "__main__":
    raise SystemExit(main())
