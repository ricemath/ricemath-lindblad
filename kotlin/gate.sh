#!/usr/bin/env bash
# Kotlin package gate: generator check, compile, tests, and the example of the page.
set -euo pipefail
cd "$(dirname "$0")/.."
command -v kotlinc >/dev/null 2>&1 || { echo "SKIPPED: Kotlin: kotlinc is not installed, nothing was tested"; exit 0; }
for tool in javac java python3 cargo; do
  command -v "$tool" >/dev/null 2>&1 || { echo "Kotlin: $tool is not installed" >&2; exit 1; }
done
KOTLINC_REAL=$(readlink -f "$(command -v kotlinc)")
STDLIB="$(dirname "$KOTLINC_REAL")/../lib/kotlin-stdlib.jar"
[ -f "$STDLIB" ] || { echo "Kotlin: kotlin-stdlib.jar is not in $(dirname "$KOTLINC_REAL")/../lib" >&2; exit 1; }

python3 -I tools/gen_kotlin.py --check
cargo build --release --offline --locked -p ricemath-lindblad-capi
LIB="$PWD/target/release/libricemath_lindblad_capi.so"
OUT=target/kotlin
mkdir -p "$OUT"
cargo run --offline --locked --quiet -p ricemath-lindblad-wasm --example fixture_results > "$OUT/fixture_results.tsv"

rm -rf "$OUT/java" "$OUT/classes" "$OUT/page"
mkdir -p "$OUT/java" "$OUT/classes" "$OUT/page"
javac --release 22 -d "$OUT/java" java/src/main/java/com/ricemath/lindblad/*.java
kotlinc -Werror -jvm-target 22 -java-parameters -cp "$OUT/java" \
  kotlin/src/main/kotlin/com/ricemath/lindblad/kotlin/*.kt kotlin/src/test/kotlin/*.kt -d "$OUT/classes"
CP="$OUT/classes:$OUT/java:$STDLIB"
run() { java --enable-native-access=ALL-UNNAMED -Xss16m -Dricemath.lindblad.lib="$LIB" -cp "$CP" "$@"; }
run TestMainKt coverage
run TestMainKt errors
run TestMainKt page
run TestMainKt replay "$OUT/fixture_results.tsv"

# The examples of the page: code block, then output block.
python3 -I - "$OUT/page" <<'PYEOF'
import re
import sys
from pathlib import Path

dest = Path(sys.argv[1])
text = Path("kotlin/README.md").read_text()
code = re.findall(r"```kotlin\n(.*?)```", text, re.DOTALL)
outs = re.findall(r"```text\n(.*?)```", text, re.DOTALL)
if len(code) != 2 or len(outs) != 2:
    sys.exit("kotlin/README.md must have two kotlin blocks and two text blocks")
for index, name in enumerate(("Example", "ErrorExample")):
    (dest / name).mkdir()
    (dest / name / f"{name}.kt").write_text(code[index])
    (dest / name / "expected.txt").write_text(outs[index])
PYEOF
for name in Example ErrorExample; do
  kotlinc -Werror -jvm-target 22 -cp "$OUT/classes:$STDLIB" "$OUT/page/$name/$name.kt" -d "$OUT/page/$name/out"
  java --enable-native-access=ALL-UNNAMED -Dricemath.lindblad.lib="$LIB" \
    -cp "$OUT/page/$name/out:$CP" "${name}Kt" > "$OUT/page/$name/actual.txt"
  diff "$OUT/page/$name/expected.txt" "$OUT/page/$name/actual.txt" || { echo "Kotlin: page example $name differs" >&2; exit 1; }
done
echo "Kotlin package: tests and page examples passed"
