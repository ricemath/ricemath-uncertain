"""Build API specifications and number-form coverage from Rust declarations.

The JSON specification is also YAML 1.2. Contracts are taken from the Rust
documentation, not inferred from numerical results. A form describes accepted
inputs, not a promise that every real parameter accepts that form.
"""

import json
import operator
import re
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HEADER = "function\tf64\tf32\tuncertain\tratio\tinteger\n"
SPEC = "spec/public.yaml"


def contract(lines: list[str], start: int) -> str:
    """Extract the summary, usage and errors preceding a declaration."""
    docs = []
    attribute = False
    for line in reversed(lines[:start]):
        text = line.strip()
        if text.endswith(("]", "])")):
            attribute = not text.startswith("#[")
            continue
        if attribute:
            if text.startswith("#["):
                attribute = False
            continue
        if text.startswith("///"):
            docs.append(text.removeprefix("///").strip())
        else:
            break
    text = "\n".join(reversed(docs))
    return text.split("# Examples", 1)[0].strip()


def declarations(root: Path) -> list[dict]:
    """Inventory inherent and free functions, including the two API macros."""
    entries = []
    for path in sorted((root / "src").rglob("*.rs")):
        lines = path.read_text().splitlines()
        owner = ""
        for index, line in enumerate(lines):
            if line.startswith("#[cfg(test)]"):
                break
            stripped = line.strip()
            if stripped.startswith("impl"):
                match = re.search(r"\b(UncertainN|Uncertain|McResult|RatioInterval)\b", line)
                owner = match[1] if match and " for " not in line else ""
            match = re.match(r"\s*pub (?:const )?fn (\w+)\b", line)
            if not match:
                continue
            name = match[1]
            qualified = f"{owner}::{name}" if line.startswith(" ") and owner else name
            signature = line.strip()
            end = index
            while "{" not in signature:
                end += 1
                signature += " " + lines[end].strip()
            signature = signature.split("{", 1)[0].strip()
            entries.append(
                {
                    "function": qualified,
                    "source": path.relative_to(root).as_posix(),
                    "signature": signature,
                    "contract": contract(lines, index),
                }
            )
        entries.extend(macro_entries(path, root, "\n".join(lines)))
    names = [entry["function"] for entry in entries]
    if len(set(names)) != len(names):
        msg = "duplicate public function names in audit inventory"
        raise ValueError(msg)
    return sorted(entries, key=operator.itemgetter("function"))


def macro_entries(path: Path, root: Path, text: str) -> list[dict]:
    """Expand the unary and batch API macro invocations."""
    entries = []
    for invocation in re.finditer(r"\bunary!\((.*?)\);", text, re.DOTALL):
        entries.extend(
            {
                "function": f"UncertainN::{name}",
                "source": path.relative_to(root).as_posix(),
                "signature": f"pub fn {name}(self) -> Self",
                "contract": "First-order propagation; undefined real derivatives yield NaN. "
                "T is f32 or f64. See docs/derivatives.md for the domain and derivative.",
            }
            for name in re.findall(r"(\w+)\s*=>", invocation[1])
        )
    for invocation in re.finditer(r"\bbatch_op!\s*\{(.*?)\}", text, re.DOTALL):
        entries.extend(
            {
                "function": name,
                "source": path.relative_to(root).as_posix(),
                "signature": f"pub fn {name}<T: Float, const N: usize>"
                "(a: &[UncertainN<T, N>], b: &[UncertainN<T, N>], "
                "out: &mut [UncertainN<T, N>]) -> Result<(), BatchError>",
                "contract": "Elementwise scalar-equivalent arithmetic. Equal lengths, "
                "including empty slices; LengthMismatch precedes any write.",
            }
            for name in re.findall(r'(\w+)\s+\w+\s+"', invocation[1])
        )
    return entries


def forms(entry: dict) -> list[str]:
    """Describe input forms conservatively from their declared types."""
    signature = entry["signature"]
    inputs = signature.split(" -> ", 1)[0]
    name = entry["function"]
    fixed = "UncertainN" in inputs or name.startswith("UncertainN::")
    generic = "T" in inputs.split("(", 1)[-1] or fixed
    dynamic = "Uncertain" in inputs.replace("UncertainN", "") or name.startswith("Uncertain::")
    uncertain = "Uncertain" in inputs or (
        (fixed or dynamic) and bool(re.search(r"\bself\b|\bSelf\b", inputs))
    )
    measured_pair = ("nominal:" in inputs and "std_dev:" in inputs) or (
        "value:" in inputs and "uncertainty:" in inputs
    )
    real = generic or dynamic or bool(re.search(r"\bf(?:32|64)\b", inputs))
    integer = re.search(r"\b(?:i32|i64|u32|u64|usize)\b", inputs.split("(", 1)[-1])
    return [
        "yes: declared input or f64 instantiation"
        if "f64" in inputs or generic or dynamic
        else "no: no f64 input",
        "yes: declared input or f32 instantiation"
        if "f32" in inputs or generic
        else "no: no f32 input",
        "yes: nominal and standard-deviation pair"
        if measured_pair
        else (
            "yes: uncertain input or receiver; other parameters retain declared types"
            if uncertain
            else (
                "no: no uncertain input; measured-parameter audit remains open"
                if real
                else "no: no real input; uncertainty does not apply"
            )
        ),
        "yes: Fraction input" if "Fraction" in inputs else "no: no Fraction input",
        "yes: integer parameter; real parameters retain declared types"
        if integer
        else "no: no integer input; checked real-parameter conversion remains open",
    ]


def render(root: Path) -> dict[str, str]:
    """Return deterministic generated files; no dates or machine paths."""
    entries = declarations(root)
    modules = sorted({Path(entry["source"]).stem for entry in entries})
    tables = {
        f"docs/number-forms/{module}.tsv": HEADER
        + "".join(
            "\t".join([entry["function"], *forms(entry)]) + "\n"
            for entry in entries
            if Path(entry["source"]).stem == module
        )
        for module in modules
    }
    spec = {
        "schema": "rust-api-contracts-v1",
        "generator": "tools/rule_audit.py",
        "scope": "Free and inherent Rust API functions, including unary and batch macros. "
        "Operator trait implementations follow Rust trait contracts.",
        "functions": sorted({entry["function"].split("::")[-1] for entry in entries}),
        "contracts": {entry["function"]: entry for entry in entries},
    }
    return {
        SPEC: json.dumps(spec, indent=2, ensure_ascii=False) + "\n",
        **tables,
        "docs/number-forms.tsv": HEADER
        + "".join(text.removeprefix(HEADER) for text in tables.values()),
    }


def faults(root: Path) -> list[str]:
    """Reject missing, stale and unexpected generated module tables."""
    expected = render(root)
    errors = [
        f"{name}: missing or stale; run tools/rule_audit.py --write"
        for name, text in expected.items()
        if not (root / name).is_file() or (root / name).read_text() != text
    ]
    errors.extend(
        f"{path.relative_to(root)}: unexpected module table"
        for path in sorted((root / "docs/number-forms").glob("*.tsv"))
        if path.relative_to(root).as_posix() not in expected
    )
    return errors


def write(root: Path) -> None:
    """Generate specifications, module tables and their joined register."""
    for name, text in render(root).items():
        path = root / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text)


def self_test() -> None:
    """Exercise coverage, macro expansion, drift and conservative form labels."""
    with tempfile.TemporaryDirectory() as folder:
        root = Path(folder)
        (root / "src").mkdir()
        source = root / "src/fixed.rs"
        source.write_text(
            "impl<T: Float, const N: usize> UncertainN<T, N> {\n"
            "    /// Declares an indexed input.\n"
            "    pub fn input(index: usize, nominal: T, std_dev: T) -> Option<Self> {}\n"
            "    unary!(sin => d_sin, cos => d_cos);\n}\n"
            "mod dynamic {\n    impl Uncertain {\n"
            "        /// Propagates with exact derivatives.\n"
            "        pub fn propagate(inputs: [&Self; K]) -> Self {}\n    }\n}\n"
            'batch_op! { add_batch Add "+"; }\n'
        )
        entries = {entry["function"]: entry for entry in declarations(root)}
        assert set(entries) == {
            "UncertainN::input",
            "UncertainN::sin",
            "UncertainN::cos",
            "Uncertain::propagate",
            "add_batch",
        }
        assert forms(entries["UncertainN::input"])[2] == "yes: nominal and standard-deviation pair"
        assert forms(entries["UncertainN::sin"])[2].startswith("yes:")
        write(root)
        assert not faults(root)
        spec = root / SPEC
        spec.write_text("{}\n")
        assert any(SPEC in fault for fault in faults(root))
        write(root)
        (root / "docs/number-forms/fixed.tsv").unlink()
        assert any("fixed.tsv" in fault for fault in faults(root))
        write(root)
        source.write_text(source.read_text() + "/// A new API.\npub fn added(x: f64) {}\n")
        assert faults(root)
        write(root)
        assert not faults(root)
        (root / "docs/number-forms/extra.tsv").write_text(HEADER)
        assert any("unexpected module" in fault for fault in faults(root))
        source.write_text(source.read_text() + "pub fn added() {}\n")
        try:
            declarations(root)
        except ValueError:
            pass
        else:
            msg = "duplicate names must fail"
            raise AssertionError(msg)
    print("rule audit self-test: ok")


def main() -> int:
    """Write generated files or reject missing and stale files."""
    if sys.argv[1:] == ["--self-test"]:
        self_test()
        return 0
    if sys.argv[1:] not in (["--write"], ["--check"]):
        print("usage: rule_audit.py --write | --check | --self-test", file=sys.stderr)
        return 2
    if sys.argv[1] == "--write":
        write(ROOT)
    # Like the bibliography outputs, the ignored join is absent in a fresh clone.
    joined = ROOT / "docs/number-forms.tsv"
    if not joined.is_file():
        joined.write_text(render(ROOT)["docs/number-forms.tsv"])
    errors = faults(ROOT)
    for error in errors:
        print(error, file=sys.stderr)
    if not errors:
        print(f"rule audit: {len(declarations(ROOT))} functions; specifications and forms ok")
    return bool(errors)


if __name__ == "__main__":
    sys.exit(main())
