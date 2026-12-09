"""Check the npm release workflow (standard library only, no network).

Rules for .github/workflows/npm.yml:
  1. A step that runs `npm publish` without `--dry-run` must be guarded by
     `github.ref_type == 'tag'` and `startsWith(github.ref_name, 'npm-v')`.
  2. The job that publishes must name `environment: npm`.
  3. The tag pattern must be `npm-v*`.
  4. The workflow must check that the tag is `npm-v` + the version in wasm/js/package.json.
  5. Every `uses:` line must pin an action by a 40-character commit sha.

Usage:
  python3 -I tools/check_npm_workflow.py FILE     check one workflow file
  python3 -I tools/check_npm_workflow.py --self-test
"""

import pathlib
import re
import sys
import tempfile

JOB_HEADER = re.compile(r"^  ([A-Za-z_][A-Za-z0-9_-]*):\s*$")
STEP_START = re.compile(r"^      - ")
PUBLISH = re.compile(r"\bnpm publish\b")
ENVIRONMENT_NPM = re.compile(r"^\s+environment:\s*npm\s*$")
TAG_PATTERN = re.compile(r"\btags:.*['\"]?npm-v\*['\"]?")
VERSION_CHECK = "npm-v$version"
USES = re.compile(r"^\s*(?:-\s+)?uses:\s*(\S+)")
FULL_SHA = re.compile(r"^[0-9a-f]{40}$")
TAG_GUARD = ("github.ref_type == 'tag'", "startsWith(github.ref_name, 'npm-v')")


def _job_bounds(lines: list[str], index: int) -> tuple[int, int]:
    """Return (header line index, end index) of the job that holds line `index`."""
    start = 0
    for number in range(index, -1, -1):
        if JOB_HEADER.match(lines[number]):
            start = number
            break
    end = len(lines)
    for number in range(start + 1, len(lines)):
        if JOB_HEADER.match(lines[number]):
            end = number
            break
    return start, end


def _guard_text(lines: list[str], index: int) -> str:
    """Return the `if:` lines of the job and of the step that holds line `index`."""
    job_start, _ = _job_bounds(lines, index)
    first_step = index
    for number in range(job_start + 1, index + 1):
        if STEP_START.match(lines[number]):
            first_step = number
            break
    step_start = job_start
    for number in range(index, job_start, -1):
        if STEP_START.match(lines[number]):
            step_start = number
            break
    guards = []
    for number in range(job_start + 1, index + 1):
        is_job_level = number < first_step
        is_this_step = number >= step_start
        if "if:" in lines[number] and (is_job_level or is_this_step):
            guards.append(lines[number])
    return "\n".join(guards)


def check_text(name: str, text: str) -> list[str]:
    """Return the error strings for the text of one workflow file."""
    errors: list[str] = []
    lines = text.splitlines()

    tag_lines = [n for n, line in enumerate(lines, 1) if "tags:" in line]
    if not any(TAG_PATTERN.search(lines[n - 1]) for n in tag_lines):
        at = tag_lines[0] if tag_lines else 1
        errors.append(f"{name}:{at}: tag pattern is not npm-v* (rule: tag pattern)")

    if VERSION_CHECK not in text or "package.json" not in text:
        errors.append(f"{name}:1: tag/version check is missing (rule: tag/version check)")

    for index, line in enumerate(lines):
        if PUBLISH.search(line) and "--dry-run" not in line:
            guard = _guard_text(lines, index)
            if not all(part in guard for part in TAG_GUARD):
                errors.append(
                    f"{name}:{index + 1}: npm publish without --dry-run can run on "
                    "workflow_dispatch (rule: publish only on npm-v tag)"
                )
            job_start, job_end = _job_bounds(lines, index)
            block = lines[job_start:job_end]
            if not any(ENVIRONMENT_NPM.match(item) for item in block):
                errors.append(
                    f"{name}:{index + 1}: publish job has no environment: npm "
                    "(rule: environment npm)"
                )

        match = USES.match(line)
        if match:
            ref = match.group(1)
            sha = ref.rpartition("@")[2]
            if "@" not in ref or not FULL_SHA.match(sha):
                errors.append(
                    f"{name}:{index + 1}: action is not pinned by a 40-character sha "
                    "(rule: sha pin)"
                )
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
    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')
    runs-on: ubuntu-24.04
    environment: npm
    steps:
      - name: Publish
        if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')
        run: npm publish --provenance --access public
"""


def self_test() -> int:
    """Check each failure case and the good file. Return 0 when all cases pass."""
    failures = []
    if check_text("good.yml", GOOD):
        failures.append("good file was refused")

    cases = {
        "publish on dispatch": GOOD.replace(
            "        if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')\n"
            "        run: npm publish --provenance",
            "        run: npm publish --provenance",
        ),
        "no environment": GOOD.replace("    environment: npm\n", ""),
        "wrong tag pattern": GOOD.replace("tags: ['npm-v*']", "tags: ['v*']"),
        "no version check": GOOD.replace("npm-v$version", "x$version").replace(
            "package.json", "pkg.json"
        ),
        "unpinned action": GOOD.replace(
            "actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683",
            "actions/checkout@v4",
        ),
    }
    expected_rule = {
        "publish on dispatch": "publish only on npm-v tag",
        "no environment": "environment npm",
        "wrong tag pattern": "tag pattern",
        "no version check": "tag/version check",
        "unpinned action": "sha pin",
    }
    for label, bad in cases.items():
        errors = check_text("bad.yml", bad)
        if not any(expected_rule[label] in error for error in errors):
            failures.append(f"{label}: expected rule '{expected_rule[label]}', got {errors}")

    with tempfile.TemporaryDirectory() as directory:
        path = pathlib.Path(directory) / "bad.yml"
        path.write_text(cases["publish on dispatch"], encoding="utf-8")
        errors = check_text(str(path), path.read_text(encoding="utf-8"))
        if not any(f"{path}:" in error for error in errors):
            failures.append("error does not name the file")

    for failure in failures:
        print(f"self-test FAILED: {failure}", file=sys.stderr)
    if failures:
        return 1
    print("npm workflow self-test: all cases pass")
    return 0


def main(argv: list[str]) -> int:
    """Run the self-test or check one file."""
    if argv == ["--self-test"]:
        return self_test()
    if len(argv) != 1:
        print("usage: check_npm_workflow.py FILE | --self-test", file=sys.stderr)
        return 2
    path = pathlib.Path(argv[0])
    errors = check_text(str(path), path.read_text(encoding="utf-8"))
    for error in errors:
        print(error, file=sys.stderr)
    if errors:
        return 1
    print(f"npm workflow check passed: {path}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
