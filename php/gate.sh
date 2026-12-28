#!/usr/bin/env bash
# Check the PHP package. A missing php binary is the only SKIPPED path.
set -euo pipefail
cd "$(dirname "$0")/.."

command -v php >/dev/null 2>&1 || { echo "SKIPPED: PHP: php is not installed, nothing was tested"; exit 0; }

php -r 'exit(PHP_VERSION_ID >= 80200 ? 0 : 1);' || { echo "error: PHP is older than 8.2"; exit 1; }
php -r 'exit(extension_loaded("ffi") ? 0 : 1);' || { echo "error: extension ffi is not loaded"; exit 1; }

python3 -I tools/gen_php.py --check

nice -n 10 cargo build --release --offline --locked -j 2 -p ricemath-lindblad-capi
mkdir -p target/php
nice -n 10 cargo run --offline --locked -j 2 --quiet -p ricemath-lindblad-wasm --example fixture_results > target/php/fixture_results.tsv

while IFS= read -r -d '' file; do
  php -l "$file" >/dev/null
done < <(find php -name '*.php' -print0)

export RICEMATH_LINDBLAD_LIB="$PWD/target/release/libricemath_lindblad_capi.so"
for test in php/tests/coverage.php php/tests/replay.php php/tests/errors.php php/tests/loader.php php/tests/page.php; do
  if [ "$test" = php/tests/replay.php ]; then
    php -d ffi.enable=1 -d error_reporting=E_ALL "$test" target/php/fixture_results.tsv
  else
    php -d ffi.enable=1 -d error_reporting=E_ALL "$test"
  fi
done

python3 -I - <<'PY'
import re
import subprocess
import sys
from pathlib import Path

text = Path("php/README.md").read_text()
section = text.split("## Example", 1)[1].split("\n## ", 1)[0]
php = re.search(r"```php\n(.*?)```", section, re.S)
want = re.search(r"```text\n(.*?)```", section, re.S)
if php is None or want is None:
    sys.exit("the example section has no program and output")
dest = Path("target/php/example.php")
dest.write_text(php.group(1))
env = dict(**{k: v for k, v in __import__("os").environ.items()})
proc = subprocess.run(
    ["php", "-d", "ffi.enable=1", "-d", "error_reporting=E_ALL", str(dest)],
    check=False,
    capture_output=True,
    text=True,
    env=env,
)
if proc.returncode != 0 or proc.stderr:
    sys.stderr.write(proc.stderr)
    sys.exit("the page example failed")
if proc.stdout != want.group(1):
    sys.stderr.write("got:\n" + proc.stdout + "want:\n" + want.group(1))
    sys.exit("the page example output differs")
print("PHP example: output matches the page")
PY
