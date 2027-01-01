#!/usr/bin/env bash
# Fetch what the offline gate needs from the repository. The tools come from the shared gate image.
set -euo pipefail
cd "$(dirname "$0")/../.."
for lock in $(git ls-files '*Cargo.lock'); do
  folder=$(dirname "$lock")
  cargo fetch --locked --manifest-path "$folder/Cargo.toml"
done
# The random reference check needs mpmath 1.3.0 from the shared gate image; it never skips.
python3 -c 'import mpmath; assert mpmath.__version__ == "1.3.0"' || { echo "MISSING TOOL: mpmath (version 1.3.0)"; exit 1; }
