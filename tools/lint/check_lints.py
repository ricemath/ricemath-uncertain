#!/usr/bin/env python3
"""Enforce lint standard v1 and its shrink-only exception inventory."""

import argparse
import json
import re
import shutil
import subprocess
import tempfile
import tomllib
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SKIP = {"target", ".git", "node_modules", "__pycache__"}
CONFIGS = {
    ".cargo/config.toml": '[env]\nCLIPPY_CONF_DIR = { value = "tools/lint", relative = true }\n',
    "tools/lint/clippy.toml": "cognitive-complexity-threshold = 20\ntoo-many-lines-threshold = 80\ntoo-many-arguments-threshold = 8\nallow-unwrap-in-tests = true\nallow-expect-in-tests = true\nallow-panic-in-tests = true\nallow-indexing-slicing-in-tests = true\nallow-print-in-tests = true\n",
    "tools/lint/ruff.toml": 'line-length = 100\n\n[lint]\nselect = ["ALL"]\nignore = ["D203", "D213", "COM812", "ISC001", "N802", "N803", "N806", "PLR2004", "CPY001", "INP001", "S101", "T201"]\n',
    "tools/lint/clang-tidy.yaml": "Checks: '-*,bugprone-*,cert-*,clang-analyzer-*,performance-*,portability-*,readability-*,-bugprone-easily-swappable-parameters,-readability-identifier-length,-readability-magic-numbers,-readability-math-missing-parentheses,-readability-uppercase-literal-suffix,-cert-err33-c,-clang-analyzer-security.insecureAPI.DeprecatedOrUnsafeBufferHandling'\nWarningsAsErrors: '*'\nHeaderFilterRegex: 'capi/'\nCheckOptions:\n  readability-function-cognitive-complexity.Threshold: 20\n  readability-function-size.LineThreshold: 80\n",
}
OPTIONS = {
    "strict": True,
    "allowJs": True,
    "checkJs": True,
    "noEmit": True,
    "noUnusedLocals": True,
    "noUnusedParameters": True,
    "noImplicitReturns": True,
    "noFallthroughCasesInSwitch": True,
    "exactOptionalPropertyTypes": True,
    "noImplicitOverride": True,
    "target": "es2022",
    "lib": ["es2022", "dom"],
    "module": "nodenext",
    "moduleResolution": "nodenext",
    "types": [],
}
TABLES = '[workspace.lints.rust]\nrust_2018_idioms = { level = "deny", priority = -1 }\nmissing_docs = "deny"\nmissing_debug_implementations = "deny"\nunreachable_pub = "deny"\ntrivial_casts = "deny"\ntrivial_numeric_casts = "deny"\nunused_qualifications = "deny"\nunsafe_op_in_unsafe_fn = "deny"\n\n[workspace.lints.clippy]\nall = { level = "deny", priority = -1 }\npedantic = { level = "deny", priority = -1 }\nmany_single_char_names = "allow"\nallow_attributes = "deny"\nallow_attributes_without_reason = "deny"\ncognitive_complexity = "deny"\ndbg_macro = "deny"\nexpect_used = "deny"\nfloat_cmp_const = "deny"\nindexing_slicing = "deny"\nlossy_float_literal = "deny"\nmultiple_unsafe_ops_per_block = "deny"\npanic = "deny"\nprint_stderr = "deny"\nprint_stdout = "deny"\nstd_instead_of_core = "deny"\ntodo = "deny"\nundocumented_unsafe_blocks = "deny"\nunimplemented = "deny"\nunreachable = "deny"\nunwrap_used = "deny"\n'


def files(root):
    """Yield source files without entering build or dependency directories."""
    for parent, directories, names in __import__("os").walk(root):
        directories[:] = sorted(name for name in directories if name not in SKIP)
        for name in sorted(names):
            path = Path(parent) / name
            if not path.is_symlink():
                yield path


def significant(text):
    """Ignore blank lines and full-line comments in literal configuration."""
    return [
        line.strip()
        for line in text.splitlines()
        if line.strip() and not line.lstrip().startswith("#")
    ]


def check(root):
    """Return all faults; a baseline records counts, never grants new exceptions."""
    faults = []

    def fault(path, message):
        faults.append(f"check_lints: {path}: {message}")

    def read(name):
        try:
            return (root / name).read_text(encoding="utf-8")
        except OSError as error:
            fault(name, str(error))
            return ""

    def toml(name):
        try:
            return tomllib.loads(read(name))
        except tomllib.TOMLDecodeError as error:
            fault(name, str(error))
            return {}

    manifest = toml("Cargo.toml")
    expected = tomllib.loads(TABLES)["workspace"]["lints"]
    if manifest.get("workspace", {}).get("lints") != expected:
        fault("Cargo.toml", "workspace lint tables differ from standard v1")
    # Check table text as well as values: priority, order and one entry per line matter.
    actual = read("Cargo.toml")
    for table in TABLES.strip().split("\n\n"):
        heading = table.splitlines()[0]
        match = re.search(re.escape(heading) + r"(.*?)(?=^\[|\Z)", actual, re.MULTILINE | re.DOTALL)
        if not match or significant(match.group()) != significant(table):
            fault("Cargo.toml", f"{heading} text differs from standard v1")
    workspace = manifest.get("workspace", {})
    members = workspace.get("members", [])
    manifests = {"Cargo.toml"}
    for member in members:
        for path in root.glob(member):
            manifests.add((path / "Cargo.toml").relative_to(root).as_posix())
    for name in sorted(manifests):
        if toml(name).get("lints") != {"workspace": True}:
            fault(name, "must inherit workspace lints with no local lint tables")
        if re.search(r"^\s*\[lints\.", read(name), re.MULTILINE):
            fault(name, "local lint table is forbidden")
    if "#![forbid(unsafe_code)]" not in read("src/lib.rs"):
        fault("src/lib.rs", "missing forbid(unsafe_code)")
    for name, expected_text in CONFIGS.items():
        if significant(read(name)) != significant(expected_text):
            fault(name, "configuration differs from standard v1")
    try:
        config = json.loads(read("tools/lint/tsconfig.lint.json"))
        if config.get("compilerOptions") != OPTIONS or config.get("include") != [
            "../../wasm/js/*.js",
            "../../wasm/js/*.d.ts",
        ]:
            fault("tools/lint/tsconfig.lint.json", "configuration differs from standard v1")
    except json.JSONDecodeError as error:
        fault("tools/lint/tsconfig.lint.json", str(error))

    counts = Counter()
    python_files = []
    for path in files(root):
        name = path.relative_to(root).as_posix()
        if path.suffix not in {".rs", ".py", ".c", ".h", ".cpp", ".go", ".js", ".mjs"}:
            continue
        source = path.read_text(encoding="utf-8")
        if path.suffix == ".rs":
            # Attributes may span lines, including cfg_attr(..., expect(...)).
            for attribute in re.findall(r"#\s*!?\s*\[([^\]]*)\]", source, re.DOTALL):
                if re.search(r"\ballow\s*\(", attribute):
                    fault(name, "allow attribute is forbidden")
                for match in re.finditer(r"\bexpect\s*\((.*?)\)", attribute, re.DOTALL):
                    arguments = match.group(1)
                    if not re.search(r'\breason\s*=\s*"', arguments):
                        fault(name, "expect attribute needs a reason string")
                    lints = re.split(r"\breason\s*=", arguments, maxsplit=1)[0]
                    counts[name] += len([lint for lint in lints.split(",") if lint.strip()])
        if path.suffix == ".py":
            if re.search(r"#\s*noqa\b", source):
                fault(name, "noqa comment is forbidden")
            if name.startswith(("tools/", "tests/")):
                python_files.append(name)
        else:
            counts[name] += len(
                re.findall(r"\bNOLINT(?:NEXTLINE)?\b|\bcppcheck-suppress\b|//nolint:", source)
            )
    counts = +counts
    baseline = {}
    baseline_text = read("tools/lint/baseline.txt")
    if not baseline_text.startswith("#") or "only shrinks" not in baseline_text.splitlines()[0]:
        fault("tools/lint/baseline.txt", "header must say only shrinks")
    for line in significant(baseline_text):
        parts = line.split()
        if len(parts) != 2 or not parts[1].isdigit() or int(parts[1]) < 1:
            fault("tools/lint/baseline.txt", f"invalid entry: {line}")
        elif parts[0] in baseline:
            fault("tools/lint/baseline.txt", f"duplicate entry: {parts[0]}")
        else:
            baseline[parts[0]] = int(parts[1])
    for name in sorted(counts.keys() | baseline.keys()):
        if counts.get(name, 0) != baseline.get(name, 0):
            fault(
                name, f"exception count {counts.get(name, 0)} != baseline {baseline.get(name, 0)}"
            )

    ruff_baseline = toml("tools/lint/ruff-baseline.toml")
    ignores = ruff_baseline.get("lint", {}).get("extend-per-file-ignores", {})
    if ruff_baseline != {"extend": "ruff.toml", "lint": {"extend-per-file-ignores": ignores}}:
        fault(
            "tools/lint/ruff-baseline.toml", "only extend and lint.extend-per-file-ignores allowed"
        )
    pairs = set()
    for name, codes in ignores.items():
        if not isinstance(codes, list) or not codes or len(codes) != len(set(codes)):
            fault("tools/lint/ruff-baseline.toml", f"invalid or duplicate codes for {name}")
            continue
        pairs.update((name, code) for code in codes)
    if shutil.which("ruff") and python_files:
        result = subprocess.run(
            [
                "ruff",
                "check",
                "--config",
                "tools/lint/ruff.toml",
                "--output-format",
                "json",
                *sorted(python_files),
            ],
            cwd=root,
            capture_output=True,
            text=True,
            check=False,
        )
        try:
            if result.returncode not in {0, 1}:
                raise ValueError(result.stderr.strip())
            findings = json.loads(result.stdout)
            actual_pairs = {
                (Path(item["filename"]).relative_to(root).as_posix(), item["code"])
                for item in findings
            }
            for pair in sorted(actual_pairs ^ pairs):
                fault("tools/lint/ruff-baseline.toml", f"ruff pair differs: {pair}")
        except (ValueError, KeyError, TypeError) as error:
            fault("tools/lint/ruff-baseline.toml", f"ruff failed: {error}")
    return faults, sum(counts.values())


def self_test(root):
    """Given a valid copy, reject each independently introduced regression."""
    with tempfile.TemporaryDirectory(prefix="lint-standard-") as directory:
        copy = Path(directory) / "repo"
        shutil.copytree(root, copy, ignore=shutil.ignore_patterns(*SKIP), symlinks=True)
        faults, _ = check(copy)
        if faults:
            return faults
        mutations = [
            ("src/lib.rs", lambda text: text + "\n#[allow(dead_code)]\nfn lint_probe() {}\n"),
            (
                "Cargo.toml",
                lambda text: text.replace(
                    'pedantic = { level = "deny", priority = -1 }', 'pedantic = "warn"'
                ),
            ),
            (
                "src/lib.rs",
                lambda text: (
                    text + '\n#[expect(clippy::unwrap_used, reason = "x")]\nfn lint_probe() {}\n'
                ),
            ),
        ]
        for name, mutate in mutations:
            path = copy / name
            original = path.read_text(encoding="utf-8")
            path.write_text(mutate(original), encoding="utf-8")
            failures, _ = check(copy)
            path.write_text(original, encoding="utf-8")
            if not failures:
                return [f"check_lints: {name}: self-test mutation was accepted"]
    return []


def main():
    """Run the repository check and optional isolated mutation tests."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    faults, total = check(ROOT)
    if not faults and args.self_test:
        faults = self_test(ROOT)
    if faults:
        print("\n".join(faults))
        return 1
    print(f"lint standard v1: ok, {total} baseline exceptions")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
