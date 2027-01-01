step "fresh random C inputs and number forms"
need() { command -v "$1" >/dev/null 2>&1 || fail "missing required tool: $1"; }
need python3
need awk
[ -f tools/random_check.py ] || fail "missing tools/random_check.py"
random_library="${RICEMATH_UNCERTAIN_LIB:-$PWD/target/release/libricemath_uncertain_capi.so}"
[ -f "$random_library" ] || fail "missing C library: $random_library"
WORK="${WORK:-$PWD/target/random-check}"
mkdir -p "$WORK"
python3 -I tools/random_check.py --self-test
python3 -I tools/random_check.py --library "$random_library" --table "$WORK/random.tsv"
awk -F '\t' 'NR > 1 && NF >= 2 { found = 1 } END { exit !found }' "$WORK/random.tsv" || fail "random table has no case"
node tests/random_inputs.mjs
