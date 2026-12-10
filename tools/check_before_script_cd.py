"""Check that a `before-script-linux` value does not change the directory outside a subshell.

Standard library only, no network. The Linux jobs of the wheels workflow run the value in a
shell that starts in the folder python/. A `cd` at the top level of the value leaves the shell
in another folder for the `maturin build` command that follows it. Put the directory change
inside a subshell `( ... )`, which restores the folder when it ends.

Rules:
  1. In a `before-script-linux:` block scalar, a line whose first word is `cd` must sit inside
     a `(` ... `)` group of that block.
  2. Brackets are matched by the lines `(` and `)` alone, which is the form the workflow uses.

Usage:
  python3 -I tools/check_before_script_cd.py FILE...   check workflow files
  python3 -I tools/check_before_script_cd.py --self-test
"""

import re
import sys
from pathlib import Path

KEY = re.compile(r"^(\s*)before-script-linux:\s*\|\s*$")
CD = re.compile(r"^cd(\s|$)")


def check_text(name: str, text: str) -> list[str]:
    """Return the error strings for the text of one workflow file."""
    errors = []
    lines = text.splitlines()
    i = 0
    while i < len(lines):
        m = KEY.match(lines[i])
        if not m:
            i += 1
            continue
        key_indent = len(m.group(1))
        depth = 0
        i += 1
        while i < len(lines):
            line = lines[i]
            if line.strip() and (len(line) - len(line.lstrip())) <= key_indent:
                break
            body = line.strip()
            if body == "(":
                depth += 1
            elif body == ")":
                depth = max(0, depth - 1)
            elif CD.match(body) and depth == 0:
                errors.append(
                    f"{name}:{i + 1}: before-script-linux changes the directory with cd "
                    f"outside a subshell: {body}"
                )
            i += 1
    return errors


GOOD = """jobs:
  wheels:
    steps:
      - with:
          before-script-linux: |
            (
              cd ..
              cargo build --locked --release -p ricemath-lindblad-capi
            )
      - name: next
"""

BAD = """jobs:
  wheels:
    steps:
      - with:
          before-script-linux: |
            cd ..
            cargo build --locked --release -p ricemath-lindblad-capi
      - name: next
"""


def self_test() -> list[str]:
    """Return the error strings of the built-in good and bad samples."""
    errors = []
    if check_text("good", GOOD):
        errors.append("self-test: the subshell form was rejected")
    if not check_text("bad", BAD):
        errors.append("self-test: a top-level cd was accepted")
    return errors


def main(argv: list[str]) -> int:
    """Run the self-test or check the workflow files named in argv; return the exit code."""
    if argv == ["--self-test"]:
        errors = self_test()
    else:
        if not argv:
            print("usage: check_before_script_cd.py FILE... | --self-test", file=sys.stderr)
            return 2
        errors = []
        for arg in argv:
            path = Path(arg)
            errors += check_text(str(path), path.read_text(encoding="utf-8"))
    for error in errors:
        print(error, file=sys.stderr)
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
