"""Write the Kotlin wrapper files and the function table of kotlin/README.md.

The input is the Java package in java/src/main/java/com/ricemath/uncertain/ and the page
java/README.md. Run it with no argument to write the files, or with --check to fail on a
difference. Only the Python standard library is used.
"""

from __future__ import annotations

import re
import sys
from dataclasses import dataclass, field
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
JAVA = ROOT / "java/src/main/java/com/ricemath/uncertain"
OUT = ROOT / "kotlin/src/main/kotlin/com/ricemath/uncertain/kotlin"
PAGE = ROOT / "kotlin/README.md"
BEGIN = "<!-- functions: begin (written by tools/gen_kotlin.py) -->"
END = "<!-- functions: end -->"
HEADER = "// DO NOT EDIT: written by tools/gen_kotlin.py from the Java package.\n"
PACKAGE = "package com.ricemath.uncertain.kotlin\n"

SIMPLE = {
    "double": "Double", "float": "Float", "int": "Int", "long": "Long", "boolean": "Boolean",
    "String": "String", "double[]": "DoubleArray", "double[][]": "Array<DoubleArray>",
    "boolean[]": "BooleanArray", "void": "Unit",
}
# Parameters that may be left out, with the Kotlin default.
DEFAULTS = {
    "rho": "null", "upperLimit": "null", "scale": "false", "keepChain": "false",
    "seed": "0", "line": "0", "impliedLastDigit": "false",
    "options": "TextOptions()",
}
NULLABLE = {"rho": "?", "upperLimit": "?"}
ALIAS_TYPES = ("ErrorKind", "RatioKind", "UncertainException")


@dataclass
class Param:
    """One parameter of a Java method."""

    jtype: str
    name: str


@dataclass
class Method:
    """One public method of the Java class Uncertain."""

    name: str
    static: bool
    ret: str
    params: list[Param]
    doc: list[str]


@dataclass
class Record:
    """One Java record or enum."""

    name: str
    fields: list[Param]
    doc: list[str]
    defaults: str = ""
    constants: list[str] = field(default_factory=list)


def kdoc(raw: str, indent: str) -> list[str]:
    """Return KDoc lines for the text of one Javadoc comment."""
    lines = [re.sub(r"^\s*\*\s?", "", ln) for ln in raw.strip().splitlines()]
    text = "\n".join(lines)
    text = re.sub(r"\{@code ([^}]*)\}", r"`\1`", text)
    text = re.sub(r"\{@link #?([\w.]*)(?:#(\w+))?(?:\(\))?\}", _link, text)
    text = text.replace("<p>", "").replace("@throws", "@throws")
    out = []
    for line in text.splitlines():
        out.append(f"{indent} * {line}".rstrip())
    return [f"{indent}/**", *out, f"{indent} */"]


def _link(match: re.Match[str]) -> str:
    """Return the KDoc form of one Javadoc link."""
    first, second = match.group(1), match.group(2)
    return f"[{first}.{second}]" if first and second else f"[{first or second}]"


def split_params(text: str) -> list[Param]:
    """Split a parameter list of Java into parameters."""
    found = []
    for part in re.split(r",\s*", " ".join(text.split())):
        if part:
            jtype, _, name = part.rpartition(" ")
            found.append(Param(jtype.strip(), name))
    return found


def parse_methods(source: str) -> list[Method]:
    """Return the public methods of Uncertain.java."""
    pattern = re.compile(
        r"/\*\*((?:(?!\*/).)*?)\*/\s*public (static )?([\w\[\]]+) (\w+)\(([^)]*)\)",
        re.DOTALL,
    )
    methods = []
    for m in pattern.finditer(source):
        doc = m.group(1)
        methods.append(
            Method(m.group(4), bool(m.group(2)), m.group(3), split_params(m.group(5)), [doc]),
        )
    return methods


def parse_record(path: Path) -> Record:
    """Return the record or enum that one Java file declares."""
    text = path.read_text()
    doc = re.search(r"/\*\*((?:(?!\*/).)*?)\*/\s*public (?:record|enum|final)", text, re.DOTALL)
    raw = doc.group(1) if doc else ""
    rec = re.search(r"public record (\w+)\(([^)]*)\)", text, re.DOTALL)
    if rec:
        record = Record(rec.group(1), split_params(rec.group(2)), [raw])
        new = re.search(r"new " + record.name + r"\(([^)]*)\)", text)
        record.defaults = new.group(1) if new else ""
        return record
    enum = re.search(r"public enum (\w+) \{([^;}]*)", text)
    if enum is None:
        message = f"{path.name} is not a record or an enum"
        raise ValueError(message)
    names = [n.strip() for n in enum.group(2).split(",") if n.strip()]
    return Record(enum.group(1), [], [raw], constants=names)


def ktype(jtype: str, *, nullable: str = "") -> str:
    """Return the Kotlin type of a Java type."""
    base = jtype.removesuffix("...")
    if jtype.endswith("..."):
        return "Uncertain"
    if base == "Uncertain[]":
        return "Array<Uncertain>" + nullable
    if base == "McFunction":
        return "(DoubleArray) -> Double"
    if base in SIMPLE:
        return SIMPLE[base] + nullable
    return base + nullable


def to_java(param: Param) -> str:
    """Return the expression that gives the Java value of a Kotlin parameter."""
    name, jtype = param.name, param.jtype
    if jtype.endswith("..."):
        return f"*{name}.map {{ it.java }}.toTypedArray()"
    table = {
        "Uncertain": f"{name}.java",
        "Uncertain[]": f"{name}.map {{ it.java }}.toTypedArray()",
        "TextOptions": f"{name}.toJava()",
        "BayesOptions": f"{name}?.toJava()",
        "McFunction": f"JMcFunction {{ {name}(it) }}",
    }
    return table.get(jtype, name)


def from_java(jtype: str, expr: str) -> str:
    """Return the expression that gives the Kotlin value of a Java result."""
    if jtype == "Uncertain":
        return f"Uncertain({expr})"
    if jtype == "Uncertain[]":
        return f"{expr}.map {{ Uncertain(it) }}.toTypedArray()"
    if jtype.endswith("Result") or jtype == "RatioInterval":
        return f"{expr}.toKotlin()"
    return expr


def kparams(method: Method) -> str:
    """Return the Kotlin parameter list of a method."""
    out = []
    for p in method.params:
        typ = ktype(p.jtype, nullable=NULLABLE.get(p.name, ""))
        if p.name == "options" and p.jtype == "BayesOptions":
            typ, default = "BayesOptions?", " = null"
        else:
            default = f" = {DEFAULTS[p.name]}" if p.name in DEFAULTS else ""
        vararg = "vararg " if p.jtype.endswith("...") else ""
        out.append(f"{vararg}{p.name}: {typ}{default}")
    return ", ".join(out)


def kreturn(method: Method) -> str:
    """Return the Kotlin return type of a method."""
    if method.ret == "Object[]":
        return "Pair<Uncertain, CombineResult>"
    return ktype(method.ret)


def kbody(method: Method) -> str:
    """Return the expression of the body of a wrapper method."""
    args = ", ".join(to_java(p) for p in method.params)
    target = "JUncertain" if method.static else "java"
    call = f"{target}.{method.name}({args})"
    if method.ret == "Object[]":
        return (
            f"{call}.let {{ Pair(Uncertain(it[0] as JUncertain),"
            " (it[1] as JCombineResult).toKotlin()) }"
        )
    return from_java(method.ret, call)


def render_method(method: Method, indent: str) -> list[str]:
    """Return the Kotlin lines of one wrapper method."""
    head = f"{indent}fun {method.name}({kparams(method)}): {kreturn(method)} ="
    lines = [*kdoc(method.doc[0], indent), head, f"{indent}    {kbody(method)}", ""]
    return lines


def render_class(methods: list[Method]) -> str:
    """Return the text of Uncertain.kt."""
    skip = {"close", "toString", "version"}
    chosen = [m for m in methods if m.name not in skip]
    out = [HEADER + PACKAGE, "import com.ricemath.uncertain.CombineResult as JCombineResult"]
    out += [
        "import com.ricemath.uncertain.McFunction as JMcFunction",
        "import com.ricemath.uncertain.Uncertain as JUncertain",
        "",
        "/**",
        " * A measured value: a best guess and an uncertainty, with its correlations.",
        " *",
        " * Close it when you are done. Use it in a `use` block.",
        " */",
        "class Uncertain internal constructor(internal val java: JUncertain) : AutoCloseable {",
        "    /** Frees the memory of the C library for this value. You can call it twice. */",
        "    override fun close() = java.close()",
        "",
        "    /** Writes the value with the default options, for example `1.234+/-0.056`. */",
        "    override fun toString(): String = java.toString()",
        "",
        "    /** Writes the value with the options [options]. */",
        "    fun toString(options: TextOptions): String = java.toString(options.toJava())",
        "",
    ]
    for method in chosen:
        if not method.static:
            out += render_method(method, "    ")
    out += ["    companion object {"]
    out += ["        /** The version text of the C library. */", "        fun version(): String ="]
    out += ["            JUncertain.version()", ""]
    for method in chosen:
        if method.static:
            out += render_method(method, "        ")
    while out[-1] == "":
        out.pop()
    out += ["    }", "}", ""]
    return "\n".join(out)


def render_records(records: list[Record]) -> str:
    """Return the text of Results.kt."""
    out = [HEADER + PACKAGE, "import com.ricemath.uncertain.BayesOptions as JBayesOptions"]
    for rec in records:
        if rec.fields:
            out.append(f"import com.ricemath.uncertain.{rec.name} as J{rec.name}")
    out.append("")
    out.append("/** The error type of the Java package; read `kind()` to know the cause. */")
    out.append("typealias UncertainException = com.ricemath.uncertain.UncertainException")
    out.append("")
    out.append("/** The kinds of error of the library. */")
    out.append("typealias ErrorKind = com.ricemath.uncertain.ErrorKind")
    out.append("")
    out.append("/** The kind of a ratio interval. */")
    out.append("typealias RatioKind = com.ricemath.uncertain.RatioKind")
    out.append("")
    for rec in records:
        if rec.fields:
            out += render_record(rec)
    return "\n".join(out)


def render_record(rec: Record) -> list[str]:
    """Return the Kotlin lines of one result or option class."""
    defaults = [d.strip() for d in rec.defaults.split(",")] if rec.defaults else []
    use_defaults = len(defaults) == len(rec.fields)
    names = []
    for i, f in enumerate(rec.fields):
        typ = "Double?" if f.jtype == "OptionalDouble" else ktype(f.jtype)
        value = f" = {defaults[i]}" if use_defaults else ""
        names.append(f"    val {f.name}: {typ}{value},")
    text = [re.sub(r"@param (\w+)", r"@property \1", ln) for ln in kdoc(rec.doc[0], "")]
    out = [*text, f"data class {rec.name}(", *names, ") {"]
    if rec.name.endswith("Options"):
        out += [f"    internal fun toJava() = J{rec.name}({', '.join(f.name for f in rec.fields)})"]
    else:
        out += [f"    internal fun toKotlin() = {rec.name}()"]
    out += ["}", ""]
    return out


def render_converters(records: list[Record]) -> str:
    """Return the text of Convert.kt, which turns Java results into Kotlin results."""
    out = [HEADER + PACKAGE]
    for rec in records:
        if rec.fields and not rec.name.endswith("Options"):
            out.append(f"import com.ricemath.uncertain.{rec.name} as J{rec.name}")
    out.append("")
    for rec in records:
        if not rec.fields or rec.name.endswith("Options"):
            continue
        args = []
        for f in rec.fields:
            src = f"{f.name}()"
            if f.jtype == "OptionalDouble":
                args.append(f"if ({src}.isPresent) {src}.asDouble else null")
            else:
                args.append(src)
        out.append(f"internal fun J{rec.name}.toKotlin(): {rec.name} =")
        out.append(f"    {rec.name}({', '.join(args)})")
        out.append("")
    return "\n".join(out)


def fix_results(text: str, records: list[Record]) -> str:
    """Replace the stub toKotlin members of the data classes: they live in Convert.kt."""
    for rec in records:
        text = text.replace(f"    internal fun toKotlin() = {rec.name}()\n", "")
    return re.sub(r"\) \{\n\}\n", ")\n", text)


def plain_words(page: str) -> dict[str, str]:
    """Map a function name to its In plain words paragraph of java/README.md."""
    found = {}
    for part in re.split(r"^(?=### )", page, flags=re.MULTILINE):
        head = re.match(r"### `?(\w+)`?\n", part)
        words = re.search(r"\*\*In plain words:\*\*[ \t]*(.+(?:\n(?!\n).+)*)", part)
        if head and words:
            found[head.group(1)] = words.group(1).strip()
    return found


def sentence(doc: str) -> str:
    """Return the first sentence of a Javadoc comment as plain text."""
    text = " ".join(re.sub(r"^\s*\*\s?", "", ln) for ln in doc.strip().splitlines())
    text = re.sub(r"\{@\w+ #?([^}]*)\}", r"\1", text.split("@")[0] if text.startswith("@") else text)
    first = re.split(r"\s@\w+", text)[0].strip()
    return first


def tag_text(doc: str, tag: str) -> list[str]:
    """Return the texts of the Javadoc tag in a comment."""
    flat = " ".join(re.sub(r"^\s*\*\s?", "", ln) for ln in doc.strip().splitlines())
    flat = re.sub(r"\{@\w+ #?([^}]*)\}", r"\1", flat)
    parts = re.split(r"\s(?=@\w+)", flat)
    return [p.split(" ", 1)[1].strip() for p in parts if p.startswith(f"@{tag} ") and " " in p]


def table_row(method: Method) -> str:
    """Return one line of the function table."""
    names = ", ".join(f"`{p.name}`" for p in method.params) or "none"
    ins = "; ".join(tag_text(method.doc[0], "param")) or "no input"
    out = "; ".join(tag_text(method.doc[0], "return")) or "no result"
    call = f"{method.name}({kparams(method)})"
    return f"| `{method.name}` | {names}: {ins} | {out} | `{call}` |".replace("\n", " ")


def render_page_region(methods: list[Method], words: dict[str, str]) -> str:
    """Return the function table and the function sections of the page."""
    skip = {"close", "toString"}
    chosen = [m for m in methods if m.name not in skip]
    out = ["| Function | Inputs, with units | Result, with unit | Kotlin call |",
           "|---|---|---|---|"]
    out += [table_row(m) for m in chosen]
    out.append("")
    for m in chosen:
        text = words.get(m.name) or sentence(m.doc[0])
        out += [f"### `{m.name}`", "", f"**In plain words:** {text}", ""]
    return "\n".join(out)


def build() -> dict[Path, str]:
    """Return each generated file with its text."""
    methods = parse_methods((JAVA / "Uncertain.java").read_text())
    names = ["BayesOptions", "TextOptions", "BayesResult", "BcesResult", "CombineResult",
             "FitResult", "McResult", "RatioInterval", "ScatterMlResult", "ScatterResult"]
    records = [parse_record(JAVA / f"{n}.java") for n in names]
    files = {
        OUT / "Uncertain.kt": render_class(methods),
        OUT / "Results.kt": fix_results(render_records(records), records),
        OUT / "Convert.kt": render_converters(records),
    }
    page = PAGE.read_text()
    words = plain_words((ROOT / "java/README.md").read_text())
    region = f"{BEGIN}\n\n{render_page_region(methods, words)}\n{END}"
    if BEGIN in page and END in page:
        head, _, rest = page.partition(BEGIN)
        files[PAGE] = head + region + rest.partition(END)[2]
    return files


def main(argv: list[str]) -> int:
    """Write the files, or with --check compare them and return 1 on a difference."""
    check = "--check" in argv
    status = 0
    for path, text in build().items():
        if check:
            if not path.exists() or path.read_text() != text:
                sys.stderr.write(f"gen_kotlin: {path.relative_to(ROOT)} differs\n")
                status = 1
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text)
    return status


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
