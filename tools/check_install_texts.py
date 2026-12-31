"""Reject stale statements that say a package is absent from a registry."""

import sys
from pathlib import Path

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
    """Return line-specific errors for stale registry absence statements."""
    errors = []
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
    """Check Markdown user pages under the supplied paths."""
    errors = []
    for raw in paths:
        path = Path(raw)
        candidates = [path] if path.is_file() else sorted(path.rglob("*.md"))
        for candidate in candidates:
            if candidate.parent.name in IGNORED_DOCS:
                continue
            errors.extend(check_text(str(candidate), candidate.read_text(encoding="utf-8")))
    return errors


def self_test() -> int:
    """Check that stale registry text fails and names its page."""
    errors = check_text("example.md", "The package is not on NuGet yet.")
    if errors != ["example.md:1: stale registry absence text"]:
        print(f"self-test failed: stale text was not named: {errors}", file=sys.stderr)
        return 1
    if check_text("example.md", "If the registry does not have this version, build it from the source."):
        print("self-test failed: install fallback sentence was rejected", file=sys.stderr)
        return 1
    print("install text check self-test: all cases pass")
    return 0


def main(argv: list[str]) -> int:
    """Run the checker on supplied paths or the user pages."""
    if argv == ["--self-test"]:
        return self_test()
    errors = check_paths(argv or list(PAGE_ROOTS))
    if errors:
        print("\n".join(errors), file=sys.stderr)
        return 1
    print("install texts: no stale registry absence statements")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
