"""Check the npm release workflow (standard library only, no network).

Rules for .github/workflows/npm.yml:
  1. A step that runs `npm publish` without `--dry-run` needs the guards
     `github.ref_type == 'tag'` and `startsWith(github.ref_name, 'npm-v')`.
  2. The job that publishes must name `environment: npm`.
  3. The tag pattern must be `npm-v*`.
  4. The workflow must check the tag against the version in wasm/js/package.json.
  5. Action pins (rule 5) are checked by tools/check_action_pins.py, reused here.

Usage:
  python3 -I tools/check_npm_workflow.py FILE     check one workflow file
  python3 -I tools/check_npm_workflow.py --self-test
"""

import os
import pathlib
import re
import sys
import tempfile

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from check_action_pins import check_text as check_pins  # noqa: E402

JOB = re.compile(r"^  [A-Za-z_][\w-]*:\s*$")
STEP = re.compile(r"^      - ")
GUARDS = ("github.ref_type == 'tag'", "startsWith(github.ref_name, 'npm-v')")


def check_text(name: str, text: str) -> list[str]:
    """Return the error strings for the text of one workflow file."""
    errors = list(check_pins(name, text))
    lines = text.splitlines()
    tags = [n for n, line in enumerate(lines, 1) if "tags:" in line]
    if not any("'npm-v*'" in lines[n - 1] or '"npm-v*"' in lines[n - 1] for n in tags):
        errors.append(f"{name}:{(tags or [1])[0]}: tag pattern is not npm-v* (rule 3)")
    if "npm-v$version" not in text or "package.json" not in text:
        errors.append(f"{name}:1: tag/version check is missing (rule 4)")
    for index, line in enumerate(lines):
        if "npm publish" not in line or "--dry-run" in line:
            continue
        job = max(n for n in range(index + 1) if n == 0 or JOB.match(lines[n]))
        steps = [n for n in range(job, index + 1) if STEP.match(lines[n])]
        first = steps[0] if steps else index
        this = steps[-1] if steps else index
        # Guards that apply: job-level `if:` (before the first step) and the step's own `if:`.
        guard = "\n".join(
            lines[n] for n in range(job, index + 1)
            if "if:" in lines[n] and (n < first or n >= this)
        )
        if not all(g in guard for g in GUARDS):
            errors.append(f"{name}:{index + 1}: npm publish without --dry-run can run on workflow_dispatch (rule 1)")
        end = next((n for n in range(job + 1, len(lines)) if JOB.match(lines[n])), len(lines))
        if "environment: npm" not in [l.strip() for l in lines[job:end]]:
            errors.append(f"{name}:{index + 1}: publish job has no environment: npm (rule 2)")
    return errors


GOOD = """\
name: npm
on:
  push:
    tags: ['npm-v*']
  workflow_dispatch:
jobs:
  build:
    runs-on: ubuntu-24.04
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
      - name: Check the tag matches the package version
        if: github.ref_type == 'tag'
        run: |
          version=$(node -p "require('./wasm/js/package.json').version")
          [ "$GITHUB_REF_NAME" = "npm-v$version" ] || exit 1
      - name: Dry run
        if: github.event_name == 'workflow_dispatch'
        run: npm publish --dry-run --access public
  publish:
    runs-on: ubuntu-24.04
    environment: npm
    steps:
      - name: Publish
        if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')
        run: npm publish --provenance --access public
"""

CASES = {
    "publish on dispatch": ("        if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')\n", "", "publish only on npm-v tag"),
    "no environment": ("    environment: npm\n", "", "environment: npm"),
    "wrong tag pattern": ("tags: ['npm-v*']", "tags: ['v*']", "tag pattern"),
    "no version check": ("npm-v$version", "x$version", "tag/version check"),
    "unpinned action": ("11bd71901bbe5b1630ceea73d27597364c9af683", "v4", "40-character"),
}


def self_test() -> int:
    """Check the good file and each failure case. Return 0 when all pass."""
    failures = [f"good file refused: {check_text('good.yml', GOOD)}"] if check_text("good.yml", GOOD) else []
    for label, (old, new, rule) in CASES.items():
        bad = GOOD.replace(old, new, 1)
        if bad == GOOD and label != "publish on dispatch":
            failures.append(f"{label}: case did not change the file")
        if not any(rule in e for e in check_text("bad.yml", bad)):
            failures.append(f"{label}: expected '{rule}' in {check_text('bad.yml', bad)}")
    with tempfile.TemporaryDirectory() as directory:
        path = pathlib.Path(directory) / "bad.yml"
        path.write_text(GOOD.replace(*CASES["publish on dispatch"][:2], 1), encoding="utf-8")
        if not any(f"{path}:" in e for e in check_text(str(path), path.read_text(encoding="utf-8"))):
            failures.append("error does not name the file and line")
    for failure in failures:
        print(f"self-test FAILED: {failure}", file=sys.stderr)
    if not failures:
        print("npm workflow self-test: all cases pass")
    return 1 if failures else 0


def main(argv: list[str]) -> int:
    """Run the self-test or check one file."""
    if argv == ["--self-test"]:
        return self_test()
    if len(argv) != 1:
        print("usage: check_npm_workflow.py FILE | --self-test", file=sys.stderr)
        return 2
    errors = check_text(argv[0], pathlib.Path(argv[0]).read_text(encoding="utf-8"))
    for error in errors:
        print(error, file=sys.stderr)
    if not errors:
        print(f"npm workflow check passed: {argv[0]}")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
