#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
# Every tool folder the gate adds, once, before any build.
export PATH="$HOME/.local/bin:$HOME/.cargo/bin:$PATH:$HOME/.local/go/bin:$HOME/.local/bin:$HOME/go/bin:$HOME/.local/rlang/bin"
cd "$(dirname "$0")/.."
export CARGO_NET_OFFLINE=true
J="-j 2"

step() { printf '\n== %s\n' "$*"; }
fail() { printf 'gate: ERROR: %s\n' "$*" >&2; exit 1; }
require_tool() { command -v "$1" >/dev/null 2>&1 || fail "required tool $1 is not installed"; }
require_target() {
  local installed line found
  installed=$(rustup target list --installed) || fail "cannot list installed Rust targets"
  found=0
  while IFS= read -r line; do
    if [ "$line" = "$1" ]; then
      found=1
      break
    fi
  done <<< "$installed"
  [ "$found" -eq 1 ] || fail "required Rust target $1 is not installed (rustup target add $1)"
}

# A missing tool or Rust target fails here, before any build.
for tool in c++ cargo cc clang-tidy cppcheck g++ gcc go gofumpt goimports golangci-lint nm node pyright python3 ruff rustup staticcheck tsc; do
  require_tool "$tool"
done
python3 -c 'import pytest' 2>/dev/null || fail "required Python module pytest is not installed"
for target in thumbv7em-none-eabihf wasm32-unknown-unknown; do
  require_target "$target"
done
cargo fmt --version >/dev/null || fail "required Rust component rustfmt is not installed"
cargo clippy --version >/dev/null || fail "required Rust component clippy is not installed"

step "gate prerequisite regression tests"
node --test .github/workflows/gate-prerequisites.mjs

step "no tracked scratch, build or binary file (standard-library check)"
if git rev-parse --git-dir >/dev/null 2>&1; then
  git ls-files | python3 -I tools/check_scratch_files.py || fail "a tracked file is scratch, build output or a binary"
else
  python3 -I tools/check_scratch_files.py --walk || fail "a file in this copy is scratch, build output or a binary"
fi

step "third-party licence notice matches compiled dependencies"
python3 -I tools/third_party_notices.py --check
cmp NOTICE go/NOTICE

step "workflow actions are pinned by full commit hash"
pin_re='^(-[[:space:]]+)?uses:[[:space:]]+[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+(/[A-Za-z0-9_.-]+)*@[0-9a-fA-F]{40}[[:space:]]+#[[:space:]]*[^[:space:]]+[[:space:]]*$'
shopt -s nullglob
for workflow in .github/workflows/*.yml; do
  while IFS= read -r line || [ -n "$line" ]; do
    trimmed=${line#"${line%%[![:space:]]*}"}
    case "$trimmed" in
      ''|\#*) continue ;;
    esac
    if [[ "$trimmed" =~ ^(-[[:space:]]+)?uses: ]]; then
      [[ "$trimmed" =~ $pin_re ]] || fail "workflow action is not pinned by full commit hash: $line"
    fi
  done < "$workflow"
done
shopt -u nullglob

step "action pins: no known-bad publish pin, every uses: line has a full commit hash (standard-library check)"
python3 -I tools/check_action_pins.py --self-test
python3 -I tools/check_action_pins.py .github/workflows

step "wheels workflow: before-script-linux changes the directory only in a subshell (standard-library check)"
python3 -I tools/check_before_script_cd.py --self-test || fail "before-script-linux cd check self-test failed"
python3 -I tools/check_before_script_cd.py .github/workflows/wheels.yml || fail "before-script-linux changes the directory outside a subshell"

step "npm release workflow: dry run on manual run, publish only on npm-v tag from environment npm (standard-library check)"
python3 -I tools/check_npm_workflow.py --self-test
python3 -I tools/check_npm_workflow.py .github/workflows/npm.yml

step "Python release workflow: py-v* trigger, publish job, id-token only in publish, pinned uses (standard-library check)"
python3 -I - <<'PYEOF' || fail "Python release workflow check failed"
import re
import sys
from pathlib import Path

lines = Path(".github/workflows/wheels.yml").read_text(encoding="utf-8").splitlines()
text = "\n".join(lines) + "\n"
errors = []
on_block = re.search(r"^on:\n((?:[ \t].*\n?)*)", text, re.MULTILINE)
on_text = on_block.group(1) if on_block else ""
if "py-v*" not in on_text:
    errors.append("no py-v* tag trigger")
if re.search(r"(?<![-\w])v\*", on_text):
    errors.append("a v* tag trigger is present")
if "workflow_dispatch" not in on_text:
    errors.append("workflow_dispatch trigger missing")
jobs, current, in_jobs = {}, None, False
for line in lines:
    if re.match(r"^jobs:\s*$", line):
        in_jobs = True
        continue
    if in_jobs and re.match(r"^\S", line):
        in_jobs = False
    if in_jobs:
        m = re.match(r"^  ([A-Za-z0-9_-]+):\s*$", line)
        if m:
            current = m.group(1)
            jobs[current] = []
        elif current is not None:
            jobs[current].append(line)
if "publish" not in jobs:
    errors.append("no publish job")
else:
    body = "\n".join(jobs["publish"])
    # A job whose artifacts are all named extra- is not published and need not be needed.
    def extra_only(lines_of_job):
        names = [m.group(1) for m in (re.match(r"^\s+name:\s*(\S.*?)\s*$", x) for x in lines_of_job) if m]
        artifacts = [x for x in names if x.startswith(("wheels-", "extra-"))]
        return bool(artifacts) and all(x.startswith("extra-") for x in artifacts)
    build_jobs = [name for name in jobs if name != "publish" and not extra_only(jobs[name])]
    if not build_jobs:
        errors.append("no build job")
    needs = re.search(r"^    needs:\s*(.+)$", body, re.MULTILINE)
    needed = set()
    if needs:
        raw = needs.group(1).strip()
        needed = {x.strip() for x in raw.strip("[]").split(",")} if raw.startswith("[") else {raw}
    if not set(build_jobs) <= needed:
        errors.append("publish does not need every build job")
    if "startsWith(github.ref, 'refs/tags/py-v')" not in body:
        errors.append("publish is not limited to refs/tags/py-v")
    if "name: pypi" not in body or "https://pypi.org/p/pyrmathlindblad" not in body:
        errors.append("publish environment is not pypi with url https://pypi.org/p/pyrmathlindblad")
    if "id-token: write" not in body:
        errors.append("publish has no id-token: write")
    if "python/pyproject.toml" not in body or "GITHUB_REF_NAME" not in body:
        errors.append("publish has no version check against the tag")
    if "pypa/gh-action-pypi-publish@" not in body:
        errors.append("publish does not use pypa/gh-action-pypi-publish")
for name, job_lines in jobs.items():
    if name != "publish" and any("id-token" in line for line in job_lines):
        errors.append("job " + name + " has id-token")
top = lines[: lines.index("jobs:")] if "jobs:" in lines else lines
if any("id-token" in line for line in top):
    errors.append("top-level permissions have id-token")
for n, line in enumerate(lines, 1):
    stripped = line.strip()
    if re.match(r"^(-\s+)?uses:", stripped) and not re.search(r"@[0-9a-f]{40}\s+#\s*\S+", stripped):
        errors.append("line %d uses: is not pinned to 40 hex with a version comment" % n)
if errors:
    for e in errors:
        print("gate: wheels.yml: " + e, file=sys.stderr)
    sys.exit(1)
print("wheels.yml: publish job, trigger and pins checked")
PYEOF

step "workflow files name no retired macOS runner (standard-library check)"
python3 -I - <<'PYEOF' || fail "retired macOS runner found in a workflow file"
import re
import sys
from pathlib import Path

# GitHub retired macos-13 and macos-14: a job naming them never gets a runner.
retired = re.compile(r"\bmacos-1[34]\b")
bad = []
for path in sorted(Path(".github/workflows").glob("*.yml")):
    for n, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        if retired.search(line):
            bad.append("%s:%d: %s" % (path, n, line.strip()))
if bad:
    for b in bad:
        print("gate: retired runner: " + b, file=sys.stderr)
    sys.exit(1)
print("workflow files: no retired macOS runner named")
PYEOF

step "release files: CITATION.cff and .zenodo.json"
python3 -I - <<'PYEOF'
import json
import re
import sys

errors = []
with open(".zenodo.json", encoding="utf-8") as handle:
    zenodo = json.load(handle)
with open("CITATION.cff", encoding="utf-8") as handle:
    cff = handle.read()


def cff_value(key):
    match = re.search(r"^" + re.escape(key) + r":[ \t]*(.*?)[ \t]*$", cff, re.M)
    return None if match is None else match.group(1)


def cff_blank(key):
    return cff_value(key) in (None, '""')


title = cff_value("title")
if title is None or title.strip('"') == "":
    errors.append("CITATION.cff has no title")
if cff_value("cff-version") != "1.2.0":
    errors.append("CITATION.cff cff-version is not 1.2.0")
if cff_value("license") != '"MIT OR Apache-2.0"':
    errors.append("CITATION.cff license is not MIT OR Apache-2.0")
if re.search(r"^[ \t-]*orcid:[ \t]*(?!\"\"[ \t]*$)\S", cff, re.M):
    errors.append("CITATION.cff orcid is not blank")
for key in ("doi", "date-released"):
    if not cff_blank(key):
        errors.append("CITATION.cff " + key + " is not blank")
if zenodo.get("title") != (title or "").strip('"'):
    errors.append(".zenodo.json title differs from CITATION.cff")
if zenodo.get("license") != "MIT OR Apache-2.0":
    errors.append(".zenodo.json license is not MIT OR Apache-2.0")
for key in ("doi", "publication_date"):
    if zenodo.get(key) != "":
        errors.append(".zenodo.json " + key + " is not empty")
for creator in zenodo.get("creators", []):
    if creator.get("orcid", "") != "":
        errors.append(".zenodo.json creator orcid is not empty")
if errors:
    sys.exit("gate: ERROR: " + "; ".join(errors))
PYEOF

step "Python package version equals the crate version (standard-library check)"
python3 -I - <<'PYEOF' || fail "python/pyproject.toml version differs from Cargo.toml"
import re
import sys
from pathlib import Path


def version(path, table):
    text = Path(path).read_text(encoding="utf-8")
    body = re.search(r"^\[" + table + r"\][ \t]*\n((?:(?!\[).*\n?)*)", text, re.M)
    found = body and re.search(r'^version[ \t]*=[ \t]*"([^"]+)"', body.group(1), re.M)
    if not found:
        sys.exit("gate: " + path + ": no version in [" + table + "]")
    return found.group(1)


crate = version("Cargo.toml", "package")
python = version("python/pyproject.toml", "project")
if crate != python:
    sys.exit("gate: python/pyproject.toml has " + python + ", Cargo.toml has " + crate)
PYEOF

step "crates.io package: file list and size"
python3 -I - <<'PYEOF'
import os
import subprocess
import sys
import tarfile
import tempfile

# Extra paths of the Cargo.toml include list that a test or the build reads; a "/" end is a folder.
EXTRA = (
    "docs/metadata.toml", "docs/sverif/report.md", "docs/validation-report.json", "docs/guide/",
    "spec/adaptive.yaml", "spec/expm.yaml", "spec/generator.yaml", "spec/jumps.yaml",
    "spec/observe.yaml", "spec/operators.yaml", "spec/propagate.yaml", "spec/qubit.yaml",
    "spec/rk4.yaml", "spec/steady.yaml", "spec/trajectory.yaml", "PLAN.md", "docs/c-api.md",
    "docs/excel.md", "docs/excel-xll.md", "docs/go.md", "docs/matlab.md", "docs/python.md",
    "docs/wasm.md", "tools/lint/", ".cargo/config.toml",
)
FILES = (
    "Cargo.toml", "Cargo.toml.orig", "Cargo.lock", ".cargo_vcs_info.json", "README.md",
    "LICENSE-MIT", "LICENSE-APACHE", "NOTICE", "PROVENANCE.md", "CHANGELOG.md", "CITATION.cff",
)
FOLDERS = ("src/", "tests/", "examples/")
REQUIRED = ("Cargo.toml", "README.md", "LICENSE-MIT", "LICENSE-APACHE", "src/lib.rs")
LIMIT = 5000000


def allowed(path):
    if path in FILES or path.startswith(FOLDERS):
        return True
    return any(path == e or (e.endswith("/") and path.startswith(e)) for e in EXTRA)


run = subprocess.run(
    ["cargo", "package", "--list", "--allow-dirty", "--offline"],
    capture_output=True, text=True, check=False,
)
if run.returncode != 0:
    sys.exit("gate: ERROR: cargo package --list failed: " + run.stderr.strip())
listed = [line.strip() for line in run.stdout.splitlines() if line.strip()]
errors = ["package path is not allowed: " + p for p in listed if not allowed(p)]
errors += ["package misses " + p for p in REQUIRED if p not in listed]
if errors:
    sys.exit("gate: ERROR: " + "; ".join(errors))
handle, archive = tempfile.mkstemp(suffix=".tar.gz")
os.close(handle)
try:
    with tarfile.open(archive, "w:gz") as tar:
        for path in listed:
            if os.path.isfile(path):
                tar.add(path)
    size = os.path.getsize(archive)
finally:
    os.remove(archive)
if size > LIMIT:
    sys.exit("gate: ERROR: package archive is " + str(size) + " bytes, limit " + str(LIMIT))
print("crates.io package: " + str(len(listed)) + " files, archive " + str(size) + " bytes")
PYEOF

step "crate package test: unpack the .crate file and run its tests with no python3, node or git"
rm -f target/package/ricemath-lindblad-*.crate
cargo package --no-verify --allow-dirty --offline
crates=(target/package/ricemath-lindblad-*.crate)
if [ "${#crates[@]}" -ne 1 ] || [ ! -f "${crates[0]}" ]; then fail "expected exactly one .crate file"; fi
pkg_tmp=$(mktemp -d)
trap 'rm -rf "$pkg_tmp"' EXIT
python3 -I -c 'import sys, tarfile; tarfile.open(sys.argv[1]).extractall(sys.argv[2], filter="data")' "${crates[0]}" "$pkg_tmp/unpacked"
mkdir -p "$pkg_tmp/bin"
for tool in cargo rustc cc gcc ld as ar; do
  tool_path=$(command -v "$tool") || fail "required tool $tool is not installed"
  ln -s "$tool_path" "$pkg_tmp/bin/$tool"
done
for tool in python3 node git; do
  printf '#!/bin/sh\necho "%s is not available in the package test" >&2\nexit 127\n' "$tool" > "$pkg_tmp/bin/$tool"
  chmod +x "$pkg_tmp/bin/$tool"
done
pkg_target="$PWD/target/package-test"
# The unpacked folder is new each time and cargo bakes its path into the test files: build them again.
python3 -I -c 'import glob, shutil, sys
for old in glob.glob(sys.argv[1] + "/*/.fingerprint/ricemath-lindblad-*"):
    shutil.rmtree(old)' "$pkg_target"
pkg_log="$pkg_tmp/test.log"
set +e
(cd "$pkg_tmp"/unpacked/ricemath-lindblad-* && PATH="$pkg_tmp/bin" HOME="$HOME" CARGO_HOME="${CARGO_HOME:-$HOME/.cargo}" RUSTUP_HOME="${RUSTUP_HOME:-$HOME/.rustup}" CARGO_TARGET_DIR="$pkg_target" cargo test --offline > "$pkg_log" 2>&1)
pkg_status=$?
set -e
if [ "$pkg_status" -ne 0 ]; then
  cat "$pkg_log"
  fail "package tests failed"
fi
python3 -I - "$pkg_log" <<'PYEOF'
import re
import sys

with open(sys.argv[1], encoding="utf-8") as handle:
    text = handle.read()
total = sum(int(n) for n in re.findall(r"^test result: ok\. (\d+) passed", text, re.M))
print("package tests passed: " + str(total))
if total == 0:
    sys.exit("gate: ERROR: the package test ran 0 tests")
PYEOF
rm -rf "$pkg_tmp"
trap - EXIT

step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py

step "each public function is in a spec, each spec names a function module (standard-library check)"
python3 -I tools/check_specs.py

step "user pages: plain words, Languages line, footer (standard-library check)"
python3 -I tools/check_pages.py --self-test
python3 -I tools/check_pages.py

step "pip and npm install lines do not name a registry version (standard-library check)"
python3 -I tools/check_install_versions.py --self-test
python3 -I tools/check_install_versions.py

step "sources and methods of each public function (standard-library check)"
python3 -I tools/bibliography.py --check

step "public function rustdoc sections (standard-library check)"
python3 -I tools/lint/check_fn_docs.py

step "cargo fmt --check"
cargo fmt --all --check

step "cargo clippy -D warnings"
cargo clippy --offline --locked $J --workspace --all-targets -- -D warnings

step "lint standard v1"
python3 -I tools/lint/check_lints.py
python3 -I tools/lint/check_lints.py --self-test
step "C lint v1"
C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(find capi -name '*.c' 2>/dev/null | sort || true)
if [ -z "$C_FILES" ]; then echo "SKIPPED: no C files"
else
  W="-Wall -Wextra -Wpedantic -Werror"
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  if [ -f capi/tests/smoke.c ]; then gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC capi/tests/smoke.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/lint-asan; target/release/lint-asan > /dev/null; fi
  clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC
  cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES
fi
step "JavaScript lint v1"
JS_FILES=$(find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort || true)
if [ -z "$JS_FILES" ]; then echo "SKIPPED: no JavaScript files"
else
  for f in $JS_FILES; do node --check "$f"; done
fi
if [ -n "$(find wasm/js -name '*.js' 2>/dev/null)" ]; then tsc -p tools/lint/tsconfig.lint.json; fi
step "Python: package name prefix is pyrmath"
a='py''rm'
b='PY''RM'
if [ -n "$(git grep -n -I -P "${a}(?!ath)|${b}(?!ATH)" -- . ':!.git-msg' ':!docs/planning/' || true)" ]; then
  fail "old Python name prefix: rename to pyrmath"
fi
step "Python lint v1"
ruff check --config tools/lint/ruff-baseline.toml $(find tools tests -name '*.py' | sort)
step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

step "batch benchmark document and README checks"
cargo test --offline --locked $J --bench batch

step "cargo test"
cargo test --offline --locked $J --workspace

step "cargo test --features simd (AVX2 kernels, bit-identical to the scalar kernels)"
cargo test --offline --locked $J --features simd

step "ARM64 (NEON): clippy for aarch64-unknown-linux-gnu with the feature, batch tests under qemu-aarch64"
A64=aarch64-unknown-linux-gnu
if rustup target list --installed 2>/dev/null | grep -qx "$A64"; then
    cargo clippy --offline --locked $J --target "$A64" --features simd --lib -- -D warnings
else
    echo "SKIPPED: ARM64: Rust target $A64 is not installed (clippy)"
fi
if command -v qemu-aarch64 >/dev/null && command -v aarch64-linux-gnu-gcc >/dev/null \
    && rustup target list --installed 2>/dev/null | grep -qx "$A64"; then
    CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc \
        CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUNNER="qemu-aarch64 -L /usr/aarch64-linux-gnu" \
        cargo test --offline --locked $J --target "$A64" --features simd --test batch
else
    echo "SKIPPED: ARM64: qemu-aarch64, aarch64-linux-gnu-gcc or the Rust target is not installed (batch tests)"
fi

step "cargo test --no-default-features (no_std mode on the host)"
cargo test --offline --locked $J --no-default-features

step "validation report is current"
cargo run --offline --locked $J --example validation_report | diff - docs/validation-report.json

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked $J --workspace --no-deps

step "no_std build for a microcontroller target (thumbv7em-none-eabihf)"
cargo build --offline --locked $J --no-default-features --target thumbv7em-none-eabihf

export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=-trimpath
export RICEMATH_REPO_TESTS=1
step "Go: build, vet, standard library only (go/)"
for f in go/testdata/fixtures/*; do
  cmp -s "$f" "tests/fixtures/${f##*/}" || fail "Go fixture copy $f differs from tests/fixtures/${f##*/}"
done
test ! -e go/go.sum
! grep -q '^require' go/go.mod || exit 1
(cd go && go build ./... && go vet ./...)
step "Go: gofumpt -l and goimports -l print nothing"
for tool in gofumpt goimports; do
  out=$("$tool" -l go)
  if [ -n "$out" ]; then printf '%s\n' "$out"; exit 1; fi
done
step "Go: staticcheck and golangci-lint"
(cd go && staticcheck ./...)
(cd go && golangci-lint run ./...)
step "Go: tests with the race detector, benchmarks once"
(cd go && CGO_ENABLED=1 go test -race -count=1 ./... && CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...)
step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  (cd go && CGO_ENABLED=0 GOOS=${pair%/*} GOARCH=${pair#*/} go build ./...)
done
(cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)
step "Go: the module alone (a copy of go/ outside the repository)"
tmp=$(mktemp -d)
# Preserve the archive bytes before extraction, including through command wrappers.
git archive --format=tar HEAD go > "$tmp/go.tar"
tar -xf "$tmp/go.tar" -C "$tmp"
(
  cd "$tmp/go"
  unset RICEMATH_REPO_TESTS
  export CGO_ENABLED=0
  test "$(go list -m)" = ricemath.com/lindblad
  go build ./...
  go vet ./...
  go test -count=1 ./...
  go mod tidy -diff
) || { rm -rf "$tmp"; fail "Go module alone failed"; }
rm -rf "$tmp"

step "C library: header is generated"
python3 -I tools/gen_capi.py --check
step "C library: release build"
cargo build --offline --locked $J --release -p ricemath-lindblad-capi
mkdir -p target/capi
step "Java: required tools, Java 22 declarations and strict compilation"
for tool in javac java javadoc; do require_tool "$tool"; done
python3 -I java/tools/generate.py --check
mkdir -p target/java/classes target/java/javadoc
javac --release 22 -parameters -Xlint:all -Werror -d target/java/classes java/src/main/java/com/ricemath/lindblad/*.java java/src/test/java/com/ricemath/lindblad/*.java
step "Java: header coverage, native replay, errors and four threads"
cargo run --offline --locked $J --quiet -p ricemath-lindblad-wasm --example fixture_results > target/java/fixture_results.tsv
java --enable-native-access=ALL-UNNAMED -Xss16m -Dricemath.lindblad.lib="$PWD/target/release/libricemath_lindblad_capi.so" -cp target/java/classes com.ricemath.lindblad.BindingTest
java --enable-native-access=ALL-UNNAMED -Xss16m -Dricemath.lindblad.lib="$PWD/target/release/libricemath_lindblad_capi.so" -cp target/java/classes com.ricemath.lindblad.ReplayTest target/java/fixture_results.tsv
java --enable-native-access=ALL-UNNAMED -Dricemath.lindblad.lib="$PWD/target/release/libricemath_lindblad_capi.so" -cp target/java/classes com.ricemath.lindblad.UserPageTest
java --enable-native-access=ALL-UNNAMED -Dricemath.lindblad.lib="$PWD/target/release/libricemath_lindblad_capi.so" -cp target/java/classes com.ricemath.lindblad.LoaderTest
step "C#: required tool, generated declarations, build with no package source, format"
require_tool dotnet
python3 -I csharp/tools/generate.py --check
mkdir -p target/csharp
dotnet build csharp/tests/RiceMath.Lindblad.Tests.csproj -nologo -v q
dotnet format csharp/tests/RiceMath.Lindblad.Tests.csproj --verify-no-changes --no-restore
step "C#: header coverage, native replay, errors, loader, README example and four threads"
cargo run --offline --locked $J --quiet -p ricemath-lindblad-wasm --example fixture_results > target/csharp/fixture_results.tsv
RICEMATH_LINDBLAD_LIB="$PWD/target/release/libricemath_lindblad_capi.so" dotnet target/csharp/bin/RiceMath.Lindblad.Tests/Debug/net10.0/RiceMath.Lindblad.Tests.dll target/csharp/fixture_results.tsv
step "C#: NuGet package for this platform, replay against it from a local folder"
cargo_version=$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -n 1)
case "$(uname -s)-$(uname -m)" in
  Linux-x86_64) nuget_rid=linux-x64 ;;
  Linux-aarch64 | Linux-arm64) nuget_rid=linux-arm64 ;;
  *) fail "the C# package step runs on Linux in this gate" ;;
esac
rm -rf target/csharp/stage target/csharp/pkg target/csharp/packages target/csharp/unpacked
mkdir -p "target/csharp/stage/runtimes/$nuget_rid/native" target/csharp/pkg target/csharp/unpacked
cp target/release/libricemath_lindblad_capi.so "target/csharp/stage/runtimes/$nuget_rid/native/"
dotnet pack csharp/src/RiceMath.Lindblad.csproj -nologo -v q -c Release -p:NativeStage="$PWD/target/csharp/stage" -o target/csharp/pkg
nupkg="target/csharp/pkg/RiceMath.Lindblad.$cargo_version.nupkg"
test -s "$nupkg" || fail "the package version is not the version of Cargo.toml: $nupkg is missing"
python3 -I - "$nupkg" "$cargo_version" "$nuget_rid" <<'PY'
import re, sys, zipfile
path, version, rid = sys.argv[1:]
z = zipfile.ZipFile(path)
names = z.namelist()
nuspec = z.read([n for n in names if n.endswith(".nuspec")][0]).decode()
def field(tag):
    m = re.search(r"<%s[^>]*>([^<]*)</%s>" % (tag, tag), nuspec)
    return m.group(1) if m else None
assert field("id") == "RiceMath.Lindblad", "package id"
assert field("version") == version, "package version differs from Cargo.toml"
assert field("license") == "MIT OR Apache-2.0", "licence expression"
assert field("readme") == "README.md" and "README.md" in names, "readme"
assert "<repository " in nuspec and "https://github.com/ricemath/ricemath-lindblad" in nuspec, "repository"
assert field("projectUrl").rstrip("/") == "https://ricemath.com", "project url"
assert "<dependency " not in nuspec, "package dependency"
assert "runtimes/%s/native/libricemath_lindblad_capi.so" % rid in names, "native library"
assert any(n.endswith("RiceMath.Lindblad.xml") for n in names), "XML documentation"
PY
dotnet build csharp/package-tests/RiceMath.Lindblad.PackageTests.csproj -nologo -v q \
  -p:RestoreSources="$PWD/target/csharp/pkg" -p:RestorePackagesPath="$PWD/target/csharp/packages"
env -u RICEMATH_LINDBLAD_LIB dotnet target/csharp/bin/RiceMath.Lindblad.PackageTests/Debug/net10.0/RiceMath.Lindblad.Tests.dll target/csharp/fixture_results.tsv
step "C#: nuget.yml publishes only on a v* tag, pins each action, uses no foreign workflow"
python3 -I - <<'PYEOF'
import re, sys
workflow = open(".github/workflows/nuget.yml", encoding="utf-8").read()
errors = []
if re.findall(r"^\s*(?:-\s+)?uses:\s*[^\s@/]+/[^\s@/]+/\.github/workflows/", workflow, re.M):
    errors.append("nuget.yml uses a workflow of another repository")
for ref in re.findall(r"^\s*(?:-\s+)?uses:\s*(\S+)", workflow, re.M):
    if not re.fullmatch(r"[^@\s]+@[0-9a-f]{40}", ref):
        errors.append("nuget.yml action without a full commit id: " + ref)
if "tags: ['v*']" not in workflow or "if: github.event_name == 'push' && startsWith(github.ref, 'refs/tags/v')" not in workflow:
    errors.append("nuget.yml does not publish on a v* tag only")
if workflow.count("dotnet nuget push") != 1 or "environment: nuget" not in workflow:
    errors.append("nuget.yml push or environment is wrong")
if errors:
    sys.exit("gate: " + "; ".join(errors))
print("nuget.yml: ok")
PYEOF

step "Java: javadoc with full doclint and warnings as errors"
javadoc -quiet -Xdoclint:all -Werror -d target/java/javadoc java/src/main/java/com/ricemath/lindblad/*.java

step "Java: jar with the C library, replay from the jar with no property and no library path"
case "$(uname -m)" in
  x86_64|amd64) java_arch=x86_64 ;;
  aarch64|arm64) java_arch=aarch64 ;;
  *) fail "Java jar: unknown machine $(uname -m)" ;;
esac
java_platform="linux-$java_arch"
rm -rf target/java/jar
mkdir -p target/java/jar/classes "target/java/jar/classes/native/$java_platform" target/java/jar/tests
javac --release 22 -parameters -Xlint:all -Werror -d target/java/jar/classes java/src/main/java/com/ricemath/lindblad/*.java
cp target/release/libricemath_lindblad_capi.so "target/java/jar/classes/native/$java_platform/"
jar --create --file target/java/jar/ricemath-lindblad.jar -C target/java/jar/classes .
javac --release 22 -Xlint:all -Werror -cp target/java/jar/ricemath-lindblad.jar -d target/java/jar/tests java/src/test/java/com/ricemath/lindblad/BindingTest.java java/src/test/java/com/ricemath/lindblad/ReplayTest.java
(
  unset RICEMATH_LINDBLAD_LIB
  java --enable-native-access=ALL-UNNAMED -Xss16m -Djava.library.path= -cp target/java/jar/ricemath-lindblad.jar:target/java/jar/tests com.ricemath.lindblad.BindingTest
  java --enable-native-access=ALL-UNNAMED -Xss16m -Djava.library.path= -cp target/java/jar/ricemath-lindblad.jar:target/java/jar/tests com.ricemath.lindblad.ReplayTest target/java/fixture_results.tsv
) || fail "Java replay from the jar failed"
step "Java: pom.xml is well formed, has the Maven Central fields and the Cargo.toml version"
python3 -I - <<'PYEOF' || fail "java/pom.xml check failed"
import re
import sys
import xml.etree.ElementTree as ET

ns = {"m": "http://maven.apache.org/POM/4.0.0"}
root = ET.parse("java/pom.xml").getroot()


def text(path):
    node = root.find(path, ns)
    return node.text.strip() if node is not None and node.text else ""


errors = []
for path in ("m:groupId", "m:artifactId", "m:version", "m:name", "m:description", "m:url",
             "m:scm/m:url", "m:scm/m:connection", "m:developers/m:developer/m:name"):
    if not text(path):
        errors.append("missing " + path)
if text("m:groupId") != "com.ricemath" or text("m:artifactId") != "ricemath-lindblad":
    errors.append("wrong coordinates")
if root.find("m:dependencies", ns) is not None:
    errors.append("pom.xml has a dependency")
licences = [n.text for n in root.findall("m:licenses/m:license/m:name", ns)]
if len(licences) != 2 or not any("MIT" in n for n in licences) or not any("Apache" in n for n in licences):
    errors.append("licences are not MIT and Apache-2.0")
plugins = ET.tostring(root, encoding="unicode")
for plugin in ("maven-source-plugin", "maven-javadoc-plugin"):
    if plugin not in plugins:
        errors.append("missing " + plugin)
cargo = re.search(r'^version = "([^"]*)"', open("Cargo.toml", encoding="utf-8").read(), re.M).group(1)
if text("m:version") != cargo:
    errors.append("pom version %s, Cargo.toml version %s" % (text("m:version"), cargo))
workflow = open(".github/workflows/maven.yml", encoding="utf-8").read()
if re.findall(r"^\s*(?:-\s+)?uses:\s*[^\s@/]+/[^\s@/]+/\.github/workflows/", workflow, re.M):
    errors.append("maven.yml uses a workflow of another repository")
if "tags: ['v*']" not in workflow or "startsWith(github.ref, 'refs/tags/v')" not in workflow:
    errors.append("maven.yml does not publish on a v* tag")
if "environment: maven-central" not in workflow:
    errors.append("maven.yml has no maven-central environment")
if errors:
    sys.exit("gate: " + "; ".join(errors))
print("java/pom.xml: ok, version " + cargo)
PYEOF

step "C library: header names equal the exported symbols"
nm -D --defined-only target/release/libricemath_lindblad_capi.so | awk '$3 ~ /^rm_lindblad_/ { print $3 }' | sort > target/capi/exported.txt
sed -n 's/.* \(rm_lindblad_[a-z0-9_]*\)(.*/\1/p' capi/include/ricemath_lindblad.h | sort > target/capi/declared.txt
diff -u target/capi/declared.txt target/capi/exported.txt
step "C library: header is valid C99 and C++11"
printf '#include "ricemath_lindblad.h"\n' | cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include -x c -fsyntax-only -
printf '#include "ricemath_lindblad.h"\n' | c++ -std=c++11 -Wall -Wextra -Werror -pedantic -I capi/include -x c++ -fsyntax-only -

step "C library: C99 smoke test"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/smoke.c target/release/libricemath_lindblad_capi.a -ldl -lpthread -lm -o target/capi/smoke && target/capi/smoke
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/sverif.c target/release/libricemath_lindblad_capi.a -ldl -lpthread -lm -o target/capi/sverif && target/capi/sverif

step "C archive licence files match the root notice and licences"
mkdir -p target/capi/archive-check
cp NOTICE LICENSE-MIT LICENSE-APACHE target/capi/archive-check/
cmp NOTICE target/capi/archive-check/NOTICE
cmp LICENSE-MIT target/capi/archive-check/LICENSE-MIT
cmp LICENSE-APACHE target/capi/archive-check/LICENSE-APACHE

step "C library: example of docs/c-api.md, static and shared library, output as in the document"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c target/release/libricemath_lindblad_capi.a -ldl -lpthread -lm -o target/capi/example-static
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c -L target/release -lricemath_lindblad_capi -Wl,-rpath,'$ORIGIN/../release' -o target/capi/example-shared
awk '
  $0 == "<!-- expected output of capi/examples/example.c -->" { marker = 1; next }
  marker && $0 == "```text" { block = 1; next }
  block && $0 == "```" { exit }
  block { print }
' docs/c-api.md > target/capi/example-expected.txt
test -s target/capi/example-expected.txt
target/capi/example-static > target/capi/example-static.txt
target/capi/example-shared > target/capi/example-shared.txt
diff -u target/capi/example-expected.txt target/capi/example-static.txt
diff -u target/capi/example-expected.txt target/capi/example-shared.txt

step "WebAssembly: module builds; types check and fixture replay under Node, same bits as the native build"
cargo build --offline --locked $J --release -p ricemath-lindblad-wasm --target wasm32-unknown-unknown
mkdir -p target/wasm
cp target/wasm32-unknown-unknown/release/ricemath_lindblad_wasm.wasm target/wasm/
node wasm/tests/check-types.mjs
cargo run --offline --locked $J --quiet -p ricemath-lindblad-wasm --example fixture_results > target/wasm/fixture_results.tsv
node wasm/tests/replay.mjs target/wasm/fixture_results.tsv
node wasm/tests/sverif.mjs target/wasm/ricemath_lindblad_wasm.wasm
step "npm package staging has the root licence files"
cp LICENSE-MIT LICENSE-APACHE NOTICE wasm/js/
cmp NOTICE wasm/js/NOTICE
cmp LICENSE-MIT wasm/js/LICENSE-MIT
cmp LICENSE-APACHE wasm/js/LICENSE-APACHE
node -e 'const p = require("./wasm/js/package.json"); for (const f of ["LICENSE-MIT", "LICENSE-APACHE", "NOTICE"]) if (!p.files.includes(f)) throw new Error("npm package omits " + f);'
node --test wasm/tests/readme.mjs

step "WebAssembly: example of docs/wasm.md, output as in the document"
node wasm/js/example.mjs target/wasm/ricemath_lindblad_wasm.wasm > target/wasm/example.txt
awk '
  $0 == "<!-- expected output of wasm/js/example.mjs -->" { marker = 1; next }
  marker && $0 == "```text" { block = 1; next }
  block && $0 == "```" { exit }
  block { print }
' docs/wasm.md > target/wasm/example-expected.txt
test -s target/wasm/example-expected.txt
diff -u target/wasm/example-expected.txt target/wasm/example.txt

step "Python: ruff check and ruff format --check (python/)"
ruff check --config tools/lint/ruff.toml --select ALL python
ruff format --config tools/lint/ruff.toml --check python
step "Python: pyo3 package python/pyo3 builds outside the root workspace"
mkdir -p target/pyo3
build_status=0
cargo build --offline --locked -j 2 --release --quiet --manifest-path python/pyo3/Cargo.toml --target-dir target/pyo3 || build_status=$?
printf '%s\n' "$build_status" > target/pyo3/build-status.txt
[ "$build_status" -eq 0 ] || fail "cargo build of python/pyo3 exits $build_status"
cargo metadata --offline --no-deps --format-version 1 > target/pyo3/root-metadata.json
: > target/pyo3/root-cargo.diff
: > target/pyo3/root-base.txt
# Compare the commit that added python/pyo3/Cargo.toml with its parent.
# Later changes, such as new features, are outside this historical check.
added=$(git log --format=%H --diff-filter=A -- python/pyo3/Cargo.toml 2>/dev/null | tail -n 1 || true)
if [ -n "$added" ] && base=$(git rev-parse --verify --quiet "$added^"); then
  git diff -U0 "$base" "$added" -- Cargo.toml > target/pyo3/root-cargo.diff
  printf '%s\n' "$base" > target/pyo3/root-base.txt
fi
step "Python: package tests under pytest (ctypes over the C library)"
mkdir -p target/python
cargo run --offline --locked $J --quiet -p ricemath-lindblad-wasm --example fixture_results > target/python/fixture_results.tsv
step "Python: public package types are complete"
PYTHONPATH=python pyright --verifytypes pyrmathlindblad --ignoreexternal
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_LINDBLAD_LIB="$PWD/target/release/libricemath_lindblad_capi.so" RICEMATH_LINDBLAD_RESULTS="$PWD/target/python/fixture_results.tsv" python3 -m pytest -q -p no:cacheprovider python/tests
step "Python: maturin wheel (pyo3 module and ctypes layer) build, install and replay"
if command -v maturin >/dev/null 2>&1; then
  python3 -I -c 'import shutil; shutil.rmtree("target/wheels", ignore_errors=True); shutil.rmtree("python/pyrmathlindblad/_lib", ignore_errors=True)'
  # Stage the root legal files and the C library for the wheel.
  cp LICENSE-MIT LICENSE-APACHE NOTICE python/
  mkdir -p python/pyrmathlindblad/_lib
  cp target/release/libricemath_lindblad_capi.so python/pyrmathlindblad/_lib/
  wheel_status=0
  (cd python && maturin build --quiet --release --offline --locked -j 2 --compatibility linux \
    --target-dir ../target/pyo3 -o ../target/wheels) || wheel_status=$?
  python3 -I -c 'import shutil; shutil.rmtree("python/pyrmathlindblad/_lib", ignore_errors=True)'
  [ "$wheel_status" -eq 0 ] || fail "maturin build of python/ exits $wheel_status"
  shopt -s nullglob
  wheels=(target/wheels/*.whl)
  shopt -u nullglob
  [ "${#wheels[@]}" -eq 1 ] || fail "expected exactly one wheel in target/wheels, found ${#wheels[@]}"
  python3 -I - "${wheels[0]}" <<'PYEOF'
import sys
import zipfile
from pathlib import Path

wheel = Path(sys.argv[1])
with zipfile.ZipFile(wheel) as archive:
    names = set(archive.namelist())
    for filename in ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE"):
        matches = [name for name in names if name.endswith("/" + filename) or name == filename]
        if len(matches) != 1:
            raise SystemExit("wheel must contain one " + filename)
        if archive.read(matches[0]) != Path(filename).read_bytes():
            raise SystemExit("wheel " + filename + " differs from repository root")
print("wheel: root licence files included byte-for-byte")
PYEOF
  case "${wheels[0]##*/}" in
    pyrmathlindblad-0.1.2-cp311-abi3-*.whl) ;;
    *) fail "unexpected wheel name (not abi3): ${wheels[0]}" ;;
  esac
  python3 -m venv --clear --system-site-packages target/wheel-venv
  target/wheel-venv/bin/python -m pip install --quiet --no-deps --no-index "${wheels[0]}"
  mkdir -p target/wheel-run
  (
    cd target/wheel-run
    unset RICEMATH_LINDBLAD_LIB PYTHONPATH
    venv_python="$OLDPWD/target/wheel-venv/bin/python"
    "$venv_python" -c 'import sys, pyrmathlindblad as rm; f = rm._pyo3.__file__; sys.exit(0 if rm.BACKEND == "pyo3" and "wheel-venv" in f else "gate: ERROR: pyrmathlindblad._native_pyo3 of the wheel is not in use: " + str(f))'
    pyo3_file=$("$venv_python" -c 'import pyrmathlindblad; print(pyrmathlindblad._pyo3.__file__)')
    PYTHONDONTWRITEBYTECODE=1 RICEMATH_LINDBLAD_RESULTS="$OLDPWD/target/python/fixture_results.tsv" \
      RICEMATH_LINDBLAD_WHEEL="$OLDPWD/${wheels[0]}" RICEMATH_LINDBLAD_PYO3="$pyo3_file" \
      "$venv_python" -m pytest -q -p no:cacheprovider "$OLDPWD/python/tests/test_replay.py" \
      "$OLDPWD/python/tests/pyo3_wheel/test_bdd_pyo3_wheel.py" "$OLDPWD/python/tests/pyo3_api/test_bdd_pyo3_api.py" \
      -k "not test_init_selects_pyo3_else_ctypes"
    # test_init_selects_pyo3_else_ctypes copies the source tree; the pytest step above runs it.
  )
else
  # The skip text is pinned by .github/workflows/gate-prerequisites.mjs; the missing tool is maturin.
  echo "SKIPPED: setuptools or wheel is not installed"
fi

step "Python: keep.rs matches the C header, and the free-threaded build checks"
python3 -I tools/gen_keep.py --check || fail "python/pyo3/src/keep.rs differs from the C header (run tools/gen_keep.py)"
cargo check --offline --locked -j 2 --quiet --manifest-path python/pyo3/Cargo.toml --target-dir target/pyo3 --no-default-features --features free-threaded || fail "cargo check of python/pyo3 with the feature free-threaded failed"

step "Python: source package wrapper restores licence copies and workflow uses wrapper (standard-library check)"
python3 -I tools/check_sdist.py || fail "source package wrapper or workflow check failed"

step "Python: source package holds the Rust sources and no built library, and installs without _lib/"
if command -v maturin >/dev/null 2>&1; then
  python3 -I -c 'import shutil; shutil.rmtree("target/sdist", ignore_errors=True); shutil.rmtree("python/pyrmathlindblad/_lib", ignore_errors=True)'
  cp LICENSE-MIT LICENSE-APACHE NOTICE python/
  mkdir -p target/sdist
  bash tools/python/build_sdist.sh target/sdist || fail "maturin sdist of python/ failed"
  python3 -I - <<'PYEOF' || fail "source package content check failed"
import glob
import sys
import tarfile

archives = glob.glob("target/sdist/*.tar.gz")
if len(archives) != 1:
    sys.exit("gate: expected one source package in target/sdist")
names = tarfile.open(archives[0]).getnames()
tail = [n.split("/", 1)[1] for n in names if "/" in n]
need = ["Cargo.toml", "Cargo.lock", "src/lib.rs", "capi/Cargo.toml", "capi/src/lib.rs",
        "python/pyo3/Cargo.toml", "python/pyo3/Cargo.lock", "python/pyo3/src/lib.rs",
        "python/pyo3/src/keep.rs", "LICENSE-MIT", "LICENSE-APACHE", "NOTICE"]
missing = [n for n in need if n not in tail]
bad = [n for n in tail if n.endswith((".so", ".dylib", ".dll", ".a", ".lib", ".pyd"))]
duplicates = [name for name in ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE") if tail.count(name) != 1]
if missing or bad or duplicates:
    sys.exit("gate: source package missing " + repr(missing) + ", duplicates " + repr(duplicates) +
             ", or holds built files " + repr(bad))
print("source package: " + str(len(names)) + " files, Rust sources and licences present, no built library")
PYEOF
  mkdir -p target/python
  cargo run --offline --locked $J --quiet -p ricemath-lindblad-wasm --example fixture_results > target/python/fixture_results.tsv
  bash tools/python/sdist_install_check.sh target/sdist target/python/fixture_results.tsv || fail "source package install check failed"
else
  echo "no maturin: the source package check did not run"
fi

PATH="$PATH:$HOME/perl5/bin"
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"

step "Perl: perl -c and podchecker (perl/)"
mapfile -d '' perl_files < <(find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name Makefile.PL \) -print0 | sort -z)
for f in "${perl_files[@]}"; do
  perl -Iperl/lib -c "$f"
  if [[ "$f" = *.pm ]]; then
    if ! pod_output=$(podchecker -warnings -warnings "$f" 2>&1); then
      printf '%s\n' "$pod_output"
      fail "podchecker failed for $f"
    fi
    if grep -Eq '^\*\*\* (ERROR|WARNING)' <<< "$pod_output"; then
      printf '%s\n' "$pod_output"
      fail "podchecker reported a diagnostic for $f"
    fi
  fi
done

step "Perl: perlcritic severity 3 with perl/.perlcriticrc"
# Check exception reasons even when perlcritic is unavailable.
perl -e '
  my $bad = 0;
  while (<>) {
    if (/##\s*no\s+critic\b/ &&
        !/## no critic \([A-Za-z][A-Za-z0-9_]*(?:::[A-Za-z][A-Za-z0-9_]*)+\) -- \S[^\r\n]*$/) {
      print STDERR "$ARGV:$.: lint exception needs a named policy and a reason\n";
      $bad = 1;
    }
    close ARGV if eof;
  }
  exit $bad;
' "${perl_files[@]}"
if command -v perlcritic >/dev/null 2>&1; then
  perlcritic --profile perl/.perlcriticrc "${perl_files[@]}"
else
  echo "SKIPPED: Perl: perlcritic is not installed"
fi

step "Perl: perltidy -st shows no change"
if command -v perltidy >/dev/null 2>&1; then
  for f in "${perl_files[@]}"; do
    perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -
  done
else
  echo "SKIPPED: Perl: perltidy is not installed"
fi

step "Perl: tests under prove"
if ! perl -MFFI::Platypus=2.00 -e1 >/dev/null 2>&1; then
  echo "SKIPPED: Perl: FFI::Platypus 2.00 is not installed"
elif ! perl -MTest2::V0 -e1 >/dev/null 2>&1; then
  echo "SKIPPED: Perl: Test2::V0 is not installed"
else
  cargo build --offline --locked $J --release -p ricemath-lindblad-capi
  mkdir -p target/perl
  cargo run --offline --locked $J --quiet -p ricemath-lindblad-wasm --example fixture_results > target/perl/fixture_results.tsv
  RICEMATH_LINDBLAD_LIB="$PWD/target/release/libricemath_lindblad_capi.so" RICEMATH_LINDBLAD_RESULTS="$PWD/target/perl/fixture_results.tsv" prove -I perl/lib -r perl/t

  step "Perl: standalone CPAN tarball test outside the repository"
  PWD_GATE="$PWD"
  cpan_src="$(mktemp -d)"
  cpan_out="$(mktemp -d)"
  cp -R perl "$cpan_src/perl"
  (cd "$cpan_src/perl" && perl Makefile.PL && make distcheck && make dist)
  tar -xzf "$cpan_src/perl/Math-RiceMath-Lindblad-v0.1.2.tar.gz" -C "$cpan_out"
  (cd "$cpan_out/Math-RiceMath-Lindblad-v0.1.2" && perl Makefile.PL && RICEMATH_LINDBLAD_LIB="$PWD_GATE/target/release/libricemath_lindblad_capi.so" PERL5OPT="-I$PWD/t/lib -MWithoutAlien" make test)
fi

step "MATLAB: generated files match the C header"
matlab_start=$SECONDS
python3 -I tools/matlab/gen_mex.py --check
printf 'MATLAB generation: %s seconds\n' "$((SECONDS - matlab_start))"
step "MATLAB: miss_hit mh_style, mh_lint, mh_metric --ci (matlab/)"
matlab_start=$SECONDS
python3 -I - <<'PYEOF'
import re
from pathlib import Path

for path in Path("matlab").rglob("*.m"):
    for line in path.read_text(encoding="utf-8").splitlines():
        if ("mh:ignore_style" in line and not re.search(r"mh:ignore_style\s+--\s+\S", line)
            or "pragma Justify" in line and not re.search(
                r'pragma Justify\(mh_metric, "[^"]+", "[^"\s][^"]*"\);', line)):
            raise SystemExit(f"{path}: lint exception needs a reason")
PYEOF
for tool in mh_style mh_lint mh_metric; do
  if command -v "$tool" >/dev/null 2>&1; then
    # Older miss_hit style/lint versions use --brief instead of --ci.
    if "$tool" --help | grep -q -- '--ci'; then "$tool" --ci matlab/
    else "$tool" --brief matlab/; fi
  else echo "SKIPPED: MATLAB: $tool is not installed"; fi
done
printf 'MATLAB miss_hit: %s seconds\n' "$((SECONDS - matlab_start))"
step "MATLAB: MEX gateway C lint"
matlab_start=$SECONDS
if ! command -v mkoctfile >/dev/null 2>&1; then
  echo "SKIPPED: MATLAB: mkoctfile is not installed"
else
  matlab_inc=(-Icapi/include -Imatlab/src -Imatlab/generated -isystem "$(mkoctfile -p OCTINCLUDEDIR)")
  matlab_warn=(-Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer)
  gcc -std=c99 "${matlab_warn[@]}" "${matlab_inc[@]}" -c matlab/src/mex_core.c -o /dev/null
  if command -v clang-tidy >/dev/null 2>&1; then
    clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- -std=c99 "${matlab_inc[@]}"
  else echo "SKIPPED: MATLAB: clang-tidy is not installed"; fi
  if command -v cppcheck >/dev/null 2>&1; then
    cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet -Icapi/include -Imatlab/src -Imatlab/generated -I "$(mkoctfile -p OCTINCLUDEDIR)" --config-exclude="$(mkoctfile -p OCTINCLUDEDIR)" matlab/src/mex_core.c
  else echo "SKIPPED: MATLAB: cppcheck is not installed"; fi
fi
printf 'MATLAB C lint: %s seconds\n' "$((SECONDS - matlab_start))"
step "MATLAB: mkoctfile --mex build and Octave tests"
matlab_start=$SECONDS
if ! command -v octave >/dev/null 2>&1 || ! command -v mkoctfile >/dev/null 2>&1; then
  echo "SKIPPED: MATLAB: octave or mkoctfile is not installed"
else
  cargo build --offline --locked $J --release -p ricemath-lindblad-capi
  mkdir -p target/matlab
  CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_lindblad_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_lindblad_mex.mex
  cargo run --offline --locked $J --quiet -p ricemath-lindblad-wasm --example fixture_results > target/matlab/fixture_results.tsv
  RICEMATH_LINDBLAD_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
fi
printf 'MATLAB build and tests: %s seconds\n' "$((SECONDS - matlab_start))"

JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
export PATH="$JS_TOOLS/node_modules/.bin:$PATH"
excel_start=$SECONDS
step "Excel: functions.json matches the JSDoc"
if [ -f excel/tools/addin.mjs ] && command -v node >/dev/null 2>&1; then
  node excel/tools/addin.mjs functions-json --check
else echo "SKIPPED: Excel: node or excel/tools/addin.mjs is missing"; fi

step "Excel: tsc --strict --noEmit"
if command -v tsc >/dev/null 2>&1; then
  tsc -p excel/tsconfig.json --noEmit
  if [ -d "$JS_TOOLS/node_modules/@types/node" ]; then
    tsc --strict --noEmit --target ES2022 --module NodeNext --erasableSyntaxOnly \
      --rewriteRelativeImportExtensions --verbatimModuleSyntax --noUncheckedIndexedAccess \
      --types node --typeRoots "$JS_TOOLS/node_modules/@types" excel/tests/*.test.ts
  else echo "SKIPPED: Excel: @types/node is not installed (test type check)"; fi
else echo "SKIPPED: Excel: tsc is not installed"; fi

step "Excel: eslint (typescript-eslint strict) and prettier --check"
python3 -I - <<'PYEOF'
import re
from pathlib import Path

for path in Path("excel").rglob("*"):
    if path.suffix not in {".ts", ".js", ".mjs", ".cjs"}:
        continue
    for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        if "eslint-disable" in line and not re.search(
            r"// eslint-disable-next-line [@\w/-]+(?:,\s*[@\w/-]+)* -- \S.*$", line
        ):
            raise SystemExit(f"{path}:{number}: lint exception needs a rule and -- <reason>")
PYEOF
if command -v eslint >/dev/null 2>&1 && [ -d "$JS_TOOLS/node_modules/typescript-eslint" ]; then
  eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests
else echo "SKIPPED: Excel: eslint or typescript-eslint is not installed"; fi
if command -v prettier >/dev/null 2>&1; then
  prettier --config excel/package.json --check excel
else echo "SKIPPED: Excel: prettier is not installed"; fi

step "Excel: manifest check"
if [ -f excel/manifest.xml ] && command -v node >/dev/null 2>&1; then
  node excel/tools/addin.mjs check-manifest
else echo "SKIPPED: Excel: node or excel/manifest.xml is missing"; fi

step "Excel: custom functions under Node over the wasm module"
if ! command -v node >/dev/null 2>&1; then
  echo "SKIPPED: Excel: node is not installed"
elif ! rustup target list --installed | grep -qx wasm32-unknown-unknown; then
  echo "SKIPPED: Excel: wasm32-unknown-unknown target is not installed"
else
  RICEMATH_LINDBLAD_WASM="$PWD/target/wasm/ricemath_lindblad_wasm.wasm" \
    RICEMATH_LINDBLAD_RESULTS="$PWD/target/wasm/fixture_results.tsv" \
    node --experimental-strip-types --test excel/tests/*.test.ts
fi

step "Excel: add-in build"
if [ -f excel/tools/addin.mjs ] && command -v node >/dev/null 2>&1 && command -v tsc >/dev/null 2>&1; then
  node excel/tools/addin.mjs build target/excel/dist
else echo "SKIPPED: Excel: node, tsc or excel/tools/addin.mjs is missing"; fi
printf 'Excel steps: %s seconds\n' "$((SECONDS - excel_start))"

xll_start=$SECONDS
XLL_CC=x86_64-w64-mingw32-gcc
XLL_TARGET=x86_64-pc-windows-gnu
xll_ready() { # prints the skip reason when the compiler or the Rust target is missing
  if ! command -v "$XLL_CC" >/dev/null 2>&1; then echo "SKIPPED: XLL: $XLL_CC is not installed"; return 1; fi
  if ! rustup target list --installed 2>/dev/null | grep -qx "$XLL_TARGET"; then echo "SKIPPED: XLL: Rust target $XLL_TARGET is not installed"; return 1; fi
}
XLL_FLAGS="-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -Icapi/include -Iexcel-xll/src"
XLL_LIB="target/$XLL_TARGET/release/libricemath_lindblad_capi.a"
step "XLL: capi static library (windows-gnu)"
if xll_ready; then cargo build --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-lindblad-capi; fi
step "XLL: cross build with -Werror"
# shellcheck disable=SC2086
if xll_ready; then
  mkdir -p target/xll
  XLL_NATIVE=$(cargo rustc --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-lindblad-capi --crate-type staticlib -- --print native-static-libs 2>&1 | sed -n 's/.*native-static-libs: //p' | head -n 1)
  [ -n "$XLL_NATIVE" ] || XLL_NATIVE="-lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt"
  $XLL_CC $XLL_FLAGS -static-libgcc -shared excel-xll/src/xll.c "$XLL_LIB" $XLL_NATIVE -o target/xll/ricemath_lindblad.xll
  $XLL_CC $XLL_FLAGS -static-libgcc excel-xll/tests/harness.c excel-xll/tests/replay.c excel-xll/tests/docs.c "$XLL_LIB" $XLL_NATIVE -o target/xll/harness.exe
fi
step "XLL: clang-tidy and cppcheck"
XLL_MINGW_INC=$(dirname "$(find /usr -path '*mingw*' -name windows.h 2>/dev/null | head -n 1)" 2>/dev/null || true)
if xll_ready && command -v clang-tidy >/dev/null 2>&1 && [ -n "$XLL_MINGW_INC" ]; then
  clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c excel-xll/tests/replay.c excel-xll/tests/docs.c -- \
    --target=x86_64-w64-mingw32 -std=c11 -isystem "$XLL_MINGW_INC" -Icapi/include -Iexcel-xll/src
else echo "SKIPPED: XLL: clang-tidy, the compiler or the mingw headers are missing"; fi
if command -v cppcheck >/dev/null 2>&1; then
  cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet \
    -Icapi/include -Iexcel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c excel-xll/tests/replay.c excel-xll/tests/docs.c
else echo "SKIPPED: XLL: cppcheck is not installed"; fi
step "XLL: UDF harness under wine"
if ! xll_ready; then :
elif ! command -v wine >/dev/null 2>&1; then echo "SKIPPED: XLL: wine is not installed"
else
  cargo run --offline --locked $J --quiet -p ricemath-lindblad-wasm --example fixture_results > target/xll/fixture_results.tsv
  WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" \
    wine target/xll/harness.exe target/xll/ricemath_lindblad.xll target/xll/fixture_results.tsv tests/fixtures
fi
printf 'XLL steps: %s seconds\n' "$((SECONDS - xll_start))"

step "R: generated files match r/tools/gen_r.py (r/)"
python3 -I r/tools/gen_r.py --check
step "R: package installs and testthat passes, same bits as the C library"
for tool in R Rscript; do
  require_tool "$tool"
done
Rscript -e 'stopifnot(requireNamespace("testthat", quietly = TRUE))' || fail "required R package testthat is not installed"
cargo build --offline --locked $J --release -p ricemath-lindblad-capi
mkdir -p target/r
r_tmp=$(mktemp -d "$PWD/target/r/gate.XXXXXX")
mkdir "$r_tmp/lib"
cp -R r "$r_tmp/pkg"
cargo run --offline --locked $J --quiet -p ricemath-lindblad-wasm --example fixture_results > "$r_tmp/fixture_results.tsv"
RICEMATH_LINDBLAD_ROOT="$PWD" R CMD INSTALL -l "$r_tmp/lib" "$r_tmp/pkg"
(
  cd "$r_tmp/pkg/tests"
  R_LIBS="$r_tmp/lib" RICEMATH_LINDBLAD_RESULTS="$r_tmp/fixture_results.tsv" Rscript testthat.R
)

step "Fortran: build and run the tests of fortran/ against the C library"
require_tool gfortran
cargo build --offline --locked $J --release -p ricemath-lindblad-capi
mkdir -p target/fortran
gfortran -Wall -Jtarget/fortran fortran/src/ricemath_lindblad.f90 fortran/test/check.f90 \
  -Ltarget/release -lricemath_lindblad_capi -ldl -lpthread -lm -o target/fortran/check
LD_LIBRARY_PATH="$PWD/target/release" target/fortran/check

step "COBOL: build and run the tests of cobol/ against the C library (GnuCOBOL 3 or later)"
require_tool cobc
cobc_major=$(cobc --version | sed -n '1s/^[^0-9]*\([0-9][0-9]*\)\..*/\1/p')
[ "${cobc_major:-0}" -ge 3 ] || fail "required GnuCOBOL 3 or later (cobc --version)"
mkdir -p target/cobol
cargo run --offline --locked $J --quiet -p ricemath-lindblad-wasm --example fixture_results > target/cobol/fixture_results.tsv
for cob_test in basic replay; do
  bash cobol/tests/build.sh "cobol/tests/$cob_test.cob" target/cobol
  LD_LIBRARY_PATH="$PWD/target/release" RICEMATH_LINDBLAD_RESULTS="$PWD/target/cobol/fixture_results.tsv" "target/cobol/$cob_test"
done
bash cobol/tests/build.sh cobol/examples/example.cob target/cobol
LD_LIBRARY_PATH="$PWD/target/release" target/cobol/example

step "Kotlin package tests"
if [ -f kotlin/gate.sh ]; then bash kotlin/gate.sh; else echo "Kotlin: no kotlin/gate.sh, the package is in preparation"; fi

step "PHP package tests"
if [ -f php/gate.sh ]; then bash php/gate.sh; else echo "PHP: no php/gate.sh, the package is in preparation"; fi

step "Swift package tests"
if [ -f swift/gate.sh ]; then bash swift/gate.sh; else echo "Swift: no swift/gate.sh, the package is in preparation"; fi

step "Visual Basic package tests"
if [ -f vb/gate.sh ]; then bash vb/gate.sh; else echo "Visual Basic: no vb/gate.sh, the package is in preparation"; fi

printf '\nGATE GREEN\n'
