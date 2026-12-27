#!/usr/bin/env bash
# Copy the licence texts from the repository root into python/, so that maturin finds
# the files named in python/pyproject.toml (license-files). Stops when one is missing.
set -euo pipefail

repo_root=$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)
for name in LICENSE-MIT LICENSE-APACHE NOTICE; do
  if [ ! -f "$repo_root/$name" ]; then
    echo "stage_licences: missing $repo_root/$name" >&2
    exit 1
  fi
  cp "$repo_root/$name" "$repo_root/python/$name"
done
