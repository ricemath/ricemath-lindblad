# Exact numbers use integer fractions or binary-exact decimals; cited: marks data, exact-ok: limits,
# cited-begin/end marks data blocks, exact-ok-begin/end marks constant tables.
"""Check exact decimal values in the Rust files listed in tools/exact_scope.txt."""

import argparse
import re
import sys
from collections.abc import Iterator
from fractions import Fraction
from pathlib import Path

TOKEN = re.compile(
    r"(?P<cutoff>^[ \t]*\#\[cfg\(test\)\][ \t]*\r?$)"
    r"|(?P<block>/\*)"
    r"|(?P<comment>//[^\n]*)"
    r'|(?P<raw>(?:br|cr|r)(?P<hashes>\#*)".*?"(?P=hashes))'
    r'|(?P<string>(?:b|c)?"(?:\\.|[^"\\])*")'
    r"|(?P<char>b?'(?:\\(?:u\{[0-9a-fA-F_]+\}|x[0-9a-fA-F]{2}|.)|[^'\\\n])')"
    r"|(?P<space>\s+)"
    r"|(?P<number>0(?:x[0-9a-fA-F_]+|o[0-7_]+|b[01_]+)(?:[iu](?:8|16|32|64|128|size))?"
    r"|[0-9][0-9_]*(?:\.(?![.a-zA-Z_])[0-9_]*)?"
    r"(?:[eE][+-]?[0-9][0-9_]*)?(?:f(?:32|64)|[iu](?:8|16|32|64|128|size))?)"
    r"|(?P<identifier>[^\W\d]\w*)"
    r"|(?P<range>\.\.=?)|(?P<other>.)",
    re.MULTILINE | re.DOTALL,
)
MARK = re.compile(r"//\s*(cited|exact-ok)(-begin|-end)?\s*(?::(.*))?$")


def block_end(text: str, start: int) -> int:
    """Skip a Rust block comment, including nested block comments."""
    depth = 1
    for match in re.finditer(r"/\*|\*/", text[start:]):
        depth += 1 if match.group() == "/*" else -1
        if depth == 0:
            return start + match.end()
    return len(text)


def tokens(text: str) -> Iterator[tuple[str, str, int]]:
    """Yield Rust tokens with source lines, omitting comments inside literals."""
    offset, line = 0, 1
    while offset < len(text):
        match = TOKEN.match(text, offset)
        assert match is not None
        kind = match.lastgroup
        assert kind is not None
        if kind == "cutoff":
            return
        end = block_end(text, match.end()) if kind == "block" else match.end()
        value = text[offset:end]
        if kind not in {"space", "block", "raw", "string", "char"}:
            yield kind, value, line
        line += value.count("\n")
        offset = end


def permissions(
    items: list[tuple[str, str, int]], path: str,
) -> tuple[set[int], list[str]]:
    """Collect marked source lines and reject marks without a reason or source."""
    active: set[str] = set()
    allowed: set[int] = set()
    errors: list[str] = []
    for kind, value, line in items:
        if active:
            allowed.add(line)
        mark = MARK.fullmatch(value) if kind == "comment" else None
        if mark is None:
            continue
        name, action, reason = mark.groups()
        if action == "-end":
            active.discard(name)
        elif reason is None or not reason.strip():
            errors.append(f"{path}:{line}: mark {name}{action or ''} needs text after colon")
        elif action == "-begin":
            active.add(name)
        else:
            allowed.add(line)
    return allowed, errors


def is_inexact(literal: str) -> bool:
    """Decide decimal exactness using an integer ratio, never a binary float."""
    if literal.startswith(("0x", "0o", "0b")):
        return False
    decimal = re.sub(r"f(?:32|64)$", "", literal).replace("_", "")
    if not any(char in decimal for char in ".eE") and decimal == literal.replace("_", ""):
        return False
    denominator = Fraction(decimal).denominator
    return denominator & (denominator - 1) != 0


def check_text(text: str, path: str) -> list[str]:
    """Return diagnostics for unmarked inexact literals in Rust source."""
    items = list(tokens(text))
    allowed, errors = permissions(items, path)
    previous = ""
    for kind, value, line in items:
        if kind == "number" and previous != "." and line not in allowed and is_inexact(value):
            errors.append(
                f"{path}:{line}: literal {value} is not exact; use a fraction or mark"
            )
        if kind != "comment":
            previous = value
    return errors


def self_test() -> None:
    """Exercise each required accepted and rejected lexical form in memory."""
    passes = (
        "1.0 / 3.0",
        "0.5 + 1.5 + 0.125 + 1e3 + 1e0 + 2.0e1",
        "0.1; // cited: Smith 1990",
        "// cited-begin: Smith 1990\n0.1\n0.2\n// cited-end",
        "1e-18; // exact-ok: stop limit",
        "// exact-ok-begin: formula 4/405\n0.3\n// exact-ok-end",
        "7 + 0xFF + 0b1 + 0o7 + 1_000",
        "pair.0 + pair.1.0; 1..2; 1.max(2); 3u8",
        '"0.1"; // 0.1\n/* 0.1 /* 0.2 */ 0.3 */ r#"0.3"#',
        "3f64 + 2_f32 + 1_000.5",
        "#[cfg(test)]\n0.3",
        "fn f<'a>(x: &'a f64) {}",
        "7u64 + 0xff_u8 + 0b1_u32 + 0o7_isize",
        "pair.0.1 + pair.1.0; 1..=2; 1.abs(); 2_f64",
        "'0'; '.'; '\\n'; '\\x30'; '\\u{30}'; b'1'",
        'b"0.1"; c"0.1"; br##"0.2"##; cr#"0.3"#; r"0.1"',
        '"a\\"0.1"; "multiline\n0.1"; r##"a"# 0.1"##',
        '"#[cfg(test)]"; /* #[cfg(test)] */ 1.0',
        "/*\n// cited:\n/* 0.1 */\n*/ 1.0",
        "// exact-ok-begin: constant generator\n0.1\n0.2\n// exact-ok-end",
        "// cited-begin: outer\n// exact-ok-begin: formula\n// cited-end\n0.1",
        "0.125e-3; // cited: decimal data",
    )
    fails = (
        "0.3333333333333333", "0.1_f64", "0.1f32", "1e-7", "2.5e-3",
        "3.1_41", "1_000.1", "1.1e0", "0.1; // cited:", "0.1; // exact-ok:",
        "// cited-begin:", "// cited-begin: source\n0.2\n// cited-end\n0.1",
        "0.1; // note: cited: x",
        "// exact-ok-begin:", "// exact-ok:   ", "// cited:   ",
        "// exact-ok-begin: formula\n0.2\n// exact-ok-end\n0.1",
        'r##"0.1"##; 0.1',
        "/* // cited: source */ 0.1",
        '"// cited: source"; 0.1',
        "// #[cfg(test)]\n0.1",
        '"\n#[cfg(test)]\n";\n0.1',
        "/*\n#[cfg(test)]\n*/\n0.1",
        "1..0.1", "1..=0.1", "name0.1; 0.1",
    )
    for text in passes:
        assert not check_text(text, "memory.rs"), text
    for text in fails:
        assert check_text(text, "memory.rs"), text
    assert check_text("\n0.3333333333333333", "memory.rs") == [
        "memory.rs:2: literal 0.3333333333333333 is not exact; use a fraction or mark"
    ]
    print("check_exact_numbers self-test: ok")


def main() -> int:
    """Check the repository scope, or run only the in-memory regression cases."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--self-test", action="store_true")
    if parser.parse_args().self_test:
        self_test()
        return 0
    root = Path(__file__).resolve().parent.parent
    errors: list[str] = []
    try:
        paths = (root / "tools/exact_scope.txt").read_text(encoding="utf-8").splitlines()
        for name in filter(None, paths):
            path = root / name
            if not path.is_file():
                errors.append(f"{name}: not a file")
            else:
                errors.extend(check_text(path.read_text(encoding="utf-8"), name))
    except (OSError, UnicodeError) as error:
        errors.append(str(error))
    if errors:
        print("\n".join(errors), file=sys.stderr)
        return 1
    print("check_exact_numbers: ok")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
