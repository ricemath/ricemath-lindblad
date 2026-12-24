#!/usr/bin/env python3
"""Fail when a tracked file is scratch, build output or a compiled binary.

Run with no arguments: the list comes from `git ls-files`. In a copy without git the
list is every file under the repository root, except `target/` and `.git/`.
Run with paths as arguments: only those paths are checked (used by the self-test).
"""
import fnmatch
import os
import subprocess
import sys

# Glob patterns, gitignore style: a pattern with a slash is anchored at the root,
# a pattern without one matches any path component. A trailing slash matches directories only.
SCRATCH_PATTERNS = [
    "*.orig",
    "*.tmp",
    ".grok-write-*",
    ".scratch*/",
    "perl/blib/",
    "perl/pm_to_blib",
    "perl/MYMETA.*",
    "python/build/",
    "obj/",
]
BINARY_SUFFIXES = (".o", ".so", ".a", ".dll", ".exe", ".class", ".pyc")


def matches(path, pattern):
    """Return True when the pattern matches the path or one of its directories."""
    dir_only = pattern.endswith("/")
    body = pattern.rstrip("/")
    anchored = "/" in body
    parts = path.split("/")
    last = len(parts) - 1 if dir_only else len(parts)
    for count in range(1, last + 1):
        if anchored:
            if fnmatch.fnmatchcase("/".join(parts[:count]), body):
                return True
        elif fnmatch.fnmatchcase(parts[count - 1], body):
            return True
    return False


def offending(path):
    """Return the reason a tracked path must not be in git, or None."""
    if path.endswith(BINARY_SUFFIXES):
        return "compiled binary"
    for pattern in SCRATCH_PATTERNS:
        if matches(path, pattern):
            return "matches scratch or build pattern " + pattern
    return None


def tracked_files(root):
    try:
        out = subprocess.run(
            ["git", "-C", root, "ls-files", "-z"],
            capture_output=True,
            check=True,
        ).stdout
        return [p for p in out.decode("utf-8").split("\0") if p]
    except (OSError, subprocess.CalledProcessError):
        pass
    files = []
    for dirpath, dirnames, filenames in os.walk(root):
        rel = os.path.relpath(dirpath, root)
        dirnames[:] = [
            d
            for d in dirnames
            if d not in (".git", "target")
            and not (rel == "." and d == "target")
        ]
        for name in filenames:
            full = os.path.join(rel, name) if rel != "." else name
            files.append(full.replace(os.sep, "/"))
    return files


def main(argv):
    if argv:
        paths = argv
    else:
        paths = tracked_files(".")
    bad = []
    for path in paths:
        reason = offending(path)
        if reason:
            bad.append((path, reason))
    for path, reason in bad:
        print("gate: tracked file must not be in git: " + path + " (" + reason + ")", file=sys.stderr)
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
