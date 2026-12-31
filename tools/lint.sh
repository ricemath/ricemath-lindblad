#!/bin/sh
# Lint of the languages other than Rust and Python: tools/lint.sh [--all | --list | LANGUAGE ...]
# With no argument it takes the languages whose folder has a change that no shared branch has. It builds nothing.
# A missing tool is an error. The gate runs it with --all.
set -u
cd "$(dirname "$0")/.." || exit 1
for place in "$HOME/.local/bin" "$HOME/.local/opt/gnatcheck/gate-bin" "$HOME/.local/rlang/bin" "$HOME/perl5/bin"; do
    PATH="$PATH:$place"
done
export PATH LC_ALL=C.UTF-8
JS=${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}/node_modules
PATH="$JS/.bin:$PATH"
export PATH
export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=-trimpath
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
OUT=$(mktemp -d) || exit 1
trap 'rm -rf "$OUT"' EXIT
COBOL_FORM=-free
LANGUAGES="capi wasm go r java csharp fortran cobol perl matlab excel excel-xll kotlin php swift vb"

# The files with a change: commits that only this branch and its own task branch have, and the working tree.
changed() {
    git log --format= --name-only HEAD --not --exclude='origin/task/*' --remotes=origin
    git diff --name-only HEAD
    git ls-files --others --exclude-standard
}

files() { # files FOLDER PATTERN...: existing tracked and new files below the folder
    folder=$1; shift
    for pattern in "$@"; do git ls-files --cached --others --exclude-standard -- "$folder/$pattern"; done | sort -u |
        while IFS= read -r file; do
            [ ! -f "$file" ] || printf '%s\n' "$file"
        done
}

lint_capi() {
    C_INC="-I capi/include"
    C_FILES=$(files capi '*.c')
    W="-Wall -Wextra -Wpedantic -Werror"
    for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null || return 1; done
    for h in $(files capi 'include/*.h'); do
        echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c - || return 1
        echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ - || return 1
    done
    printf '#include "ricemath_lindblad.h"\n' | cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include -x c -fsyntax-only - || return 1
    printf '#include "ricemath_lindblad.h"\n' | c++ -std=c++11 -Wall -Wextra -Werror -pedantic -I capi/include -x c++ -fsyntax-only - || return 1
    clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC || return 1
    cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES
}

type_check() { # each TypeScript project below the folder
    for p in $(files "$1" 'tsconfig*.json' '*/tsconfig*.json'); do tsc --noEmit -p "$p" || return 1; done
}

lint_wasm() {
    for f in $(files wasm '*.js' '*.mjs'; files tools '*.js' '*.mjs'); do node --check "$f" || return 1; done
    if [ -f tools/lint/tsconfig.lint.json ]; then tsc -p tools/lint/tsconfig.lint.json || return 1; fi
    type_check wasm
}

lint_go() {
    for tool in gofumpt goimports; do
        out=$("$tool" -l go) || return 1
        if [ -n "$out" ]; then printf '%s\n' "$out"; return 1; fi
    done
    (cd go && go vet ./... && staticcheck ./... && golangci-lint run ./...)
}

lint_r() {
    Rscript -e 'for (f in list.files("r", "[.]R$", recursive = TRUE, full.names = TRUE)) parse(f)' >/dev/null || return 1
    Rscript -e 'e <- new.env(); for (f in list.files("r/R", full.names = TRUE)) sys.source(f, e)
        x <- character(); codetools::checkUsageEnv(e, report = function(m) x <<- c(x, m), suppressLocalUnused = FALSE)
        x <- grep("no visible|C_", x, value = TRUE, invert = TRUE); cat(x, sep = ""); quit(status = length(x) > 0)'
}

lint_java() {
    javac --release 22 -proc:none -Xlint:all -Werror -d "$OUT/java" $(files java 'src/main/*.java') || return 1
    javac --release 22 -proc:none -Xlint:all -Werror -cp "$OUT/java" -d "$OUT/java-test" $(files java 'src/test/*.java')
}

lint_csharp() {
    DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1 dotnet format whitespace csharp --folder --verify-no-changes
}

lint_fortran() {
    todo=$(files fortran 'src/*.f90')
    while [ -n "$todo" ]; do
        wait=
        progress=false
        for f in $todo; do
            if gfortran -std=f2018 -ffree-line-length-none -Wall -Wextra -Werror -fsyntax-only -J "$OUT" -I "$OUT" "$f" 2>"$OUT/compiler.stderr"; then
                progress=true
            else wait="$wait $f"; fi
        done
        "$progress" || { cat "$OUT/compiler.stderr" >&2; return 1; }
        todo=$wait
    done
}

lint_cobol() {
    books=$(files cobol '*.cpy' | sed 's|/[^/]*$||; s|^|-I |' | sort -u)
    for f in $(files cobol '*.cbl' '*.cob'); do
        cobc -fsyntax-only -Wall $COBOL_FORM $books "$f" || return 1
    done
}

lint_perl() {
    bash -euo pipefail <<'LINT_EOF'
mapfile -t perl_files < <(git ls-files --cached --others --exclude-standard -- 'perl/*.pm' 'perl/*.t' 'perl/*.pl' perl/Makefile.PL | sort -u)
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
perlcritic --profile perl/.perlcriticrc "${perl_files[@]}"
for f in "${perl_files[@]}"; do
  perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -
done
for f in "${perl_files[@]}"; do
  if [[ "$f" = *.pm ]]; then
    pod_output=$(podchecker -warnings -warnings "$f" 2>&1)
    printf '%s\n' "$pod_output"
    if grep -Eq '^\*\*\* (ERROR|WARNING)' <<< "$pod_output"; then exit 1; fi
  fi
done
LINT_EOF
}

lint_matlab() {
    bash -euo pipefail <<'LINT_EOF'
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
  command -v "$tool" >/dev/null 2>&1 || { echo "required tool $tool is not installed" >&2; exit 1; }
  if "$tool" --help | grep -q -- '--ci'; then "$tool" --ci matlab/
  else "$tool" --brief matlab/; fi
done
matlab_inc=(-Icapi/include -Imatlab/src -Imatlab/generated -isystem "$(mkoctfile -p OCTINCLUDEDIR)")
  matlab_warn=(-Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer)
  gcc -std=c99 "${matlab_warn[@]}" "${matlab_inc[@]}" -c matlab/src/mex_core.c -o /dev/null
clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- -std=c99 "${matlab_inc[@]}"
cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet -Icapi/include -Imatlab/src -Imatlab/generated -I "$(mkoctfile -p OCTINCLUDEDIR)" --config-exclude="$(mkoctfile -p OCTINCLUDEDIR)" matlab/src/mex_core.c
LINT_EOF
}

lint_excel() {
    bash -euo pipefail <<'LINT_EOF'
JS_TOOLS=${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}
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
tsc -p excel/tsconfig.json --noEmit
[ -d "$JS_TOOLS/node_modules/@types/node" ] || { echo "required @types/node is not installed" >&2; exit 1; }
tsc --strict --noEmit --target ES2022 --module NodeNext --erasableSyntaxOnly \
  --rewriteRelativeImportExtensions --verbatimModuleSyntax --noUncheckedIndexedAccess \
  --types node --typeRoots "$JS_TOOLS/node_modules/@types" excel/tests/*.test.ts

eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests
prettier --config excel/package.json --check excel
LINT_EOF
}

lint_excel_xll() {
    XLL_KERNEL=$(x86_64-w64-mingw32-gcc -print-file-name=libkernel32.a) || return 1
    XLL_MINGW_INC="$(dirname "$XLL_KERNEL")/../include"
    clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c excel-xll/tests/replay.c excel-xll/tests/docs.c -- \
        --target=x86_64-w64-mingw32 -std=c11 -isystem "$XLL_MINGW_INC" -Icapi/include -Iexcel-xll/src || return 1
    cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet \
        -Icapi/include -Iexcel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c excel-xll/tests/replay.c excel-xll/tests/docs.c
}

lint_kotlin() {
    javac --release 22 -d "$OUT/java" java/src/main/java/com/ricemath/lindblad/*.java || return 1
    kotlinc -Werror -jvm-target 22 -java-parameters -cp "$OUT/java" \
        kotlin/src/main/kotlin/com/ricemath/lindblad/kotlin/*.kt kotlin/src/test/kotlin/*.kt -d "$OUT/kotlin"
}

lint_php() {
    for file in $(files php '*.php'); do php -l "$file" >/dev/null || return 1; done
}

lint_swift() {
    for file in $(files swift '*.swift'); do swiftc -frontend -parse "$file" || return 1; done
}

lint_vb() {
    DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1 dotnet format whitespace vb --folder --verify-no-changes
}

case "${1-}" in
    --all | --list) selected=$LANGUAGES ;;
    "") selected=$(changed | cut -d/ -f1 | sort -u) ;;
    *) selected=$* ;;
esac
# Two independent languages at a time keep the all-language check short without
# starting every compiler together. Each worker has its own scratch directory.
mkfifo "$OUT/slots" || exit 1
exec 3<>"$OUT/slots"
printf '\n\n' >&3
for language in $LANGUAGES; do
    [ -d "$language" ] && printf '%s\n' $selected | grep -qx "$language" || continue
    if [ "${1-}" = --list ]; then echo "$language"; continue; fi
    function_name=$language
    [ "$language" != excel-xll ] || function_name=excel_xll
    IFS= read -r slot <&3 || exit 1
    (
        (OUT="$OUT/$language"; mkdir -p "$OUT" && lint_"$function_name") >"$OUT/$language.txt" 2>&1 || { cat "$OUT/$language.txt"; echo "lint: $language has findings"; touch "$OUT/red"; }
        echo "lint: $language is done"
        printf '\n' >&3
    ) &
done
wait
exec 3>&-
test ! -e "$OUT/red"
