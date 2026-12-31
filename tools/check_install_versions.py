"""Check install commands and reject stale registry absence statements."""

import re
import sys
from pathlib import Path

INSTALL = re.compile(r"\b(?:pip|npm)\s+install\b", re.IGNORECASE)
PIN = re.compile(r"(?:==|@)\s*v?\d+(?:\.\d+){1,2}(?:[-+][\w.-]+)?\b")
REGISTRIES = ("NuGet", "Maven Central", "npm", "CPAN", "PyPI", "crates.io")
PAGE_ROOTS = (
    "README.md",
    "docs",
    "csharp",
    "java",
    "kotlin",
    "perl",
    "vb",
    "wasm",
    "python",
    "excel",
    "excel-xll",
    "go",
    "php",
    "swift",
    "matlab",
    "fortran",
    "cobol",
    "r",
)
IGNORED_DOCS = {"sources", "sverif", "mutants", "worker-notes", "bibliography", "methods"}


def check_text(name: str, text: str) -> list[str]:
    """Return install-version and stale registry text errors for one page."""
    errors = [
        f"{name}:{number}: pip/npm install line names a version"
        for number, line in enumerate(text.splitlines(), 1)
        if INSTALL.search(line) and PIN.search(line)
    ]
    for number, line in enumerate(text.splitlines(), 1):
        lowered = line.lower()
        if line.lstrip().startswith("|") and "not on pypi" in lowered:
            continue
        has_absence = (
            "not on " in lowered
            or "not yet on " in lowered
            or "not in " in lowered
            or "in no registry" in lowered
            or "no registry release" in lowered
        )
        if has_absence and any(registry.lower() in lowered for registry in REGISTRIES):
            errors.append(f"{name}:{number}: stale registry absence text")
    return errors


def check_paths(paths: list[str]) -> list[str]:
    """Check requested Markdown files and directories for install text errors."""
    errors = []
    for raw in paths:
        path = Path(raw)
        candidates = sorted(path.rglob("*.md")) if path.is_dir() else [path]
        for candidate in candidates:
            if candidate.parent.name in IGNORED_DOCS:
                continue
            errors.extend(check_text(str(candidate), candidate.read_text(encoding="utf-8")))
    return errors


def self_test() -> int:
    """Verify that install pins and stale registry statements are rejected."""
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
    stale = check_text("example.md", "The package is not on NuGet yet.")
    if stale != ["example.md:1: stale registry absence text"]:
        failures.append(("stale registry text", stale))
    for label, sentence in (
        ("maven absence", "The library is not in Maven Central yet."),
        ("cpan absence", "The module is not yet on CPAN."),
        ("npm absence", "The package is not yet on npm."),
    ):
        found = check_text("example.md", sentence)
        if found != ["example.md:1: stale registry absence text"]:
            failures.append((label, found))
    fallback = check_text(
        "example.md", "If the registry does not have this version, build it from the source."
    )
    if fallback:
        failures.append(("source fallback", fallback))
    for label, errors in failures:
        print(f"self-test failed: {label}: {errors}", file=sys.stderr)
    failed = bool(failures)
    if not failed:
        print("install text check self-test: all cases pass")
    return int(failed)


def main(argv: list[str]) -> int:
    """Run the checker on supplied paths or the standard user pages."""
    if argv == ["--self-test"]:
        return self_test()
    errors = check_paths(argv or list(PAGE_ROOTS))
    if errors:
        print("\n".join(errors), file=sys.stderr)
        return 1
    print("install texts: no pins or stale registry absence statements")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
