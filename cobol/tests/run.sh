#!/usr/bin/env bash
# Builds and runs the COBOL tests, once against the static and once against the shared C library.
# Needs: cobc (GnuCOBOL 3 or later), the release build of capi/ in target/release, and
# target/cobol/core_results.jsonl (the gate writes it). Run from the repository root.
set -euo pipefail
root=$(cd "$(dirname "$0")/../.." && pwd)
cd "$root"
out=target/cobol
mkdir -p "$out"
python3 -I cobol/tools/gen_replay.py "$out/core_results.jsonl" "$out/cases.txt"
python3 -I cobol/tools/gen_ratio.py "$out/ratio_cases.txt"
for test in direct replay fits ratio; do
  # Static library: calls are linked into the program.
  cobc -x -free -static -I cobol/copybooks -o "$out/$test-static" "cobol/tests/$test.cob" \
    target/release/libricemath_uncertain_capi.a -ldl -lpthread -lm
  # Shared library: calls are resolved when the program runs.
  cobc -x -free -fstatic-call -I cobol/copybooks -o "$out/$test-shared" "cobol/tests/$test.cob" \
    -L target/release -lricemath_uncertain_capi
done
"$out/direct-static"
LD_LIBRARY_PATH=target/release "$out/direct-shared"
"$out/fits-static"
LD_LIBRARY_PATH=target/release "$out/fits-shared"
"$out/replay-static" "$out/cases.txt"
LD_LIBRARY_PATH=target/release "$out/replay-shared" "$out/cases.txt"
"$out/ratio-static" "$out/ratio_cases.txt"
LD_LIBRARY_PATH=target/release "$out/ratio-shared" "$out/ratio_cases.txt"
