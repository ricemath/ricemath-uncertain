"""Draw replayable C cases, compare number forms, and export a bit-preserving table."""

from __future__ import annotations

import argparse
import contextlib
import csv
import ctypes as ct
import importlib
import importlib.util
import io
import json
import math
import os
import random
import re
import secrets
import struct
import sys
import tempfile
from dataclasses import dataclass
from pathlib import Path
from typing import TYPE_CHECKING, cast

if TYPE_CHECKING:
    from collections.abc import Callable

ROOT = Path(__file__).resolve().parents[1]
PREFIX = "rm_uncertain_"
F32_REL_LIMIT = 1 / 10000
EXACT_REL_LIMIT = 1 / 1000000000
EXACT_ABS_LIMIT = 1 / 1000000000000
MAX_ATTEMPTS = 20
MPMATH_VERSION = "1.3.0"
REFERENCE_HEADER = "function\tprogram\tcallable\targuments\tlimit_rel\tlimit_abs\tlimit_source\n"
SCALARS = {
    "double": ct.c_double,
    "float": ct.c_float,
    "int": ct.c_int,
    "int8_t": ct.c_int8,
    "int16_t": ct.c_int16,
    "int32_t": ct.c_int32,
    "int64_t": ct.c_int64,
    "uint8_t": ct.c_uint8,
    "uint16_t": ct.c_uint16,
    "uint32_t": ct.c_uint32,
    "uint64_t": ct.c_uint64,
    "size_t": ct.c_size_t,
}
HANDLE = "rm_uncertain"
Value = int | float | tuple[float, float] | ct.Structure


@dataclass(frozen=True)
class Parameter:
    """A normalized C type and its parameter name."""

    kind: str
    name: str


@dataclass(frozen=True)
class Function:
    """A C function with an optional status/out result."""

    name: str
    result: str
    inputs: tuple[Parameter, ...]
    output: str = ""
    reason: str = ""


class InvalidCaseError(Exception):
    """The C function rejected the input or returned a nonfinite result."""


def read_tsv(path: Path) -> list[dict[str, str]]:
    """Read a source table, allowing comments and an absent optional file."""
    if not path.exists():
        return []
    with path.open(encoding="utf-8") as stream:
        return list(csv.DictReader((s for s in stream if not s.startswith("#")), delimiter="\t"))


def declarations(folder: Path) -> tuple[list[Function], dict[str, type]]:
    """Discover every prototype and the supported two-field number structures."""
    files = sorted(folder.glob("*.h"))
    if not files:
        msg = f"no C headers in {folder}"
        raise ValueError(msg)
    text = "\n".join(p.read_text() for p in files)
    text = re.sub(r"/\*.*?\*/|//[^\n]*", "", text, flags=re.DOTALL)
    types: dict[str, type] = SCALARS.copy()
    for name, body, alias in re.findall(r"typedef struct (\w+)\s*\{([^}]+)\}\s*(\w+);", text):
        fields = re.findall(r"(\w+)\s+(\w+)\s*;", body)
        names = [n for _, n in fields]
        if (
            len(fields) == 2
            and names
            in (["numerator", "denominator"], ["value", "std_dev"], ["nominal", "std_dev"])
            and all(t in SCALARS for t, _ in fields)
        ):
            types[alias] = type(
                name, (ct.Structure,), {"_fields_": [(n, SCALARS[t]) for t, n in fields]}
            )
    pattern = r"([\w\s*]+?)\b(" + PREFIX + r"\w+)\s*\(([^;{}]*)\)\s*;"
    functions = [
        prototype(result, symbol, arguments, types)
        for result, symbol, arguments in re.findall(pattern, text)
    ]
    if not functions:
        msg = "no C prototypes discovered"
        raise ValueError(msg)
    return functions, types


def prototype(result: str, symbol: str, arguments: str, types: dict) -> Function:
    """Classify one prototype, allowing only unambiguous scalar output pointers."""
    params = []
    for arg in arguments.split(","):
        if arg.strip() in ("", "void"):
            continue
        match = re.fullmatch(r"\s*(.*?)\b(\w+)\s*", arg)
        if match is None:
            msg = f"unparsed C parameter: {symbol}: {arg}"
            raise ValueError(msg)
        kind = re.sub(r"\s+", " ", match[1].replace("*", " * ")).strip()
        params.append(Parameter(kind, match[2]))
    result = result.strip().splitlines()[-1].strip()
    output = ""
    if result == "int32_t" and params:
        last = params[-1]
        if last.kind == HANDLE + " * *" and last.name == "out":
            output = HANDLE
        elif (
            last.kind.endswith(" *") and last.kind[:-2] in types and last.name in ("out", "agrees")
        ):
            output = last.kind[:-2]
        if output:
            params.pop()
    reason = ""
    if (output or result) not in {*types, HANDLE}:
        reason = "text, void, or unsupported result structure"
    elif any(p.kind not in types and p.kind != "const " + HANDLE + " *" for p in params):
        reason = "array, text, callback, pointer, or unsupported input structure"
    return Function(symbol.removeprefix(PREFIX), result, tuple(params), output, reason)


def cell(value: Value, kind: str) -> str:
    """Encode a value without rounding its representation."""
    if isinstance(value, tuple):
        first, second = value
        return "u:" + cell(first, "double") + "," + cell(second, "double")
    if isinstance(value, ct.Structure) and hasattr(value, "numerator"):
        return f"r:{value.numerator}/{value.denominator}"
    if isinstance(value, ct.Structure):
        return cell((nominal(value), value.std_dev), HANDLE)
    if kind == "float":
        return "f:" + struct.pack(">f", value).hex()
    if kind == "double":
        return "d:" + struct.pack(">d", value).hex()
    return f"i:{value}"


def nominal(value: Value) -> float:
    """Convert any supported number form to its nominal double."""
    if isinstance(value, tuple):
        return value[0]
    if isinstance(value, ct.Structure):
        if hasattr(value, "numerator"):
            return value.numerator / value.denominator
        return getattr(value, "value", getattr(value, "nominal", 0))
    return value


class Library:
    """Own all temporary handles and call the declared ABI through ctypes."""

    def __init__(self, path: Path, types: dict[str, type]) -> None:
        """Load a required shared library; missing files are fatal."""
        self.lib = ct.CDLL(str(path.resolve()))
        self.types = types

    def invoke(self, function: Function, inputs: list) -> Value:
        """Call once and release every owned handle even on a C error."""
        handles = []
        try:
            args, kinds = [], []
            for parameter, value in zip(function.inputs, inputs, strict=True):
                if parameter.kind == "const " + HANDLE + " *":
                    handle = ct.c_void_p()
                    self.lib.rm_uncertain_new.argtypes = [
                        ct.c_double,
                        ct.c_double,
                        ct.POINTER(ct.c_void_p),
                    ]
                    if self.lib.rm_uncertain_new(*value, ct.byref(handle)):
                        raise InvalidCaseError
                    handles.append(handle)
                    args.append(handle)
                    kinds.append(ct.c_void_p)
                else:
                    args.append(value)
                    kinds.append(self.types[parameter.kind])
            call = getattr(self.lib, PREFIX + function.name)
            call.restype = self.types[function.result]
            if function.output:
                out = ct.c_void_p() if function.output == HANDLE else self.types[function.output]()
                call.argtypes = [*kinds, ct.POINTER(type(out))]
                if call(*args, ct.byref(out)):
                    raise InvalidCaseError
                if function.output == HANDLE:
                    handles.append(out)
                    result = []
                    for accessor in ("nominal", "std_dev"):
                        scalar = ct.c_double()
                        get = getattr(self.lib, PREFIX + accessor)
                        get.argtypes = [ct.c_void_p, ct.POINTER(ct.c_double)]
                        if get(out, ct.byref(scalar)):
                            raise InvalidCaseError
                        result.append(scalar.value)
                    return result[0], result[1]
                return cast("Value", out if isinstance(out, ct.Structure) else out.value)
            call.argtypes = kinds
            return call(*args)
        finally:
            self.lib.rm_uncertain_free.argtypes = [ct.c_void_p]
            self.lib.rm_uncertain_free.restype = None
            for handle in handles:
                self.lib.rm_uncertain_free(handle)


def base_name(name: str) -> str:
    """Find the plain function name for a known form suffix."""
    for suffix in ("_f32", "_u", "_ratio", "_i64"):
        if name.endswith(suffix):
            return name.removesuffix(suffix)
    return name


def sources(root: Path) -> tuple[dict, dict, set[str]]:
    """Read ranges, examples, documented form semantics, and open findings."""
    ranges = {}
    for path in sorted((root / "tools/random_inputs.d").glob("ranges*.tsv")):
        for row in read_tsv(path):
            ranges[(row["function"], row["input"])] = row
    examples = {}
    for path in (
        root / "docs/number-forms.tsv",
        *sorted((root / "docs/number-forms").glob("*.tsv")),
    ):
        for row in read_tsv(path):
            examples[row["function"]] = row
    findings = {r["function"] for r in read_tsv(root / "tools/random_inputs.d/findings.tsv")}
    return ranges, examples, findings


def input_source(function: Function, ranges: dict, examples: dict, root: Path) -> list | None:
    """Prefer explicit ranges, then number-form examples, then spec examples."""
    base = base_name(function.name)
    example = examples.get(function.name, examples.get(base, {})).get("example")
    if not example:
        spec = root / "spec/functions" / (base + ".yaml")
        if spec.exists():
            match = re.search(r"^example:\s*(\{.*\}|\[.*\])\s*$", spec.read_text(), re.MULTILINE)
            example = match[1] if match else None
    values = json.loads(example) if example else {}
    if isinstance(values, list):
        values = dict(zip((p.name for p in function.inputs), values, strict=True))
    result = []
    for parameter in function.inputs:
        row = ranges.get((function.name, parameter.name), ranges.get((base, parameter.name)))
        if row:
            result.append(row)
        elif parameter.name in values:
            result.append({"example": values[parameter.name]})
        else:
            return None
    return result


def draw(rng: random.Random, parameter: Parameter, source: dict, types: dict) -> Value:
    """Draw a typed input from a range or a log-scaled example."""
    kind = parameter.kind
    if "example" in source:
        value = source["example"]
        if kind not in ("double", "float", "const " + HANDLE + " *"):
            return value
        value = nominal(value) * math.exp(rng.uniform(math.log(1 / 4), math.log(4)))
    else:
        low, high = float(source["low"]), float(source["high"])
        if source["kind"] == "integer":
            value = rng.randint(int(low), int(high))
        elif source["kind"] == "log":
            value = math.exp(rng.uniform(math.log(low), math.log(high)))
        elif source["kind"] == "real":
            value = rng.uniform(low, high)
        else:
            msg = f"unknown range kind: {source}"
            raise ValueError(msg)
    if kind == "const " + HANDLE + " *":
        return value, abs(value) * 10 ** rng.uniform(-6, -2)
    if kind in ("double", "float"):
        return ct.c_float(value).value if kind == "float" else value
    scalar = types[kind]
    if issubclass(scalar, ct.Structure):
        names = [field[0] for field in scalar._fields_]
        if names == ["numerator", "denominator"]:
            return scalar(rng.randint(-1000, 1000), rng.randint(1, 1000))
        return scalar(value, abs(value) * 10 ** rng.uniform(-6, -2))
    return int(value)


def comparison(
    function: Function, inputs: list, result: Value, check: Check
) -> tuple[Value, bool, str]:
    """Compare a form against the plain call at exactly its nominal inputs."""
    functions = {f.name: f for f in check.functions if not f.reason}
    base = base_name(function.name)
    if base == function.name or base not in functions:
        return result, True, "no corresponding plain form"
    plain = functions[base]
    converted = [
        int(nominal(v)) if p.kind in SCALARS and p.kind not in ("double", "float") else nominal(v)
        for p, v in zip(plain.inputs, inputs, strict=True)
    ]
    expected = check.invoke(plain, converted)
    value = nominal(result)
    expected = nominal(expected)
    _, examples, _ = sources(check.root)
    row = examples.get(function.name, examples.get(base, {}))
    column = {"_f32": "f32", "_ratio": "ratio", "_i64": "integer"}
    semantics = next((row.get(v, "") for k, v in column.items() if function.name.endswith(k)), "")
    if function.name.endswith("_f32"):
        if "native" in semantics:
            return (
                expected,
                math.isclose(value, expected, rel_tol=F32_REL_LIMIT),
                f"relative {F32_REL_LIMIT}",
            )
        expected = ct.c_float(expected).value
        return expected, cell(value, "float") == cell(expected, "float"), "identical f32 bits"
    if function.name.endswith("_u"):
        uncertainty = (
            result[1] if isinstance(result, tuple) else cast("ct.Structure", result).std_dev
        )
        valid = math.isfinite(uncertainty) and uncertainty >= 0
        return (
            expected,
            valid and cell(value, "double") == cell(expected, "double"),
            "identical nominal bits; finite nonnegative uncertainty",
        )
    if "exact" in semantics:
        return (
            expected,
            math.isclose(value, expected, rel_tol=EXACT_REL_LIMIT, abs_tol=EXACT_ABS_LIMIT),
            f"relative {EXACT_REL_LIMIT} or absolute {EXACT_ABS_LIMIT}",
        )
    return expected, cell(value, "double") == cell(expected, "double"), "identical f64 bits"


def describe(value: Value) -> str:
    """Format result values with stable decimal text and hexadecimal bits."""
    kind = "double" if isinstance(value, (int, float)) else HANDLE
    return f"{nominal(value):.17g}({cell(value, kind)})"


def diagnostic(seed: int, function: Function, inputs: list, observed: tuple) -> str:
    """Include decimal values, bits, both results, difference, and the limit."""
    result, expected, limit = observed
    values = ",".join(
        f"{nominal(v):.17g}({cell(v, HANDLE if isinstance(v, tuple) else p.kind)})"
        for p, v in zip(function.inputs, inputs, strict=True)
    )
    return (
        f"seed {seed} {function.name} inputs=[{values}] result={describe(result)} "
        f"expected={describe(expected)} difference={nominal(result) - nominal(expected):.17g} "
        f"limit={limit}"
    )


class CaseRandom(random.Random):
    """A reproducible test-case generator; its output has no security purpose."""


@dataclass
class Check:
    """The inputs and destinations of a single seeded check."""

    seed: int
    count: int
    functions: list[Function]
    types: dict
    invoke: Callable
    root: Path
    table: io.TextIOBase | None = None
    rng: CaseRandom | None = None
    reference: dict | None = None


def case(check: Check, function: Function, source: list, rng: CaseRandom) -> bool:
    """Try one case at most twenty times and write either evidence or a failure."""
    inputs = []
    for _attempt in range(MAX_ATTEMPTS):
        inputs = [
            draw(cast("random.Random", rng), p, s, check.types)
            for p, s in zip(function.inputs, source, strict=True)
        ]
        try:
            result = check.invoke(function, inputs)
            if not math.isfinite(nominal(result)):
                continue
            expected, passed, limit = comparison(function, inputs, result, check)
            break
        except (InvalidCaseError, OverflowError, ZeroDivisionError):
            continue
    else:
        print(
            diagnostic(
                check.seed,
                function,
                inputs,
                (math.nan, math.nan, f"{MAX_ATTEMPTS} attempts; expected valid result"),
            )
        )
        return False
    if not passed:
        print(diagnostic(check.seed, function, inputs, (result, expected, limit)))
    if check.table:
        cells = [
            cell(v, HANDLE if isinstance(v, tuple) else p.kind)
            for p, v in zip(function.inputs, inputs, strict=True)
        ]
        check.table.write(
            "\t".join([function.name, *cells, cell(result, function.output or function.result)])
            + "\n"
        )
    return passed


def run(check: Check) -> int:
    """Run bounded draws; every rejection is retried and every failure is reported."""
    print(f"random check: seed {check.seed}")
    if check.table:
        check.table.write(f"# seed {check.seed}\n")
    rng = CaseRandom(check.seed)
    ranges, examples, findings = sources(check.root)
    print(f"open findings: {len(findings)}")
    failures, cases, drawn = 0, 0, 0
    missing = []
    for function in check.functions:
        if function.reason or function.name in findings:
            continue
        source = input_source(function, ranges, examples, check.root)
        if source is None:
            missing.append(function.name)
            continue
        for _ in range(check.count):
            passed = case(check, function, source, rng)
            failures += not passed
            cases += 1
        drawn += 1
    print(f"no inputs: {len(missing)}" + (" " + ",".join(missing) if missing else ""))
    if cases == 0:
        failures += 1
        print("random check: table has no case")
    if failures:
        print(f"random check: {failures} failures; repeat with RICEMATH_RANDOM_SEED={check.seed}")
        return 1
    print(f"random check: {cases} cases, {drawn} functions, 0 failures")
    return 0


def find_mpmath() -> object | None:
    """Return the mpmath module in the required version, or None."""
    try:
        mpmath = importlib.import_module("mpmath")
    except ImportError:
        return None
    return mpmath if mpmath.__version__ == MPMATH_VERSION else None


def reference_rows(root: Path) -> list[dict[str, str]]:
    """Read every program file of the list of references."""
    rows = []
    for path in sorted((root / "tools/random_reference.d").glob("*.tsv")):
        rows.extend(read_tsv(path))
    names = [r["function"] for r in rows]
    validate(len(names) == len(set(names)), "a function has two lines in random_reference.d")
    return rows


def load_callable(root: Path, program: str, name: str) -> Callable:
    """Import a program of tools/oracle/ as a module; it writes no file."""
    path = root / program
    sys.path.insert(0, str(path.parent))
    spec = importlib.util.spec_from_file_location("reference_" + path.stem, path)
    if spec is None or spec.loader is None:
        raise ImportError(str(path))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return cast("Callable", getattr(module, name))


def reference_case(check: Check, function: Function, source: list, line: dict, mp: object) -> bool:
    """Draw one case, compare the Rust nominal with the mpmath result, print a failure."""
    rng, references = check.rng, check.reference
    validate(rng is not None and references is not None, "reference mode needs rng and references")
    reference = cast("dict", references)[function.name]
    names = line["arguments"].split(",")
    inputs: list = []
    for _attempt in range(MAX_ATTEMPTS):
        inputs = [
            draw(cast("random.Random", rng), p, s, check.types)
            for p, s in zip(function.inputs, source, strict=True)
        ]
        try:
            result = check.invoke(function, inputs)
        except (InvalidCaseError, OverflowError, ZeroDivisionError):
            continue
        if math.isfinite(nominal(result)):
            break
    else:
        print(diagnostic(check.seed, function, inputs, (math.nan, math.nan, "no valid case")))
        return False
    by_name = {p.name: nominal(v) for p, v in zip(function.inputs, inputs, strict=True)}
    kinds = {p.name: p.kind for p in function.inputs}
    values = [
        int(by_name[n])
        if kinds[n] in SCALARS and kinds[n] not in ("double", "float")
        else by_name[n]
        for n in names
    ]
    expected = reference(function.name, *values)
    number = cast("Callable", mp.mpf)  # type: ignore[attr-defined]
    difference = abs(number(nominal(result)) - number(expected))
    scale = abs(number(expected)) or 1
    limit_abs = line["limit_abs"]
    if number(expected) == 0 and limit_abs:
        passed, limit = difference <= number(limit_abs), f"absolute {limit_abs}"
    else:
        passed = difference / scale <= number(line["limit_rel"])
        limit = f"relative {line['limit_rel']}"
    if not passed:
        print(diagnostic(check.seed, function, inputs, (result, float(expected), limit)))
    return passed


def run_reference(check: Check, mp: object | None, *, complete: bool = False) -> int:
    """Compare every listed function with its independent mpmath calculation."""
    print(f"random check: seed {check.seed}")
    if mp is None:
        print(f"MISSING TOOL: mpmath (version {MPMATH_VERSION})")
        return 1
    mp.mp.dps = 50  # type: ignore[attr-defined]
    rows = reference_rows(check.root)
    lines = {r["function"]: r for r in rows if r["callable"] != "none"}
    listed = {r["function"] for r in rows}
    none = sum(r["callable"] == "none" for r in rows)
    check.reference = {}
    for name, line in lines.items():
        check.reference[name] = load_callable(check.root, line["program"], line["callable"])
    ranges, examples, findings = sources(check.root)
    rng_functions = 0
    failures, cases, no_line = 0, 0, 0
    check.rng = CaseRandom(check.seed)
    for function in check.functions:
        if function.reason or function.name in findings:
            continue
        source = input_source(function, ranges, examples, check.root)
        if complete and function.name not in listed:
            print(f"random check: {function.name} has no line in tools/random_reference.d/")
            failures += 1
            no_line += 1
            continue
        if function.name not in lines or source is None:
            no_line += 1
            continue
        rng_functions += 1
        for _ in range(check.count):
            failures += not reference_case(check, function, source, lines[function.name], mp)
            cases += 1
    print(
        f"reference: {rng_functions} functions, none: {none}, no line: {no_line}, "
        f"open findings: {len(findings)}"
    )
    if cases == 0:
        failures += 1
        print("random check: table has no case")
    if failures:
        print(f"random check: {failures} failures; repeat with RICEMATH_RANDOM_SEED={check.seed}")
        return 1
    print(f"random check: {cases} cases, {rng_functions} functions, 0 failures")
    return 0


def reference_self_test() -> int:
    """Prove that a wrong reference exits 1 and that a missing mpmath is named."""
    mp = find_mpmath()
    if mp is None:
        return run_reference(Check(0, 1, [], {}, print, ROOT), None)
    with tempfile.TemporaryDirectory() as folder:
        root = Path(folder)
        (root / "tools/random_reference.d").mkdir(parents=True)
        (root / "tools/random_inputs.d").mkdir(parents=True)
        (root / "tools/random_inputs.d/ranges.tsv").write_text(
            "function\tinput\tlow\thigh\tkind\treason\tcheck\ndouble_it\tx\t1\t2\treal\tr\tc\n"
        )
        (root / "stand_in.py").write_text("def ref(name, x):\n    return 2 * x\n")
        (root / "tools/random_reference.d/stand_in.tsv").write_text(
            REFERENCE_HEADER + "double_it\tstand_in.py\tref\tx\t1e-13\t\tself-test\n"
        )
        function = Function("double_it", "double", (Parameter("double", "x"),))

        def outcome(invoke: Callable) -> tuple[int, str]:
            out = io.StringIO()
            with contextlib.redirect_stdout(out):
                code = run_reference(Check(7, 3, [function], SCALARS, invoke, root), mp)
            return code, out.getvalue()

        code, _ = outcome(lambda _f, inputs: 2 * inputs[0])
        validate(code == 0, "self-test: a right result must pass")
        code, text = outcome(lambda _f, inputs: 2 * inputs[0] + 1)
        validate(code == 1, "self-test: a wrong result must exit 1")
        for part in ("seed 7 double_it", "inputs=[", "result=", "expected=", "repeat with"):
            validate(part in text, f"self-test: the failure line lacks {part}")
    return 0


def self_test() -> None:
    """Prove seed replay, new entropy, bounded retry, and a deliberately bad form."""
    with tempfile.TemporaryDirectory() as folder:
        root = Path(folder)
        data = root / "tools/random_inputs.d"
        data.mkdir(parents=True)
        (data / "ranges.tsv").write_text("function\tinput\tlow\thigh\tkind\nprobe\tx\t1\t4\treal\n")
        plain = Function("probe", "double", (Parameter("double", "x"),))
        form = Function("probe_f32", "float", (Parameter("float", "x"),))
        functions = [plain, form]

        def stand_in(_function: Function, inputs: list) -> float:
            return nominal(inputs[0]) * 2

        def capture(seed: int, invoke: Callable) -> tuple[int, str, str]:
            stdout, table = io.StringIO(), io.StringIO()
            with contextlib.redirect_stdout(stdout):
                status = run(Check(seed, 3, functions, SCALARS, invoke, root, table))
            return status, stdout.getvalue(), table.getvalue()

        first = capture(19, stand_in)
        assert first == capture(19, stand_in)
        assert first[0] == 0
        assert first[1].startswith("random check: seed 19\n")
        seed_a, seed_b = secrets.randbits(63), secrets.randbits(63)
        assert seed_a != seed_b
        assert capture(seed_a, stand_in)[2] != capture(seed_b, stand_in)[2]

        def wrong(function: Function, inputs: list) -> float:
            return stand_in(function, inputs) + (1 if function.name.endswith("_f32") else 0)

        status, output, _ = capture(19, wrong)
        assert status == 1
        assert all(
            s in output
            for s in (
                "seed 19",
                "probe_f32",
                "inputs=",
                "result=",
                "expected=",
                "difference=",
                "limit=",
                "repeat with RICEMATH_RANDOM_SEED=19",
            )
        )
        attempts = []

        def rejected(function: Function, inputs: list) -> float:
            attempts.append(function.name)
            if len(attempts) == 1:
                raise InvalidCaseError
            return stand_in(function, inputs)

        assert capture(19, rejected)[0] == 0
        assert len(attempts) == 10

        def always_invalid(_function: Function, _inputs: list) -> float:
            raise InvalidCaseError

        assert capture(19, always_invalid)[0] == 1
        assert capture(19, lambda _function, _inputs: math.nan)[0] == 1
    form_self_test()
    print("random check self-test: ok")


def form_self_test() -> None:
    """Check rounded/native floats, exact ratios, and uncertainty invariants."""
    with tempfile.TemporaryDirectory() as folder:
        root = Path(folder)
        (root / "docs").mkdir()
        path = root / "docs/number-forms.tsv"
        plain = Function("probe", "double", (Parameter("double", "x"),))
        float_form = Function("probe_f32", "float", (Parameter("float", "x"),))
        uncertain = Function("probe_u", "pair", (Parameter("pair", "x"),))
        ratio = Function("probe_ratio", "double", (Parameter("pair", "x"),))
        check = Check(
            1,
            1,
            [plain, float_form, uncertain, ratio],
            SCALARS,
            lambda _function, inputs: inputs[0],
            root,
        )
        assert comparison(float_form, [ct.c_float(1 / 3).value], ct.c_float(1 / 3).value, check)[1]
        assert not comparison(float_form, [1], 1 + 1 / 100, check)[1]
        path.write_text("function\tf32\tratio\nprobe\tnative\texact\n")
        assert comparison(float_form, [1], 1 + F32_REL_LIMIT / 2, check)[1]
        assert not comparison(float_form, [1], 1 + F32_REL_LIMIT * 2, check)[1]
        assert comparison(ratio, [1], 1 + EXACT_REL_LIMIT / 2, check)[1]
        assert not comparison(ratio, [1], 1 + EXACT_REL_LIMIT * 2, check)[1]
        assert comparison(uncertain, [(1, 0)], (1, 0), check)[1]
        assert not comparison(uncertain, [(1, 0)], (1, -1), check)[1]
        assert not comparison(uncertain, [(1, 0)], (1, math.nan), check)[1]
        assert not comparison(uncertain, [(1, 0)], (2, 0), check)[1]
        assert cell(1, "int64_t") == "i:1"
        assert cell(1, "double") == "d:3ff0000000000000"
        assert cell(ct.c_float(1).value, "float") == "f:3f800000"
        assert cell((1, 0), HANDLE) == "u:d:3ff0000000000000,d:0000000000000000"
        for field in ("value", "nominal"):
            pair = type(
                "Pair",
                (ct.Structure,),
                {"_fields_": [(field, ct.c_double), ("std_dev", ct.c_double)]},
            )
            assert nominal(pair(1, 0)) == 1
            assert cell(pair(1, 0), "pair") == cell((1, 0), HANDLE)
            assert comparison(uncertain, [pair(1, 0)], pair(1, 0), check)[1]
        ratio_type = type(
            "Ratio",
            (ct.Structure,),
            {"_fields_": [("numerator", ct.c_int64), ("denominator", ct.c_int64)]},
        )
        assert nominal(ratio_type(1, 2)) == 1 / 2
        assert cell(ratio_type(1, 2), "ratio") == "r:1/2"


def validate(condition: object, message: str) -> None:
    """Raise a useful configuration error without silently skipping work."""
    if not condition:
        raise ValueError(message)


def main() -> int:
    """Parse CLI options; missing required files are errors rather than skips."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--count", type=int, default=200)
    parser.add_argument("--table", type=Path)
    parser.add_argument(
        "--library", type=Path, default=ROOT / "target/release/libricemath_uncertain_capi.so"
    )
    parser.add_argument("--self-test", action="store_true")
    parser.add_argument("--reference", action="store_true")
    parser.add_argument("--complete", action="store_true")
    args = parser.parse_args()
    if args.self_test:
        self_test()
        return reference_self_test()
    seed = (
        int(os.environ["RICEMATH_RANDOM_SEED"])
        if "RICEMATH_RANDOM_SEED" in os.environ
        else secrets.randbits(63)
    )
    try:
        functions, types = declarations(ROOT / "capi/include")
        listed = {
            r["function"]: r["reason"]
            for r in read_tsv(ROOT / "tools/random_inputs.d/not-drawn.tsv")
        }
        actual = {f.name: f.reason for f in functions if f.reason}
        validate(args.count > 0, "--count must be positive")
        validate(listed == actual, "not-drawn.tsv does not match header exclusions")
        library = Library(args.library, types)
        if args.reference:
            return run_reference(
                Check(seed, args.count, functions, types, library.invoke, ROOT),
                find_mpmath(),
                complete=args.complete,
            )
        with (
            args.table.open("w", encoding="utf-8", newline="")
            if args.table
            else contextlib.nullcontext() as table
        ):
            return run(Check(seed, args.count, functions, types, library.invoke, ROOT, table))
    except (OSError, ValueError) as error:
        print(f"random check: seed {seed}")
        print(f"random check: {error}")
        print(f"random check: 1 failures; repeat with RICEMATH_RANDOM_SEED={seed}")
        return 1


if __name__ == "__main__":
    sys.exit(main())
