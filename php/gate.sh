#!/usr/bin/env bash
# Gate of the PHP package: generator check, syntax check and the test programs over the C library.
set -euo pipefail
command -v php >/dev/null 2>&1 || { echo "SKIPPED: PHP: php is not installed, nothing was tested"; exit 0; }
cd "$(dirname "${BASH_SOURCE[0]}")/.."

fail() { echo "PHP gate: $*" >&2; exit 1; }

php -r 'exit(version_compare(PHP_VERSION, "8.2.0", ">=") ? 0 : 1);' || fail "PHP is older than 8.2 ($(php -r 'echo PHP_VERSION;'))"
php -d ffi.enable=1 -r 'exit(extension_loaded("ffi") ? 0 : 1);' || fail "the PHP extension ffi is not loaded"

python3 -I tools/gen_php.py --check || fail "generated files are not up to date: run python3 -I tools/gen_php.py"

cargo build --release --offline --locked -p ricemath-uncertain-capi
LIB="$PWD/target/release/libricemath_uncertain_capi.so"
[ -f "$LIB" ] || LIB="$(ls "$PWD"/target/release/libricemath_uncertain_capi.* | head -n 1)"
mkdir -p target/php

# The replay reads the case files and the oracle result files of the repository, as the Java replay does.
for f in tools/oracle/cases_arith.json tools/oracle/cases_math.json tests/fixtures/arith_o.jsonl tests/fixtures/math_o.jsonl; do
  [ -f "$f" ] || fail "replay data missing: $f"
done

while IFS= read -r file; do
  php -l "$file" >/dev/null || fail "syntax error in $file"
done < <(find php/src php/tests -name '*.php' | sort)

export RICEMATH_UNCERTAIN_LIB="$LIB"
for test in coverage replay errors loader page; do
  echo "PHP test: $test"
  php -d ffi.enable=1 -d error_reporting=-1 "php/tests/$test.php"
done
echo "PHP gate: ok"
