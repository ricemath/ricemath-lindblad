"""Check public Rust functions for required rustdoc sections using only the standard library."""

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
FUNCTION = re.compile(r"\bpub\s+(?:(?:const|async|unsafe|extern)\s+)*fn\s+((?:r#)?\w+)")
NON_CODE = re.compile(
    r'//[^\n]*|/\*|(?:br|r)(?P<hashes>\#*)"[\s\S]*?"(?P=hashes)'
    r'|"(?:\\.|[^"\\])*"|\'(?:\\.|[^\'\\\n])\'',
)


def mask_non_code(source: str) -> str:
    """Blank comments and literals, preserving offsets and newlines, including nested comments."""
    parts = []
    offset = 0
    while match := NON_CODE.search(source, offset):
        end = match.end()
        if match.group() == "/*":
            depth = 1
            while depth and end < len(source):
                if source.startswith("/*", end):
                    depth += 1
                    end += 2
                elif source.startswith("*/", end):
                    depth -= 1
                    end += 2
                else:
                    end += 1
        parts.extend((source[offset:match.start()],
                      re.sub(r"[^\n]", " ", source[match.start():end])))
        offset = end
    return "".join(parts) + source[offset:]


def attached_docs(source: str, code: str, start: int) -> list[str]:
    """Return the preceding triple-slash block, allowing intervening outer attributes."""
    end = start
    while True:
        while end and source[end - 1].isspace():
            end -= 1
        if not end or code[end - 1] != "]":
            break
        depth = 1
        end -= 1
        while end and depth:
            end -= 1
            depth += {"[": -1, "]": 1}.get(code[end], 0)
        if not end or code[end - 1] != "#":
            return []
        end -= 1
    # Comments are blank in code; use the original text to recover the doc block.
    lines = source[:end].splitlines()
    docs = []
    for line in reversed(lines):
        stripped = line.strip()
        if stripped.startswith("///") and not stripped.startswith("////"):
            docs.append(stripped[3:].strip())
        elif stripped:
            break
    return list(reversed(docs))


def sections(docs: list[str]) -> set[str]:
    """Return level-one headings outside fenced examples."""
    found = set()
    fence = ""
    for line in docs:
        if line.startswith(("```", "~~~")):
            if not fence:
                fence = line[:3]
            elif line.startswith(fence):
                fence = ""
        elif not fence and line.startswith("# "):
            found.add(line[2:].strip())
    return found


def check_source(source: str) -> list[tuple[int, str, list[str]]]:
    """Return line, function name and missing headings for each public function fault."""
    code = mask_non_code(source)
    faults = []
    for match in FUNCTION.finditer(code):
        required = ["Usage", "Examples", "See also"]
        start, angles = match.end(), 0
        while start < len(code):
            char = code[start]
            if char == "(" and not angles:
                break
            if char == "<":
                angles += 1
            elif char == ">" and code[start - 1] != "-":
                angles -= 1
            start += 1
        end, depth = start + 1, 1
        while depth and end < len(code):
            depth += {"(": 1, ")": -1}.get(code[end], 0)
            end += 1
        signature = re.split(r"[;{]", code[end:], maxsplit=1)[0]
        if re.match(r"\s*->\s*(?:\w+::)*Result\s*<", signature):
            required.append("Errors")
        present = sections(attached_docs(source, code, match.start()))
        missing = [heading for heading in required if heading not in present]
        if missing:
            faults.append((source.count("\n", 0, match.start()) + 1, match[1], missing))
    return faults


def main() -> int:
    """Check every src/**/*.rs file; print actionable diagnostics and return a failing status."""
    failed = False
    for path in sorted((ROOT / "src").rglob("*.rs")):
        # Generated forms inherit the documentation of their plain function.
        if "generated" in path.relative_to(ROOT / "src").parts:
            continue
        for line, name, missing in check_source(path.read_text(encoding="utf-8")):
            print(f"{path.relative_to(ROOT)}:{line}: {name}: missing "
                  + ", ".join(f"# {heading}" for heading in missing))
            failed = True
    if not failed:
        print("public function rustdoc sections: ok")
    return int(failed)


if __name__ == "__main__":
    sys.exit(main())
