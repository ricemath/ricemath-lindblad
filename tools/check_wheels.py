"""Gate check of .github/workflows/wheels.yml: the py-v* publish job and its pins.

Usage: python3 -I tools/check_wheels.py .github/workflows/wheels.yml
Exits 1 and prints each failure on stderr; prints a summary line on success.
"""
import re
import sys

path = sys.argv[1]
text = open(path, encoding="utf-8").read()
lines = text.splitlines()
errors = []

# Trigger: py-v* tags and workflow_dispatch only; no v* tag trigger.
on_block = re.search(r"^on:\n((?:[ \t].*\n?)*)", text, re.M)
on_text = on_block.group(1) if on_block else ""
if "py-v*" not in on_text:
    errors.append("no py-v* tag trigger")
if re.search(r"(?<![-\w])v\*", on_text):
    errors.append("a v* tag trigger is present")
if "workflow_dispatch" not in on_text:
    errors.append("workflow_dispatch trigger missing")

# Jobs are the keys indented two spaces under the top-level jobs: key.
jobs = {}
current = None
in_jobs = False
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
            continue
        if current is not None:
            jobs[current].append(line)

if "publish" not in jobs:
    errors.append("no publish job")
else:
    body = "\n".join(jobs["publish"])
    build_jobs = [name for name in jobs if name != "publish"]
    if not build_jobs:
        errors.append("no build job")
    needs = re.search(r"^    needs:\s*(.+)$", body, re.M)
    needed = set()
    if needs:
        raw = needs.group(1).strip()
        if raw.startswith("["):
            needed = {x.strip() for x in raw.strip("[]").split(",")}
        else:
            needed = {raw}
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

# id-token: write only in publish.
for name, job_lines in jobs.items():
    if name != "publish" and any("id-token" in line for line in job_lines):
        errors.append(f"job {name} has id-token")
top = lines[: lines.index("jobs:")] if "jobs:" in lines else lines
if any("id-token" in line for line in top):
    errors.append("top-level permissions have id-token")

# Every uses: line is pinned to a 40-hex commit with a version comment.
for n, line in enumerate(lines, 1):
    stripped = line.strip()
    if re.match(r"^(-\s+)?uses:", stripped):
        if not re.search(r"@[0-9a-f]{40}\s+#\s*\S+", stripped):
            errors.append(f"line {n} uses: is not pinned to 40 hex with a version comment")

if errors:
    for e in errors:
        print(f"gate: wheels.yml: {e}", file=sys.stderr)
    sys.exit(1)
print("wheels.yml: publish job, trigger and pins checked")
