#!/usr/bin/env bash
# Install the Python source package into a new virtual environment with no built C library,
# then run the replay test on it.
# Usage: tools/python/sdist_install_check.sh <folder with the .tar.gz> <results file>
set -euo pipefail

[ "$#" -eq 2 ] || { echo "usage: $0 <folder with the .tar.gz> <results file>" >&2; exit 2; }
root=$(cd "$(dirname "$0")/../.." && pwd)
sdist_dir=$(cd "$1" && pwd)
results=$(cd "$(dirname "$2")" && pwd)/$(basename "$2")
[ -f "$results" ] || { echo "missing results file: $results" >&2; exit 2; }
shopt -s nullglob
archives=("$sdist_dir"/*.tar.gz)
[ "${#archives[@]}" -eq 1 ] || { echo "want one .tar.gz in $sdist_dir, found ${#archives[@]}" >&2; exit 1; }

unset RICEMATH_UNCERTAIN_LIB PYTHONPATH
work=$(mktemp -d)
trap 'python3 -I -c "import shutil, sys; shutil.rmtree(sys.argv[1], ignore_errors=True)" "$work"' EXIT
python3 -m venv --system-site-packages "$work/venv"
py="$work/venv/bin/python"
[ -x "$py" ] || py="$work/venv/Scripts/python.exe"

if "$py" -c 'import maturin' 2>/dev/null; then
  "$py" -m pip install --no-deps --no-build-isolation "${archives[0]}"
else
  # maturin is only a program here: unpack, build the wheel offline, install it.
  mkdir "$work/unpacked"
  python3 -I -c 'import sys, tarfile; tarfile.open(sys.argv[1]).extractall(sys.argv[2], filter="data")' "${archives[0]}" "$work/unpacked"
  src=("$work/unpacked"/*/)
  (cd "${src[0]}" && maturin build --release --offline -i "$py" --out "$work/wheels")
  "$py" -m pip install --no-deps --no-index --find-links "$work/wheels" pyrmathuncertain
fi

mkdir "$work/run"
cd "$work/run"
"$py" - <<'PY'
import importlib.util
import pathlib
import sys

package = pathlib.Path(importlib.util.find_spec("pyrmathuncertain").origin).parent
if (package / "_lib").exists():
    sys.exit(f"_lib/ exists in the install: {package / '_lib'}")
from pyrmathuncertain import _native

module = importlib.util.find_spec("pyrmathuncertain._native_pyo3").origin
if pathlib.Path(_native.lib._name).resolve() != pathlib.Path(module).resolve():
    sys.exit(f"the ctypes layer loaded {_native.lib._name}, not the module file {module}")
print("ctypes layer loaded the module file", module)
PY
RICEMATH_UNCERTAIN_CORE="$results" PYTHONDONTWRITEBYTECODE=1 \
  "$py" -m pytest -q -p no:cacheprovider "$root/python/tests/test_replay.py"
