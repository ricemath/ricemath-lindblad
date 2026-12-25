"""Register of sources and methods for every public function (standard library only).

`--check` fails, with the name and what to write, when the register is not true.
`--write` makes the generated files: works.bib, the bibliography page, the `# References`
part of each rustdoc, the Sources lines of the functions page and one README line.
`--root DIR` works on another tree (the tests use it). See docs/bibliography/README.md.
"""

import argparse
import re
import sys
import tomllib
from pathlib import Path

KINDS = {"published", "textbook", "derived", "definition", "algorithm", "constants", "same-as"}
READS = {"direct": 2, "via": 1, "none": 0}
ROLES = {"formula", "algorithm", "constants", "range", "see-also"}
LABELS = ("What it calculates", "Equation", "Steps", "Range and errors")
LAST_LABEL = {"derived": "Derivation", "definition": "Definition"}
READ_WORDS = {
    "direct": "read in the original by the author of the spec",
    "via": "taken from another work that was read",
    "none": "nobody read this work; only its publication data are checked",
}
PAGE = "https://github.com/ricemath/ricemath-lindblad/blob/main/"


def load(path: Path) -> dict:
    """Read a TOML file; a missing file is an empty table."""
    return tomllib.loads(path.read_text(encoding="utf-8")) if path.is_file() else {}


def public_functions(root: Path) -> dict[str, Path]:
    """Return `name` or `Type::name` for each public function of src/, with its file."""
    found: dict[str, Path] = {}
    for path in sorted((root / "src").rglob("*.rs")):
        owner, skip = None, False
        for line in path.read_text(encoding="utf-8").splitlines():
            if re.match(r"^(pub(\([a-z]+\))? )?mod \w+ \{", line):
                skip = True
            elif line.startswith("}"):
                skip, owner = False, None
            elif line.startswith("impl") and " for " not in line and not skip:
                match = re.match(r"^impl\s*(?:<[^{]*?>)?\s*(\w+)", line)
                owner = match.group(1) if match else None
            fn = re.match(r"^(\s*)pub (?:const )?fn (\w+)", line)
            if fn and not skip:
                if not fn.group(1):
                    found[fn.group(2)] = path
                elif owner:
                    found[f"{owner}::{fn.group(2)}"] = path
    return found


def slug(heading: str) -> str:
    """Return the anchor of a markdown heading."""
    return re.sub(r"[^a-z0-9 _-]", "", heading.strip().lower()).replace(" ", "-")


def section(root: Path, method: str) -> str | None:
    """Return the text of the method section named `docs/methods/<module>.md#<anchor>`."""
    file, _, anchor = method.partition("#")
    path = root / file
    if not path.is_file():
        return None
    text, start, level = path.read_text(encoding="utf-8").splitlines(), None, 0
    for number, line in enumerate(text):
        head = re.match(r"^(#{1,6}) (.+)$", line)
        if start is None and head and slug(head.group(2)) == anchor:
            start, level = number, len(head.group(1))
        elif start is not None and head and len(head.group(1)) <= level:
            return "\n".join(text[start:number])
    return None if start is None else "\n".join(text[start:])


class Register:
    """The two tables, the gap lists and the public functions of one tree."""

    def __init__(self, root: Path) -> None:
        """Read the tables, the gap lists and src/ of the tree at `root`."""
        self.root = root
        bib = root / "docs/bibliography"
        self.works = load(bib / "works.toml")
        self.funcs = load(bib / "functions.toml")
        self.public = public_functions(root)
        self.gaps: dict[str, str] = {}
        gap_file = root / "docs/missing-citations.txt"
        for line in gap_file.read_text(encoding="utf-8").splitlines() if gap_file.is_file() else []:
            if line.strip():
                name, _, reason = line.partition("\t")
                self.gaps[name] = reason
        first = bib / "first-gaps.txt"
        self.first = set(first.read_text(encoding="utf-8").split()) if first.is_file() else set()

    def entry(self, name: str) -> tuple[str, dict] | None:
        """Return the entry key and table of a public function (`Type::*` covers accessors)."""
        if name in self.funcs:
            return name, self.funcs[name]
        wild = name.partition("::")[0] + "::*"
        return (wild, self.funcs[wild]) if "::" in name and wild in self.funcs else None

    def complete(self, name: str, seen: tuple = ()) -> bool:
        """Say whether the function is complete by the rule of the README."""
        found = self.entry(name)
        if not found or name in seen:
            return False
        key, entry = found
        kind = entry.get("kind")
        if kind == "same-as":
            return self.complete(entry.get("of", ""), (*seen, name))
        if kind in ("definition", "derived"):
            return self.section_faults(key, entry) == []
        return any(
            r.get("read") in ("direct", "via") and r.get("locator") not in (None, "", "missing")
            for r in entry.get("refs", [])
        )

    def section_faults(self, key: str, entry: dict) -> list[str]:
        """Return the faults of the method section of one entry."""
        method = entry.get("method")
        if not method:
            return [f'{key}: write method = "docs/methods/<module>.md#<heading>"']
        text = section(self.root, method)
        if text is None:
            return [f"{key}: heading missing for {method}; write the section"]
        last = LAST_LABEL.get(str(entry.get("kind")), "Source")
        need = [x for x in (*LABELS, last) if not re.search(rf"^\*\*{x}\.\*\*", text, re.MULTILINE)]
        return [f"{key}: section {method} lacks the paragraph **{x}.**" for x in need]

    def rank(self, work: str) -> int:
        """Return the strongest `read` of a work over all refs."""
        return max(
            (
                READS.get(r.get("read"), 0)
                for e in self.funcs.values()
                for r in e.get("refs", [])
                if r.get("work") == work
            ),
            default=0,
        )

    def faults(self) -> list[str]:
        """Return every fault of the register."""
        out: list[str] = []
        for key, entry in self.funcs.items():
            base = key.partition("::")[0]
            if key.endswith("::*"):
                if not any(n.startswith(base + "::") for n in self.public):
                    out.append(f"{key}: no public function of that type in src/; remove the entry")
            elif key not in self.public:
                out.append(f"{key}: not in src/; remove the entry or write the right name")
            out += self.entry_faults(key, entry)
        return out + self.gap_faults() + self.spec_faults()

    def gap_faults(self) -> list[str]:
        """Return the faults of the gap lists and of the works table."""
        out: list[str] = []
        for name in self.public:
            if not self.entry(name) and name not in self.gaps:
                out.append(
                    f"{name}: public function without an entry; write one in "
                    "functions.toml, or add a line to docs/missing-citations.txt"
                )
            elif self.entry(name) and not self.complete(name) and name not in self.gaps:
                out.append(
                    f"{name}: not complete; write `{name}<TAB>reason` in docs/missing-citations.txt"
                )
            elif self.entry(name) and self.complete(name) and name in self.gaps:
                out.append(f"{name}: complete but in docs/missing-citations.txt; remove the line")
        for name in self.gaps:
            if name not in self.public:
                out.append(f"{name}: in the gap list but not in src/; remove the line")
            if name not in self.first:
                out.append(
                    f"{name}: not in docs/bibliography/first-gaps.txt; "
                    "that list only gets shorter, close the gap instead"
                )
        out += [
            f"{name}: in first-gaps.txt but not in src/; remove the line"
            for name in self.first - set(self.public)
        ]
        out += [
            f"works.toml [{key}]: write {field}"
            for key, work in self.works.items()
            for field in ("kind", "authors", "title", "year", "checked")
            if field not in work
        ]
        return out

    def entry_faults(self, key: str, entry: dict) -> list[str]:
        """Return the faults of one function entry."""
        out: list[str] = []
        kind = entry.get("kind")
        if kind not in KINDS:
            return [f"{key}: kind must be one of {sorted(KINDS)}"]
        if kind == "same-as":
            if entry.get("of") not in self.public:
                out.append(f"{key}: `of` must name a public function")
            if entry.get("refs"):
                out.append(f"{key}: a same-as entry has no refs; remove them")
            return out
        out += self.section_faults(key, entry)
        for ref in entry.get("refs", []):
            out += self.ref_faults(key, ref)
        return out

    def ref_faults(self, key: str, ref: dict) -> list[str]:
        """Return the faults of one ref of an entry."""
        out: list[str] = []
        work, read = ref.get("work"), ref.get("read")
        if work not in self.works:
            out.append(f"{key}: ref names work {work!r} that is not in works.toml")
        if read not in READS:
            out.append(f"{key}: ref {work}: read must be direct, via or none")
        if ref.get("role") not in ROLES:
            out.append(f"{key}: ref {work}: role must be one of {sorted(ROLES)}")
        if read == "via" and ref.get("via") not in self.works:
            out.append(f"{key}: ref {work}: read is via; write via = <key of the work read>")
        locator = ref.get("locator", "")
        if read in ("direct", "via") and locator in ("", "missing"):
            out.append(f"{key}: ref {work}: a {read} ref needs a locator that was read")
        if read == "none" and locator != "missing":
            out.append(f'{key}: ref {work}: read is none; write locator = "missing"')
        return out

    def spec_faults(self) -> list[str]:
        """Return the faults of spec citations that say more than the register."""
        out: list[str] = []
        for path in sorted((self.root / "spec").glob("*.yaml")):
            text = path.read_text(encoding="utf-8")
            for block in re.split(r"^  - source:", text, flags=re.MULTILINE)[1:]:
                work = re.search(r"^\s+work:\s*(\S+)", block, re.MULTILINE)
                read = re.search(r"^\s+read:\s*(\S+)", block, re.MULTILINE)
                if work and work.group(1) not in self.works:
                    out.append(f"{path.name}: citation work {work.group(1)} is not in works.toml")
                elif work and read and READS.get(read.group(1), 0) > self.rank(work.group(1)):
                    out.append(
                        f"{path.name}: citation {work.group(1)} says read: {read.group(1)};"
                        " the register says less"
                    )
        return out

    # ----- generated text -----

    def author_text(self, work: dict) -> str:
        """Return 'A and B' form of the authors."""
        names = work.get("authors", [])
        return " and ".join(names) if len(names) < 3 else f"{names[0]} and others"

    def citation(self, key: str) -> str:
        """Return one line of publication data."""
        work = self.works.get(key, {})
        where = work.get("container", "")
        for part in ("volume", "issue", "pages"):
            if part in work:
                where += (
                    f" {work[part]}"
                    if part == "volume"
                    else f" ({work[part]})"
                    if part == "issue"
                    else f", {work[part]}"
                )
        if "publisher" in work:
            where = (where + ", " if where else "") + work["publisher"]
        text = f"{self.author_text(work)} ({work.get('year')}), {work.get('title')}"
        return (
            text
            + (f", {where.strip()}" if where.strip() else "")
            + (f", doi {work['doi']}" if "doi" in work else "")
        )

    def status(self, name: str) -> str:
        """Return the one-line state of a function."""
        found = self.entry(name)
        if not found:
            return f"open: {self.gaps.get(name, 'no entry')}"
        if self.complete(name):
            return "complete"
        return f"open: {self.gaps.get(name, 'see docs/missing-citations.txt')}"

    def summary(self, name: str) -> str:
        """Return the plain-words sources sentence of a function."""
        entry = (self.entry(name) or (name, {}))[1]
        kind = entry.get("kind")
        if kind == "same-as":
            return f"the same calculation as {entry.get('of')}"
        parts = []
        if kind == "definition":
            parts.append("a definition, written out in the method page")
        elif kind == "derived":
            parts.append("derived in this repository, the derivation is in the method page")
        for ref in entry.get("refs", []):
            work = self.works.get(ref.get("work"), {})
            word = {"direct": "read", "via": "read through another work", "none": "not read"}
            parts.append(
                f"{ref.get('role')}: {self.author_text(work)} ({work.get('year')}), "
                f"{word.get(ref.get('read'), '?')}"
            )
        return "; ".join(parts) if parts else "no source named"

    def rustdoc(self, name: str) -> list[str]:
        """Return the lines of the `# References` section of a function."""
        entry = (self.entry(name) or (name, {}))[1]
        lines = ["# References", ""]
        if entry.get("kind") == "same-as":
            lines.append(f"Same calculation as `{entry.get('of')}`.")
        elif not entry.get("refs"):
            lines.append(
                "No outside source is needed: "
                + (
                    "this repository derives it."
                    if entry.get("kind") == "derived"
                    else "it is a definition or simple helper."
                )
            )
        for ref in entry.get("refs", []):
            locator = ref.get("locator")
            lines.append(
                f"- {self.citation(ref.get('work'))}. Role: {ref.get('role')}. "
                f"Locator: {locator}. Read: {ref.get('read')}"
                + (f" (via {ref.get('via')})" if ref.get("via") else "")
                + "."
            )
        if entry.get("refs"):
            lines.append("")
        if entry.get("method"):
            lines.append(f"Method: `{entry['method']}`.")
        lines.append(f"Status: {self.status(name)}.")
        return lines

    def bib(self) -> str:
        """Return works.bib."""
        types = {"paper": "article", "book": "book", "report": "techreport"}
        out = ["% Generated by tools/bibliography.py --write from docs/bibliography/works.toml.\n"]
        for key in sorted(self.works):
            work = self.works[key]
            fields = [
                ("author", " and ".join(work.get("authors", []))),
                ("title", work.get("title")),
                ("year", work.get("year")),
                (
                    "journal" if work.get("kind") == "paper" else "howpublished",
                    work.get("container"),
                ),
                ("volume", work.get("volume")),
                ("number", work.get("issue")),
                ("pages", work.get("pages")),
                ("publisher", work.get("publisher")),
                ("edition", work.get("edition")),
                ("doi", work.get("doi")),
                ("url", work.get("url")),
                ("note", f"checked: {work.get('checked')}"),
            ]
            body = "".join(f"  {k} = {{{v}}},\n" for k, v in fields if v not in (None, ""))
            out.append(f"@{types.get(work.get('kind'), 'misc')}{{{key},\n{body}}}\n")
        return "\n".join(out)

    def page(self) -> str:
        """Return docs/pages/bibliography.md."""
        out = [
            "# Bibliography\n",
            (
                "Each work that a public function names, the functions that use it and whether "
                "anyone read it. Generated by `tools/bibliography.py --write`; do not edit.\n"
            ),
            "A work with the state none was not read: its entry shows publication data only.\n",
        ]
        for key in sorted(self.works):
            users = sorted(
                {
                    n
                    for n, e in self.funcs.items()
                    for r in e.get("refs", [])
                    if r.get("work") == key
                }
            )
            state = next(w for w, v in READS.items() if v == self.rank(key))
            out.append(
                f"## {key}\n\n{self.citation(key)}.\n\n"
                f"Publication data checked: {self.works[key].get('checked')}.\n\n"
                f"Read state: {state} ({READ_WORDS[state]}).\n\n"
                f"Used by: {', '.join(f'`{u}`' for u in users) or 'no function'}.\n"
            )
        return "\n".join(out)

    def counts(self) -> tuple[int, int]:
        """Return (complete, total) over the public functions."""
        done = sum(1 for n in self.public if self.complete(n))
        return done, len(self.public)

    def readme_line(self) -> str:
        """Return the README line."""
        done, total = self.counts()
        return (
            f"Sources and methods: {done} of {total} public functions show a complete source "
            f"or derivation and a method page; the others are listed as open in the "
            f"[bibliography]({PAGE}docs/pages/bibliography.md)."
        )


def with_references(lines: list[str], reg: Register) -> list[str]:
    """Return the file lines with the `# References` section of every function set."""
    out = lines.copy()
    index = 0
    while index < len(out):
        fn = re.match(r"^(\s*)pub (?:const )?fn (\w+)", out[index])
        owner = None
        if fn:
            for back in range(index, -1, -1):
                head = re.match(r"^impl\s*(?:<[^{]*?>)?\s*(\w+)", out[back])
                if out[back].startswith("impl") and " for " not in out[back]:
                    owner = head.group(1) if head else None
                    break
                if out[back].startswith("}") and back != index:
                    break
            key = f"{owner}::{fn.group(2)}" if fn.group(1) and owner else fn.group(2)
            if key in reg.public and (fn.group(1) == "" or owner):
                index += insert_references(out, index, fn.group(1), key, reg)
        index += 1
    return out


def insert_references(out: list[str], at: int, indent: str, key: str, reg: Register) -> int:
    """Set the section above the function at `at`; return how many lines were added."""
    top = at
    while top > 0 and out[top - 1].strip().startswith("#["):
        top -= 1
    first = top
    while first > 0 and out[first - 1].strip().startswith("///"):
        first -= 1
    if first == top:
        return 0
    block = [f"{indent}/// {x}".rstrip() for x in reg.rustdoc(key)]
    start = next((n for n in range(first, top) if out[n].strip() == "/// # References"), None)
    if start is None:
        new = [f"{indent}///", *block]
        out[top:top] = new
    else:
        new = block
        out[start:top] = new
    return len(new) - ((top - start) if start is not None else 0)


def sources_paragraph(reg: Register, name: str) -> str | None:
    """Return the Sources line of a function page section, or None."""
    found = reg.entry(name)
    if not found:
        return None
    _, entry = found
    link = f"{PAGE}{entry.get('method', '')}" if entry.get("method") else ""
    text = f"**Sources:** {reg.summary(name)}; status: {reg.status(name)}."
    return text + (f" Method and equations: [{entry['method']}]({link})." if link else "")


def with_sources(text: str, reg: Register) -> str:
    """Set the Sources line at the end of each function section of the functions page."""
    lines = text.split("\n")
    result: list[str] = []
    head = None
    pending: list[str] = []

    def flush() -> None:
        nonlocal pending
        if head and pending:
            while pending and not pending[-1].strip():
                pending.pop()
            pending = [x for x in pending if not x.startswith("**Sources:**")]
            while pending and not pending[-1].strip():
                pending.pop()
            para = sources_paragraph(reg, head)
            if para:
                pending += ["", para]
            pending.append("")
        result.extend(pending)
        pending = []

    for line in lines:
        match = re.match(r"^(#{1,3}) (.+)$", line)
        if match:
            flush()
            head = match.group(2).strip() if len(match.group(1)) == 3 else None
        pending.append(line)
    flush()
    return "\n".join(result)


def with_readme(text: str, reg: Register) -> str:
    """Set the one README line at the end of the Sources part."""
    lines = text.split("\n")
    for number, line in enumerate(lines):
        if line.startswith("Sources and methods:"):
            del lines[number - 1 : number + 1]
            break
    for number, line in enumerate(lines):
        if line == "## Release notes":
            at = number - 1
            while at > 0 and not lines[at].strip():
                at -= 1
            lines[at + 1 : at + 1] = ["", reg.readme_line()]
            break
    return "\n".join(lines)


def generated(root: Path) -> dict[Path, str]:
    """Return the text of every generated file that this tree has or needs."""
    reg = Register(root)
    files = {
        root / "docs/bibliography/works.bib": reg.bib(),
        root / "docs/pages/bibliography.md": reg.page(),
    }
    sources: dict[Path, list[str]] = {}
    for name, path in reg.public.items():
        if reg.entry(name):
            sources.setdefault(path, path.read_text(encoding="utf-8").split("\n"))
    for path, lines in sources.items():
        files[path] = "\n".join(with_references(lines, reg))
    page = root / "docs/pages/functions.md"
    if page.is_file():
        files[page] = with_sources(page.read_text(encoding="utf-8"), reg)
    readme = root / "README.md"
    if readme.is_file() and "## Release notes" in readme.read_text(encoding="utf-8"):
        files[readme] = with_readme(readme.read_text(encoding="utf-8"), reg)
    return files


def main() -> int:
    """Run `--check` or `--write`."""
    parser = argparse.ArgumentParser(description=(__doc__ or "").splitlines()[0])
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--write", action="store_true")
    parser.add_argument("--root", default=str(Path(__file__).resolve().parents[1]))
    args = parser.parse_args()
    root = Path(args.root)
    if args.write:
        for path, text in generated(root).items():
            if not path.is_file() or path.read_text(encoding="utf-8") != text:
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text(text, encoding="utf-8")
    if args.check:
        faults = Register(root).faults()
        for path, text in generated(root).items():
            if not path.is_file() or path.read_text(encoding="utf-8") != text:
                faults.append(
                    f"{path.relative_to(root)}: differs from `--write`; run "
                    "python3 -I tools/bibliography.py --write"
                )
        for fault in faults:
            print(f"bibliography: {fault}", file=sys.stderr)
        if faults:
            return 1
        done, total = Register(root).counts()
        print(f"bibliography: ok ({done} of {total} public functions complete)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
