#!/usr/bin/env bash
# Install the Python source package into a new virtual environment with no built C library, then
# replay the fixtures on it. Usage: sdist_install_check.sh <folder with the .tar.gz> <results file>
set -euo pipefail
[ "$#" -eq 2 ] || { echo "usage: $0 <folder with the .tar.gz> <results file>" >&2; exit 2; }
root=$(cd "$(dirname "$0")/../.." && pwd)
dist=$(cd "$1" && pwd)
results=$(cd "$(dirname "$2")" && pwd)/$(basename "$2")
[ -f "$results" ] || { echo "sdist check: no results file $results" >&2; exit 1; }
shopt -s nullglob
archives=("$dist"/*.tar.gz)
shopt -u nullglob
[ "${#archives[@]}" -eq 1 ] || { echo "sdist check: expected one .tar.gz in $dist" >&2; exit 1; }
archive=${archives[0]}
unset RICEMATH_LINDBLAD_LIB PYTHONPATH
work=$(mktemp -d)
trap 'python3 -I -c "import shutil, sys; shutil.rmtree(sys.argv[1], ignore_errors=True)" "$work"' EXIT
python3 -m venv --system-site-packages "$work/venv"
vpy="$work/venv/bin/python"
[ -x "$vpy" ] || vpy="$work/venv/Scripts/python.exe"
offline=(--offline)
[ "${CARGO_NET_OFFLINE:-}" = "false" ] && offline=()
if "$vpy" -c 'import maturin' 2>/dev/null; then
  "$vpy" -m pip install --quiet --no-deps --no-build-isolation "$archive"
else
  mkdir "$work/unpacked"
  python3 -I -c 'import sys, tarfile; tarfile.open(sys.argv[1]).extractall(sys.argv[2], filter="data")' "$archive" "$work/unpacked"
  src=$(find "$work/unpacked" -mindepth 1 -maxdepth 1 -type d | head -n 1)
  (cd "$src" && maturin build --quiet --release "${offline[@]}" --out "$work/wheels")
  "$vpy" -m pip install --quiet --no-deps --no-index --find-links "$work/wheels" pyrmathlindblad
fi
cd "$work"
"$vpy" -I - <<'PY'
import importlib.util
import sys
from pathlib import Path

spec = importlib.util.find_spec("pyrmathlindblad")
folder = Path(spec.origin).parent
if (folder / "_lib").exists():
    sys.exit("sdist check: _lib/ exists in the install: " + str(folder / "_lib"))
from pyrmathlindblad import _native

module = importlib.util.find_spec("pyrmathlindblad._native_pyo3").origin
loaded = Path(_native.LIB._name).resolve()
if loaded != Path(module).resolve():
    sys.exit("sdist check: the ctypes layer loaded " + str(loaded) + ", not the module file " + module)
print("sdist check: ctypes layer loaded the module file " + module)
PY
RICEMATH_LINDBLAD_RESULTS="$results" RICEMATH_LINDBLAD_WHEEL="$archive" \
  "$vpy" -m pytest -q -p no:cacheprovider "$root/python/tests/test_replay.py"
echo "sdist check: ok"
