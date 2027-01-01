"""Generate the Kotlin wrapper, its coverage table and the function table of the page."""

import importlib.util
import re
import sys
from collections.abc import Callable
from dataclasses import dataclass
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def _load_camel() -> Callable[[str], str]:
    """Return `camel` from the Java generator without a path change."""
    path = ROOT / "java/tools/generate.py"
    spec = importlib.util.spec_from_file_location("java_generate", path)
    if spec is None or spec.loader is None:
        message = f"cannot load {path}"
        raise ImportError(message)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    func: Callable[[str], str] = module.camel
    return func


camel = _load_camel()
HEADER = ROOT / "capi/include/ricemath_lindblad.h"
JAVA = ROOT / "java/src/main/java/com/ricemath/lindblad/Lindblad.java"
JAVA_PAGE = ROOT / "java/README.md"
WRAPPER = ROOT / "kotlin/src/main/kotlin/com/ricemath/lindblad/kotlin/Wrappers.kt"
TSV = ROOT / "kotlin/not-in-this-package.tsv"
PAGE = ROOT / "kotlin/README.md"
BEGIN = "<!-- functions:begin (written by tools/gen_kotlin.py) -->"
END = "<!-- functions:end -->"
TYPES = {
    "long": "Long",
    "int": "Int",
    "double": "Double",
    "float": "Float",
    "double[]": "DoubleArray",
    "float[]": "FloatArray",
    "String": "String",
    "void": "Unit",
    "Complex": "Complex",
    "Complex32": "Complex32",
    "LindbladException.Kind": "ErrorKind",
}
# Builders whose `out` array gets a default size, as a factor of d (times d for the matrix).
DEFAULT_OUT = {
    "destroy": "2 * d * d",
    "create": "2 * d * d",
    "numberOperator": "2 * d * d",
    "spinZ": "2 * d * d",
    "spinRaise": "2 * d * d",
    "spinLower": "2 * d * d",
    "spinX": "2 * d * d",
    "spinY": "2 * d * d",
    "thermalState": "2 * d * d",
    "coherentKet": "2 * d",
}
METHOD = re.compile(
    r"((?:/\*\*(?:(?!\*/).)*\*/\s*)?)public static ([\w.\[\]]+) (\w+)\(([^)]*)\)\s*\{",
    re.DOTALL,
)


@dataclass
class Method:
    """One public static method of the Java class."""

    name: str
    ret: str
    params: list[tuple[str, str]]
    summary: str
    docs: dict[str, str]


def parse_doc(block: str) -> tuple[str, dict[str, str]]:
    """Return the summary and the `@param` texts of a Javadoc block."""
    lines = [
        re.sub(r"^\s*(/\*\*|\*/|\*)?\s?", "", ln).strip() for ln in block.splitlines()
    ]
    lines = [ln.removesuffix("*/").strip() for ln in lines]
    summary = next((ln for ln in lines if ln and not ln.startswith("@")), "")
    docs = {}
    for ln in lines:
        found = re.match(r"@param (\w+) (.*)", ln)
        if found:
            docs[found.group(1)] = found.group(2)
    return summary, docs


def parse_java(text: str) -> list[Method]:
    """Read the public static methods of `Lindblad.java`."""
    out = []
    for found in METHOD.finditer(text):
        block, ret, name, raw = found.groups()
        params = []
        for item in filter(None, (p.strip() for p in raw.split(","))):
            kind, _, pname = item.rpartition(" ")
            params.append((kind.strip(), pname))
        summary, docs = parse_doc(block)
        out.append(Method(name, ret, params, summary, docs))
    return out


def ktype(java: str) -> str:
    """Map a Java type to its Kotlin spelling."""
    if java not in TYPES:
        message = f"unknown Java type {java}"
        raise ValueError(message)
    return TYPES[java]


def has_default(method: Method) -> bool:
    """Return True when `out` of this method gets a default: the Double form of a builder."""
    kinds = {n: k for k, n in method.params}
    return method.name in DEFAULT_OUT and kinds.get("out") == "double[]"


def signature(method: Method) -> str:
    """Return the Kotlin parameter list text, with defaults for builders."""
    parts = []
    for kind, name in method.params:
        text = f"{name}: {ktype(kind)}"
        if name == "out" and has_default(method):
            array = ktype(kind)
            text += f" = {array}(({DEFAULT_OUT[method.name]}).toInt())"
        parts.append(text)
    return ", ".join(parts)


def result_type(method: Method) -> str:
    """Return the Kotlin result type; a builder with a default `out` returns it."""
    if has_default(method):
        return ktype({n: k for k, n in method.params}["out"])
    return ktype(method.ret)


def render_function(method: Method) -> str:
    """Return the Kotlin source of one wrapper function."""
    lines = ["/**", f" * {method.summary}"]
    lines += [f" * @param {n} {method.docs.get(n, 'input')}" for _, n in method.params]
    lines.extend(
        (" * @throws LindbladException when the native call rejects its input", " */")
    )
    args = ", ".join(n for _, n in method.params)
    kind = result_type(method)
    tail = "" if kind == "Unit" else f": {kind}"
    head = f"public fun {method.name}({signature(method)}){tail}"
    if has_default(method):
        body = f" {{\n    J.{method.name}({args})\n    return out\n}}"
    elif method.ret == "void":
        body = f" {{\n    J.{method.name}({args})\n}}"
    else:
        body = f" = J.{method.name}({args})"
    return "\n".join(lines) + "\n" + head + body + "\n"


def render_wrapper(methods: list[Method]) -> str:
    """Return the whole generated Kotlin file."""
    head = (
        "// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.\n"
        "// Thin layer over the Java classes: no calculation and no native call here.\n"
        '@file:JvmName("LindbladKt")\n\n'
        "package com.ricemath.lindblad.kotlin\n\n"
        "import com.ricemath.lindblad.Lindblad as J\n\n"
        "/** A double precision complex number with fields `re` and `im`. */\n"
        "public typealias Complex = J.Complex\n\n"
        "/** A single precision complex number with fields `re` and `im`. */\n"
        "public typealias Complex32 = J.Complex32\n\n"
        "/** The error that a rejected native call throws. */\n"
        "public typealias LindbladException = com.ricemath.lindblad.LindbladException\n\n"
        "/** The kind of a native error: `INVALID_INPUT`, `NO_VALUE` and others. */\n"
        "public typealias ErrorKind = com.ricemath.lindblad.LindbladException.Kind\n\n"
    )
    return head + "\n".join(render_function(m) for m in methods)


def header_names(text: str) -> list[str]:
    """Return the C function names of the header, with no prefix."""
    return re.findall(r"rm_lindblad_(\w+)\(", text)


def render_tsv(names: list[str], methods: list[Method]) -> str:
    """Return the table of C functions that the Java package has not."""
    have = {m.name for m in methods}
    rows = ["# function<TAB>reason: C functions that this package does not call"]
    seen = set()
    for name in names:
        # The number forms of this language come with their own task.
        if name.endswith(("_ratio", "_i64")) and name.rsplit("_", 1)[0] in names:
            rows.append(
                f"rm_lindblad_{name}\tthe forms of this language come with its own task"
            )
            continue
        base = name.removesuffix("_f32")
        if camel(base) not in have and base not in seen:
            seen.add(base)
            rows.append(f"rm_lindblad_{base}\tthe Java package has no method for it")
    return "\n".join(rows) + "\n"


def java_sections(text: str) -> dict[str, str]:
    """Map each `###` name of the Java page to its section body."""
    found = re.finditer(
        r"^### (\w+)\n(.*?)(?=^#{1,3} |\Z)", text, re.MULTILINE | re.DOTALL
    )
    return {m.group(1): m.group(2) for m in found}


def cell(text: str) -> str:
    """Return text that is safe inside a table cell."""
    return " ".join(text.split()).replace("|", "\\|")


def section_facts(body: str | None, method: Method) -> tuple[str, str, str]:
    """Return plain words, inputs and result of a function for the page."""
    names = ", ".join(f"`{n}`" for _, n in method.params) or "none"
    result = f"`{result_type(method)}`"
    if body is None:
        return method.summary, names, result
    plain = re.search(
        r"^\*\*In plain words:\*\*.*?(?:\n\n|\Z)", body, re.MULTILINE | re.DOTALL
    )
    inputs = re.search(r"^\*\*Inputs:\*\*\n((?:- .*\n?)+)", body, re.MULTILINE)
    res = re.search(r"^\*\*Result:\*\* (.*)$", body, re.MULTILINE)
    text = plain.group(0).strip() if plain else f"**In plain words:** {method.summary}"
    if inputs:
        names = "; ".join(ln[2:] for ln in inputs.group(1).splitlines())
    if res:
        result = res.group(1) + f" (`{result_type(method)}`)"
    return text, names, result


def render_page_block(methods: list[Method], page: str) -> str:
    """Return the function table and one section for each function."""
    sections = java_sections(page)
    rows = [
        "| Function | Inputs, with units | Result, with unit |",
        "| --- | --- | --- |",
    ]
    parts = []
    names = []
    for method in methods:
        if method.name in names:
            continue
        names.append(method.name)
        plain, inputs, result = section_facts(sections.get(method.name), method)
        rows.append(f"| `{method.name}` | {cell(inputs)} | {cell(result)} |")
        sig = f"`{method.name}({signature(method)})` returns `{result_type(method)}`."
        parts.append(f"### {method.name}\n\n{sig}\n\n{plain}\n")
    intro = (
        "Each function has a `Double` form and a `Float` form with the same name.\n"
        "They share one line. Each `work` size is in the Java page.\n\n"
    )
    return intro + "\n".join(rows) + "\n\n" + "\n".join(parts)


def render_page(methods: list[Method]) -> str:
    """Return the Kotlin page with the generated block replaced."""
    text = PAGE.read_text()
    start, stop = text.index(BEGIN) + len(BEGIN), text.index(END)
    block = render_page_block(methods, JAVA_PAGE.read_text())
    return text[:start] + "\n\n" + block + "\n" + text[stop:]


def outputs() -> dict[Path, str]:
    """Return the text of each generated file."""
    methods = parse_java(JAVA.read_text())
    names = header_names(HEADER.read_text())
    return {
        WRAPPER: render_wrapper(methods),
        TSV: render_tsv(names, methods),
        PAGE: render_page(methods),
    }


def main(argv: list[str]) -> int:
    """Write the files, or with `--check` compare them."""
    bad = 0
    for path, text in outputs().items():
        if "--check" in argv:
            if not path.exists() or path.read_text() != text:
                print(
                    f"gen_kotlin: {path.relative_to(ROOT)} differs; run tools/gen_kotlin.py"
                )
                bad = 1
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text)
    return bad


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
