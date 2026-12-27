"""Reject registry version pins on pip and npm install command lines."""

import re
import sys
from pathlib import Path

INSTALL = re.compile(r"\b(?:pip|npm)\s+install\b", re.IGNORECASE)
PIN = re.compile(r"(?:==|@)\s*v?\d+(?:\.\d+){1,2}(?:[-+][\w.-]+)?\b")
PAGES = (
    "README.md",
    "python/README.md",
    "wasm/js/README.md",
    "go/README.md",
    "perl/README.md",
    "docs",
)


def check_text(name: str, text: str) -> list[str]:
    """Return install-version pin errors found in one text file."""
    return [
        f"{name}:{number}: pip/npm install line names a version"
        for number, line in enumerate(text.splitlines(), 1)
        if INSTALL.search(line) and PIN.search(line)
    ]


def check_paths(paths: list[str]) -> list[str]:
    """Check the requested Markdown files and directories for version pins."""
    errors = []
    for raw in paths:
        path = Path(raw)
        candidates = sorted(path.rglob("*.md")) if path.is_dir() else [path]
        for candidate in candidates:
            errors.extend(check_text(str(candidate), candidate.read_text(encoding="utf-8")))
    return errors


def self_test() -> int:
    """Verify that pinned pip and npm commands are rejected."""
    cases = (
        ("pip pin", "pip install package==0.0.0"),
        ("npm pin", "npm install package@0.0.0"),
        ("unpinned", "npm install package"),
    )
    failures = [
        (label, check_text("test.md", line))
        for label, line in cases
        if bool(check_text("test.md", line)) != (label != "unpinned")
    ]
    for label, errors in failures:
        print(f"self-test failed: {label}: {errors}", file=sys.stderr)
    failed = bool(failures)
    if not failed:
        print("install version check self-test: all cases pass")
    return int(failed)


def main(argv: list[str]) -> int:
    """Run the checker on supplied paths or the standard user pages."""
    if argv == ["--self-test"]:
        return self_test()
    errors = check_paths(argv or list(PAGES))
    if errors:
        print("\n".join(errors), file=sys.stderr)
        return 1
    print("install lines: no pip or npm version pins")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
