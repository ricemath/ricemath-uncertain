#!/usr/bin/env bash
# Visual Basic: tests and example over the C# assembly RiceMath.Uncertain.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."
command -v dotnet >/dev/null 2>&1 || { echo "SKIPPED: Visual Basic: dotnet is not installed, nothing was tested"; exit 0; }

cargo build --release --offline --locked -p ricemath-uncertain-capi
lib="$PWD/target/release/libricemath_uncertain_capi.so"
[ -f "$lib" ] || { echo "vb/gate.sh: ERROR: $lib was not built" >&2; exit 1; }

# The tests read the committed replay data, like the C# tests. Nothing is left over from an earlier step.
rm -rf target/vb/nosrc
mkdir -p target/vb/nosrc
for project in vb/example/Example.vbproj vb/tests/RiceMath.Uncertain.Vb.Tests.vbproj; do
  dotnet restore "$project" -p:RestoreSources="$PWD/target/vb/nosrc"
  dotnet build "$project" --no-restore -c Release -warnaserror
done

export RICEMATH_UNCERTAIN_LIB="$lib" RICEMATH_REPO="$PWD"
dotnet target/vb/bin/RiceMath.Uncertain.Vb.Tests/Release/net10.0/RiceMath.Uncertain.Vb.Tests.dll

# The example of the page runs and prints the output of the page.
python3 -I - vb/README.md target/vb <<'PY'
import re, sys
text = open(sys.argv[1], encoding="utf-8").read()
code = re.search(r"```vb\n(.*?)```", text, re.S)
out = re.search(r"The program prints:\s*```text\n(.*?)```", text, re.S)
if not code or not out:
    raise SystemExit("vb/gate.sh: ERROR: the page has no example or no output")
open(sys.argv[2] + "/page_example.vb", "w", encoding="utf-8").write(code.group(1))
open(sys.argv[2] + "/page_output.txt", "w", encoding="utf-8").write(out.group(1))
PY
cmp -s target/vb/page_example.vb vb/example/Program.vb || { echo "vb/gate.sh: ERROR: the example of the page differs from vb/example/Program.vb" >&2; exit 1; }
dotnet target/vb/bin/RiceMath.Uncertain.Vb.Example/Release/net10.0/RiceMath.Uncertain.Vb.Example.dll > target/vb/example_output.txt
cmp target/vb/example_output.txt target/vb/page_output.txt || { echo "vb/gate.sh: ERROR: the output of the example differs from the page" >&2; exit 1; }
echo "Visual Basic: tests and example passed"
