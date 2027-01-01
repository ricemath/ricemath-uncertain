"""Write the generated Swift wrapper files and the function table of swift/README.md."""

from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HEADER = ROOT / "capi/include/ricemath_uncertain.h"
OUT = ROOT / "swift/Sources/RiceMathUncertain/Generated.swift"
PAGE = ROOT / "swift/README.md"
NOT_HERE = ROOT / "swift/not-in-this-package.tsv"
FUNCTIONS_MD = ROOT / "docs/pages/functions.md"
DECL = re.compile(
    r"^(?:int32_t|void|const char \*)\s*(rm_uncertain_\w+)\((.*?)\);\s*(?:/\*\s*(.*?)\s*\*/)?\s*$"
)
PLAIN = re.compile(r"^\*\*In plain words:\*\*[ \t]*(.+(?:\n(?!\n).+)*)", re.MULTILINE)
SECTION_NAMES = (
    "correlated_values",
    "correlation",
    "covariance",
    "covariance_matrix",
    "erf",
    "erfc",
    "gamma",
)
# C name (without prefix) -> Swift call, for the functions written by hand.
HAND = {
    "status_name": "UncertainError.statusName",
    "version": "Uncertain.version",
    "format": "Uncertain.format(_:_:digits:style:exponent:alwaysSign:)",
    "format_f32": "Uncertain.format(_:_:digits:style:exponent:alwaysSign:) with Float",
    "parse": "Uncertain.parse(_:impliedLastDigit:)",
    "weighted_mean": "Uncertain.weightedMean(_:_:)",
    "weighted_mean_scaled": "Uncertain.weightedMeanScaled(_:_:)",
    "combine_work_len": "Uncertain.combineWorkLen(_:)",
    "weighted_mean_correlated": "Uncertain.weightedMeanCorrelated(_:_:)",
    "weights_of_mean": "Uncertain.weightsOfMean(_:)",
    "agrees_within": "Uncertain.agreesWithin(_:_:_:_:correlation:k:)",
    "weighted_mean_of": "Uncertain.weightedMeanOf(_:)",
    "ratio_interval": "Uncertain.ratioInterval(_:_:_:_:correlation:k:)",
    "ratio_interval_of": "Uncertain.ratioInterval(_:_:k:)",
    "correlated_values": "Uncertain.correlatedValues(_:_:)",
    "covariance_matrix": "Uncertain.covarianceMatrix(_:)",
    "free": "automatic (deinit)",
}
UNARY = ("const rm_uncertain *", "rm_uncertain **")
BINARY = ("const rm_uncertain *", "const rm_uncertain *", "rm_uncertain **")
GET = ("const rm_uncertain *", "double *")
PAIR = ("const rm_uncertain *", "const rm_uncertain *", "double *")
WITH_DOUBLE = ("const rm_uncertain *", "double", "rm_uncertain **")
WITH_INT = ("const rm_uncertain *", "int32_t", "rm_uncertain **")


def camel(name: str) -> str:
    """Return lowerCamelCase for a snake_case name."""
    head, *rest = name.split("_")
    return head + "".join(p[:1].upper() + p[1:] for p in rest)


def parse_header(text: str) -> list[tuple[str, tuple[str, ...], str]]:
    """Return (short name, parameter types, comment) of each function of the header."""
    found = []
    for line in text.splitlines():
        match = DECL.match(line.strip())
        if not match:
            continue
        params = []
        for item in match.group(2).split(","):
            text = item.strip()
            if text and text != "void":
                params.append(re.sub(r"\s*\b\w+$", "", text).strip())
        found.append((match.group(1)[len("rm_uncertain_") :], tuple(params), match.group(3) or ""))
    return found


def norm_types(types: tuple[str, ...]) -> tuple[str, ...]:
    """Make the spelling of C pointer types uniform."""
    return tuple(re.sub(r"\s*\*", " *", t).replace("* *", "**") for t in types)


def emit_one(short: str, types: tuple[str, ...]) -> str | None:
    """Return the Swift text of one simple function, or None when it is written by hand."""
    types = norm_types(types)
    swift = "copy" if short == "clone" else camel(short)
    cname = f"rm_uncertain_{short}"
    result = None
    if types in (UNARY, BINARY):
        params = "_ other: Uncertain" if types == BINARY else ""
        args = "handle, other.handle, " if types == BINARY else "handle, "
        result = _method(swift, cname, params, args)
    elif types in (GET, PAIR):
        pair = types == PAIR
        args = "handle, other.handle, " if pair else "handle, "
        result = _getter(swift, cname, "_ other: Uncertain" if pair else "", args)
    elif types == WITH_DOUBLE:
        result = _method(swift, cname, "_ value: Double", "handle, value, ")
        result += _method(swift, cname, "_ value: Float", "handle, Double(value), ")
    elif types == WITH_INT:
        result = _method(swift, cname, "_ exponent: Int32", "handle, exponent, ")
    elif short in ("new", "exact", "exact_i64"):
        result = _static(short, cname)
    return result


def _method(swift: str, cname: str, params: str, args: str) -> str:
    return (
        f"    public func {swift}({params}) throws -> Uncertain {{\n"
        f"        var out: OpaquePointer?\n"
        f'        try check({cname}({args}&out), "{cname}")\n'
        f"        return Uncertain(owning: out)\n"
        f"    }}\n\n"
    )


def _getter(swift: str, cname: str, params: str, args: str) -> str:
    return (
        f"    public func {swift}({params}) throws -> Double {{\n"
        f"        var out = 0.0\n"
        f'        try check({cname}({args}&out), "{cname}")\n'
        f"        return out\n"
        f"    }}\n\n"
    )


def _static(short: str, cname: str) -> str:
    body = (
        "        var out: OpaquePointer?\n"
        '        try check({c}({a}, &out), "{c}")\n'
        "        return Uncertain(owning: out)\n"
        "    }}\n\n"
    )
    if short == "new":
        sig, args = (
            "newInput(_ nominal: {t}, _ stdDev: {t})",
            ("nominal, stdDev", "Double(nominal), Double(stdDev)"),
        )
    elif short == "exact_i64":
        out = ""
        for name in ("exactI64", "exact"):
            out += f"    public static func {name}(_ value: Int64) throws -> Uncertain {{\n"
            out += body.format(c=cname, a="value")
        return out
    else:
        sig, args = "exact(_ value: {t})", ("value", "Double(value)")
    out = ""
    for kind, arg in zip(("Double", "Float"), args, strict=True):
        out += f"    public static func {sig.format(t=kind)} throws -> Uncertain {{\n"
        out += body.format(c=cname, a=arg)
    return out


def generate_swift(funcs: list[tuple[str, tuple[str, ...], str]]) -> str:
    """Return the text of Generated.swift."""
    parts = [
        (
            "// DO NOT EDIT: written by tools/gen_swift.py from the C header.\n"
            "// Run `python3 tools/gen_swift.py` to write it again.\n\n"
            "import CRiceMathUncertain\n\n"
            "extension Uncertain {\n"
        )
    ]
    for short, types, _ in funcs:
        text = emit_one(short, types)
        if text:
            parts.append(text)
    parts[-1] = parts[-1].rstrip("\n") + "\n"
    parts.append("}\n")
    return "".join(parts)


def not_here() -> dict[str, str]:
    """Return function -> reason from swift/not-in-this-package.tsv."""
    result = {}
    for line in NOT_HERE.read_text().splitlines():
        if line.strip() and not line.startswith("#"):
            name, _, reason = line.partition("\t")
            result[name.strip()] = reason.strip()
    return result


def input_text(types: tuple[str, ...]) -> str:
    """Describe the inputs of a call with units."""
    types = norm_types(types)
    if types in (UNARY, GET):
        return "`self`: a value in any unit (angles in radians)"
    if types in (BINARY, PAIR):
        return "`self` and `other`: values in any unit"
    if types == WITH_DOUBLE:
        return "`self` in any unit; a number with no unit"
    if types == WITH_INT:
        return "`self` in any unit; a whole number with no unit"
    return "see the C header"


def result_text(types: tuple[str, ...]) -> str:
    """Describe the result of a call with its unit."""
    types = norm_types(types)
    if types in (GET, PAIR):
        return "`Double`: unit of the value, its square for a variance or covariance"
    if types[-1:] == ("rm_uncertain **",):
        return "`Uncertain`: a new value, unit follows the function"
    return "see the Swift call"


def table(funcs: list[tuple[str, tuple[str, ...], str]]) -> str:
    """Return the function table of the page."""
    missing = not_here()
    rows = ["| Swift call | C function | Inputs | Result | Meaning |", "|---|---|---|---|---|"]
    for short, types, comment in funcs:
        if short in missing:
            call = "not in this package"
            inputs, result = "none", f"none. {missing[short]}"
        elif short in HAND:
            call, inputs, result = HAND[short], "see the Swift call", "see the Swift call"
        else:
            call = f"`{camel('copy' if short == 'clone' else short)}`"
            if short in ("new", "exact", "exact_i64"):
                names = {"new": "newInput", "exact": "exact", "exact_i64": "exactI64"}
                call = f"`Uncertain.{names[short]}`"
            inputs, result = input_text(types), result_text(types)
        call = call if call.startswith(("`", "not")) else f"`{call}`"
        rows.append(f"| {call} | `rm_uncertain_{short}` | {inputs} | {result} | {comment} |")
    return "\n".join(rows)


def plain_words(name: str) -> str | None:
    """Return the In plain words paragraph of a function in docs/pages/functions.md."""
    key = name.replace("_", "")
    for part in re.split(r"^(?=### )", FUNCTIONS_MD.read_text(), flags=re.MULTILINE):
        if part.startswith("### "):
            head = part.splitlines()[0][4:].replace("`", "")
            if head.rpartition("::")[2].replace("_", "").lower() == key:
                found = PLAIN.search(part)
                return found.group(1).strip() if found else None
    return None


def sections() -> str:
    """Return the page sections with the plain words of the functions of the root list."""
    out = []
    for name in SECTION_NAMES:
        text = plain_words(name)
        if text is None:
            message = f"no plain words for {name} in docs/pages/functions.md"
            raise SystemExit(message)
        out.append(f"### {name}\n\n**In plain words:** {text}\n")
    return "\n".join(out)


def replace_block(page: str, tag: str, content: str) -> str:
    """Put content between the two marker comments of tag."""
    begin, end = f"<!-- {tag}:begin -->", f"<!-- {tag}:end -->"
    head, _, rest = page.partition(begin)
    _, _, tail = rest.partition(end)
    return f"{head}{begin}\n{content}\n{end}{tail}"


def build() -> dict[Path, str]:
    """Return each generated file with its text."""
    funcs = parse_header(HEADER.read_text())
    page = PAGE.read_text()
    page = replace_block(page, "swift-functions", table(funcs))
    page = replace_block(page, "swift-sections", sections())
    return {OUT: generate_swift(funcs), PAGE: page}


def main(argv: list[str]) -> int:
    """Write the files, or with --check compare them."""
    files = build()
    if "--check" in argv:
        bad = [str(p) for p, t in files.items() if not p.exists() or p.read_text() != t]
        for name in bad:
            print(f"gen_swift: {name} differs; run python3 tools/gen_swift.py")
        return 1 if bad else 0
    for path, text in files.items():
        path.write_text(text)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
