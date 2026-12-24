"""Fail when a tracked file is scratch, build output or a compiled binary.

Paths come on standard input, one per line: `git ls-files | check_scratch_files.py --stdin`.
With `--walk`, the paths are every file under the current folder except `target/` and `.git/`
(used in a copy without git). Paths given as arguments are checked as well (self-test).
"""

import fnmatch
import sys
from collections.abc import Iterable
from pathlib import Path

# Glob patterns in gitignore style. A pattern with a slash is anchored at the root;
# one without matches any path component. A trailing slash matches folders only.
SCRATCH_PATTERNS = (
    "*.orig",
    "*.tmp",
    ".grok-write-*",
    ".scratch*/",
    "perl/blib/",
    "perl/pm_to_blib",
    "perl/MYMETA.*",
    "python/build/",
    "obj/",
)
BINARY_SUFFIXES = (".o", ".so", ".a", ".dll", ".exe", ".class", ".pyc")
SKIPPED_FOLDERS = (".git", "target", "__pycache__")


def matches(path: str, pattern: str) -> bool:
    """Return True when the pattern matches the path or one of its folders."""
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


def offending(path: str) -> str | None:
    """Return the reason the path must not be in git, or None when it may stay."""
    if path.endswith(BINARY_SUFFIXES):
        return "compiled binary"
    for pattern in SCRATCH_PATTERNS:
        if matches(path, pattern):
            return "matches scratch or build pattern " + pattern
    return None


def walked_files(root: Path) -> list[str]:
    """Return every file under root, leaving out the skipped folders."""
    files = []
    for item in root.rglob("*"):
        rel = item.relative_to(root)
        if any(part in SKIPPED_FOLDERS for part in rel.parts[:-1]):
            continue
        if item.is_file():
            files.append(rel.as_posix())
    return files


def check(paths: Iterable[str]) -> int:
    """Print each offending path to standard error; return 1 when any is found."""
    bad = [(p, offending(p)) for p in paths if offending(p)]
    for path, reason in bad:
        msg = "gate: tracked file must not be in git: " + path
        print(msg + " (" + str(reason) + ")", file=sys.stderr)
    return 1 if bad else 0


def main(argv: list[str]) -> int:
    """Read the paths from the chosen source and check them."""
    if "--walk" in argv:
        paths = walked_files(Path())
    else:
        paths = [line.strip() for line in sys.stdin if line.strip()]
    paths.extend(a for a in argv if a != "--walk")
    return check(paths)


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
