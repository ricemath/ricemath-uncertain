#!/usr/bin/env bash
# Gate of the Swift package: generator check, build, tests, and the example of the page.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

command -v swift >/dev/null 2>&1 || { echo "SKIPPED: Swift: swift is not installed, nothing was tested"; exit 0; }

fail() { echo "Swift gate: $*" >&2; exit 1; }

echo "Swift: generator output equals the files on disk"
python3 -I tools/gen_swift.py --check || fail "tools/gen_swift.py --check found a difference"
for f in swift/Sources/RiceMathUncertain/Generated.swift; do
  head -n 3 "$f" | grep -q 'DO NOT EDIT' || fail "$f has no DO NOT EDIT line"
done

echo "Swift: C library"
cargo build --release --offline --locked -p ricemath-uncertain-capi
LIB_DIR="$PWD/target/release"
[ -f "$LIB_DIR/libricemath_uncertain_capi.so" ] || fail "no libricemath_uncertain_capi.so in target/release"
mkdir -p target/swift

echo "Swift: build with warnings as errors"
SWIFT_LINK=(-Xlinker -L -Xlinker "$LIB_DIR" -Xlinker -rpath -Xlinker "$LIB_DIR")
swift build --package-path swift --scratch-path "$PWD/target/swift" \
  -Xswiftc -warnings-as-errors "${SWIFT_LINK[@]}"

echo "Swift: tests"
TEST_LOG="$PWD/target/swift/test.log"
swift test --package-path swift --scratch-path "$PWD/target/swift" \
  -Xswiftc -warnings-as-errors "${SWIFT_LINK[@]}" 2>&1 | tee "$TEST_LOG"
tests_run=$(sed -n 's/.*Executed \([0-9][0-9]*\) tests\{0,1\}.*/\1/p' "$TEST_LOG" | tail -n 1)
[ -n "$tests_run" ] && [ "$tests_run" -gt 0 ] || fail "no XCTest test was executed"
if grep -Eq "with [1-9][0-9]* failure|error:|skipped" "$TEST_LOG"; then
  fail "the test log has a failure, an error or a skipped test"
fi
echo "Swift: $tests_run tests executed"

echo "Swift: example of the page"
PAGE=swift/README.md
EXAMPLE_DIR=target/swift/example
mkdir -p "$EXAMPLE_DIR"
awk '/^## Example/{on=1} on&&/^```swift/{grab=1;next} grab&&/^```/{exit} grab{print}' "$PAGE" > "$EXAMPLE_DIR/page_example.swift"
awk '/^## Example/{on=1} on&&/^```text/{grab=1;next} grab&&/^```/{exit} grab{print}' "$PAGE" > "$EXAMPLE_DIR/page_output.txt"
[ -s "$EXAMPLE_DIR/page_example.swift" ] || fail "the page has no swift example"
[ -s "$EXAMPLE_DIR/page_output.txt" ] || fail "the page has no example output"
cmp "$EXAMPLE_DIR/page_example.swift" swift/Sources/RiceMathUncertainExample/main.swift \
  || fail "the example of the page differs from swift/Sources/RiceMathUncertainExample/main.swift"
"$(swift build --package-path swift --scratch-path "$PWD/target/swift" --show-bin-path)/RiceMathUncertainExample" \
  > "$EXAMPLE_DIR/actual_output.txt"
cmp "$EXAMPLE_DIR/page_output.txt" "$EXAMPLE_DIR/actual_output.txt" \
  || fail "the output of the example differs from the page"
echo "Swift gate: ok"
