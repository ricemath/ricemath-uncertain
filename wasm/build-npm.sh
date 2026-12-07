#!/usr/bin/env bash
# Build the npm package folder wasm/js/: the release wasm32-unknown-unknown module and the
# licence files of the repository root. The copied files are git-ignored; never commit them.
# Extra arguments go to cargo build (for example --offline).
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
cargo build --release --target wasm32-unknown-unknown --manifest-path wasm/Cargo.toml "$@"
target_dir="${CARGO_TARGET_DIR:-$root/target}"
cp "$target_dir/wasm32-unknown-unknown/release/ricemath_uncertain_wasm.wasm" wasm/js/ricemath_uncertain_wasm.wasm
for file in LICENSE-MIT LICENSE-APACHE NOTICE; do
  cp "$file" "wasm/js/$file"
done
printf 'build-npm: wasm/js/ is ready for npm pack\n'
