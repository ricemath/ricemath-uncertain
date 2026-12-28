#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network.
set -euo pipefail
export PATH="$HOME/.cargo/bin:$HOME/.local/bin:$PATH:$HOME/.local/go/bin:$HOME/go/bin:$HOME/.local/share/ricemath-js-tools/node_modules/.bin:$HOME/perl5/bin:$HOME/.local/rlang/bin"
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"

fail() { printf 'gate: ERROR: %s\n' "$*" >&2; exit 1; }
have() { command -v "$1" >/dev/null 2>&1; }
# Optional tools do not belong to the mandatory setup-provider audit.
optional_tool() { command -v "$1" >/dev/null 2>&1; }
require_tool() { have "$1" || fail "required tool $1 is not installed"; }
require_target() {
  local installed
  installed=$(rustup target list --installed) || fail "cannot list installed Rust targets"
  grep -qx "$1" <<< "$installed" || fail "required Rust target $1 is not installed (rustup target add $1)"
}

# Check prerequisites before any build, so an incomplete environment cannot pass.
for tool in rustup rustc cargo grep; do require_tool "$tool"; done
for target in thumbv7em-none-eabihf aarch64-unknown-linux-gnu wasm32-unknown-unknown; do
  require_target "$target"
done
for tool in python3 gcc g++ clang-tidy cppcheck node tsc ruff cc c++ go gofumpt goimports staticcheck golangci-lint maturin aarch64-linux-gnu-gcc find sort cmp awk diff head mkdir dirname perl podchecker perlcritic perltidy prove cobc javac java javadoc jar dotnet; do
  require_tool "$tool"
done
QEMU=$(command -v qemu-aarch64-static || command -v qemu-aarch64) || fail "required tool qemu-aarch64-static or qemu-aarch64 is not installed"
[ -d /usr/aarch64-linux-gnu ] || fail "required sysroot /usr/aarch64-linux-gnu is missing"
PY_INC=$(python3 -c 'import sysconfig; print(sysconfig.get_paths()["include"])')
[ -f "$PY_INC/Python.h" ] || fail "required Python header $PY_INC/Python.h is missing"
python3 -c 'import pytest' || fail "required Python module pytest is not installed"
perl -MTest2::V0 -e1 >/dev/null 2>&1 || fail "required Perl module Test2::V0 is not installed"
cobc_major=$(cobc --version | sed -n '1s/^[^0-9]*\([0-9][0-9]*\)\..*/\1/p')
[ "${cobc_major:-0}" -ge 3 ] || fail "required cobc is GnuCOBOL 3 or later"
cargo fmt --version >/dev/null || fail "required Rust component rustfmt is not installed"
cargo clippy --version >/dev/null || fail "required Rust component clippy is not installed"
printf '%s; %s\n' "$(rustc --version)" "$(cargo clippy --version)"
cd "$(dirname "$0")/.."
export CARGO_NET_OFFLINE=true
J="-j 2"

step() { printf '\n== %s\n' "$*"; }

# Scratch and build files must never be tracked. With git: the index. Without git: the files of this copy, minus target/.
scratch_list() {
  if git rev-parse --is-inside-work-tree >/dev/null 2>&1; then git ls-files
  else find . -path ./target -prune -o -path ./.git -prune -o -type f -print | sed 's#^\./##'
  fi
}
scratch_check() {
  local f bad=0
  while IFS= read -r f; do
    case "$f" in
      *.orig|*.tmp|.grok-write-*|*/.grok-write-*|.scratch*/*|*/.scratch*/*|perl/blib/*|perl/pm_to_blib|perl/MYMETA.*|python/build/*|obj/*|*/obj/*|go/internal/docsnip*/*|ricemath_uncertain.o|*.o|*.so|*.a|*.dll|*.exe|*.class|*.pyc)
        printf 'gate: ERROR: scratch or build file is tracked: %s\n' "$f" >&2; bad=1 ;;
    esac
  done < <(scratch_list)
  [ "$bad" = 0 ]
}

step "scratch and build files: none tracked"
scratch_check || fail "remove the tracked scratch or build files listed above (git rm)"

step "third-party notices: NOTICE holds the licence texts of the compiled crates"
python3 -I tools/third_party_notices.py --check || fail "NOTICE is old; run python3 -I tools/third_party_notices.py --write"

step "gate prerequisite regression tests"
node --test .github/workflows/gate-prerequisites.mjs
node --test tests/python_sdist.test.mjs

step "sources and methods of the public functions"
python3 -I tests/bibliography/run.py
python3 -I tools/bibliography.py --check

step "install lines: no pip or npm install line names a version"
python3 -I tools/check_install_versions.py --self-test
python3 -I tools/check_install_versions.py

step "user pages: function sections, plain words, footer, banned text"
python3 -I tools/check_pages.py --self-test
python3 -I tools/check_pages.py

step "exact numbers: no rounded decimal literal in the scope files"
python3 -I tools/check_exact_numbers.py --self-test
python3 -I tools/check_exact_numbers.py

step "release files: CITATION.cff and .zenodo.json"
python3 -I - <<'RELEASE_FILES'
import json
from pathlib import Path
import re


def require(condition, message):
    if not condition:
        raise SystemExit(message)


citation = Path("CITATION.cff").read_text()
metadata = json.loads(Path(".zenodo.json").read_text())
# CFF uses a small, explicit subset of YAML here; no third-party parser is needed.
def scalar(key):
    values = re.findall(r"^\s*(?:-\s+)?" + re.escape(key) + r":([^\n]*)$", citation, re.M)
    return [value.strip().strip('"') for value in values]


require(scalar("cff-version") == ["1.2.0"], "CITATION.cff: expected cff-version 1.2.0")
titles = scalar("title")
require(len(titles) == 1 and bool(titles[0]), "CITATION.cff: expected a title")
require(scalar("license") == ["MIT OR Apache-2.0"], "CITATION.cff: unexpected license")
require(metadata.get("title") == titles[0], ".zenodo.json: title differs from CITATION.cff")
require(metadata.get("license") == "MIT OR Apache-2.0", ".zenodo.json: unexpected license")
for field in ("orcid", "doi", "date-released"):
    require(all(value.strip() == '""' for value in re.findall(
        r"^\s*(?:-\s+)?" + re.escape(field) + r":([^\n]*)$", citation, re.M
    )), f"CITATION.cff: {field} must be absent or empty")
for field in ("doi", "publication_date"):
    require(metadata.get(field) == "", f".zenodo.json: {field} must be empty")
creators = metadata.get("creators")
require(isinstance(creators, list) and bool(creators), ".zenodo.json: expected creators")
for creator in creators:
    require(isinstance(creator, dict) and creator.get("orcid") == "",
            ".zenodo.json: creator orcid must be empty")
RELEASE_FILES

step "crates.io package: file list and size"
python3 -I - <<'PACKAGE_FILES'
import os
from pathlib import Path
import subprocess
import tarfile
import tempfile

ROOT_FILES = ("Cargo.toml", "Cargo.toml.orig", "Cargo.lock", ".cargo_vcs_info.json",
              "README.md", "LICENSE-MIT", "LICENSE-APACHE", "NOTICE", "PROVENANCE.md",
              "CHANGELOG.md", "CITATION.cff")
FOLDERS = ("src/", "tests/", "examples/")
# Files outside FOLDERS that a test, a doc test or a build reads (Cargo.toml include).
EXTRA = ("benches/batch.rs", "docs/benchmarks.md", "docs/core-spec.md", "docs/f32.md",
         "docs/monte-carlo.md", "docs/mutants/math.md", "docs/mutants/14-math.md", "docs/validation/",
         "docs/validation-report.json", "tools/oracle/cases_arith.json",
         "tools/oracle/cases_math.json")
REQUIRED = ("Cargo.toml", "README.md", "LICENSE-MIT", "LICENSE-APACHE", "src/lib.rs")
LIMIT = 5_000_000


def allowed(path):
    if path in ROOT_FILES or path.startswith(FOLDERS):
        return True
    return any(path == extra or (extra.endswith("/") and path.startswith(extra))
               for extra in EXTRA)


result = subprocess.run(["cargo", "package", "--list", "--allow-dirty", "--offline"],
                        capture_output=True, text=True, check=False)
if result.returncode != 0:
    raise SystemExit(f"cargo package --list failed (exit {result.returncode}):\n{result.stderr}")
paths = [line.strip() for line in result.stdout.splitlines() if line.strip()]
for path in paths:
    if not allowed(path):
        raise SystemExit(f"crates.io package: path not allowed: {path}")
for path in REQUIRED:
    if path not in paths:
        raise SystemExit(f"crates.io package: required file missing: {path}")
handle, archive = tempfile.mkstemp(suffix=".tar.gz")
os.close(handle)
try:
    with tarfile.open(archive, "w:gz") as tar:
        for path in paths:
            if Path(path).is_file():
                tar.add(path)
    size = Path(archive).stat().st_size
finally:
    os.remove(archive)
if size > LIMIT:
    raise SystemExit(f"crates.io package: archive is {size} bytes, limit {LIMIT}")
print(f"crates.io package: {len(paths)} files, archive {size} bytes")
PACKAGE_FILES

step "crates.io package: unpacked package tests (no python3, node, git)"
python3 -I - <<'PACKAGE_TEST'
import glob
import os
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile

root = os.getcwd()
# ricemath-core 0.1.3 is not on the registry yet: patch it to the checked copy, by absolute path.
patch = ["--config", f"patch.crates-io.ricemath-core.path='{root}/vendor/generated/ricemath-core'"]
out = subprocess.run(["cargo", "package", "--no-verify", "--allow-dirty", "--offline", *patch],
                     capture_output=True, text=True, check=False)
if out.returncode != 0:
    raise SystemExit(f"cargo package failed:\n{out.stderr}")
crates = sorted(glob.glob(os.path.join(root, "target", "package", "ricemath-uncertain-*.crate")))
if len(crates) != 1:
    raise SystemExit(f"expected exactly one .crate file, found {len(crates)}")
# A fresh target folder: a test binary built for another unpack path would keep its old paths.
shutil.rmtree(os.path.join(root, "target", "package-test"), ignore_errors=True)
tmp = tempfile.mkdtemp(prefix="pkgtest-")
try:
    with tarfile.open(crates[0], "r:gz") as tar:
        tar.extractall(tmp)
    dirs = glob.glob(os.path.join(tmp, "ricemath-uncertain-*"))
    if len(dirs) != 1:
        raise SystemExit("unpacked package folder not found")
    bindir = os.path.join(tmp, "bin")
    os.mkdir(bindir)
    for tool in ("cargo", "rustc", "cc", "gcc", "ld", "as", "ar"):
        real = shutil.which(tool)
        if real:
            os.symlink(real, os.path.join(bindir, tool))
    for tool in ("python3", "node", "git"):
        path = os.path.join(bindir, tool)
        with open(path, "w") as handle:
            handle.write(f"#!/bin/sh\necho '{tool} is not available in the package test' >&2\nexit 127\n")
        os.chmod(path, 0o755)
    env = dict(os.environ, PATH=bindir,
               CARGO_TARGET_DIR=os.path.join(root, "target", "package-test"))
    # cargo needs its home and rustup toolchain: keep HOME, drop nothing else.
    result = subprocess.run(["cargo", "test", "--offline", *patch], cwd=dirs[0], env=env,
                            capture_output=True, text=True, check=False)
    total = sum(int(n) for n in re.findall(r"test result: ok\. (\d+) passed", result.stdout))
    if result.returncode != 0:
        sys.stdout.write(result.stdout[-20000:])
        sys.stderr.write(result.stderr[-20000:])
        raise SystemExit(f"package tests failed (exit {result.returncode})")
    print(f"package tests passed: {total}")
    if total == 0:
        raise SystemExit("package tests ran 0 tests")
finally:
    shutil.rmtree(tmp, ignore_errors=True)
PACKAGE_TEST

step "workflow actions are pinned by full commit hash"
python3 -I - <<'WORKFLOW_PINS'
from pathlib import Path
import re

for path in sorted(Path(".github/workflows").rglob("*")):
    if path.suffix not in {".yml", ".yaml"}:
        continue
    for number, line in enumerate(path.read_text().splitlines(), 1):
        match = re.match(r"^\s*(?:-\s+)?uses\s*:\s*(.*?)\s*$", line)
        if match and not re.fullmatch(r"[^\s@]+@[0-9a-fA-F]{40}\s+#\s*\S.*", match[1]):
            raise SystemExit(f"{path}:{number}: uses must have a full commit hash and tag comment")
WORKFLOW_PINS

step "wheels workflow: py-v* trigger, publish needs wheels, id-token only on publish, version check, pins"
python3 -I tools/check_wheels_workflow.py
python3 -I tools/check_wheels_workflow.py --self-test

step "npm workflow: tag-only publish, dry run on manual run, npm-v* tag, version check, pins"
python3 -I tools/check_npm_workflow.py .github/workflows/npm.yml
python3 -I tools/check_npm_workflow.py --self-test

step "workflow action pins: no known-bad publish pin, every uses sha is 40 hex"
python3 -I tools/check_action_pins.py
python3 -I tools/check_action_pins.py --self-test

step "Python package version equals the crate version"
python3 -I tools/check_python_version.py
python3 -I tools/check_python_version.py --self-test

step "cargo fmt --check"
cargo fmt --all --check

MSRV=$(python3 -I -c 'import tomllib; print(tomllib.load(open("Cargo.toml", "rb"))["package"]["rust-version"])')
MSRV_TOOLCHAIN="$MSRV"
case "$MSRV_TOOLCHAIN" in
  *.*.*) ;;
  *.*|*) MSRV_TOOLCHAIN="$MSRV_TOOLCHAIN.0" ;;
esac
step "minimum Rust version check ($MSRV_TOOLCHAIN)"
if rustup run "$MSRV_TOOLCHAIN" rustc --version >/dev/null 2>&1; then
  RUSTUP_TOOLCHAIN="$MSRV_TOOLCHAIN" CARGO_TARGET_DIR=target/msrv cargo check --offline --locked --release --workspace --lib
elif [ "${CI:-false}" = true ]; then
  fail "minimum Rust toolchain $MSRV_TOOLCHAIN is not installed in CI"
else
  printf 'not run: minimum Rust toolchain %s is not installed\n' "$MSRV_TOOLCHAIN"
fi

step "cargo clippy -D warnings"
cargo clippy --offline $J --workspace --all-targets -- -D warnings

step "lint standard v1"
python3 -I tools/lint/check_lints.py
python3 -I tools/lint/check_lints.py --self-test
step "vendored number core matches its SNAPSHOT"
python3 -I tools/check_core_snapshot.py
python3 -I tools/check_core_snapshot.py --self-test
for copy in ricemath-core fluid-twophase roots; do
  python3 -I tools/check_core_snapshot.py "vendor/generated/$copy"
done
step "real-crate example (tools/interop): offline and locked from an empty target folder"
python3 -I -c 'import shutil; shutil.rmtree("target/interop-clean", ignore_errors=True)'
CARGO_TARGET_DIR="$PWD/target/interop-clean" cargo test --offline --locked $J -p ricemath-interop-example
step "public function rustdoc sections"
python3 -I tools/lint/check_fn_docs.py
step "C lint v1"
C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(find capi -name '*.c' 2>/dev/null | sort)
[ -n "$C_FILES" ] || fail "no C files found for C lint"
W="-Wall -Wextra -Wpedantic -Werror"
cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
if [ -f capi/tests/smoke.c ]; then gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC capi/tests/smoke.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/lint-asan; target/release/lint-asan > /dev/null; fi
clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC
cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES
step "JavaScript lint v1"
for f in $(find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort); do node --check "$f"; done
tsc -p tools/lint/tsconfig.lint.json
step "Python: package name prefix is pyrmath"
a='py''rm'; b='PY''RM'
if git grep -n -I -P "${a}(?!ath)|${b}(?!ATH)" -- . ':!.git-msg' ':!docs/planning/'; then fail "old Python name prefix: rename to pyrmath"; fi
step "Python lint v1"
ruff check --config tools/lint/ruff-baseline.toml $(find tools tests -path 'vendor/generated' -prune -o -name '*.py' -print | sort)
step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

step "oracle fixture headers and case counts (Rust only)"
cargo test --offline $J --test replay_arith fixture_headers_and_counts

step "math oracle fixture headers and case counts (Rust only)"
cargo test --offline $J --test fixtures_math math_fixture_headers_and_counts

step "cargo test"
cargo test --offline $J --workspace

step "validation report: regenerate into target/ and compare with docs/validation-report.json"
cargo run --offline $J --example validation_report -- target/validation-report.json
cmp target/validation-report.json docs/validation-report.json

step "cargo test --no-default-features (no_std mode on the host)"
cargo test --offline $J --no-default-features

step "no_std check crate, library without std and alloc (host)"
cargo build --offline $J -p no-std-check
cargo clippy --offline $J --no-default-features --all-targets -- -D warnings

step "cargo clippy and test with alloc but no std"
cargo clippy --offline $J --no-default-features --features alloc --all-targets -- -D warnings
cargo test --offline $J --no-default-features --features alloc

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline $J --workspace --no-deps

step "no_std build for a microcontroller target (thumbv7em-none-eabihf)"
cargo build --offline $J --no-default-features --target thumbv7em-none-eabihf
cargo build --offline $J -p no-std-check --target thumbv7em-none-eabihf


step "SIMD feature: clippy and tests with --features simd"
cargo clippy --offline --locked $J -p ricemath-uncertain --all-targets --features simd -- -D warnings
cargo test --offline --locked $J -p ricemath-uncertain --features simd
cargo build --offline --locked $J -p ricemath-uncertain --no-default-features --features simd

step "SIMD: batch tests with the scalar kernel forced"
RICEMATH_UNCERTAIN_BATCH_KERNEL=scalar cargo test --offline --locked $J -p ricemath-uncertain --features simd --test batch --test batch_kernels

step "SIMD: aarch64 NEON kernels pass clippy and build without std (aarch64-unknown-linux-gnu)"
cargo clippy --offline --locked $J -p ricemath-uncertain --features simd --target aarch64-unknown-linux-gnu --all-targets -- -D warnings
cargo build --offline --locked $J -p ricemath-uncertain --features simd --lib --no-default-features --target aarch64-unknown-linux-gnu

step "SIMD: aarch64 batch tests under qemu-user"
CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUNNER="$QEMU -L /usr/aarch64-linux-gnu" cargo test --offline --locked $J -p ricemath-uncertain --features simd --target aarch64-unknown-linux-gnu --lib --test batch --test batch_kernels


step "feature mc: clippy, doc, and tests in debug and release"
cargo clippy --offline $J --features mc --all-targets -- -D warnings
RUSTDOCFLAGS="-D warnings" cargo doc --offline $J --features mc --no-deps
cargo test --offline $J --features mc
cargo test --offline $J --release --features mc --test mc

step "no_std build for a target without an operating system (wasm32-unknown-unknown)"
cargo build --offline $J -p no-std-check --target wasm32-unknown-unknown

step "C library: release build"
cargo build --offline $J --release -p ricemath-uncertain-capi
mkdir -p target/capi

step "C library: C99 smoke test"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/smoke.c target/release/libricemath_uncertain_capi.a -ldl -lpthread -lm -o target/capi/smoke
target/capi/smoke

step "C library: header is valid C++11"
printf '#include "ricemath_uncertain.h"\n' | c++ -std=c++11 -Wall -Wextra -Werror -fsyntax-only -I capi/include -x c++ -

step "C library: example of docs/c-api.md, static and shared library, output as in the document"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c target/release/libricemath_uncertain_capi.a -ldl -lpthread -lm -o target/capi/example
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c -L target/release -lricemath_uncertain_capi -o target/capi/example-shared
awk '
  $0 == "<!-- expected output of capi/examples/example.c -->" { marker = 1; next }
  marker && $0 == "```text" { block = 1; next }
  block && $0 == "```" { exit }
  block { print }
' docs/c-api.md > target/capi/example.expected
test -s target/capi/example.expected
target/capi/example > target/capi/example.actual
diff -u target/capi/example.expected target/capi/example.actual
LD_LIBRARY_PATH=target/release target/capi/example-shared > target/capi/example-shared.actual
diff -u target/capi/example.expected target/capi/example-shared.actual

WASM=target/wasm32-unknown-unknown/release/ricemath_uncertain_wasm.wasm

step "wasm module: release build and clippy for wasm32-unknown-unknown, every function of the C header exported (Node)"
cargo build --offline $J --release --target wasm32-unknown-unknown -p ricemath-uncertain-wasm
cargo clippy --offline $J --target wasm32-unknown-unknown -p ricemath-uncertain-wasm -- -D warnings
node tools/wasm/exports.mjs "$WASM"

step "JavaScript wrapper: names of wasm/js/uncertain.js and wasm/js/uncertain.d.ts agree (Node)"
node tools/wasm/check-dts.mjs "$WASM"

step "npm page: first example of wasm/js/README.md runs on the packed package, sections and links (Node)"
node --test wasm/tests/readme.mjs

step "wasm line fits with scatter, weighted mean, header coverage: reference files and invalid input (Node)"
node --test wasm/tests/fit.mjs wasm/tests/line_scatter.mjs wasm/tests/combine.mjs wasm/tests/coverage.mjs wasm/tests/ratio.mjs

step "wasm replay: every case of tools/oracle/cases_arith.json and cases_math.json, bits equal to the Rust core (Node)"
cargo run --offline $J --quiet -p ricemath-uncertain-wasm --example core_results |
  node tools/wasm/replay.mjs "$WASM"

step "wasm module: example of docs/wasm.md under Node, output as in the document and as the C example"
mkdir -p target/wasm
awk '
  $0 == "<!-- expected output of wasm/js/example.mjs -->" { marker = 1; next }
  marker && $0 == "```text" { block = 1; next }
  block && $0 == "```" { exit }
  block { print }
' docs/wasm.md > target/wasm/example.expected
awk '
  $0 == "<!-- expected output of capi/examples/example.c -->" { marker = 1; next }
  marker && $0 == "```text" { block = 1; next }
  block && $0 == "```" { exit }
  block { print }
' docs/c-api.md > target/wasm/c-example.expected
test -s target/wasm/example.expected
test -s target/wasm/c-example.expected
node wasm/js/example.mjs "$WASM" > target/wasm/example.actual
diff -u target/wasm/example.expected target/wasm/example.actual
head -n 6 target/wasm/example.actual > target/wasm/example.c-part
diff -u target/wasm/c-example.expected target/wasm/example.c-part


export PATH="$PATH:$HOME/.local/go/bin:$HOME/.local/bin:$HOME/go/bin"
export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=-trimpath
export RICEMATH_REPO_TESTS=1
step "Go: build, vet, standard library only (go/)"
test ! -e go/go.sum
! grep -q '^require' go/go.mod
for copy in go/testdata/fixtures/*; do
  original="tests/fixtures/$(basename "$copy")"
  cmp -s "$copy" "$original" || fail "fixture copy differs: $copy and $original"
done
GO_CGO_TAGS="-tags ricemath_capi"
(
  cd go
  go build ./...
  go vet $GO_CGO_TAGS ./...
)
step "Go: gofumpt -l and goimports -l print nothing"
for tool in gofumpt goimports; do
  out=$("$tool" -l go)
  if [ -n "$out" ]; then printf '%s\n' "$out"; exit 1; fi
done
step "Go: staticcheck and golangci-lint"
# Keep analyzer caches with build artifacts, including when the home directory is read-only.
export STATICCHECK_CACHE="$PWD/target/staticcheck" GOLANGCI_LINT_CACHE="$PWD/target/golangci-lint"
for tool in staticcheck golangci-lint; do
  if [ "$tool" = staticcheck ]; then (cd go && staticcheck -tags ricemath_capi ./...);
  else (cd go && golangci-lint run --build-tags ricemath_capi ./...); fi
done
step "Go: tests with the race detector, benchmarks once"
(
  cd go
  CGO_ENABLED=1 go test -tags ricemath_capi -race -count=1 ./...
  CGO_ENABLED=1 go test -tags ricemath_capi -run '^$' -bench . -benchtime 1x ./...
)
step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  (cd go && export CGO_ENABLED=0 GOOS="${pair%/*}" GOARCH="${pair#*/}"; go build ./...; if [ "$GOARCH" = s390x ]; then go vet ./...; fi)
done
step "Go: the module alone (a copy of go/ outside the repository)"
if have_go_alone=$(command -v go); then
  go_alone=$(mktemp -d)
  # Keep binary archive data out of captured command output.
  git archive --format=tar --output="$go_alone/go.tar" HEAD go
  tar -xf "$go_alone/go.tar" -C "$go_alone"
  (
    cd "$go_alone/go"
    unset RICEMATH_REPO_TESTS
    export CGO_ENABLED=0
    test "$(go list -m)" = ricemath.com/uncertain
    go build ./...
    go vet ./...
    go test -count=1 ./...
    go mod tidy -diff
  )
  rm -rf "$go_alone"
fi

# Java: the package com.ricemath.uncertain over the C library (java/). javac, java and javadoc are required.
step "Java: javac -Xlint:all -Werror, release 22, package and tests"
require_tool javac
require_tool java
require_tool javadoc
JAVA_OUT=target/java
mkdir -p "$JAVA_OUT/main" "$JAVA_OUT/test" "$JAVA_OUT/doc"
javac --release 22 -Xlint:all -Werror -d "$JAVA_OUT/main" $(find java/src/main/java -name '*.java' | sort)
javac --release 22 -Xlint:all -Werror -cp "$JAVA_OUT/main" -d "$JAVA_OUT/test" $(find java/src/test/java -name '*.java' | sort)
step "Java: tests over the shared library (replay, errors, threads, callbacks, header coverage, page)"
for java_test in ReplayTest BindingTest FitTest TextTest RatioTest; do
  java --enable-native-access=ALL-UNNAMED -Dricemath.uncertain.lib="$PWD/target/release/libricemath_uncertain_capi.so" \
    -cp "$JAVA_OUT/main:$JAVA_OUT/test" "com.ricemath.uncertain.$java_test"
done
step "Java: offline jar, bundled replay, loader cleanup, Central metadata and workflow"
require_tool jar
java -cp "$JAVA_OUT/test" com.ricemath.uncertain.PackagingTest
node --test java/tools/central.test.mjs
JAVA_PLATFORM=$(java --enable-native-access=ALL-UNNAMED -cp "$JAVA_OUT/main:$JAVA_OUT/test" com.ricemath.uncertain.LoaderTest platform)
mkdir -p "$JAVA_OUT/resources/native/$JAVA_PLATFORM" "$JAVA_OUT/resources/META-INF"
cp target/release/libricemath_uncertain_capi.so "$JAVA_OUT/resources/native/$JAVA_PLATFORM/"
cp LICENSE-MIT LICENSE-APACHE NOTICE "$JAVA_OUT/resources/META-INF/"
jar --create --file "$JAVA_OUT/ricemath-uncertain.jar" -C "$JAVA_OUT/main" . -C "$JAVA_OUT/resources" .
(
  unset RICEMATH_UNCERTAIN_LIB LD_LIBRARY_PATH DYLD_LIBRARY_PATH JAVA_TOOL_OPTIONS JDK_JAVA_OPTIONS _JAVA_OPTIONS
  for java_test in ReplayTest BindingTest LoaderTest; do
    java --enable-native-access=ALL-UNNAMED -Djava.library.path= \
      -cp "$JAVA_OUT/ricemath-uncertain.jar:$JAVA_OUT/test" "com.ricemath.uncertain.$java_test"
  done
)
step "Java: javadoc -Xdoclint:all with no warning"
java_doc=$(javadoc -Xdoclint:all --release 22 -d "$JAVA_OUT/doc" -sourcepath java/src/main/java com.ricemath.uncertain 2>&1) || { printf '%s\n' "$java_doc"; fail "javadoc failed"; }
if grep -qi 'warning' <<< "$java_doc"; then printf '%s\n' "$java_doc"; fail "javadoc printed a warning"; fi

# C#: the assembly RiceMath.Uncertain over the C library (csharp/). dotnet is required; nothing is installed or downloaded.
step "C#: dotnet is installed"
require_tool dotnet
step "C#: restore with no package source, build with warnings as errors (output under target/csharp)"
dotnet restore csharp/src/RiceMath.Uncertain.csproj --configfile csharp/nuget.config
dotnet restore csharp/tests/RiceMath.Uncertain.Tests.csproj --configfile csharp/nuget.config
dotnet build csharp/src/RiceMath.Uncertain.csproj --no-restore -c Release
dotnet build csharp/tests/RiceMath.Uncertain.Tests.csproj --no-restore -c Release
step "C#: dotnet format --verify-no-changes"
dotnet format csharp/src/RiceMath.Uncertain.csproj --verify-no-changes --no-restore
dotnet format csharp/tests/RiceMath.Uncertain.Tests.csproj --verify-no-changes --no-restore
step "C#: tests over the shared library (header coverage, replay, errors, callbacks, threads, loader)"
RICEMATH_UNCERTAIN_LIB="$PWD/target/release/libricemath_uncertain_capi.so" RICEMATH_REPO="$PWD" \
  dotnet target/csharp/bin/RiceMath.Uncertain.Tests/Release/net10.0/RiceMath.Uncertain.Tests.dll
step "C#: dotnet pack for this platform, version equal to Cargo.toml, replay against the local package only"
cs_version=$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -1)
[ -n "$cs_version" ] || fail "no version in Cargo.toml"
cs_rid=$(dotnet --info | sed -n 's/^ *RID: *//p' | head -1)
[ -n "$cs_rid" ] || fail "cannot read the .NET runtime identifier"
rm -rf target/csharp/native target/csharp/pack target/csharp/pkgtest target/csharp/packages
mkdir -p "target/csharp/native/$cs_rid/native" target/csharp/pack target/csharp/pkgtest
cp target/release/libricemath_uncertain_capi.so "target/csharp/native/$cs_rid/native/"
dotnet pack csharp/src/RiceMath.Uncertain.csproj -c Release --no-restore -p:Version="$cs_version" -p:NativeRoot="$PWD/target/csharp/native" -p:ContinuousIntegrationBuild=true
cs_pkg="target/csharp/pack/RiceMath.Uncertain.$cs_version.nupkg"
[ -f "$cs_pkg" ] || fail "dotnet pack did not write $cs_pkg"
python3 -I - "$cs_pkg" "$cs_version" "$cs_rid" <<'NUPKG'
import re, sys, zipfile
pkg, version, rid = sys.argv[1:4]
z = zipfile.ZipFile(pkg)
names = z.namelist()
nuspec = z.read(next(n for n in names if n.endswith(".nuspec"))).decode()
def need(cond, msg):
    if not cond:
        raise SystemExit(f"gate: ERROR: nupkg: {msg}")
need(re.search(r"<id>RiceMath\.Uncertain</id>", nuspec), "id")
need(re.search(rf"<version>{re.escape(version)}</version>", nuspec), "version differs from Cargo.toml")
need(re.search(r'<license type="expression">MIT OR Apache-2.0</license>', nuspec), "license expression")
need("<readme>README.md</readme>" in nuspec and "README.md" in names, "readme")
need(re.search(r"<repository [^>]*url=\"https://github.com/ricemath/ricemath-uncertain\"", nuspec), "repository url")
need(re.search(r"<projectUrl>https://ricemath.com/?</projectUrl>", nuspec), "project url")
need("<dependency " not in nuspec, "the package must have no dependency")
need(any(n.startswith(f"runtimes/{rid}/native/") for n in names), f"no library for {rid}")
need("lib/net10.0/RiceMath.Uncertain.xml" in names, "XML documentation")
NUPKG
printf '<?xml version="1.0" encoding="utf-8"?>\n<configuration><packageSources><clear /><add key="local" value="%s" /></packageSources></configuration>\n' "$PWD/target/csharp/pack" > target/csharp/pkgtest/nuget.config
(unset RICEMATH_UNCERTAIN_LIB
 dotnet restore csharp/package-test/RiceMath.Uncertain.PackageTests.csproj --configfile target/csharp/pkgtest/nuget.config --packages target/csharp/packages -p:PackageUnderTest="$cs_version"
 dotnet build csharp/package-test/RiceMath.Uncertain.PackageTests.csproj --no-restore -c Release -p:PackageUnderTest="$cs_version"
 RICEMATH_REPO="$PWD" dotnet target/csharp/bin/RiceMath.Uncertain.PackageTests/Release/net10.0/RiceMath.Uncertain.PackageTests.dll)
git ls-files csharp | grep -E '(^|/)(obj|bin)/' && fail "build output is tracked in csharp/"

# Fortran: gfortran and fpm are required (fpm lives in $HOME/.local/rlang/bin or on PATH).
step "Fortran: gfortran and fpm are installed"
require_tool gfortran
require_tool fpm
step "Fortran: fpm build and fpm test (fortran/), replay of the case files, static C library"
mkdir -p target/fortran/lib
cp target/release/libricemath_uncertain_capi.a target/fortran/lib/
python3 -I fortran/tools/make_replay.py . "$PWD/target/fortran/replay.txt"
fortran_before=$(git status --porcelain --untracked-files=all -- fortran)
(
  cd fortran
  export RM_REPLAY="$PWD/../target/fortran/replay.txt"
  nice -n 10 fpm build --flag "-std=f2018 -Wall -Wextra -Werror" --link-flag "-L$PWD/../target/fortran/lib"
  nice -n 10 fpm test --flag "-std=f2018 -Wall -Wextra -Werror" --link-flag "-L$PWD/../target/fortran/lib"
)
[ "$fortran_before" = "$(git status --porcelain --untracked-files=all -- fortran)" ] || fail "Fortran build changed the source tree"

# R: Rscript and testthat are required (Rscript lives in $HOME/.local/rlang/bin or on PATH).
step "R: Rscript and testthat are installed"
require_tool Rscript
require_tool R
Rscript -e 'if (!requireNamespace("testthat", quietly = TRUE)) quit(status = 1)' || fail "required R package testthat is not installed"
step "R: build and install r/ into a temporary library over the C library, run testthat"
cargo build --offline --locked $J --release -p ricemath-uncertain-capi
R_LIB="$PWD/target/r/lib"
mkdir -p "$R_LIB"
RM_ROOT="$PWD" R CMD INSTALL --no-docs --no-test-load -l "$R_LIB" r > target/r/install.log 2>&1 || { cat target/r/install.log; fail "R CMD INSTALL failed"; }
(cd r/tests && RICEMATH_REPO_ROOT="$OLDPWD" R_LIBS="$R_LIB" Rscript testthat.R) || fail "R tests failed"

step "Ada: every function of the C header is in ada/src or has a reason (Node)"
node --test ada/tests/coverage.mjs
# Ada tools are optional. All generated files stay outside ada/.
export ADA_BUILD_ROOT="$PWD/target/ada"
export GPR_PROJECT_PATH="/usr/share/gpr${GPR_PROJECT_PATH:+:$GPR_PROJECT_PATH}"
# gnatcheck is installed outside the default PATH; put it first when the folder exists.
if [ -d "$HOME/.local/opt/gnatcheck/gate-bin" ]; then
  PATH="$HOME/.local/opt/gnatcheck/gate-bin:$PATH"
  export PATH
fi
step "Ada: missing-tool and Rust-source regression tests"
node --test ada/tests/gate.mjs
ada_before=$(git status --porcelain --untracked-files=all --ignored -- ada)
step "Ada: strict compiler checks"
if optional_tool gprbuild; then
  nice -n 10 gprbuild -P ada/ricemath_uncertain.gpr -U -j2
else printf 'SKIPPED: gprbuild\n'; fi
step "Ada: gnatformat --check"
if optional_tool gprbuild && optional_tool gnatformat; then
  gnatformat --check --no-subprojects -P ada/ricemath_uncertain.gpr
  gnatformat --check --no-subprojects -P ada/tests/tests.gpr
else printf 'SKIPPED: gnatformat\n'; fi
step "Ada: gnatcheck"
if optional_tool gprbuild && optional_tool gnatcheck; then
  # The rule file path must be absolute: gnatcheck reads a relative one from the project folder.
  gnatcheck_status=0
  nice -n 10 gnatcheck -P ada/ricemath_uncertain.gpr -U -j2 -rules -from="$PWD/ada/gnatcheck.rules" || gnatcheck_status=$?
  if [ "$gnatcheck_status" -ne 0 ]; then
    if [ -s "$ADA_BUILD_ROOT/obj/gnatcheck.out" ]; then
      cat "$ADA_BUILD_ROOT/obj/gnatcheck.out"
    fi
    fail "gnatcheck exited with status $gnatcheck_status"
  fi
else printf 'SKIPPED: gnatcheck\n'; fi
step "Ada: gnatprove level 2, silver (absence of run-time errors)"
if optional_tool gprbuild && optional_tool gnatprove; then
  nice -n 10 gnatprove -P ada/ricemath_uncertain.gpr -j2 --level=2 --mode=silver --timeout=10 --checks-as-errors=on
else printf 'SKIPPED: gnatprove\n'; fi
step "Ada: AUnit tests"
if optional_tool gprbuild; then
  gprls -P aunit -s >/dev/null 2>&1 || fail "AUnit is not installed (gprls cannot find aunit.gpr); install AUnit"
  nice -n 10 gprbuild -P ada/tests/tests.gpr -j2
  target/ada/bin/run_tests
else printf 'SKIPPED: AUnit\n'; fi
[ "$ada_before" = "$(git status --porcelain --untracked-files=all --ignored -- ada)" ] || fail "Ada build changed the source tree"

step "Python: ruff check and ruff format --check (python/)"
ruff check --config tools/lint/ruff.toml python
ruff format --config tools/lint/ruff.toml --check python
step "Notebook: first_steps.ipynb is generated from its source and its outputs agree"
python3 -I tools/gen_notebook.py --check
RICEMATH_UNCERTAIN_LIB="$PWD/target/release/libricemath_uncertain_capi.so" python3 -I tools/check_notebook.py
step "Python: package tests under pytest (ctypes over the C library)"
mkdir -p target/python
cargo run --offline --locked $J --quiet -p ricemath-uncertain-wasm --example core_results > target/python/core_results.jsonl
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_UNCERTAIN_LIB="$PWD/target/release/libricemath_uncertain_capi.so" RICEMATH_UNCERTAIN_CORE="$PWD/target/python/core_results.jsonl" python3 -m pytest -q -p no:cacheprovider python/tests

step "Python: pyo3 package (python/pyo3): fmt, clippy, build, wheel, tests"
  (
    export CARGO_TARGET_DIR="$PWD/target/pyo3" CARGO_BUILD_JOBS=2
    cargo fmt --manifest-path python/pyo3/Cargo.toml --check
    cargo clippy --offline --locked $J --manifest-path python/pyo3/Cargo.toml --all-targets -- -D warnings
    cargo build --offline --locked $J --release --manifest-path python/pyo3/Cargo.toml
    python3 -c 'import shutil; shutil.rmtree("target/pyo3/wheels", ignore_errors=True); shutil.rmtree("target/pyo3/site", ignore_errors=True)'
    # python/pyproject.toml builds the pyrmathuncertain wheel: the module _native_pyo3 and the ctypes layer.
    bash tools/python/stage_licences.sh
    (cd python && maturin build --offline --locked --release -i python3 -o ../target/pyo3/wheels)
    python3 -I tools/python/check_wheel_licences.py target/pyo3/wheels
    python3 -I -m zipfile -e target/pyo3/wheels/*.whl target/pyo3/site
      PYTHONPATH="$PWD/target/pyo3/site:$PWD/python" PYTHONDONTWRITEBYTECODE=1 RICEMATH_UNCERTAIN_LIB="$PWD/target/release/libricemath_uncertain_capi.so" RICEMATH_UNCERTAIN_CORE="$PWD/target/python/core_results.jsonl" python3 -m pytest -q -p no:cacheprovider python/pyo3/tests
  )

step "Python: wheel install and replay through the pyo3 module"
  (
    python3 -c 'import shutil; [shutil.rmtree(p, ignore_errors=True) for p in ("target/wheel-venv", "target/wheel-run")]'
    shopt -s nullglob
    wheels=(target/pyo3/wheels/pyrmathuncertain-0.1.2-cp311-abi3-*.whl)
    all=(target/pyo3/wheels/*.whl)
    [ "${#wheels[@]}" -eq 1 ] && [ "${#all[@]}" -eq 1 ] || fail "want exactly one pyrmathuncertain-0.1.2-cp311-abi3-*.whl, found: ${all[*]}"
    listing=$(python3 -I -m zipfile -l "${wheels[0]}")
    grep -Eq '^pyrmathuncertain/_native_pyo3\.[^ ]*(so|pyd) ' <<<"$listing" || fail "wheel holds no pyrmathuncertain/_native_pyo3 module: ${wheels[0]}"
    grep -q '^pyrmathuncertain/_ctypes\.py ' <<<"$listing" || fail "wheel holds no ctypes layer: ${wheels[0]}"
    python3 -m venv --system-site-packages --without-pip target/wheel-venv
    ROOT_DIR="$PWD"
    VENV_PY="$ROOT_DIR/target/wheel-venv/bin/python"
    "$VENV_PY" -m pip install -q --no-deps --no-index "${wheels[0]}"
    mkdir -p target/wheel-run
    cd target/wheel-run
    unset RICEMATH_UNCERTAIN_LIB PYTHONPATH
    "$VENV_PY" -c 'import pyrmathuncertain as p, pyrmathuncertain._native_pyo3 as n, sys; sys.exit(0 if "site-packages" in n.__file__ and p.Uncertain is n.Uncertain and "pyrmathuncertain._native" not in sys.modules else f"not the pyo3 module of the installed wheel: {n.__file__}")'
    PYTHONDONTWRITEBYTECODE=1 RICEMATH_UNCERTAIN_CORE="$ROOT_DIR/target/python/core_results.jsonl" \
      "$VENV_PY" -m pytest -q -p no:cacheprovider "$ROOT_DIR/python/tests/test_replay.py"
  )


step "Python: source package (no built C library), keep.rs list, free-threaded build check"
  (
    python3 -I tools/gen_keep.py --check
    export CARGO_NET_OFFLINE=true
    python3 -c 'import shutil; shutil.rmtree("target/sdist-out", ignore_errors=True)'
    tools/python/build_sdist.sh target/sdist-out
    python3 -I - target/sdist-out <<'SDIST_FILES'
import sys
import tarfile
from pathlib import Path

archives = sorted(Path(sys.argv[1]).glob("*.tar.gz"))
if len(archives) != 1:
    sys.exit(f"want one source package in {sys.argv[1]}, found {len(archives)}")
with tarfile.open(archives[0]) as tar:
    names = [name.split("/", 1)[1] for name in tar.getnames() if "/" in name]
bad = [n for n in names if n.endswith((".so", ".dylib", ".dll", ".a", ".lib", ".pyd"))]
if bad:
    sys.exit(f"source package holds built files: {bad[:5]}")
for want in ("Cargo.toml", "src/lib.rs", "capi/Cargo.toml", "capi/src/lib.rs",
             "python/pyo3/Cargo.toml", "python/pyo3/Cargo.lock", "python/pyo3/src/lib.rs",
             "python/pyo3/src/keep.rs", "LICENSE-MIT", "LICENSE-APACHE", "NOTICE"):
    if want not in names:
        sys.exit(f"source package lacks {want}")
SDIST_FILES
    bash tools/python/sdist_install_check.sh target/sdist-out target/python/core_results.jsonl
    cargo check --offline --locked $J --manifest-path python/pyo3/Cargo.toml --no-default-features --features free-threaded
  )

step "Perl: perl -c and podchecker (perl/)"
perl_files=$(find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name Makefile.PL \) | sort)
for f in $perl_files; do
  perl -Iperl/lib -c "$f"
done
for f in $(find perl -type f -name '*.pm' | sort); do
  pod_output=$(podchecker -warnings -warnings "$f" 2>&1) || {
    printf '%s\n' "$pod_output" >&2
    exit 1
  }
  if printf '%s\n' "$pod_output" | grep -Eiq '^\*\*\* (warning|error):'; then
    printf '%s\n' "$pod_output" >&2
    exit 1
  fi
done

step "Perl: perlcritic severity 3 with perl/.perlcriticrc"
perlcritic --profile perl/.perlcriticrc $(find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name Makefile.PL \) | sort)
if grep -rnE '## *no critic' perl | grep -vE '## *no critic *\([A-Za-z]+(::[A-Za-z]+)+\) -- [^[:space:]].*'; then
  echo "FAIL: a no critic line has no named policy and reason"
  exit 1
fi

step "Perl: perltidy 20260826 -st shows no change"
perl -MPerl::Tidy -e 'exit($Perl::Tidy::VERSION eq "20260826" ? 0 : 1)' || fail "required Perl::Tidy version 20260826 is not installed"
for f in $(find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name Makefile.PL \) | sort); do
  perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -
done

step "Perl: tests under prove"
prove -I perl/lib -r perl/t

step "Perl: standalone CPAN tarball smoke test"
perl_src=$PWD/perl
perl_work=$(mktemp -d "${TMPDIR:-/tmp}/ricemath-perl-dist-XXXXXX")
perl_unpack=$(mktemp -d "${TMPDIR:-/tmp}/ricemath-perl-unpack-XXXXXX")
cp -R "$perl_src/." "$perl_work/"
(cd "$perl_work" && perl Makefile.PL && make distcheck && make dist)
tar -xzf "$perl_work/Math-RiceMath-Uncertain-v0.1.2.tar.gz" -C "$perl_unpack"
(cd "$perl_unpack/Math-RiceMath-Uncertain-v0.1.2"&& perl Makefile.PL && make test)

step "COBOL: GnuCOBOL tests over the C library (cobol/), static and shared, replay of the oracle cases"
cargo build --offline --locked $J --release -p ricemath-uncertain-capi
mkdir -p target/cobol
cargo run --offline --locked $J --quiet -p ricemath-uncertain-wasm --example core_results > target/cobol/core_results.jsonl
bash cobol/tests/run.sh

# Isolated tail checks use stdin and provide only the earlier step's setup.
# Run MATLAB checks for script invocations, as with the completion marker below.
if [ -n "${BASH_SOURCE[0]:-}" ]; then
step "MATLAB: generated files match the C header"
python3 -I tools/matlab/gen_mex.py --check
step "MATLAB: miss_hit mh_style, mh_lint, mh_metric --ci (matlab/)"
python3 -I - <<'PYLINT'
from pathlib import Path
import re
for path in Path("matlab").rglob("*.m"):
    for line in path.read_text().splitlines():
        if "mh:ignore_style" in line and not re.search(r"mh:ignore_style -- \S", line):
            raise SystemExit(f"{path}: style suppression needs a reason")
        if "pragma Justify" in line and not re.search(r'Justify\([^,]+, *"[^"]+", *"[^"\s][^"]*"\)', line):
            raise SystemExit(f"{path}: metric suppression needs a reason")
PYLINT
for tool in mh_style mh_lint mh_metric; do
  if command -v "$tool" >/dev/null 2>&1; then
    # Older miss_hit releases expose --ci only on mh_metric.
    if "$tool" --help | grep -q -- '--ci'; then "$tool" --ci matlab/
    else "$tool" --brief matlab/; fi
  fi
done
step "MATLAB: MEX gateway C lint"
if command -v mkoctfile >/dev/null 2>&1; then
  MATLAB_INC=(-Icapi/include -Imatlab/src -Imatlab/generated -isystem "$(mkoctfile -p OCTINCLUDEDIR)")
  MATLAB_WARN=(-Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer)
  if command -v gcc >/dev/null 2>&1; then gcc -std=c99 "${MATLAB_WARN[@]}" "${MATLAB_INC[@]}" -c matlab/src/mex_core.c -o /dev/null; fi
  if command -v clang-tidy >/dev/null 2>&1; then clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- -std=c99 "${MATLAB_INC[@]}"; fi
  if command -v cppcheck >/dev/null 2>&1; then cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c; fi
fi
step "MATLAB: mkoctfile --mex build and Octave tests"
if command -v octave >/dev/null 2>&1 && command -v mkoctfile >/dev/null 2>&1; then
  cargo build --offline --locked $J --release -p ricemath-uncertain-capi
  mkdir -p target/matlab
  CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_uncertain_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_uncertain_mex.mex
  cargo run --offline --locked $J --quiet -p ricemath-uncertain-wasm --example core_results > target/matlab/fixture_results.tsv
  RICEMATH_UNCERTAIN_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
fi
fi

printf '\ngate: green\n'

# Keep the legacy completion line for callers that evaluate individual steps.
# A complete script invocation also emits the project gate's success marker.
if [ -n "${BASH_SOURCE[0]:-}" ]; then
  # This body is also run alone. The caller may pass step and not the have function.
  have() { command -v "$1" >/dev/null 2>&1; }
  JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
  PATH="$JS_TOOLS/node_modules/.bin:$PATH"
  step "Excel: functions.json matches the JSDoc"
  if [ -f excel/tools/addin.mjs ] && command -v node >/dev/null 2>&1; then
    node excel/tools/addin.mjs functions-json --check
  else printf 'SKIPPED: node or excel/tools/addin.mjs missing\n'; fi
  step "Excel: tsc --strict --noEmit"
  if command -v tsc >/dev/null 2>&1; then
    tsc -p excel/tsconfig.json --noEmit
    if [ -d "$JS_TOOLS/node_modules/@types/node" ]; then
      tsc --noEmit --strict --target ES2022 --module NodeNext --erasableSyntaxOnly --rewriteRelativeImportExtensions --verbatimModuleSyntax --noUncheckedIndexedAccess --types node --typeRoots "$JS_TOOLS/node_modules/@types" excel/tests/*.test.ts
    else printf 'SKIPPED: @types/node missing (Excel test types)\n'; fi
  else printf 'SKIPPED: tsc missing\n'; fi
  step "Excel: eslint (typescript-eslint strict) and prettier --check"
  if command -v eslint >/dev/null 2>&1 && [ -d "$JS_TOOLS/node_modules/typescript-eslint" ]; then
    eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests
  else printf 'SKIPPED: eslint or typescript-eslint missing\n'; fi
  if command -v prettier >/dev/null 2>&1; then
    prettier --config excel/package.json --check excel
  else printf 'SKIPPED: prettier missing\n'; fi
  # Validate every suppression even when the optional lint tools are absent.
  python3 -I - <<'EXCEL_LINT'
from pathlib import Path
import re
for path in sorted(Path("excel").rglob("*")):
    if path.suffix not in {".ts", ".js", ".mjs", ".cjs"}:
        continue
    for number, line in enumerate(path.read_text().splitlines(), 1):
        if "eslint-disable" in line and not re.fullmatch(
            r"\s*// eslint-disable-next-line [@\w/-]+(?:,\s*[@\w/-]+)* -- \S.*", line
        ):
            raise SystemExit(f"{path}:{number}: eslint-disable needs a named rule and -- reason")
EXCEL_LINT
  step "Excel: manifest check"
  if [ -f excel/manifest.xml ] && command -v node >/dev/null 2>&1; then
    node excel/tools/addin.mjs check-manifest
  else printf 'SKIPPED: node or excel/manifest.xml missing\n'; fi
  step "Excel: custom functions under Node over the wasm module"
  if command -v node >/dev/null 2>&1 && [ -f target/wasm32-unknown-unknown/release/ricemath_uncertain_wasm.wasm ]; then
    mkdir -p target/wasm
    cp target/wasm32-unknown-unknown/release/ricemath_uncertain_wasm.wasm target/wasm/ricemath_uncertain_wasm.wasm
    cargo run --offline --locked $J --quiet -p ricemath-uncertain-wasm --example core_results > target/wasm/fixture_results.tsv
    RICEMATH_UNCERTAIN_WASM="$PWD/target/wasm/ricemath_uncertain_wasm.wasm" RICEMATH_UNCERTAIN_RESULTS="$PWD/target/wasm/fixture_results.tsv" node --experimental-strip-types --test excel/tests/*.test.ts
  else printf 'SKIPPED: node or wasm target missing\n'; fi
  step "Excel: add-in build"
  if [ -f excel/tools/addin.mjs ] && command -v node >/dev/null 2>&1 && command -v tsc >/dev/null 2>&1; then
    node excel/tools/addin.mjs build target/excel/dist
  else printf 'SKIPPED: node, tsc or excel/tools/addin.mjs missing\n'; fi
  XLL_CC=x86_64-w64-mingw32-gcc
  XLL_TARGET=x86_64-pc-windows-gnu
  xll_ready() {
    if ! command -v "$XLL_CC" >/dev/null 2>&1; then printf 'SKIPPED: XLL compiler %s missing\n' "$XLL_CC"; return 1; fi
    if ! rustup target list --installed | grep -qx "$XLL_TARGET"; then
      printf 'SKIPPED: XLL Rust target %s missing\n' "$XLL_TARGET"; return 1
    fi
  }
  XLL_FLAGS="-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer -Icapi/include -Iexcel-xll/src"
  step "XLL: capi static library (windows-gnu)"
  if xll_ready; then
    cargo build --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-uncertain-capi
  fi
  step "XLL: cross build with -Werror"
  if xll_ready; then
    mkdir -p target/xll
    NATIVE=$(cargo rustc --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-uncertain-capi --crate-type staticlib -- --print native-static-libs 2>&1 | sed -n 's/.*native-static-libs: //p')
    NATIVE=${NATIVE:--lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt}
    XLL_LIB="target/$XLL_TARGET/release/libricemath_uncertain_capi.a"
    # Static libgcc keeps the XLL free of libgcc_s_seh-1.dll, which needs libwinpthread under wine.
    $XLL_CC $XLL_FLAGS -static-libgcc -shared excel-xll/src/xll.c "$XLL_LIB" $NATIVE -o target/xll/ricemath_uncertain.xll
    $XLL_CC $XLL_FLAGS excel-xll/tests/harness.c excel-xll/tests/replay.c "$XLL_LIB" $NATIVE -o target/xll/harness.exe
  fi
  step "XLL: clang-tidy and cppcheck"
  if command -v "$XLL_CC" >/dev/null 2>&1; then
    XLL_INCLUDE="$(dirname "$($XLL_CC -print-file-name=libkernel32.a)")/../include"
    if command -v clang-tidy >/dev/null 2>&1; then
      clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c excel-xll/tests/replay.c -- --target=x86_64-w64-mingw32 -std=c11 -Icapi/include -Iexcel-xll/src -isystem "$XLL_INCLUDE"
    else printf 'SKIPPED: clang-tidy missing (XLL)\n'; fi
    if command -v cppcheck >/dev/null 2>&1; then
      cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -D_WIN64 -Icapi/include -Iexcel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c excel-xll/tests/replay.c
    else printf 'SKIPPED: cppcheck missing (XLL)\n'; fi
  else printf 'SKIPPED: XLL compiler missing (lint headers)\n'; fi
  step "XLL: UDF harness under wine"
  if xll_ready; then
    if command -v wine >/dev/null 2>&1; then
      cargo run --offline --locked $J --quiet -p ricemath-uncertain-wasm --example core_results -- --xll-records > target/xll/fixture_results.tsv
      python3 -I excel-xll/tools/gen_ratio.py target/xll/ratio_cases.txt
      WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_uncertain.xll target/xll/fixture_results.tsv tests/fixtures target/xll/ratio_cases.txt
    else printf 'SKIPPED: wine missing (XLL harness)\n'; fi
  fi
  step "Kotlin package tests"
  if [ -f kotlin/gate.sh ]; then bash kotlin/gate.sh; else echo "Kotlin: no kotlin/gate.sh, the package is in preparation"; fi
  step "PHP package tests"
  if [ -f php/gate.sh ]; then bash php/gate.sh; else echo "PHP: no php/gate.sh, the package is in preparation"; fi
  step "Swift package tests"
  if [ -f swift/gate.sh ]; then bash swift/gate.sh; else echo "Swift: no swift/gate.sh, the package is in preparation"; fi
  step "Visual Basic package tests"
  if [ -f vb/gate.sh ]; then bash vb/gate.sh; else echo "Visual Basic: no vb/gate.sh, the package is in preparation"; fi
  printf '\nGATE GREEN\n'
fi
