"""Make the PHP declarations, wrapper classes and function table from the C header.

Run without an argument to write the files. Run with --check to compare them and exit 1 on a
difference. Python standard library only.
"""

import re
import sys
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
SCALAR = {"double": "float", "float": "float", "int32_t": "int", "size_t": "int", "uint64_t": "int"}


def camel(name: str, upper: bool = False) -> str:  # noqa: FBT001, FBT002
    """Turn snake_case into camelCase or PascalCase."""
    parts = name.split("_")
    head = parts[0].capitalize() if upper else parts[0]
    return head + "".join(p.capitalize() for p in parts[1:])


def strip_comments(text: str) -> str:
    """Remove C comments and preprocessor lines."""
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.DOTALL)
    lines = [ln for ln in text.splitlines() if not ln.lstrip().startswith("#")]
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
    return sorted(found, key=lambda pair: pair[1])


def parse_ratio_kinds(text: str) -> list[tuple[str, int]]:
    """Return the names and values of the ratio kinds."""
    return [
        (m.group(1), int(m.group(2)))
        for m in re.finditer(r"RM_UNCERTAIN_RATIO_(\w+) = (\d+)", text)
    ]


def struct_class(cname: str) -> str:
    """Give the PHP class name of a C struct."""
    name = camel(cname.removeprefix(PREFIX), upper=True)
    return name.replace("Line", "Line", 1)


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
            setup.append(f"$c{camel(name, True)} = Marshal::doubles({var});")
            args.append(f"$c{camel(name, True)}")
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
    bad = bad or any(k == "struct" and t.startswith("const") for (t, _), k in zip(params, kinds, strict=True))
    if rtype != "int32_t" or bad or len(outs) != 1:
        return None
    if outs[0][1] in ("params", "cov", "work", "weights") or outs[0][1].startswith("chain"):
        return None
    sig, setup, args, _ = php_params(params)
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
