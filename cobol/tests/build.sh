#!/usr/bin/env bash
# Build one COBOL program of cobol/ against the C library.
# Usage: cobol/tests/build.sh <source.cob> <output-dir>. The library comes from target/release.
set -euo pipefail
cd "$(dirname "$0")/../.."
src=$1
out=$2
mkdir -p "$out"
name=$(basename "$src" .cob)
cobc -x -free -fstatic-call -Wno-others -I cobol/copybooks "$src" \
  -L target/release -lricemath_lindblad_capi -o "$out/$name" 2>&1 | grep -v 'FORTIFY_SOURCE\|previous definition' || true
test -x "$out/$name"
