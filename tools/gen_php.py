"""Make the PHP declarations, wrapper classes and function table from the C header.

Run without an argument to write the files. Run with --check to compare them and exit 1 on a
difference. Python standard library only.
"""

import re
import sys
from operator import itemgetter
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HEADER = ROOT / "capi/include/ricemath_uncertain.h"
SRC = ROOT / "php/src"
README = ROOT / "php/README.md"
BEGIN = "<!-- functions:begin -->"
END = "<!-- functions:end -->"
BANNER = "// DO NOT EDIT. Made by tools/gen_php.py from capi/include/ricemath_uncertain.h.\n"
NOT_WRAPPED = {"rm_uncertain_free": "The class Value frees its handle when PHP frees the value."}
RENAME = {"new": "newInput", "clone": "copy"}
NULLABLE = {"rho", "upper_limit"}
FIELD_CAST = {("rm_uncertain_ratio_result", "kind"): "RatioKind::from({})"}
PREFIX = "rm_uncertain_"
SCALAR = {
    "double": "float",
    "float": "float",
    "int32_t": "int",
    "int64_t": "int",
    "size_t": "int",
    "uint64_t": "int",
}


def camel(name: str, *, upper: bool = False) -> str:
    """Turn snake_case into camelCase or PascalCase."""
    parts = name.split("_")
    head = parts[0].capitalize() if upper else parts[0]
    return head + "".join(p.capitalize() for p in parts[1:])


def strip_comments(text: str) -> str:
    """Remove C comments and preprocessor lines."""
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.DOTALL)
    skip = ("#", 'extern "C"')
    lines = [ln for ln in text.splitlines() if not ln.lstrip().startswith(skip) and ln != "}"]
    return "\n".join(lines)


def comments_of(text: str) -> dict[str, str]:
    """Map each function name to its one-line comment."""
    found = {}
    for match in re.finditer(r"(rm_uncertain_\w+)\([^;]*\);\s*/\*\s*(.*?)\s*\*/", text, re.DOTALL):
        found[match.group(1)] = " ".join(match.group(2).split())
    return found


def parse_functions(code: str) -> list[tuple[str, str, list[tuple[str, str]]]]:
    """Return (name, return type, [(type, name)]) for each function."""
    out = []
    pattern = r"^([\w ]+?[ *]+)(rm_uncertain_\w+)\(([^)]*)\);"
    for match in re.finditer(pattern, code, re.MULTILINE):
        params = []
        arg_text = match.group(3).strip()
        if arg_text not in ("void", ""):
            for arg in arg_text.split(","):
                m = re.match(r"^(.*?)(\w+)$", arg.strip())
                if m is None:
                    continue
                params.append((m.group(1).strip().replace(" *", " *").rstrip(), m.group(2)))
        out.append((match.group(2), match.group(1).strip(), params))
    return out


def parse_structs(code: str) -> dict[str, list[tuple[str, str]]]:
    """Return the fields of each struct that has a typedef name."""
    structs = {}
    for match in re.finditer(r"typedef struct (\w+) \{(.*?)\} (\w+);", code, re.DOTALL):
        fields = [
            (m.group(1), m.group(2))
            for m in re.finditer(r"^\s*(\w+)\s+(\w+);", match.group(2), re.MULTILINE)
        ]
        structs[match.group(3)] = fields
    return structs


def parse_statuses(text: str) -> list[tuple[str, int]]:
    """Return (name, status) from the defines and the status comments."""
    found = [
        (m.group(1).lower(), int(m.group(2)))
        for m in re.finditer(r"#define RM_UNCERTAIN_(\w+) (\d+)", text)
        if m.group(1) != "OK"
    ]
    known = {n for _, n in found}
    for m in re.finditer(r"\b(\d{1,2}) ([a-z]+(?:_[a-z]+)+)\b", " ".join(text.split())):
        if int(m.group(1)) not in known and int(m.group(1)) > 10:
            found.append((m.group(2), int(m.group(1))))
            known.add(int(m.group(1)))
    return sorted(found, key=itemgetter(1))


def parse_ratio_kinds(text: str) -> list[tuple[str, int]]:
    """Return the names and values of the ratio kinds."""
    return [
        (m.group(1), int(m.group(2)))
        for m in re.finditer(r"RM_UNCERTAIN_RATIO_(\w+) = (\d+)", text)
    ]


def struct_class(cname: str) -> str:
    """Give the PHP class name of a C struct."""
    return camel(cname.removeprefix(PREFIX), upper=True)


def ptr_kind(ctype: str) -> str:
    """Classify a parameter type."""
    plain = ctype.replace("const ", "").replace(" ", "")
    if plain in SCALAR:
        return "scalar"
    kinds = {
        "rm_uncertain*": "handle",
        "rm_uncertain**": "outhandle",
        "rm_uncertain*const*": "handles",
        "double*": "outdouble",
        "size_t*": "outsize",
        "int32_t*": "outint",
        "uint8_t*": "bytes",
    }
    if plain in kinds:
        return "array" if ctype.startswith("const double") else kinds[plain]
    if ctype.startswith("const double"):
        return "array"
    return "struct" if plain.endswith("*") else "other"


def php_params(params: list[tuple[str, str]]) -> tuple[list[str], list[str], list[str], str]:
    """Return PHP parameters, setup lines, C arguments and the return type of a simple function."""
    sig, setup, args, ret = [], [], [], "void"
    guard = [n for t, n in params if ptr_kind(t) == "array" and n not in ("params", "cov")]
    first_array = next((n for t, n in params if ptr_kind(t) == "array"), None)
    for ctype, name in params:
        kind, var = ptr_kind(ctype), "$" + camel(name)
        if kind == "scalar" and name == "n" and first_array:
            args.append("count($" + camel(first_array) + ")")
        elif kind == "scalar":
            sig.append(SCALAR[ctype.replace("const ", "")] + " " + var)
            args.append(var)
        elif kind == "handle":
            sig.append("Value " + var)
            args.append(var + "->ptr")
        elif kind == "array":
            sig.append(("?array " if name in NULLABLE else "array ") + var)
            if name in guard[1:]:
                tail = ", ".join("$" + camel(g) for g in guard[1:])
                setup.append(f"Marshal::same('{{FN}}', count(${camel(guard[0])}), {tail});")
            setup.append(f"$c{camel(name, upper=True)} = Marshal::doubles({var});")
            args.append(f"$c{camel(name, upper=True)}")
        else:
            args.append("$out")
            ret = kind
            setup.append(out_setup(kind, ctype))
    return sig, setup, args, ret


def out_setup(kind: str, ctype: str) -> str:
    """Write the line that makes the output memory."""
    ffi_type = {
        "outhandle": "rm_uncertain *",
        "outdouble": "double",
        "outsize": "size_t",
        "outint": "int32_t",
    }.get(kind)
    if ffi_type is None:
        ffi_type = ctype.replace("const ", "").replace("*", "").strip()
    return f"$out = $ffi->new('{ffi_type}[1]');"


def result_line(kind: str, ctype: str, name: str, structs: dict[str, list[tuple[str, str]]]) -> str:
    """Write the return line for one output."""
    if kind == "outhandle":
        return "return new Value($out[0]);"
    if kind == "outdouble":
        return "return $out[0];"
    if kind == "outsize":
        return "return (int) $out[0];"
    if kind == "outint":
        return "return $out[0] !== 0;" if name == "agrees" else "return $out[0];"
    cname = ctype.replace("const ", "").replace("*", "").strip()
    fields = []
    for ftype, fname in structs[cname]:
        expr = f"$out[0]->{fname}"
        cast = FIELD_CAST.get((cname, fname))
        fields.append(cast.format(expr) if cast else expr if ftype != "size_t" else f"(int) {expr}")
    return f"return new {struct_class(cname)}(" + ", ".join(fields) + ");"


def return_doc(kind: str, ctype: str) -> tuple[str, str]:
    """Give the PHP return type and the words for the table."""
    if kind == "outhandle":
        return "Value", "`Value`"
    if kind == "outdouble":
        return "float", "`float`"
    if kind == "outsize":
        return "int", "`int`"
    if kind == "outint":
        return "bool", "`bool`"
    cname = ctype.replace("const ", "").replace("*", "").strip()
    return struct_class(cname), f"`{struct_class(cname)}`"


def generic_method(
    fn: tuple[str, str, list[tuple[str, str]]], doc: str, structs: dict[str, list[tuple[str, str]]]
) -> tuple[str, str, str, str] | None:
    """Write one method from the signature. Return (php name, php text, inputs, result)."""
    cname, rtype, params = fn
    kinds = [ptr_kind(t) for t, _ in params]
    outs = [(t, n, k) for (t, n), k in zip(params, kinds, strict=True) if is_output(t, n, k)]
    bad = any(k in ("other", "handles", "bytes") for k in kinds)
    bad = bad or any(
        k == "struct" and t.startswith("const")
        for (t, _), k in zip(params, kinds, strict=True)
    )
    if rtype != "int32_t" or bad or len(outs) != 1:
        return None
    if outs[0][1] in ("params", "cov", "work", "weights") or outs[0][1].startswith("chain"):
        return None
    sig, setup, args, _ = php_params(params)
    setup = list(dict.fromkeys(line.replace("{FN}", cname) for line in setup))
    ptype, words = return_doc(outs[0][2], outs[0][0])
    name = RENAME.get(cname.removeprefix(PREFIX), camel(cname.removeprefix(PREFIX)))
    lines = [
        "$ffi = Library::ffi();",
        *setup,
        f"$status = $ffi->{cname}(" + ", ".join(args) + ");",
        f"Marshal::check($status, '{cname}');",
        result_line(outs[0][2], outs[0][0], outs[0][1], structs),
    ]
    return name, method_text(name, doc, sig, ptype, lines), ", ".join(sig), words


def is_output(ctype: str, name: str, kind: str) -> bool:
    """Tell whether a parameter is an output."""
    if kind in ("outhandle", "outdouble", "outsize", "outint"):
        return not ctype.startswith("const")
    return kind == "struct" and not ctype.startswith("const") and name != "options"


def method_text(name: str, doc: str, sig: list[str], ret: str, body: list[str]) -> str:
    """Write the PHP text of one method."""
    inner = "\n".join("        " + line for line in body)
    return (
        f"    /** {doc} */\n    public static function {name}({', '.join(sig)}): {ret}\n"
        f"    {{\n{inner}\n    }}\n"
    )


X4 = "array $x, array $y, array $sx, array $sy, ?array $rho"
CALL4 = "$cx, $cy, $csx, $csy, $crho, $n"
PRE4 = [
    "$ffi = Library::ffi();",
    "$n = count($x);",
    "Marshal::same('rm_uncertain_fit_line', $n, $y, $sx, $sy, $rho);",
    "$cx = Marshal::doubles($x);",
    "$cy = Marshal::doubles($y);",
    "$csx = Marshal::doubles($sx);",
    "$csy = Marshal::doubles($sy);",
    "$crho = Marshal::doubles($rho);",
    "$params = Marshal::zeros(2);",
    "$cov = Marshal::zeros(4);",
]


def line_fit(cfunc: str, tail_in: str, struct: str, extra: str = "") -> dict[str, object]:
    """Make the entry of a line fit that returns params, cov and one statistics struct."""
    cls = "FitResult"
    stats = struct
    return {
        "sig": X4 + tail_in,
        "ret": cls,
        "doc": "Fit a line; the result has params, cov and the statistics.",
        "body": [
            *PRE4,
            f"$out = $ffi->new('{struct}[1]');",
            f"$status = $ffi->{cfunc}({CALL4}{extra}, $params, $cov, $out);",
            f"Marshal::check($status, '{cfunc}');",
            (f"return new FitResult(Marshal::read($params, 2), Marshal::read($cov, 4), "
            f"{struct_class(stats)}::fromC($out[0]));"),
        ],
    }


GUARDS = {
    "rm_uncertain_fit_polynomial": [
        "$p = $degree + 1;", "Marshal::same('rm_uncertain_fit_polynomial', count($x), $y, $sy);",
    ],
    "rm_uncertain_fit_linear_model": [
        "Marshal::same('rm_uncertain_fit_linear_model', count($y), $sy);",
        "Marshal::same('rm_uncertain_fit_linear_model', count($y) * $p, Marshal::flat($design));",
    ],
    "rm_uncertain_fit_gls": [
        "Marshal::same('rm_uncertain_fit_gls', count($y) * $p, Marshal::flat($design));",
        "Marshal::same('rm_uncertain_fit_gls', count($y) * count($y), Marshal::flat($covY));",
    ],
}


def fit_entry(cfunc: str, sig: str, call: str, work: str) -> dict[str, object]:
    """Make the entry of a fit that has a work area and a p by p covariance."""
    guard = GUARDS[cfunc]
    return {
        "sig": sig,
        "ret": "FitResult",
        "doc": "Fit a model; the result has params, cov and the statistics.",
        "body": [
            "$ffi = Library::ffi();",
            *guard,
            *work.splitlines(),
            "$cparams = Marshal::zeros($p);",
            "$ccov = Marshal::zeros($p * $p);",
            "$out = $ffi->new('rm_uncertain_fit_stats[1]');",
            f"$status = $ffi->{cfunc}({call}, $cparams, $ccov, $cwork, $workLen, $out);",
            f"Marshal::check($status, '{cfunc}');",
            ("return new FitResult(Marshal::read($cparams, $p), Marshal::read($ccov, $p * $p), "
            "FitStats::fromC($out[0]));"),
        ],
    }


def text_entry(cfunc: str, ctype: str) -> dict[str, object]:
    """Make the entry of a format function."""
    return {
        "sig": f"{ctype} $value, {ctype} $uncertainty, ?FormatOptions $options",
        "ret": "string",
        "doc": "Write a value with its uncertainty as text. Null options give the defaults.",
        "body": [
            "$ffi = Library::ffi();",
            "$opt = $options?->toC() ?? FormatOptions::defaults()->toC();",
            "$needed = $ffi->new('size_t[1]');",
            f"$status = $ffi->{cfunc}($value, $uncertainty, $opt, null, 0, $needed);",
            f"Marshal::check($status, '{cfunc}');",
            "$cap = (int) $needed[0] + 1;",
            "$buf = $ffi->new('uint8_t[' . $cap . ']');",
            f"$status = $ffi->{cfunc}($value, $uncertainty, $opt, $buf, $cap, $needed);",
            f"Marshal::check($status, '{cfunc}');",
            "return \\FFI::string($buf, (int) $needed[0]);",
        ],
    }


BODIES: dict[str, dict[str, object]] = {
    "rm_uncertain_status_name": {
        "sig": "int $status", "ret": "string", "doc": "Give the text of a status number.",
        "body": ["return (string) Library::ffi()->rm_uncertain_status_name($status);"],
    },
    "rm_uncertain_version": {
        "sig": "", "ret": "string", "doc": "Give the version text of the C library.",
        "body": ["return (string) Library::ffi()->rm_uncertain_version();"],
    },
    "rm_uncertain_correlated_values": {
        "sig": "array $nominals, array $cov", "ret": "array",
        "doc": "Make values from n nominals and a covariance table. Gives a list of Value.",
        "body": [
            "$ffi = Library::ffi();",
            "$n = count($nominals);",
            "Marshal::same('rm_uncertain_correlated_values', $n * $n, Marshal::flat($cov));",
            "$out = $ffi->new('rm_uncertain *[' . max($n, 1) . ']');",
            ("$status = $ffi->rm_uncertain_correlated_values(Marshal::doubles($nominals), "
            "Marshal::doubles(Marshal::flat($cov)), $n, $out);"),
            "Marshal::check($status, 'rm_uncertain_correlated_values');",
            "return Marshal::values($out, $n);",
        ],
    },
    "rm_uncertain_covariance_matrix": {
        "sig": "array $values", "ret": "array",
        "doc": "Give the covariance table of a list of Value, as rows.",
        "body": [
            "$ffi = Library::ffi();",
            "$n = count($values);",
            "$out = Marshal::zeros($n * $n);",
            "$status = $ffi->rm_uncertain_covariance_matrix(Marshal::handles($values), $n, $out);",
            "Marshal::check($status, 'rm_uncertain_covariance_matrix');",
            "return Marshal::rows(Marshal::read($out, $n * $n), $n);",
        ],
    },
    "rm_uncertain_monte_carlo": {
        "sig": "array $inputs, callable $f, int $samples, int $seed", "ret": "McResult",
        "doc": "Run a Monte Carlo trial of f over a list of Value. f gets a list of numbers.",
        "body": [
            "$ffi = Library::ffi();",
            "$n = count($inputs);",
            "$out = $ffi->new('rm_uncertain_mc_result[1]');",
            ("$callback = static fn ($x, $size, $user): float => "
            "(float) $f(Marshal::read($x, $size));"),
            ("$status = $ffi->rm_uncertain_monte_carlo(Marshal::handles($inputs), $n, $callback, "
            "null, $samples, $seed, $out);"),
            "Marshal::check($status, 'rm_uncertain_monte_carlo');",
            "return McResult::fromC($out[0]);",
        ],
    },
    "rm_uncertain_fit_line_weighted": {
        "sig": "array $x, array $y, array $sy, bool $scale", "ret": "FitResult",
        "doc": "Fit y = a + b x when only y has an uncertainty.",
        "body": [
            "$ffi = Library::ffi();",
            "$n = count($x);",
            "Marshal::same('rm_uncertain_fit_line_weighted', $n, $y, $sy);",
            "$params = Marshal::zeros(2);",
            "$cov = Marshal::zeros(4);",
            "$out = $ffi->new('rm_uncertain_fit_stats[1]');",
            ("$status = $ffi->rm_uncertain_fit_line_weighted(Marshal::doubles($x), "
            "Marshal::doubles($y), Marshal::doubles($sy), $n, (int) $scale, $params, $cov, $out);"),
            "Marshal::check($status, 'rm_uncertain_fit_line_weighted');",
            ("return new FitResult(Marshal::read($params, 2), Marshal::read($cov, 4), "
            "FitStats::fromC($out[0]));"),
        ],
    },
    "rm_uncertain_fit_line_york": line_fit(
        "rm_uncertain_fit_line_york", ", bool $scale", "rm_uncertain_fit_stats", ", (int) $scale"
    ),
    "rm_uncertain_fit_polynomial": fit_entry(
        "rm_uncertain_fit_polynomial", "array $x, array $y, array $sy, int $degree, bool $scale",
        "Marshal::doubles($x), Marshal::doubles($y), Marshal::doubles($sy), count($x), "
        "$degree, (int) $scale",
        "$workLen = Marshal::workLength("
        "$ffi->rm_uncertain_fit_work_len_normal($p, $w = $ffi->new('size_t[1]')), "
        "'rm_uncertain_fit_work_len_normal', $w);\n$cwork = Marshal::zeros($workLen);",
    ),
    "rm_uncertain_fit_linear_model": fit_entry(
        "rm_uncertain_fit_linear_model",
        "array $design, int $p, array $y, array $sy, bool $scale",
        "Marshal::doubles(Marshal::flat($design)), $p, Marshal::doubles($y), "
        "Marshal::doubles($sy), count($y), (int) $scale",
        "$workLen = Marshal::workLength("
        "$ffi->rm_uncertain_fit_work_len_normal($p, $w = $ffi->new('size_t[1]')), "
        "'rm_uncertain_fit_work_len_normal', $w);\n$cwork = Marshal::zeros($workLen);",
    ),
    "rm_uncertain_fit_gls": fit_entry(
        "rm_uncertain_fit_gls",
        "array $design, int $p, array $y, array $covY, bool $scale",
        "Marshal::doubles(Marshal::flat($design)), $p, Marshal::doubles($y), "
        "Marshal::doubles(Marshal::flat($covY)), count($y), (int) $scale",
        "$workLen = Marshal::workLength("
        "$ffi->rm_uncertain_fit_work_len_gls(count($y), $p, $w = $ffi->new('size_t[1]')), "
        "'rm_uncertain_fit_work_len_gls', $w);\n$cwork = Marshal::zeros($workLen);",
    ),
    "rm_uncertain_line_predict": {
        "sig": "array $params, array $cov, float $x", "ret": "LinePrediction",
        "doc": "Give the value and the standard deviation of a fitted line at x.",
        "body": [
            "$ffi = Library::ffi();",
            "Marshal::same('rm_uncertain_line_predict', 2, $params);",
            "Marshal::same('rm_uncertain_line_predict', 4, $cov);",
            "$out = Marshal::zeros(2);",
            ("$status = $ffi->rm_uncertain_line_predict(Marshal::doubles($params), "
            "Marshal::doubles(Marshal::flat([$cov])), $x, $out, $out + 1);"),
            "Marshal::check($status, 'rm_uncertain_line_predict');",
            "return new LinePrediction($out[0], $out[1]);",
        ],
    },
    "rm_uncertain_fit_parameters": {
        "sig": "array $params, array $cov", "ret": "array",
        "doc": "Make one correlated Value for each fitted parameter. Gives a list of Value.",
        "body": [
            "$ffi = Library::ffi();",
            "$p = count($params);",
            "Marshal::same('rm_uncertain_fit_parameters', $p * $p, $cov);",
            "$out = $ffi->new('rm_uncertain *[' . max($p, 1) . ']');",
            ("$status = $ffi->rm_uncertain_fit_parameters(Marshal::doubles($params), "
            "Marshal::doubles(Marshal::flat([$cov])), $p, $out);"),
            "Marshal::check($status, 'rm_uncertain_fit_parameters');",
            "return Marshal::values($out, $p);",
        ],
    },
    "rm_uncertain_format": text_entry("rm_uncertain_format", "float"),
    "rm_uncertain_format_f32": text_entry("rm_uncertain_format_f32", "float"),
    "rm_uncertain_parse": {
        "sig": "string $text, int $impliedLastDigit", "ret": "ParseResult",
        "doc": "Read a value and its uncertainty from text.",
        "body": [
            "$ffi = Library::ffi();",
            "$len = strlen($text);",
            "$buf = $ffi->new('uint8_t[' . max($len, 1) . ']');",
            "\\FFI::memcpy($buf, $text, $len);",
            "$value = $ffi->new('double[1]');",
            "$uncertainty = $ffi->new('double[1]');",
            "$kind = $ffi->new('int32_t[1]');",
            "$pos = $ffi->new('size_t[1]');",
            ("$status = $ffi->rm_uncertain_parse($buf, $len, $impliedLastDigit, $value, "
            "$uncertainty, $kind, $pos);"),
            "Marshal::check($status, 'rm_uncertain_parse', (int) $kind[0], (int) $pos[0]);",
            "return new ParseResult($value[0], $uncertainty[0]);",
        ],
    },
    "rm_uncertain_weighted_mean_correlated": {
        "sig": "array $values, array $cov", "ret": "CombineResult",
        "doc": "Give the weighted mean of values that are correlated; cov is a table of rows.",
        "body": [
            "$ffi = Library::ffi();",
            "$n = count($values);",
            "Marshal::same('rm_uncertain_weighted_mean_correlated', $n * $n, Marshal::flat($cov));",
            "$w = $ffi->new('size_t[1]');",
            ("$workLen = Marshal::workLength($ffi->rm_uncertain_combine_work_len($n, $w), "
            "'rm_uncertain_combine_work_len', $w);"),
            "$out = $ffi->new('rm_uncertain_combine_result[1]');",
            ("$status = $ffi->rm_uncertain_weighted_mean_correlated(Marshal::doubles($values), "
            "Marshal::doubles(Marshal::flat($cov)), $n, Marshal::zeros($workLen), "
            "$workLen, $out);"),
            "Marshal::check($status, 'rm_uncertain_weighted_mean_correlated');",
            "return CombineResult::fromC($out[0]);",
        ],
    },
    "rm_uncertain_weights_of_mean": {
        "sig": "array $u", "ret": "array", "doc": "Give the weights of the mean; they sum to 1.",
        "body": [
            "$n = count($u);",
            "$out = Marshal::zeros($n);",
            ("$status = Library::ffi()->rm_uncertain_weights_of_mean(Marshal::doubles($u), $n, "
            "$out);"),
            "Marshal::check($status, 'rm_uncertain_weights_of_mean');",
            "return Marshal::read($out, $n);",
        ],
    },
    "rm_uncertain_weighted_mean_of": {
        "sig": "array $values", "ret": "MeanOfValues",
        "doc": "Give the weighted mean of a list of Value, with the statistics.",
        "body": [
            "$ffi = Library::ffi();",
            "$out = $ffi->new('rm_uncertain *[1]');",
            "$stats = $ffi->new('rm_uncertain_combine_result[1]');",
            ("$status = $ffi->rm_uncertain_weighted_mean_of(Marshal::handles($values), "
            "count($values), $out, $stats);"),
            "Marshal::check($status, 'rm_uncertain_weighted_mean_of');",
            "return new MeanOfValues(new Value($out[0]), CombineResult::fromC($stats[0]));",
        ],
    },
    "rm_uncertain_fit_line_bces": line_fit(
        "rm_uncertain_fit_line_bces", ", int $line", "rm_uncertain_bces_stats", ", $line"
    ),
    "rm_uncertain_fit_line_scatter": line_fit(
        "rm_uncertain_fit_line_scatter", "", "rm_uncertain_line_scatter_fit"
    ),
    "rm_uncertain_line_scatter_at_chi2": line_fit(
        "rm_uncertain_line_scatter_at_chi2", ", float $targetChi2",
        "rm_uncertain_line_scatter_fit", ", $targetChi2",
    ),
    "rm_uncertain_fit_line_scatter_ml": line_fit(
        "rm_uncertain_fit_line_scatter_ml", "", "rm_uncertain_line_scatter_ml_fit"
    ),
    "rm_uncertain_fit_line_bayes": {
        "sig": X4 + ", ?array $upperLimit, ?LineBayesOptions $options, bool $keepChain",
        "ret": "FitResult",
        "doc": "Fit a line by a Bayesian sampler. Upper limits are flags, one for each point.",
        "body": [
            *PRE4,
            "Marshal::same('rm_uncertain_fit_line_bayes', $n, $upperLimit);",
            "$o = $options ?? new LineBayesOptions();",
            "$w = $ffi->new('size_t[1]');",
            ("$workLen = Marshal::workLength($ffi->rm_uncertain_line_bayes_work_len($n, "
            "$o->components, $w), 'rm_uncertain_line_bayes_work_len', $w);"),
            "$limits = $upperLimit === null ? null : Marshal::bytes($upperLimit);",
            "$chainLen = $keepChain ? 3 * $o->samples : 0;",
            "$chain = $keepChain ? Marshal::zeros($chainLen) : null;",
            "$out = $ffi->new('rm_uncertain_line_bayes_fit[1]');",
            ("$status = $ffi->rm_uncertain_fit_line_bayes($cx, $cy, $csx, $csy, $crho, $limits, "
            "$n, "
            "$o->toC(), Marshal::zeros($workLen), $workLen, $chain, $chainLen, $params, $cov, "
            "$out);"),
            "Marshal::check($status, 'rm_uncertain_fit_line_bayes');",
            ("return new FitResult(Marshal::read($params, 2), Marshal::read($cov, 4), "
            "LineBayesFit::fromC($out[0]), "
            "$chain === null ? null : Marshal::read($chain, $chainLen));"),
        ],
    },
}


DEFAULTS = {
    "FormatOptions": {"digits": 2, "style": 0, "exponent": 0, "always_sign": 0},
    "LineBayesOptions": {"components": 3, "burn_in": 5000, "samples": 20000, "thin": 1, "seed": 0},
}
RESULT_UNITS = {
    "nominal": "unit of the value", "stdDev": "unit of the value",
    "variance": "unit of the value squared", "correlation": "no unit",
    "covariance": "unit of a times unit of b", "derivative": "unit of value per unit of input",
    "agreesWithin": "no unit",
}
RADIANS = {"sin", "cos", "tan", "sinh", "cosh", "tanh"}
NO_UNIT_NAMES = {"correlation", "k", "base", "exponent", "scale", "line", "samples", "seed"}


def struct_files(structs: dict[str, list[tuple[str, str]]], kinds: list[tuple[str, int]]) -> str:
    """Write Results.php."""
    out = [
        "<?php\n\n" + BANNER + "\ndeclare(strict_types=1);\n\nnamespace RiceMath\\Uncertain;\n",
        "use FFI\\CData;\n",
        "/** The ratio kinds of a ratio interval. */\nenum RatioKind: int\n{",
    ]
    out += [f"    case {camel(n.lower(), upper=True)} = {v};" for n, v in kinds]
    out.append("}\n")
    for cname, fields in structs.items():
        out.append(struct_class_text(cname, fields))
    out.append(FIXED)
    return "\n".join(out)


def struct_class_text(cname: str, fields: list[tuple[str, str]]) -> str:
    """Write the PHP class of one C struct."""
    cls = struct_class(cname)
    defaults = DEFAULTS.get(cls, {})
    params, reads = [], []
    for ftype, fname in fields:
        pt = "RatioKind" if (cname, fname) in FIELD_CAST else SCALAR[ftype]
        default = f" = {defaults[fname]}" if fname in defaults else ""
        params.append(f"        public {pt} ${camel(fname)}{default},")
        expr = f"$c->{fname}"
        cast = FIELD_CAST.get((cname, fname))
        reads.append(cast.format(expr) if cast else expr if ftype != "size_t" else f"(int) {expr}")
    text = (
        f"/** The C struct {cname}. */\nfinal readonly class {cls}\n{{\n"
        "    public function __construct(\n" + "\n".join(params) + "\n    ) {\n    }\n\n"
        "    /** Read the struct from C memory. */\n"
        "    public static function fromC(CData $c): self\n    {\n"
        f"        return new self({', '.join(reads)});\n    }}\n"
    )
    if defaults:
        sets = "\n".join(f"        $c[0]->{f} = $this->{camel(f)};" for _, f in fields)
        text += (
            "\n    /** Give the default options. */\n    public static function defaults(): self\n"
            "    {\n        return new self();\n    }\n"
            "\n    /** Copy the options to C memory. */\n    public function toC(): CData\n    {\n"
            f"        $c = Library::ffi()->new('{cname}[1]');\n{sets}\n\n"
            "        return $c;\n    }\n"
        )
    return text + "}\n"


FIXED = """/** A fit: parameters, covariance (row by row), statistics, maybe a chain. */
final readonly class FitResult
{
    /**
     * @param list<float> $params
     * @param list<float> $cov
     * @param list<float>|null $chain
     */
    public function __construct(
        public array $params,
        public array $cov,
        public object $stats,
        public ?array $chain = null,
    ) {
    }
}

/** The value and the standard deviation of a fitted line at one point. */
final readonly class LinePrediction
{
    public function __construct(public float $value, public float $stdDev)
    {
    }
}

/** A value and its uncertainty, read from text. */
final readonly class ParseResult
{
    public function __construct(public float $value, public float $uncertainty)
    {
    }
}

/** A weighted mean as a Value, with the statistics of the combination. */
final readonly class MeanOfValues
{
    public function __construct(public Value $value, public CombineResult $stats)
    {
    }
}
"""


def error_kind_text(statuses: list[tuple[str, int]]) -> str:
    """Write ErrorKind.php."""
    cases = "\n".join(f"    case {camel(n, upper=True)} = {v};" for n, v in statuses)
    return (
        "<?php\n\n" + BANNER + "\ndeclare(strict_types=1);\n\nnamespace RiceMath\\Uncertain;\n\n"
        "/** The kind of an error of the C library. */\nenum ErrorKind: int\n{\n" + cases
        + "\n    case LibraryNotLoaded = -1;\n    case Unknown = 0;\n\n"
        "    /** Find the kind of a status of the C library. */\n"
        "    public static function fromStatus(int $status): self\n    {\n"
        "        return self::tryFrom($status) ?? self::Unknown;\n    }\n}\n"
    )


def unit_of(php: str, sig: str) -> tuple[str, str]:
    """Give the input and result unit words for the table."""
    parts = []
    for item in [s for s in sig.split(", ") if s]:
        name = item.split("$")[-1]
        if item.startswith("Value"):
            unit = "radians" if php in RADIANS else "any unit"
        elif item.startswith(("array", "?array")):
            unit = "one unit for each list"
        elif item.startswith("float") and name not in NO_UNIT_NAMES:
            unit = "any unit"
        else:
            unit = "no unit"
        parts.append(f"`{item}` ({unit})")
    return "; ".join(parts) if parts else "none", RESULT_UNITS.get(php, "")


def method_of(fn: tuple[str, str, list[tuple[str, str]]], doc: str,
              structs: dict[str, list[tuple[str, str]]]) -> tuple[str, str, str, str] | None:
    """Make a method from a hand-written entry or from the signature."""
    cname = fn[0]
    entry = BODIES.get(cname)
    if entry is None:
        return generic_method(fn, doc, structs)
    name = RENAME.get(cname.removeprefix(PREFIX), camel(cname.removeprefix(PREFIX)))
    sig = [s.strip() for s in str(entry["sig"]).split(", ") if s.strip()]
    ret = str(entry["ret"])
    body = [str(line) for line in entry["body"]]  # type: ignore[attr-defined]
    return name, method_text(name, str(entry["doc"]), sig, ret, body), ", ".join(sig), f"`{ret}`"


def build() -> dict[Path, str]:
    """Make the text of every generated file."""
    raw = HEADER.read_text()
    code = strip_comments(raw)
    comments = comments_of(raw)
    structs = parse_structs(code)
    decl = re.sub(r"\n{3,}", "\n\n", code).strip() + "\n"
    methods, rows, missing = [], [], []
    for fn in parse_functions(code):
        if fn[0] in NOT_WRAPPED:
            continue
        made = method_of(fn, comments.get(fn[0], f"Call {fn[0]}.").rstrip(".") + ".", structs)
        if made is None:
            missing.append(fn[0])
            continue
        name, text, inputs, words = made
        unit_in, unit_out = unit_of(name, inputs)
        methods.append(text)
        result = words + (f" ({unit_out})" if unit_out else " (same unit as the input)")
        rows.append(f"| `Uncertain::{name}` | {unit_in} | {result} |")
    if missing:
        sys.exit("gen_php: no wrapper rule for " + ", ".join(missing))
    uncertain = (
        "<?php\n\n" + BANNER + "\ndeclare(strict_types=1);\n\nnamespace RiceMath\\Uncertain;\n\n"
        "/** One static method for each function of the C library. */\nfinal class Uncertain\n{\n"
        + "\n".join(methods) + "}\n"
    )
    table = "| Function | Inputs (units) | Result (unit) |\n|---|---|---|\n" + "\n".join(rows)
    return {
        SRC / "declarations.h": "/* DO NOT EDIT. Made by tools/gen_php.py. */\n" + decl,
        SRC / "ErrorKind.php": error_kind_text(parse_statuses(raw)),
        SRC / "Results.php": struct_files(structs, parse_ratio_kinds(raw)),
        SRC / "Uncertain.php": uncertain,
        README: put_table(README.read_text(), table),
    }


def put_table(page: str, table: str) -> str:
    """Put the table between the two marker comments of the page."""
    head, _, rest = page.partition(BEGIN)
    _, _, tail = rest.partition(END)
    return f"{head}{BEGIN}\n{table}\n{END}{tail}"


def main(argv: list[str]) -> int:
    """Write the files, or with --check compare them."""
    files = build()
    bad = 0
    for path, text in files.items():
        if "--check" in argv:
            if not path.is_file() or path.read_text() != text:
                print(f"gen_php: {path.relative_to(ROOT)} is not up to date")
                bad += 1
        else:
            path.write_text(text)
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
