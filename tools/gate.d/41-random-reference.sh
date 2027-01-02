step "random inputs against an independent mpmath calculation"
need() { command -v "$1" >/dev/null 2>&1 || fail "missing required tool: $1"; }
need python3
[ -f tools/random_check.py ] || fail "missing tools/random_check.py"
random_library="${RICEMATH_UNCERTAIN_LIB:-$PWD/target/release/libricemath_uncertain_capi.so}"
[ -f "$random_library" ] || fail "missing C library: $random_library"
python3 -I tools/random_check.py --reference --complete --library "$random_library"
