#!/usr/bin/env bash
# Gate of the Swift package: generator check, build, tests, and the example of the page.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

command -v swift >/dev/null 2>&1 || { echo "SKIPPED: Swift: swift is not installed, nothing was tested"; exit 0; }

fail() { echo "SWIFT GATE FAILED: $*" >&2; exit 1; }

echo "== Swift: generated files"
python3 -I tools/gen_swift.py --check

echo "== Swift: C library"
nice -n 10 cargo build --release --offline --locked -j 2 -p ricemath-lindblad-capi
LIB_DIR="$PWD/target/release"
[ -f "$LIB_DIR/libricemath_lindblad_capi.so" ] || fail "no libricemath_lindblad_capi.so in target/release"

echo "== Swift: replay data"
mkdir -p target/swift
nice -n 10 cargo run --offline --locked -j 2 --quiet -p ricemath-lindblad-wasm --example fixture_results > target/swift/fixture_results.tsv
[ -s target/swift/fixture_results.tsv ] || fail "the replay data is empty"

LINK=(-Xlinker "-L$LIB_DIR" -Xlinker -rpath -Xlinker "$LIB_DIR")
WARN=(-Xswiftc -warnings-as-errors)

echo "== Swift: tests"
RICEMATH_REPLAY_DATA="$PWD/target/swift/fixture_results.tsv" \
  swift test --package-path swift --scratch-path "$PWD/target/swift" "${WARN[@]}" "${LINK[@]}" 2>&1 \
  | tee target/swift/test.log
executed=$(grep -E '^[[:space:]]*Executed [0-9]+ tests?' target/swift/test.log | tail -1 | sed -E 's/^[[:space:]]*Executed ([0-9]+) tests?.*/\1/')
[ -n "$executed" ] && [ "$executed" -gt 0 ] || fail "no XCTest test was executed"
grep -Eq 'Executed [0-9]+ tests?, with 0 failures' target/swift/test.log || fail "a test failed"
if grep -Eqi '(skipped|XCTSkip)' target/swift/test.log; then fail "a test was skipped"; fi
echo "Swift: $executed tests executed"

echo "== Swift: example of the page"
python3 -I tools/gen_swift.py --extract-example target/swift/example
cmp target/swift/example/example.swift swift/Sources/RiceMathLindbladExample/main.swift \
  || fail "the example of the page differs from the example program"
swift build --package-path swift --scratch-path "$PWD/target/swift" "${WARN[@]}" "${LINK[@]}" \
  --product RiceMathLindbladExample
target/swift/debug/RiceMathLindbladExample > target/swift/example/actual.txt
diff target/swift/example/expected.txt target/swift/example/actual.txt \
  || fail "the output of the example differs from the page"
echo "Swift: gate passed"
