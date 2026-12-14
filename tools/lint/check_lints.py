"""Enforce lint standard v1 and its shrink-only exception inventory."""

import argparse
import json
import os
import re
import shutil
import subprocess
import tempfile
import tomllib
from collections import Counter
from collections.abc import Iterator
from pathlib import Path
from typing import Any

ROOT = Path(__file__).resolve().parents[2]
SKIP = {"target", ".git", "node_modules", "__pycache__"}
CONFIGS = {
    ".cargo/config.toml": '[env]\nCLIPPY_CONF_DIR = { value = "tools/lint", relative = true }\n',
    "tools/lint/clippy.toml": (
        "cognitive-complexity-threshold = 20\n"
        "too-many-lines-threshold = 80\n"
        "too-many-arguments-threshold = 8\n"
        "allow-unwrap-in-tests = true\n"
        "allow-expect-in-tests = true\n"
        "allow-panic-in-tests = true\n"
        "allow-indexing-slicing-in-tests = true\n"
        "allow-print-in-tests = true\n"
    ),
    "tools/lint/ruff.toml": (
        "line-length = 100\n"
        "\n"
        "[lint]\n"
        'select = ["ALL"]\n'
        'ignore = ["D203", "D213", "COM812", "ISC001", "N802", "N803", "N806",'
        ' "PLR2004", "CPY001", "INP001", "S101", "T201"]\n'
    ),
    "tools/lint/clang-tidy.yaml": (
        "Checks: '-*,bugprone-*,cert-*,clang-analyzer-*,performance-*,"
        "portability-*,readability-*,-bugprone-easily-swappable-parameters,"
        "-readability-identifier-length,-readability-magic-numbers,"
        "-readability-math-missing-parentheses,"
        "-readability-uppercase-literal-suffix,-cert-err33-c,"
        "-clang-analyzer-security.insecureAPI.DeprecatedOrUnsafeBufferHandling'\n"
        "WarningsAsErrors: '*'\n"
        "HeaderFilterRegex: 'capi/'\n"
        "CheckOptions:\n"
        "  readability-function-cognitive-complexity.Threshold: 20\n"
        "  readability-function-size.LineThreshold: 80\n"
    ),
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
TABLES = (
    "[workspace.lints.rust]\n"
    'rust_2018_idioms = { level = "deny", priority = -1 }\n'
    'missing_docs = "deny"\n'
    'missing_debug_implementations = "deny"\n'
    'unreachable_pub = "deny"\n'
    'trivial_casts = "deny"\n'
    'trivial_numeric_casts = "deny"\n'
    'unused_qualifications = "deny"\n'
    'unsafe_op_in_unsafe_fn = "deny"\n'
    "\n"
    "[workspace.lints.clippy]\n"
    'all = { level = "deny", priority = -1 }\n'
    'pedantic = { level = "deny", priority = -1 }\n'
    'many_single_char_names = "allow"\n'
    'allow_attributes = "deny"\n'
    'allow_attributes_without_reason = "deny"\n'
    'cognitive_complexity = "deny"\n'
    'dbg_macro = "deny"\n'
    'expect_used = "deny"\n'
    'float_cmp_const = "deny"\n'
    'indexing_slicing = "deny"\n'
    'lossy_float_literal = "deny"\n'
    'multiple_unsafe_ops_per_block = "deny"\n'
    'panic = "deny"\n'
    'print_stderr = "deny"\n'
    'print_stdout = "deny"\n'
    'std_instead_of_core = "deny"\n'
    'todo = "deny"\n'
    'undocumented_unsafe_blocks = "deny"\n'
    'unimplemented = "deny"\n'
    'unreachable = "deny"\n'
    'unwrap_used = "deny"\n'
)


def files(root: Path) -> Iterator[Path]:
    """Yield source files without entering build or dependency directories."""
    for parent, directories, names in os.walk(root):
        parent_path = Path(parent)
        directories[:] = sorted(
            name for name in directories
            if name not in SKIP and not (parent_path.name == "vendor" and name == "generated")
        )
        for name in sorted(names):
            path = Path(parent) / name
            if not path.is_symlink():
                yield path


def significant(text: str) -> list[str]:
    """Ignore blank lines and full-line comments in literal configuration."""
    return [
        line.strip()
        for line in text.splitlines()
        if line.strip() and not line.lstrip().startswith("#")
    ]


class Checker:
    """Collect independent configuration, source and inventory faults."""

    def __init__(self, root: Path) -> None:
        """Initialize one repository scan."""
        self.root = root
        self.faults: list[str] = []
        self.counts: Counter[str] = Counter()
        self.python_files: list[str] = []

    def fault(self, path: str, message: str) -> None:
        """Record a fault with its repository path."""
        self.faults.append(f"check_lints: {path}: {message}")

    def read(self, name: str) -> str:
        """Read a repository file, recording missing or unreadable files."""
        try:
            return (self.root / name).read_text(encoding="utf-8")
        except OSError as error:
            self.fault(name, str(error))
            return ""

    def toml(self, name: str) -> dict[str, Any]:
        """Parse TOML while recording malformed input."""
        try:
            return tomllib.loads(self.read(name))
        except tomllib.TOMLDecodeError as error:
            self.fault(name, str(error))
            return {}

    def manifests(self) -> None:
        """Check manifests against lint standard v1."""
        manifest = self.toml("Cargo.toml")
        expected = tomllib.loads(TABLES)["workspace"]["lints"]
        if manifest.get("workspace", {}).get("lints") != expected:
            self.fault("Cargo.toml", "workspace lint tables differ from standard v1")
        # Check table text as well as values: priority, order and one entry per line matter.
        actual = self.read("Cargo.toml")
        for table in TABLES.strip().split("\n\n"):
            heading = table.splitlines()[0]
            match = re.search(
                re.escape(heading) + r"(.*?)(?=^\[|\Z)", actual, re.MULTILINE | re.DOTALL
            )
            if not match or significant(match.group()) != significant(table):
                self.fault("Cargo.toml", f"{heading} text differs from standard v1")
        name = "python/pyo3/Cargo.toml"
        local = TABLES.replace("workspace.lints", "lints").replace(
            "[lints.rust]\n", '[lints.rust]\nunsafe_code = "forbid"\n'
        )
        actual = self.read(name)
        if self.toml(name).get("lints") != tomllib.loads(local)["lints"]:
            self.fault(name, "excluded package lint tables differ from standard v1")
        if significant(actual[actual.find("[lints.rust]") :]) != significant(local):
            self.fault(name, "excluded package lint table text differs from standard v1")
        members = manifest.get("workspace", {}).get("members", [])
        manifests = {"Cargo.toml"}
        for member in members:
            manifests.update(
                (path / "Cargo.toml").relative_to(self.root).as_posix()
                for path in self.root.glob(member)
            )
        for name in sorted(manifests):
            if self.toml(name).get("lints") != {"workspace": True}:
                self.fault(name, "must inherit workspace lints with no local lint tables")
            if re.search(r"^\s*\[lints\.", self.read(name), re.MULTILINE):
                self.fault(name, "local lint table is forbidden")

    def unsafe_rule(self) -> None:
        """R1: forbid unsafe by default; permit one gated SIMD module exception."""
        lib = self.read("src/lib.rs")
        policies = (
            '#![cfg_attr(not(feature = "simd"), forbid(unsafe_code))]',
            '#![cfg_attr(feature = "simd", deny(unsafe_code))]',
        )
        if any(lib.count(policy) != 1 for policy in policies):
            self.fault("src/lib.rs", "missing exact default-forbid and SIMD-deny policy")
        remaining = lib
        for policy in policies:
            remaining = remaining.replace(policy, "")
        if re.search(r"(?:forbid|deny|allow)\(\s*unsafe_code", remaining):
            self.fault("src/lib.rs", "unexpected unsafe_code policy")
        total = sum(
            len(re.findall(r"expect\(\s*unsafe_code", path.read_text(encoding="utf-8")))
            for path in (self.root / "src").rglob("*.rs")
        )
        exception = (
            '#[cfg(feature = "simd")]\n'
            '#[cfg_attr(\n'
            '    any(target_arch = "x86_64", target_arch = "aarch64"),\n'
            '    expect(\n'
            '        unsafe_code,\n'
            '        reason = "SIMD kernels: std::arch intrinsics, '
            'scalar kernels are the reference"\n'
            '    )\n'
            ')]\n'
            'mod simd;'
        )
        if total != 1 or lib.count(exception) != 1:
            self.fault("src/lib.rs", "needs exactly one expect on feature-gated mod simd")

    def configs(self) -> None:
        """Check configs against lint standard v1."""
        self.unsafe_rule()
        for name, expected_text in CONFIGS.items():
            if significant(self.read(name)) != significant(expected_text):
                self.fault(name, "configuration differs from standard v1")
        try:
            config = json.loads(self.read("tools/lint/tsconfig.lint.json"))
            if config.get("compilerOptions") != OPTIONS or config.get("include") != [
                "../../wasm/js/*.js",
                "../../wasm/js/*.d.ts",
            ]:
                self.fault(
                    "tools/lint/tsconfig.lint.json", "configuration differs from standard v1"
                )
        except json.JSONDecodeError as error:
            self.fault("tools/lint/tsconfig.lint.json", str(error))

    def rust_attributes(self, name: str, source: str) -> None:
        """Count Rust expectations and reject attributes without reasons."""
        # Attributes may span lines, including cfg_attr(..., expect(...)).
        for attribute in re.findall(r"#\s*!?\s*\[([^\]]*)\]", source, re.DOTALL):
            if re.search(r"\ballow\s*\(", attribute):
                self.fault(name, "allow attribute is forbidden")
            for match in re.finditer(r"\bexpect\s*\((.*?)\)", attribute, re.DOTALL):
                arguments = match.group(1)
                if not re.search(r'\breason\s*=\s*"', arguments):
                    self.fault(name, "expect attribute needs a reason string")
                lints = re.split(r"\breason\s*=", arguments, maxsplit=1)[0]
                self.counts[name] += len([lint for lint in lints.split(",") if lint.strip()])

    def sources(self) -> None:
        """Check sources against lint standard v1."""
        for path in files(self.root):
            name = path.relative_to(self.root).as_posix()
            if path.suffix not in {".rs", ".py", ".c", ".h", ".cpp", ".go", ".js", ".mjs"}:
                continue
            source = path.read_text(encoding="utf-8")
            if path.suffix == ".rs":
                self.rust_attributes(name, source)
            if path.suffix == ".py":
                if re.search(r"#\s*noqa\b", source):
                    self.fault(name, "noqa comment is forbidden")
                if name.startswith(("tools/", "tests/")):
                    self.python_files.append(name)
            else:
                self.counts[name] += len(
                    re.findall(r"\bNOLINT(?:NEXTLINE)?\b|\bcppcheck-suppress\b|//nolint:", source)
                )

    def baseline(self) -> None:
        """Check baseline against lint standard v1."""
        self.counts = +self.counts
        baseline = {}
        baseline_text = self.read("tools/lint/baseline.txt")
        if not baseline_text.startswith("#") or "only shrinks" not in baseline_text.splitlines()[0]:
            self.fault("tools/lint/baseline.txt", "header must say only shrinks")
        for line in significant(baseline_text):
            parts = line.split()
            if len(parts) != 2 or not parts[1].isdigit() or int(parts[1]) < 1:
                self.fault("tools/lint/baseline.txt", f"invalid entry: {line}")
            elif parts[0] in baseline:
                self.fault("tools/lint/baseline.txt", f"duplicate entry: {parts[0]}")
            else:
                baseline[parts[0]] = int(parts[1])
        for name in sorted(self.counts.keys() | baseline.keys()):
            if self.counts.get(name, 0) != baseline.get(name, 0):
                self.fault(
                    name,
                    f"exception count {self.counts.get(name, 0)} "
                    f"!= baseline {baseline.get(name, 0)}",
                )

    def ruff(self) -> None:
        """Check ruff against lint standard v1."""
        ruff_baseline = self.toml("tools/lint/ruff-baseline.toml")
        ignores = ruff_baseline.get("lint", {}).get("extend-per-file-ignores", {})
        if ruff_baseline != {"extend": "ruff.toml", "lint": {"extend-per-file-ignores": ignores}}:
            self.fault(
                "tools/lint/ruff-baseline.toml",
                "only extend and lint.extend-per-file-ignores allowed",
            )
        pairs = set()
        for name, codes in ignores.items():
            if not isinstance(codes, list) or not codes or len(codes) != len(set(codes)):
                self.fault(
                    "tools/lint/ruff-baseline.toml", f"invalid or duplicate codes for {name}"
                )
                continue
            pairs.update((name, code) for code in codes)
        executable = shutil.which("ruff")
        if executable and self.python_files:
            # Keep command arguments fixed; match files() and filter to its Python inventory.
            result = subprocess.run(
                [
                    "/usr/bin/env",
                    "ruff",
                    "check",
                    "--config",
                    "tools/lint/ruff.toml",
                    "--output-format",
                    "json",
                    "--no-respect-gitignore",
                    "--config",
                    'include = ["*.py"]',
                    "--exclude",
                    "target,.git,node_modules,__pycache__,vendor/generated",
                    "tools",
                    "tests",
                ],
                cwd=self.root,
                capture_output=True,
                text=True,
                check=False,
            )
            try:
                if result.returncode not in {0, 1}:
                    self.fault("tools/lint/ruff-baseline.toml", result.stderr.strip())
                    return
                findings = json.loads(result.stdout)
                actual_pairs = {
                    (Path(item["filename"]).relative_to(self.root).as_posix(), item["code"])
                    for item in findings
                    if Path(item["filename"]).relative_to(self.root).as_posix()
                    in self.python_files
                }
                for pair in sorted(actual_pairs ^ pairs):
                    self.fault("tools/lint/ruff-baseline.toml", f"ruff pair differs: {pair}")
            except (ValueError, KeyError, TypeError) as error:
                self.fault("tools/lint/ruff-baseline.toml", f"ruff failed: {error}")


def check(root: Path) -> tuple[list[str], int]:
    """Return independent faults and the number of recorded exceptions."""
    checker = Checker(root)
    checker.manifests()
    checker.configs()
    checker.sources()
    checker.baseline()
    checker.ruff()
    return checker.faults, sum(checker.counts.values())


def self_test(root: Path) -> list[str]:
    """Given a valid copy, reject each independently introduced regression."""
    with tempfile.TemporaryDirectory(prefix="lint-standard-") as directory:
        copy = Path(directory) / "repo"
        shutil.copytree(root, copy, ignore=shutil.ignore_patterns(*SKIP), symlinks=True)
        faults, base_total = check(copy)
        if faults:
            return faults
        vendor_file = copy / "vendor/generated/lint-probe.rs"
        vendor_file.parent.mkdir(parents=True, exist_ok=True)
        vendor_file.write_text(
            '#[allow(dead_code)]\n#[expect(clippy::unwrap_used, reason = "vendor")]\n'
            'fn vendor_probe() {}\n',
            encoding="utf-8",
        )
        vendor_faults, vendor_total = check(copy)
        if vendor_faults or vendor_total != base_total:
            return ["check_lints: vendor/generated: lint inventory changed"]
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
            (
                "src/batch.rs",
                lambda text: (
                    text + '\n#[expect(unsafe_code, reason = "x")]\nfn lint_probe() {}\n'
                ),
            ),
        ]
        mutations.extend([
            (
                "src/lib.rs",
                lambda text: text.replace(
                    '#![cfg_attr(not(feature = "simd"), forbid(unsafe_code))]\n'
                    '#![cfg_attr(feature = "simd", deny(unsafe_code))]',
                    "#![deny(unsafe_code)]",
                ),
            ),
            (
                "src/lib.rs",
                lambda text: text.replace('#[cfg(feature = "simd")]\n', ""),
            ),
        ])
        mutations.extend((
            ("python/pyo3/Cargo.toml", mutations[1][1]),
            (
                "tools/oracle/verify_math_oracles.py",
                lambda text: text + "\nsubprocess.run([sys.executable, str(ROOT)], check=True)\n",
            ),
        ))
        for name, mutate in mutations:
            path = copy / name
            original = path.read_text(encoding="utf-8")
            path.write_text(mutate(original), encoding="utf-8")
            failures, _ = check(copy)
            path.write_text(original, encoding="utf-8")
            if not failures:
                return [f"check_lints: {name}: self-test mutation was accepted"]
    return []


def main() -> int:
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
