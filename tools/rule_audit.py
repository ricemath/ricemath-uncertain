"""Build API specifications and number-form coverage from Rust declarations.

The JSON specification is also YAML 1.2. Contracts are taken from the Rust
documentation, not inferred from numerical results. A form describes accepted
inputs, not a promise that every real parameter accepts that form.
"""

import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HEADER = "function\tf64\tf32\tuncertain\tratio\tinteger\n"
OUTPUTS = ("spec/public.yaml", "docs/number-forms/core.tsv", "docs/number-forms.tsv")


def contract(lines: list[str], start: int) -> str:
    """Extract the summary, usage and errors preceding a declaration."""
    docs = []
    for line in reversed(lines[:start]):
        text = line.strip()
        if text.startswith("///"):
            docs.append(text.removeprefix("///").strip())
        elif not (text.startswith("#[") or docs == []):
            break
    text = "\n".join(reversed(docs))
    return text.split("# Examples", 1)[0].strip()


def declarations(root: Path) -> list[dict]:
    """Inventory inherent and free functions, including the two API macros."""
    entries = []
    for path in sorted((root / "src").glob("*.rs")):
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
            entries.append({
                "function": qualified,
                "source": path.relative_to(root).as_posix(),
                "signature": signature,
                "contract": contract(lines, index),
            })
        entries.extend(macro_entries(path, root, "\n".join(lines)))
    names = [entry["function"] for entry in entries]
    if len(set(names)) != len(names):
        msg = "duplicate public function names in audit inventory"
        raise ValueError(msg)
    return sorted(entries, key=lambda entry: entry["function"])


def macro_entries(path: Path, root: Path, text: str) -> list[dict]:
    """Expand the unary and batch API macro invocations."""
    entries = []
    for invocation in re.finditer(r"\bunary!\((.*?)\);", text, re.DOTALL):
        for name in re.findall(r"(\w+)\s*=>", invocation[1]):
            entries.append({
                "function": f"UncertainN::{name}",
                "source": path.relative_to(root).as_posix(),
                "signature": f"pub fn {name}(self) -> Self",
                "contract": "First-order propagation; undefined real derivatives yield NaN. "
                "T is f32 or f64. See docs/derivatives.md for the domain and derivative.",
            })
    for invocation in re.finditer(r"\bbatch_op!\s*\{(.*?)\}", text, re.DOTALL):
        for name in re.findall(r"(\w+)\s+\w+\s+\"", invocation[1]):
            entries.append({
                "function": name,
                "source": path.relative_to(root).as_posix(),
                "signature": f"pub fn {name}<T: Float, const N: usize>"
                "(a: &[UncertainN<T, N>], b: &[UncertainN<T, N>], "
                "out: &mut [UncertainN<T, N>]) -> Result<(), BatchError>",
                "contract": "Elementwise scalar-equivalent arithmetic. Equal lengths, "
                "including empty slices; LengthMismatch precedes any write.",
            })
    return entries


def forms(entry: dict) -> list[str]:
    """Describe input forms conservatively from their declared types."""
    signature = entry["signature"]
    inputs = signature.split(" -> ", 1)[0]
    name = entry["function"]
    fixed = "UncertainN" in inputs or name.startswith("UncertainN::")
    generic = "T" in inputs.split("(", 1)[-1] or fixed
    dynamic = "Uncertain" in inputs.replace("UncertainN", "") or name.startswith("Uncertain::")
    uncertain = "Uncertain" in inputs or bool(re.search(r"\bself\b|\bSelf\b", inputs))
    integer = re.search(r"\b(?:i32|i64|u32|u64|usize)\b", inputs.split("(", 1)[-1])
    return [
        "yes: declared input or f64 instantiation" if "f64" in inputs or generic or dynamic
        else "no: no f64 input",
        "yes: declared input or f32 instantiation" if "f32" in inputs or generic
        else "no: no f32 input",
        "yes: uncertain input or receiver; other parameters retain declared types" if uncertain
        else "no: no uncertain input; measured-parameter audit remains open",
        "yes: Fraction input" if "Fraction" in inputs else "no: no Fraction input",
        "yes: integer parameter; real parameters retain declared types" if integer
        else "no: no integer input; checked real-parameter conversion remains open",
    ]


def render(root: Path) -> dict[str, str]:
    """Return deterministic generated files; no dates or machine paths."""
    entries = declarations(root)
    rows = HEADER + "".join(
        "\t".join([entry["function"], *forms(entry)]) + "\n" for entry in entries
    )
    spec = {
        "schema": "rust-api-contracts-v1",
        "generator": "tools/rule_audit.py",
        "scope": "Free and inherent Rust API functions, including unary and batch macros. "
        "Operator trait implementations follow Rust trait contracts.",
        "functions": {entry["function"]: entry for entry in entries},
    }
    return {
        OUTPUTS[0]: json.dumps(spec, indent=2, ensure_ascii=False) + "\n",
        OUTPUTS[1]: rows,
        OUTPUTS[2]: rows,
    }


def main() -> int:
    """Write generated files or reject missing and stale files."""
    if sys.argv[1:] not in (["--write"], ["--check"]):
        print("usage: rule_audit.py --write | --check", file=sys.stderr)
        return 2
    expected = render(ROOT)
    faults = []
    for name, text in expected.items():
        path = ROOT / name
        if sys.argv[1] == "--write":
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text)
        elif not path.is_file() or path.read_text() != text:
            faults.append(f"{name}: missing or stale; run tools/rule_audit.py --write")
    for fault in faults:
        print(fault, file=sys.stderr)
    if not faults:
        print(f"rule audit: {len(declarations(ROOT))} functions; specifications and forms ok")
    return bool(faults)


if __name__ == "__main__":
    sys.exit(main())
