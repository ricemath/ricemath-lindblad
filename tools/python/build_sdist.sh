#!/usr/bin/env bash
# Build the Python source package without duplicate root licence files.
set -euo pipefail
[ "$#" -eq 1 ] || { echo "usage: $0 OUT_FOLDER" >&2; exit 2; }
root=$(cd "$(dirname "$0")/../.." && pwd)
out=$1
case "$out" in
  /*) ;;
  *) out="$root/$out" ;;
esac
mkdir -p "$out"
tmp=$(mktemp -d)
restore() {
  local name
  for name in LICENSE-MIT LICENSE-APACHE NOTICE; do
    if [ -f "$tmp/$name" ]; then
      mv "$tmp/$name" "$root/python/$name"
    fi
  done
  rmdir "$tmp"
}
trap restore EXIT
for name in LICENSE-MIT LICENSE-APACHE NOTICE; do
  if [ -f "$root/python/$name" ]; then
    mv "$root/python/$name" "$tmp/$name"
  fi
done
cd "$root/python"
${MATURIN:-maturin} sdist --out "$out"
