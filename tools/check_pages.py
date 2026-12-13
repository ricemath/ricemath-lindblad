#!/usr/bin/env python3
"""Check the user pages of the library: docs/pages/functions.md and the pages that copy it.

Standard library only. Use `--self-test` to run the built-in cases."""
import re
import sys
from pathlib import Path

B = "https://github.com/ricemath/ricemath-lindblad/blob/main/"
U = B + "docs/pages/under-construction.md#"
LANGUAGES = (
    "**Languages:** "
    f"[Rust]({B}README.md) | [Go]({B}go/README.md) | [Python]({B}python/README.md) | "
    f"[JavaScript and TypeScript]({B}wasm/js/README.md) | [C]({B}docs/c-api.md) | "
    f"[R (under construction)]({U}r) | [Perl]({B}docs/perl.md) | "
    f"[Java (under construction)]({U}java) | [Ada (under construction)]({U}ada) | "
    f"[Kotlin (under construction)]({U}kotlin) | [Fortran (under construction)]({U}fortran) | "
    f"[MATLAB and Octave]({B}docs/matlab.md) | [C# and .NET (under construction)]({U}csharp) | "
    f"[Excel]({B}docs/excel.md) | [PHP (under construction)]({U}php) | "
    f"[Swift (under construction)]({U}swift) | [Visual Basic (under construction)]({U}vb)"
)
FOOTER = (
    "---\n"
    "**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.\n\n"
    "Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence]"
    f"({B}LICENSE-MIT) or the [Apache Licence 2.0]({B}LICENSE-APACHE), at your option.\n\n"
    "<!-- user-page -->"
)
MARK = "<!-- user-page -->"
BANNED = ["factory-progress", "dev-0", "PLAN.md", "mutants", "lint standard", "fixture",
          "route O", "route X", "not yet published", "names no overlap"]
PAGES = ["README.md", "python/README.md", "wasm/js/README.md", "go/README.md"]
NOT_IN = re.compile(r"^Not in this language: (.*)$", re.M)


def norm(name):
    return name.replace("_", "").lower()


def root_functions(lib):
    names = []
    for m in re.finditer(r"^pub use ([^;]*);", lib, re.M):
        body = m.group(1)
        body = body[body.index("{") + 1:body.rindex("}")] if "{" in body else body.split("::")[-1]
        names += [n.strip() for n in body.split(",")]
    return [n for n in names if re.fullmatch(r"[a-z][a-z0-9_]*", n)]


def sections(text):
    """Map each `###` header to its 'In plain words' paragraph (None when missing)."""
    out = {}
    for m in re.finditer(r"^### (.+?)\n(.*?)(?=^#{1,3} |\Z)", text, re.M | re.S):
        p = re.search(r"^\*\*In plain words:\*\*[ ]*(.*?)(?:\n\n|\Z)", m.group(2), re.M | re.S)
        out[m.group(1).strip().strip("`")] = p.group(0).strip() if p else None
    return out


def check_functions(text, names):
    errs, secs = [], sections(text)
    have = {norm(k.split("::")[-1]): v for k, v in secs.items()}
    for n in names:
        if norm(n) not in secs and norm(n) not in have:
            errs.append(f"no ### header for {n}")
        elif not have.get(norm(n)):
            errs.append(f"no In plain words paragraph for {n}")
    return errs


def check_page(name, text, ref):
    errs = []
    if MARK not in text:
        return errs
    exempt = name.endswith(("functions.md", "under-construction.md"))
    if LANGUAGES not in text:
        errs.append("Languages line missing or changed")
    if FOOTER not in text:
        errs.append("footer missing or changed")
    if not exempt and "## Release notes" not in text:
        errs.append("## Release notes missing")
    body = text.split("\n## Technical notes")[0]
    for b in BANNED:
        if b in body:
            errs.append(f"banned text: {b}")
    skip = {norm(n) for m in NOT_IN.finditer(text) for n in re.split(r"[,\s]+", m.group(1)) if n}
    if name.endswith("under-construction.md"):
        return errs
    secs = {}
    for k, v in sections(text).items():
        secs[norm(re.sub(r"^New", "", k.split("::")[-1].split(".")[-1].rstrip("()")))] = v
    for k, v in ref.items():
        key = norm(k.split("::")[-1])
        got = {norm(h): p for h, p in sections(text).items()}
        got.update(secs)
        if key in got and got[key] != v and got[key] is not None:
            errs.append(f"plain words of {k} differ from functions.md")
        elif key not in got and key not in skip and not k.startswith("Model") and ref.get(k):
            if any(key == norm(x) for x in skip):
                continue
            if text.count(f"### ") and any(norm(h) == key for h in got):
                continue
            errs.append(f"function {k} is not documented and not listed in Not in this language")
    return errs


def run(root):
    root = Path(root)
    names = root_functions((root / "src/lib.rs").read_text())
    fpath = root / "docs/pages/functions.md"
    ftext = fpath.read_text()
    errs = [f"{fpath}: {e}" for e in check_functions(ftext, names)]
    ref = {k: v for k, v in sections(ftext).items() if v}
    pages = [root / p for p in PAGES] + sorted(root.glob("docs/*.md")) + sorted(root.glob("docs/pages/*.md"))
    for p in pages:
        if p.exists():
            errs += [f"{p.relative_to(root)}: {e}" for e in check_page(str(p), p.read_text(), ref)]
    return errs


def self_test():
    para = "**In plain words:** Tells a thing."
    good = f"# t\n\n{LANGUAGES}\n\n### rafter_length\n\n{para}\n\n**Inputs:** x\n\n{FOOTER}\n"
    ref = sections(good)
    assert not check_functions(good, ["rafter_length"])
    assert check_functions(good.replace("### rafter_length", "### other"), ["rafter_length"])
    assert check_functions(good.replace(para, "nothing"), ["rafter_length"])
    page = "# p\n\n" + LANGUAGES + "\n\n### RafterLength\n\n" + para + "\n\n## Release notes\n\n" + FOOTER + "\n"
    assert not check_page("p.md", page, ref), check_page("p.md", page, ref)
    go = page.replace("RafterLength", "NewRafterLength")
    assert not check_page("p.md", go, ref)
    assert check_page("p.md", page.replace("Tells a thing.", "Tells more."), ref)
    assert check_page("p.md", page.replace(FOOTER, MARK), ref)
    assert check_page("p.md", page.replace(LANGUAGES, "x"), ref)
    assert check_page("p.md", page.replace("## Release notes\n", ""), ref)
    assert check_page("p.md", page.replace("## Release", "mutants\n\n## Release"), ref)
    assert not check_page("p.md", page.replace("## Release notes", "## Release notes\n\n## Technical notes\n\nmutants"), ref)
    missing = page.replace("### RafterLength\n\n" + para, "")
    assert check_page("p.md", missing, ref)
    assert not check_page("p.md", missing + "Not in this language: rafter_length\n", ref)
    assert not check_page("p.md", "no marker here", ref)
    print("self-test ok")


if __name__ == "__main__":
    if "--self-test" in sys.argv:
        self_test()
    else:
        errors = run(Path(__file__).resolve().parent.parent)
        print("\n".join(errors) if errors else "pages ok")
        sys.exit(1 if errors else 0)
