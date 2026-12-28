#!/usr/bin/env bash
# Kotlin package: generator check, compile, tests over the C library, page example.
set -euo pipefail
cd "${BASH_SOURCE[0]%/*}/.."
command -v kotlinc >/dev/null 2>&1 || { echo "SKIPPED: Kotlin: kotlinc is not installed, nothing was tested"; exit 0; }
fail() { echo "kotlin/gate.sh: ERROR: $*" >&2; exit 1; }
command -v javac >/dev/null 2>&1 || fail "javac is not installed"
command -v java >/dev/null 2>&1 || fail "java is not installed"
stdlib="$(dirname "$(readlink -f "$(command -v kotlinc)")")/../lib/kotlin-stdlib.jar"
[ -f "$stdlib" ] || fail "kotlin-stdlib.jar is not in $stdlib"

echo "== Kotlin: generator is current"
python3 -I tools/gen_kotlin.py --check || fail "tools/gen_kotlin.py --check found a difference"

echo "== Kotlin: C library"
cargo build --release --offline --locked -p ricemath-uncertain-capi
lib="$PWD/target/release/libricemath_uncertain_capi.so"
[ -f "$lib" ] || fail "no $lib"

out=target/kotlin
rm -rf "$out"
mkdir -p "$out/java" "$out/main" "$out/test" "$out/example"
echo "== Kotlin: compile Java sources, Kotlin package and tests"
javac --release 22 -d "$out/java" $(find java/src/main/java -name '*.java' | sort)
kotlinc -Werror -jvm-target 22 -cp "$out/java" -d "$out/main" $(find kotlin/src/main/kotlin -name '*.kt' | sort)
kotlinc -Werror -jvm-target 22 -cp "$out/java:$out/main" -d "$out/test" $(find kotlin/src/test/kotlin -name '*.kt' | sort)
cp="$out/java:$out/main:$out/test:$stdlib"

for t in coverage errors replay page; do
  echo "== Kotlin: test $t"
  java --enable-native-access=ALL-UNNAMED -Dricemath.uncertain.lib="$lib" -Dricemath.repo="$PWD" \
    -cp "$cp" TestMainKt "$t"
done

echo "== Kotlin: example of the page"
awk '/^```kotlin$/ && !done {on=1; next} /^```$/ && on {on=0; done=1} on' kotlin/README.md > "$out/example/Room.kt"
awk '/^```text$/ && !done {on=1; next} /^```$/ && on {on=0; done=1} on' kotlin/README.md > "$out/example/expected.txt"
[ -s "$out/example/Room.kt" ] || fail "no Kotlin example on the page"
kotlinc -Werror -jvm-target 22 -cp "$out/java:$out/main" -d "$out/example" "$out/example/Room.kt"
java --enable-native-access=ALL-UNNAMED -Dricemath.uncertain.lib="$lib" \
  -cp "$out/java:$out/main:$out/example:$stdlib" RoomKt > "$out/example/actual.txt"
diff "$out/example/expected.txt" "$out/example/actual.txt" || fail "the output of the page example differs"
echo "Kotlin: gate steps passed"
