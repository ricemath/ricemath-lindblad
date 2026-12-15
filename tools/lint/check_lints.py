"""Lint standard v1 check (standard library only): python3 -I tools/lint/check_lints.py.

Rules (ricemath plan file 29, section 1.9):
R1 root Cargo.toml holds the two [workspace.lints.*] tables exactly; every workspace
   Cargo.toml has [lints] workspace = true and no [lints.*] table; src/lib.rs forbids unsafe
   code.
R2 tools/lint/clippy.toml, ruff.toml, clang-tidy.yaml and .cargo/config.toml equal the texts
   below (blank and comment lines ignored); the compilerOptions of tsconfig.lint.json equal.
R3 no allow lint attribute (also in cfg_attr) in .rs files; each expect attribute has a reason;
   no noqa comment in .py files.
R4 per file, the lint names in expect attributes plus the C and Go exception markers, counted,
   equal tools/lint/baseline.txt.
R5 tools/lint/ruff-baseline.toml holds only the extend line and the per-file table; when ruff
   is on PATH, the (file, code) pairs that ruff finds equal the pairs of that table.
R6 --self-test: a copy of the repository passes, and fails after each of three changes.

Prints one line `check_lints: <path>: <fault>` per fault and exits 1, else prints
`lint standard v1: ok, <N> baseline exceptions`.
"""

import asyncio
import json
import pathlib
import re
import shutil
import sys
import tempfile

ROOT = pathlib.Path(__file__).resolve().parent.parent.parent
SKIP = {"target", ".git", "node_modules"}

RUST_TABLE = """[workspace.lints.rust]
rust_2018_idioms = { level = "deny", priority = -1 }
missing_docs = "deny"
missing_debug_implementations = "deny"
unreachable_pub = "deny"
trivial_casts = "deny"
trivial_numeric_casts = "deny"
unused_qualifications = "deny"
unsafe_op_in_unsafe_fn = "deny"
"""
CLIPPY_TABLE = """[workspace.lints.clippy]
all = { level = "deny", priority = -1 }
pedantic = { level = "deny", priority = -1 }
many_single_char_names = "allow"
allow_attributes = "deny"
allow_attributes_without_reason = "deny"
cognitive_complexity = "deny"
dbg_macro = "deny"
expect_used = "deny"
float_cmp_const = "deny"
indexing_slicing = "deny"
lossy_float_literal = "deny"
multiple_unsafe_ops_per_block = "deny"
panic = "deny"
print_stderr = "deny"
print_stdout = "deny"
std_instead_of_core = "deny"
todo = "deny"
undocumented_unsafe_blocks = "deny"
unimplemented = "deny"
unreachable = "deny"
unwrap_used = "deny"
"""
TEXTS = {
    "tools/lint/clippy.toml": """cognitive-complexity-threshold = 20
too-many-lines-threshold = 80
too-many-arguments-threshold = 8
allow-unwrap-in-tests = true
allow-expect-in-tests = true
allow-panic-in-tests = true
allow-indexing-slicing-in-tests = true
allow-print-in-tests = true
""",
    "tools/lint/ruff.toml": """line-length = 100
[lint]
select = ["ALL"]
ignore = ["D203", "D213", "COM812", "ISC001", "N802", "N803", "N806", "PLR2004", "CPY001", \
"INP001", "S101", "T201"]
""",
    "tools/lint/clang-tidy.yaml": """Checks: '-*,bugprone-*,cert-*,clang-analyzer-*,\
performance-*,portability-*,readability-*,-bugprone-easily-swappable-parameters,\
-readability-identifier-length,-readability-magic-numbers,-readability-math-missing-parentheses,\
-readability-uppercase-literal-suffix,-cert-err33-c,\
-clang-analyzer-security.insecureAPI.DeprecatedOrUnsafeBufferHandling'
WarningsAsErrors: '*'
HeaderFilterRegex: 'capi/'
CheckOptions:
  readability-function-cognitive-complexity.Threshold: 20
  readability-function-size.LineThreshold: 80
""",
    ".cargo/config.toml": """[env]
CLIPPY_CONF_DIR = { value = "tools/lint", relative = true }
""",
}
TSCONFIG_OPTIONS = {
    "strict": True, "allowJs": True, "checkJs": True, "noEmit": True, "noUnusedLocals": True,
    "noUnusedParameters": True, "noImplicitReturns": True, "noFallthroughCasesInSwitch": True,
    "exactOptionalPropertyTypes": True, "noImplicitOverride": True, "target": "es2022",
    "lib": ["es2022", "dom"], "module": "nodenext", "moduleResolution": "nodenext", "types": [],
}
# Marker texts are built from parts, so that this file does not hold them itself.
MARKERS = ["NO" + "LINTNEXTLINE", "NO" + "LINT", "cppcheck" + "-suppress", "//" + "nolint:"]
NOQA = "#" + " noqa"
FORBID = "#![forbid(" + "unsafe_code)]"
# The feature `simd` (off by default) lifts the ban to a deny;
# the module src/simd/x86_64.rs has the reason.
SIMD_FORBID = ('#![cfg_attr(not(feature = "simd"), forbid(' + "unsafe_code))]",
               '#![cfg_attr(feature = "simd", deny(' + "unsafe_code))]")
ATTR = re.compile(r"#!?\[\s*(?:cfg_attr\s*\([^\]]*?)?\b(allow|expect)\s*\(", re.DOTALL)


def files(root: pathlib.Path, suffixes: set[str]) -> list[pathlib.Path]:
    """Return the files with these suffixes, skipping target/, .git/ and node_modules/."""
    out = []
    for p in sorted(root.rglob("*")):
        rel = p.relative_to(root)
        if p.is_file() and p.suffix in suffixes and not SKIP.intersection(rel.parts):
            out.append(p)
    return out


def meaningful(text: str) -> list[str]:
    """Return the lines that are not blank and not comments, stripped of the line end."""
    joined = text.replace("\\\n", "")
    return [ln.rstrip() for ln in joined.splitlines()
            if ln.strip() and not ln.lstrip().startswith("#")]


def table(text: str, header: str) -> list[str]:
    """Return the meaningful lines of a TOML table, the header line included."""
    lines = text.splitlines()
    if header not in lines:
        return []
    start = lines.index(header)
    end = next((i for i in range(start + 1, len(lines)) if lines[i].startswith("[")), len(lines))
    return meaningful("\n".join(lines[start:end]))


def rule_1(root: pathlib.Path, faults: list[str]) -> None:
    """Check the lint tables, the member [lints] tables and the unsafe-code ban."""
    cargo = (root / "Cargo.toml").read_text(encoding="utf-8")
    for want in (RUST_TABLE, CLIPPY_TABLE):
        header = want.splitlines()[0]
        if table(cargo, header) != meaningful(want):
            faults.append(f"Cargo.toml: {header} differs from lint standard v1")
    for path in files(root, {".toml"}):
        if path.name != "Cargo.toml":
            continue
        text = path.read_text(encoding="utf-8")
        rel = path.relative_to(root)
        if table(text, "[lints]") != ["[lints]", "workspace = true"]:
            faults.append(f"{rel}: needs [lints] with workspace = true only")
        if re.search(r"^\[lints\.", text, re.MULTILINE):
            faults.append(f"{rel}: has its own [lints.*] table")
    lib = root / "src" / "lib.rs"
    text = lib.read_text(encoding="utf-8")
    if FORBID not in text and not all(m in text for m in SIMD_FORBID):
        faults.append("src/lib.rs: needs " + FORBID)


def rule_2(root: pathlib.Path, faults: list[str]) -> None:
    """Check the lint configuration texts."""
    for rel, want in TEXTS.items():
        path = root / rel
        if not path.is_file():
            faults.append(f"{rel}: missing")
        elif meaningful(path.read_text(encoding="utf-8")) != meaningful(want):
            faults.append(f"{rel}: differs from lint standard v1")
    ts = root / "tools" / "lint" / "tsconfig.lint.json"
    try:
        options = json.loads(ts.read_text(encoding="utf-8")).get("compilerOptions")
    except (OSError, ValueError):
        options = None
    if options != TSCONFIG_OPTIONS:
        faults.append("tools/lint/tsconfig.lint.json: compilerOptions differ from lint standard v1")


def attributes(text: str) -> list[tuple[str, str]]:
    """Return (kind, attribute text) of each allow or expect lint attribute."""
    out = []
    for m in ATTR.finditer(text):
        depth, i = 0, m.end() - 1
        while i < len(text):
            depth += {"(": 1, ")": -1}.get(text[i], 0)
            if depth == 0:
                break
            i += 1
        out.append((m.group(1), text[m.end() : i]))
    return out


def lint_names(body: str) -> int:
    """Return the count of lint names in an expect attribute body (before `reason`)."""
    head = body.split("reason", 1)[0]
    return len([p for p in head.split(",") if re.fullmatch(r"\s*[\w:]+\s*", p)])


def rule_3_4(root: pathlib.Path, faults: list[str]) -> dict[str, int]:
    """Check the allow, expect and noqa rules; return the exception count per file."""
    counts: dict[str, int] = {}
    for path in files(root, {".rs", ".c", ".h", ".go", ".py"}):
        rel = str(path.relative_to(root))
        text = path.read_text(encoding="utf-8")
        if path.suffix == ".py":
            if NOQA in text:
                faults.append(f"{rel}: holds a noqa comment")
            continue
        n = sum(text.count(m) for m in MARKERS if m != "NO" + "LINT")
        n += len(re.findall(r"NO" + r"LINT(?!NEXTLINE)", text))
        if path.suffix == ".rs":
            for kind, body in attributes(text):
                if kind == "allow":
                    faults.append(f"{rel}: holds an allow lint attribute")
                elif 'reason = "' not in body:
                    faults.append(f"{rel}: an expect attribute has no reason")
                else:
                    n += lint_names(body)
        if n:
            counts[rel] = n
    return counts


def read_baseline(root: pathlib.Path, faults: list[str]) -> dict[str, int]:
    """Return the counts of tools/lint/baseline.txt."""
    out = {}
    for line in (root / "tools" / "lint" / "baseline.txt").read_text(encoding="utf-8").splitlines():
        if not line.strip() or line.startswith("#"):
            continue
        parts = line.split()
        if len(parts) != 2 or not parts[1].isdigit():
            faults.append(f"tools/lint/baseline.txt: bad line {line!r}")
            continue
        out[parts[0]] = int(parts[1])
    return out


async def run_captured(cmd: list[str], cwd: pathlib.Path) -> tuple[int, str, str]:
    """Run a command in cwd; return its exit code, stdout and stderr as text."""
    proc = await asyncio.create_subprocess_exec(
        *cmd, cwd=cwd, stdout=asyncio.subprocess.PIPE, stderr=asyncio.subprocess.PIPE)
    out, err = await proc.communicate()
    return (proc.returncode if proc.returncode is not None else -1,
            out.decode("utf-8", "replace"), err.decode("utf-8", "replace"))


def ruff_pairs(root: pathlib.Path, faults: list[str]) -> set[tuple[str, str]] | None:
    """Return the (file, code) pairs of ruff over tools/ and tests/, or None without ruff."""
    ruff = shutil.which("ruff")
    if ruff is None:
        return None
    targets = [str(p.relative_to(root)) for p in files(root, {".py"})
               if p.relative_to(root).parts[0] in {"tools", "tests"}]
    if not targets:
        return set()
    cmd = [ruff, "check", "--config", "tools/lint/ruff.toml", "--output-format", "json",
           *targets]
    code, out, err = asyncio.run(run_captured(cmd, root))
    if code not in (0, 1):
        faults.append(f"ruff: exited {code}: {err.strip()[:200]}")
        return set()
    try:
        found = json.loads(out)
    except ValueError:
        faults.append(f"ruff: no JSON output: {err.strip()[:200]}")
        return set()
    return {(str(pathlib.Path(f["filename"]).resolve().relative_to(root.resolve())), f["code"])
            for f in found}


def rule_5(root: pathlib.Path, faults: list[str]) -> None:
    """Check the ruff baseline file and, with ruff, its pairs."""
    text = (root / "tools" / "lint" / "ruff-baseline.toml").read_text(encoding="utf-8")
    lines = meaningful(text)
    if lines[:2] != ['extend = "ruff.toml"', "[lint.extend-per-file-ignores]"]:
        faults.append("tools/lint/ruff-baseline.toml: must start with the extend line and"
                      " [lint.extend-per-file-ignores]")
        return
    listed = set()
    for line in lines[2:]:
        m = re.fullmatch(r'"([^"]+)"\s*=\s*\[(.*)\]', line)
        if m is None:
            faults.append(f"tools/lint/ruff-baseline.toml: bad line {line!r}")
            continue
        listed |= {(m.group(1), c) for c in re.findall(r'"([A-Z]+[0-9]+)"', m.group(2))}
    found = ruff_pairs(root, faults)
    if found is not None and found != listed:
        for rel, code in sorted(found - listed):
            faults.append(f"{rel}: ruff {code} is not in tools/lint/ruff-baseline.toml")
        for rel, code in sorted(listed - found):
            faults.append(f"{rel}: ruff {code} is in the baseline but does not fire")


def check(root: pathlib.Path) -> tuple[list[str], int]:
    """Run R1 to R5 on a repository; return the faults and the baseline total."""
    faults: list[str] = []
    rule_1(root, faults)
    rule_2(root, faults)
    counts = rule_3_4(root, faults)
    baseline = read_baseline(root, faults)
    faults.extend(f"{rel}: {counts.get(rel, 0)} lint exceptions, tools/lint/baseline.txt"
                  f" says {baseline.get(rel, 0)}"
                  for rel in sorted(set(counts) | set(baseline))
                  if counts.get(rel, 0) != baseline.get(rel, 0))
    rule_5(root, faults)
    return faults, sum(baseline.values())


def self_test() -> list[str]:
    """Return the faults of the self test (R6): one pass and three failing changes."""
    out = []
    with tempfile.TemporaryDirectory() as tmp:
        copy = pathlib.Path(tmp) / "repo"
        shutil.copytree(ROOT, copy, ignore=shutil.ignore_patterns(*SKIP))
        if check(copy)[0]:
            out.append("self-test: the copy of the repository does not pass")
        lib, cargo = copy / "src" / "lib.rs", copy / "Cargo.toml"
        changes = [
            (lib, lambda t: t + "\n#[allow(dead_code)]\nconst _X: u8 = 0;\n", "an allow"),
            (cargo, lambda t: t.replace('pedantic = { level = "deny"',
                                        'pedantic = { level = "warn"'), "pedantic set to warn"),
            (lib, lambda t: t + '\n#[expect(clippy::unwrap_used, reason = "x")]\n'
             'const _Y: u8 = 0;\n', "an expect that is not in the baseline"),
        ]
        for path, change, what in changes:
            before = path.read_text(encoding="utf-8")
            path.write_text(change(before), encoding="utf-8")
            if not check(copy)[0]:
                out.append(f"self-test: {what} is not found")
            path.write_text(before, encoding="utf-8")
    return out


def main() -> int:
    """Run the check (or the self test with --self-test); return the exit code."""
    if sys.argv[1:] == ["--self-test"]:
        faults = self_test()
        total = None
    else:
        faults, total = check(ROOT)
    for f in faults:
        print(f"check_lints: {f}")
    if faults:
        return 1
    if total is None:
        print("lint standard v1: self-test ok")
    else:
        print(f"lint standard v1: ok, {total} baseline exceptions")
    return 0


if __name__ == "__main__":
    sys.exit(main())
