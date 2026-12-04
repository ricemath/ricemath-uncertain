#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network.
set -euo pipefail
export PATH="$HOME/.cargo/bin:$HOME/.local/bin:$PATH"
printf '%s; %s\n' "$(rustc --version)" "$(cargo clippy --version)"
cd "$(dirname "$0")/.."
export CARGO_NET_OFFLINE=true
J="-j 2"

step() { printf '\n== %s\n' "$*"; }

step "cargo fmt --check"
cargo fmt --all --check

step "cargo clippy -D warnings"
cargo clippy --offline $J --workspace --all-targets -- -D warnings

have() { command -v "$1" >/dev/null 2>&1 || { echo "SKIPPED: $1 is not installed"; return 1; }; }
step "lint standard v1"
python3 -I tools/lint/check_lints.py
python3 -I tools/lint/check_lints.py --self-test
step "public function rustdoc sections"
python3 -I tools/lint/check_fn_docs.py
step "C lint v1"
C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(find capi -name '*.c' 2>/dev/null | sort)
if [ -z "$C_FILES" ]; then echo "SKIPPED: no C files"
elif have gcc; then
  W="-Wall -Wextra -Wpedantic -Werror"
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  if [ -f capi/tests/smoke.c ]; then gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC capi/tests/smoke.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/lint-asan; target/release/lint-asan > /dev/null; fi
  if have clang-tidy; then clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC; fi
  if have cppcheck; then cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES; fi
fi
step "JavaScript lint v1"
for f in $(find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort); do have node && node --check "$f"; done
if [ -n "$(find wasm/js -name '*.js' 2>/dev/null)" ] && have tsc; then tsc -p tools/lint/tsconfig.lint.json; fi
step "Python lint v1"
if have ruff; then ruff check --config tools/lint/ruff-baseline.toml $(find tools tests -name '*.py' | sort); fi
step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

step "oracle fixture headers and case counts (Rust only)"
cargo test --offline $J --test replay_arith fixture_headers_and_counts

step "math oracle fixture headers and case counts (Rust only)"
cargo test --offline $J --test fixtures_math math_fixture_headers_and_counts

step "cargo test"
cargo test --offline $J --workspace

step "validation report: regenerate into target/ and compare with validation-report.json"
cargo run --offline $J --example validation_report -- target/validation-report.json
cmp target/validation-report.json validation-report.json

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
if rustup target list --installed 2>/dev/null | grep -qx thumbv7em-none-eabihf; then
  cargo build --offline $J --no-default-features --target thumbv7em-none-eabihf
  cargo build --offline $J -p no-std-check --target thumbv7em-none-eabihf
else
  echo "SKIPPED: rust target thumbv7em-none-eabihf is not installed on this host"
fi

step "SIMD: batch tests with the scalar kernel forced"
RICEMATH_UNCERTAIN_BATCH_KERNEL=scalar cargo test --offline --locked $J -p ricemath-uncertain --test batch --test batch_kernels

step "SIMD: aarch64 NEON kernels pass clippy and build without std (aarch64-unknown-linux-gnu)"
if rustup target list --installed 2>/dev/null | grep -qx aarch64-unknown-linux-gnu; then
  cargo clippy --offline --locked $J -p ricemath-uncertain --target aarch64-unknown-linux-gnu --all-targets -- -D warnings
  cargo build --offline --locked $J -p ricemath-uncertain --lib --no-default-features --target aarch64-unknown-linux-gnu
else
  echo "SKIPPED: rust target aarch64-unknown-linux-gnu is not installed"
fi

step "SIMD: aarch64 batch tests under qemu-user"
QEMU=$(command -v qemu-aarch64-static || command -v qemu-aarch64 || true)
if ! rustup target list --installed 2>/dev/null | grep -qx aarch64-unknown-linux-gnu; then
  echo "SKIPPED: rust target aarch64-unknown-linux-gnu is not installed; aarch64 tests under qemu-user"
elif [ -z "$QEMU" ]; then
  echo "SKIPPED: qemu-aarch64 is not installed; aarch64 tests under qemu-user"
elif ! have aarch64-linux-gnu-gcc >/dev/null; then
  echo "SKIPPED: aarch64-linux-gnu-gcc is not installed; aarch64 tests under qemu-user"
elif [ ! -d /usr/aarch64-linux-gnu ]; then
  echo "SKIPPED: sysroot /usr/aarch64-linux-gnu is missing; aarch64 tests under qemu-user"
else
  CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUNNER="$QEMU -L /usr/aarch64-linux-gnu" cargo test --offline --locked $J -p ricemath-uncertain --target aarch64-unknown-linux-gnu --lib --test batch --test batch_kernels
fi

step "feature mc: clippy, doc, and tests in debug and release"
cargo clippy --offline $J --features mc --all-targets -- -D warnings
RUSTDOCFLAGS="-D warnings" cargo doc --offline $J --features mc --no-deps
cargo test --offline $J --features mc
cargo test --offline $J --release --features mc --test mc

step "no_std build for a target without an operating system (wasm32-unknown-unknown)"
if rustup target list --installed 2>/dev/null | grep -qx wasm32-unknown-unknown; then
  cargo build --offline $J -p no-std-check --target wasm32-unknown-unknown
else
  echo "SKIPPED: rust target wasm32-unknown-unknown is not installed on this host"
fi

step "C library: release build"
cargo build --offline $J --release -p ricemath-uncertain-capi
mkdir -p target/capi

step "C library: C99 smoke test"
if command -v cc >/dev/null 2>&1; then
  cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/smoke.c target/release/libricemath_uncertain_capi.a -ldl -lpthread -lm -o target/capi/smoke
  target/capi/smoke
else
  echo "SKIPPED: cc is not installed; C library smoke test"
fi

step "C library: header is valid C++11"
if command -v c++ >/dev/null 2>&1; then
  printf '#include "ricemath_uncertain.h"\n' | c++ -std=c++11 -Wall -Wextra -Werror -fsyntax-only -I capi/include -x c++ -
else
  echo "SKIPPED: c++ is not installed; C library header check"
fi

step "C library: example of docs/c-api.md, static and shared library, output as in the document"
if command -v cc >/dev/null 2>&1; then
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
else
  echo "SKIPPED: cc is not installed; C library example"
fi

wasm_ready() {
  if ! command -v node >/dev/null 2>&1; then
    echo "SKIPPED: node is not installed; $1"
    return 1
  fi
  if ! rustup target list --installed 2>/dev/null | grep -qx wasm32-unknown-unknown; then
    echo "SKIPPED: rust target wasm32-unknown-unknown is not installed; $1"
    return 1
  fi
}
WASM=target/wasm32-unknown-unknown/release/ricemath_uncertain_wasm.wasm

step "wasm module: release build and clippy for wasm32-unknown-unknown, every function of the C header exported (Node)"
if wasm_ready "wasm module"; then
  cargo build --offline $J --release --target wasm32-unknown-unknown -p ricemath-uncertain-wasm
  cargo clippy --offline $J --target wasm32-unknown-unknown -p ricemath-uncertain-wasm -- -D warnings
  node tools/wasm/exports.mjs "$WASM"
fi

step "JavaScript wrapper: names of wasm/js/uncertain.js and wasm/js/uncertain.d.ts agree (Node)"
if wasm_ready "JavaScript wrapper"; then node tools/wasm/check-dts.mjs "$WASM"; fi

step "wasm replay: every case of tools/oracle/cases_arith.json and cases_math.json, bits equal to the Rust core (Node)"
if wasm_ready "wasm replay"; then
  cargo run --offline $J --quiet -p ricemath-uncertain-wasm --example core_results |
    node tools/wasm/replay.mjs "$WASM"
fi

step "wasm module: example of docs/wasm.md under Node, output as in the document and as the C example"
if wasm_ready "wasm example"; then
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
fi

export PATH="$PATH:$HOME/.local/go/bin:$HOME/.local/bin:$HOME/go/bin"
export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=
have_go() {
  if ! command -v go >/dev/null 2>&1; then
    echo "SKIPPED: go is not installed; $1"
    return 1
  fi
}
step "Go: build, vet, standard library only (go/)"
if have_go "build and vet"; then
  test ! -e go/go.sum
  ! grep -q '^require' go/go.mod
  (
    cd go
    go build ./...
    go vet ./...
  )
fi
step "Go: gofumpt -l and goimports -l print nothing"
if have_go "formatters"; then
  for tool in gofumpt goimports; do
    if command -v "$tool" >/dev/null 2>&1; then
      out=$("$tool" -l go)
      if [ -n "$out" ]; then printf '%s\n' "$out"; exit 1; fi
    else
      echo "SKIPPED: $tool is not installed"
    fi
  done
fi
step "Go: staticcheck and golangci-lint"
if have_go "linters"; then
  for tool in staticcheck golangci-lint; do
    if command -v "$tool" >/dev/null 2>&1; then
      if [ "$tool" = staticcheck ]; then (cd go && staticcheck ./...);
      else (cd go && golangci-lint run ./...); fi
    else
      echo "SKIPPED: $tool is not installed"
    fi
  done
fi
step "Go: tests with the race detector, benchmarks once"
if have_go "tests and benchmarks"; then
  if command -v cc >/dev/null 2>&1; then
    (
      cd go
      CGO_ENABLED=1 go test -race -count=1 ./...
      CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...
    )
  else
    echo "SKIPPED: cc is not installed; Go race detector and cgo package"
    (
      cd go
      CGO_ENABLED=0 go test -count=1 ./...
      CGO_ENABLED=0 go test -run '^$' -bench . -benchtime 1x ./...
    )
  fi
fi
step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
if have_go "cross builds"; then
  for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
    (cd go && export CGO_ENABLED=0 GOOS="${pair%/*}" GOARCH="${pair#*/}"; go build ./...; if [ "$GOARCH" = s390x ]; then go vet ./...; fi)
  done
fi

step "Python: ruff check and ruff format --check (python/)"
if have ruff; then
  ruff check --config tools/lint/ruff.toml python
  ruff format --config tools/lint/ruff.toml --check python
fi
step "Python: package tests under pytest (ctypes over the C library)"
if python3 -c 'import pytest' >/dev/null 2>&1; then
  mkdir -p target/python
  cargo run --offline --locked $J --quiet -p ricemath-uncertain-wasm --example core_results > target/python/core_results.jsonl
  PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_UNCERTAIN_LIB="$PWD/target/release/libricemath_uncertain_capi.so" RICEMATH_UNCERTAIN_CORE="$PWD/target/python/core_results.jsonl" python3 -m pytest -q -p no:cacheprovider python/tests
else
  echo "SKIPPED: pytest is not installed; Python package tests"
fi

step "Python: pyo3 package (python/pyo3): fmt, clippy, build, wheel, tests"
if ! have python3 >/dev/null; then
  echo "SKIPPED: python3 is not installed; pyo3 package"
else
  PY_INC=$(python3 -c 'import sysconfig; print(sysconfig.get_paths()["include"])')
  if [ ! -f "$PY_INC/Python.h" ]; then
    echo "SKIPPED: Python.h is missing; pyo3 package"
  elif ! have maturin >/dev/null; then
    echo "SKIPPED: maturin is not installed; pyo3 package"
  else
    (
      export CARGO_TARGET_DIR="$PWD/target/pyo3" CARGO_BUILD_JOBS=2
      cargo fmt --manifest-path python/pyo3/Cargo.toml --check
      cargo clippy --offline --locked $J --manifest-path python/pyo3/Cargo.toml --all-targets -- -D warnings
      cargo build --offline --locked $J --release --manifest-path python/pyo3/Cargo.toml
      python3 -c 'import shutil; shutil.rmtree("target/pyo3/wheels", ignore_errors=True); shutil.rmtree("target/pyo3/site", ignore_errors=True)'
      maturin build --offline --locked --release -m python/pyo3/Cargo.toml -i python3 -o target/pyo3/wheels
      python3 -I -m zipfile -e target/pyo3/wheels/*.whl target/pyo3/site
      if python3 -c 'import pytest' >/dev/null 2>&1; then
        PYTHONPATH="$PWD/target/pyo3/site:$PWD/python" PYTHONDONTWRITEBYTECODE=1 RICEMATH_UNCERTAIN_LIB="$PWD/target/release/libricemath_uncertain_capi.so" RICEMATH_UNCERTAIN_CORE="$PWD/target/python/core_results.jsonl" python3 -m pytest -q -p no:cacheprovider python/pyo3/tests
      else
        echo "SKIPPED: pytest is not installed; pyo3 package tests"
      fi
    )
  fi
fi

PATH="$PATH:$HOME/perl5/bin"; export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"

# Perl steps test tools with command -v and print SKIPPED lines on stderr, so the
# pyo3 gate-skip test, which runs this tail with a stubbed have, counts only its own line.
phave() { command -v "$1" >/dev/null 2>&1; }

step "Perl: perl -c and podchecker (perl/)"
if ! phave perl; then
  echo "SKIPPED: perl is not installed" >&2
else
  perl_files=$(find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name Makefile.PL \) | sort)
  for f in $perl_files; do
    if [[ "$f" = *.t ]] && ! perl -MTest2::V0 -e1 >/dev/null 2>&1; then
      echo "SKIPPED: Perl module Test2::V0 is not installed; syntax check of $f" >&2
      continue
    fi
    perl -Iperl/lib -c "$f"
  done
  if phave podchecker; then
    for f in $(find perl -type f -name '*.pm' | sort); do
      pod_output=$(podchecker -warnings -warnings "$f" 2>&1) || {
        printf '%s\n' "$pod_output" >&2
        exit 1
      }
      if printf '%s\n' "$pod_output" | grep -Eq '\*\*\* (ERROR|WARNING)'; then
        printf '%s\n' "$pod_output" >&2
        exit 1
      fi
    done
  else
    echo "SKIPPED: podchecker is not installed" >&2
  fi
fi

step "Perl: perlcritic severity 3 with perl/.perlcriticrc"
if phave perl; then
  if phave perlcritic; then
    perlcritic --profile perl/.perlcriticrc $(find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name Makefile.PL \) | sort)
  else
    echo "SKIPPED: perlcritic is not installed" >&2
  fi
fi
if grep -rnE '## *no critic' perl | grep -vE '## *no critic *\([A-Za-z]+(::[A-Za-z]+)+\) -- [^[:space:]].*'; then
  echo "FAIL: a no critic line has no named policy and reason"
  exit 1
fi

step "Perl: perltidy -st shows no change"
if phave perltidy; then
  for f in $(find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name Makefile.PL \) | sort); do
    perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -
  done
else
  echo "SKIPPED: perltidy is not installed" >&2
fi

step "Perl: tests under prove"
if ! phave perl; then
  echo "SKIPPED: perl is not installed" >&2
elif ! perl -MTest2::V0 -e1 >/dev/null 2>&1; then
  echo "SKIPPED: Perl module Test2::V0 is not installed" >&2
else
  prove -I perl/lib -r perl/t
fi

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
  if have "$tool"; then
    # Older miss_hit releases expose --ci only on mh_metric.
    if "$tool" --help | grep -q -- '--ci'; then "$tool" --ci matlab/
    else "$tool" --brief matlab/; fi
  fi
done
step "MATLAB: MEX gateway C lint"
if have mkoctfile; then
  MATLAB_INC=(-Icapi/include -Imatlab/src -Imatlab/generated -isystem "$(mkoctfile -p OCTINCLUDEDIR)")
  MATLAB_WARN=(-Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer)
  if have gcc; then gcc -std=c99 "${MATLAB_WARN[@]}" "${MATLAB_INC[@]}" -c matlab/src/mex_core.c -o /dev/null; fi
  if have clang-tidy; then clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- -std=c99 "${MATLAB_INC[@]}"; fi
  if have cppcheck; then cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c; fi
fi
step "MATLAB: mkoctfile --mex build and Octave tests"
if have octave && have mkoctfile; then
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
  printf '\nGATE GREEN\n'
fi
