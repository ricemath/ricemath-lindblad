"""Check the user pages of the library.

It reads docs/pages/functions.md and the pages that copy it. Standard library only.
Use `--self-test` to run the built-in cases.
"""

import re
import sys
from pathlib import Path

B = "https://github.com/ricemath/ricemath-lindblad/blob/main/"
U = B + "docs/pages/under-construction.md#"
LANGUAGES = (
    "**Languages:** "
    f"[Rust]({B}README.md) | [Go]({B}go/README.md) | [Python]({B}python/README.md) | "
    f"[JavaScript and TypeScript]({B}wasm/js/README.md) | [C]({B}docs/c-api.md) | "
    f"[R]({B}r/README.md) | [Perl]({B}docs/perl.md) | "
    f"[Java]({B}java/README.md) | [Ada (under construction)]({U}ada) | "
    f"[Kotlin]({B}kotlin/README.md) | [Fortran]({B}fortran/README.md) | "
    f"[MATLAB and Octave]({B}docs/matlab.md) | [C# and .NET]({B}csharp/README.md) | "
    f"[Excel]({B}docs/excel.md) | [PHP]({B}php/README.md) | "
    f"[Swift]({B}swift/README.md) | [Visual Basic]({B}vb/README.md) | "
    f"[COBOL]({B}cobol/README.md)"
)
FOOTER = (
    "---\n"
    "**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, "
    "who makes this library.\n\n"
    "Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence]"
    f"({B}LICENSE-MIT) or the [Apache Licence 2.0]({B}LICENSE-APACHE), "
    "at your option.\n\n"
    "<!-- user-page -->"
)
MARK = "<!-- user-page -->"
BANNED = [
    "factory-progress",
    "dev-0",
    "PLAN.md",
    "mutants",
    "lint standard",
    "fixture",
    "route O",
    "route X",
    "not yet published",
    "names no overlap",
]
PAGES = [
    "README.md",
    "python/README.md",
    "wasm/js/README.md",
    "go/README.md",
    "r/README.md",
    "fortran/README.md",
    "cobol/README.md",
    "java/README.md",
    "csharp/README.md",
    "kotlin/README.md",
    "php/README.md",
    "swift/README.md",
    "vb/README.md",
]
PREP = "<!-- package: in preparation -->"
M = re.MULTILINE
MS = re.MULTILINE | re.DOTALL
NOT_IN = re.compile(r"^Not in this language: (.*)$", M)


def norm(name: str) -> str:
    """Return a name in lower case, without `_`, `()` and the path before it."""
    last = re.split(r"::|\.", name.strip().strip("`"))[-1]
    return last.replace("()", "").replace("_", "").lower()


def root_functions(lib: str) -> list[str]:
    """Return the function names of the `pub use` lines of the crate root."""
    names: list[str] = []
    for found in re.finditer(r"^pub use ([^;]*);", lib, M):
        body = found.group(1)
        inner = body[body.index("{") + 1 : body.rindex("}")] if "{" in body else ""
        body = inner or body.rsplit("::", 1)[-1]
        names += [n.strip() for n in body.split(",")]
    return [n for n in names if re.fullmatch(r"[a-z][a-z0-9_]*", n)]


def sections(text: str) -> dict[str, str | None]:
    """Map each `###` header to its "In plain words" paragraph, or None."""
    out: dict[str, str | None] = {}
    plain = r"^\*\*In plain words:\*\*[ ]*(.*?)(?:\n\n|\Z)"
    for found in re.finditer(r"^### (.+?)\n(.*?)(?=^#{1,3} |\Z)", text, MS):
        para = re.search(plain, found.group(2), MS)
        out[found.group(1).strip()] = para.group(0).strip() if para else None
    return out


def check_functions(text: str, names: list[str]) -> list[str]:
    """Check that each root function has a header and a plain-words paragraph."""
    errs: list[str] = []
    have = {norm(k): v for k, v in sections(text).items()}
    for name in names:
        if norm(name) not in have:
            errs.append(f"no ### header for {name}")
        elif not have[norm(name)]:
            errs.append(f"no In plain words paragraph for {name}")
    return errs


def page_sections(text: str) -> dict[str, str | None]:
    """Map the normalised header names of a page to their paragraphs (also without `New`)."""
    out: dict[str, str | None] = {}
    for head, para in sections(text).items():
        key = norm(head)
        out[key] = para
        if key.startswith("new"):
            out.setdefault(key[3:], para)
    return out


def check_page(name: str, text: str, ref: dict[str, str | None]) -> list[str]:
    """Check one page. A page without the user-page line has no fault."""
    if MARK not in text:
        return []
    errs: list[str] = []
    if LANGUAGES not in text:
        errs.append("Languages line missing or changed")
    if FOOTER not in text:
        errs.append("footer missing or changed")
    own = name.endswith(("functions.md", "under-construction.md"))
    if not own and "## Release notes" not in text:
        errs.append("## Release notes missing")
    body = text.partition("\n## Technical notes")[0]
    errs += [f"banned text: {b}" for b in BANNED if b in body]
    if name.endswith("under-construction.md"):
        return errs
    if PREP in text:
        return errs
    skip = {norm(n) for m in NOT_IN.finditer(text) for n in re.split(r"[,\s]+", m.group(1)) if n}
    got = page_sections(text)
    for fname, para in ref.items():
        key = norm(fname)
        if key in got and got[key] != para:
            errs.append(f"plain words of {fname} differ from functions.md")
        elif key not in got and key not in skip:
            errs.append(f"function {fname} is not documented and not in Not in this language")
    return errs


def run(root: Path) -> list[str]:
    """Check functions.md against the crate root and each user page of the repository."""
    names = root_functions((root / "src/lib.rs").read_text())
    # Generated forms share the page of their plain function.
    generated = {
        name
        for path in (root / "src/generated").glob("*.rs")
        for name in re.findall(r"^pub fn (\w+)\(", path.read_text(), M)
    }
    names = [name for name in names if name not in generated]
    ftext = (root / "docs/pages/functions.md").read_text()
    errs = [f"docs/pages/functions.md: {e}" for e in check_functions(ftext, names)]
    ref: dict[str, str | None] = {
        k: v for k, v in sections(ftext).items() if v and not k.startswith("Model")
    }
    pages = [root / p for p in PAGES]
    pages += sorted(root.glob("docs/*.md")) + sorted(root.glob("docs/pages/*.md"))
    for page in pages:
        if page.exists():
            rel = str(page.relative_to(root))
            errs += [f"{rel}: {e}" for e in check_page(rel, page.read_text(), ref)]
    return errs


def self_test() -> None:
    """Run the cases: a good page, and each fault that the check must find."""
    para = "**In plain words:** Tells a thing."
    good = f"# t\n\n{LANGUAGES}\n\n### rafter_length\n\n{para}\n\n**Inputs:** x\n\n{FOOTER}\n"
    ref = sections(good)
    assert not check_functions(good, ["rafter_length"])
    assert check_functions(good.replace("### rafter_length", "### other"), ["rafter_length"])
    assert check_functions(good.replace(para, "nothing"), ["rafter_length"])
    page = f"# p\n\n{LANGUAGES}\n\n### RafterLength\n\n{para}\n\n## Release notes\n\n{FOOTER}\n"
    assert not check_page("p.md", page, ref)
    assert not check_page("p.md", page.replace("RafterLength", "NewRafterLength"), ref)
    assert check_page("p.md", page.replace("Tells a thing.", "Tells more."), ref)
    assert check_page("p.md", page.replace(FOOTER, MARK), ref)
    assert check_page("p.md", page.replace(LANGUAGES, "x"), ref)
    assert check_page("p.md", page.replace("## Release notes\n", ""), ref)
    assert check_page("p.md", page.replace("## Release", "mutants\n\n## Release"), ref)
    tech = page.replace("## Release notes", "## Release notes\n\n## Technical notes\n\nmutants")
    assert not check_page("p.md", tech, ref)
    missing = page.replace(f"### RafterLength\n\n{para}", "")
    assert check_page("p.md", missing, ref)
    assert not check_page("p.md", missing + "Not in this language: rafter_length\n", ref)
    assert not check_page("p.md", "no marker here", ref)
    prep = f"# k\n\n{LANGUAGES}\n\n{PREP}\n\n## Release notes\n\n{FOOTER}\n"
    assert not check_page("k/README.md", prep, ref)
    assert check_page("k/README.md", prep.replace(PREP, ""), ref)
    assert check_page("k/README.md", prep.replace(FOOTER, MARK), ref)
    print("self-test ok")


if __name__ == "__main__":
    if "--self-test" in sys.argv:
        self_test()
    else:
        errors = run(Path(__file__).resolve().parent.parent)
        print("\n".join(errors) if errors else "pages ok")
        sys.exit(1 if errors else 0)
