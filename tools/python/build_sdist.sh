#!/usr/bin/env bash
set -euo pipefail

if [ "$#" -ne 1 ]; then
  echo "usage: tools/python/build_sdist.sh OUT_FOLDER" >&2
  exit 2
fi

repo_root=$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)
out_folder=$1
mkdir -p "$out_folder"
out_folder=$(cd "$out_folder" && pwd)
python_dir="$repo_root/python"
licences=(LICENSE-MIT LICENSE-APACHE NOTICE)
moved=()

restore_licences() {
  local name
  for name in "${moved[@]}"; do
    if [ -f "$python_dir/$name.build_sdist_saved" ]; then
      mv "$python_dir/$name.build_sdist_saved" "$python_dir/$name"
    fi
  done
}
trap restore_licences EXIT

for name in "${licences[@]}"; do
  if [ -f "$python_dir/$name" ]; then
    mv "$python_dir/$name" "$python_dir/$name.build_sdist_saved"
    moved+=("$name")
  fi
done

cd "$python_dir"
"${MATURIN:-maturin}" sdist --out "$out_folder"
