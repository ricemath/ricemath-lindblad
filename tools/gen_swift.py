"""Write the Swift wrappers, the replay dispatch and the page tables from the C header.

Use no argument to write the files, `--check` to find a difference, and
`--extract-example DIR` to write the example and its output from the page into DIR.
Standard library only.
"""

import importlib.util
import re
import sys
from dataclasses import dataclass
from pathlib import Path
from types import ModuleType

ROOT = Path(__file__).resolve().parent.parent
HEADER = ROOT / "capi/include/ricemath_lindblad.h"
FUNCTIONS_PAGE = ROOT / "docs/pages/functions.md"
README = ROOT / "swift/README.md"
TEMPLATES = ROOT / "swift/tools/templates.py"
LIB_DIR = ROOT / "swift/Sources/RiceMathLindblad"
DISPATCH = ROOT / "swift/tests/RiceMathLindbladTests/GeneratedDispatch.swift"
BEGIN = "<!-- functions:begin -->"
END = "<!-- functions:end -->"
DECL = re.compile(r"/\* ([^\n]*?) \*/ int32_t rm_lindblad_(\w+)\(([^;]+)\);")
HELPERS = {"error_kind", "error_kind_name", "version"}
RESULT_ARRAYS = ("out", "values", "vectors")
INVERSE_TIME = {
    "h": "1/time",
    "h1": "1/time",
    "rates": "1/time",
    "omega": "1/time",
    "omega_rabi": "1/time",
    "detuning": "1/time",
    "gamma1": "1/time",
    "gamma_phi": "1/time",
}
TIME = {"t": "time", "tau": "time", "dtau": "time"}
RESULT_UNITS = {
    "liouvillian": "1/time",
    "effective_hamiltonian": "1/time",
    "lindblad_rhs": "state per time",
    "hermitian_eigenvalues": "unit of the matrix",
    "hermitian_eigensystem": "values: unit of the matrix; vectors: no unit",
}
SECTION = re.compile(r"^### (.+?)\n(.*?)(?=^#{1,3} |\Z)", re.MULTILINE | re.DOTALL)
PLAIN = re.compile(
    r"^\*\*In plain words:\*\*[ ]*(.*?)(?:\n\n|\Z)", re.MULTILINE | re.DOTALL
)


def load_module(name: str, path: Path) -> ModuleType:
    """Load one Python file as a module."""
    spec = importlib.util.spec_from_file_location(name, path)
    if spec is None or spec.loader is None:
        message = f"cannot load {path}"
        raise SystemExit(message)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def load_templates() -> ModuleType:
    """Load the fixed Swift text from its file."""
    return load_module("swift_templates", TEMPLATES)


camel = load_module("java_generate", ROOT / "java/tools/generate.py").camel
norm = load_module("check_pages", ROOT / "tools/check_pages.py").norm


@dataclass(frozen=True)
class Param:
    """Hold one parameter of a C function."""

    ctype: str
    cname: str
    role: str

    @property
    def swift(self) -> str:
        """Return the Swift name."""
        return camel(self.cname)

    @property
    def is_complex(self) -> bool:
        """Tell whether the entries are complex numbers."""
        return "Complex" in self.ctype

    @property
    def is_input(self) -> bool:
        """Tell whether the caller gives this value."""
        if self.role == "array":
            return "const" in self.ctype
        return self.role in {"size", "real", "complex"}


@dataclass(frozen=True)
class Func:
    """Hold one C function of the header."""

    comment: str
    cname: str
    params: tuple[Param, ...]

    @property
    def single(self) -> bool:
        """Tell whether this is the float form."""
        return self.cname.endswith("_f32")

    @property
    def base(self) -> str:
        """Return the name without the float suffix."""
        return self.cname.removesuffix("_f32")

    @property
    def swift(self) -> str:
        """Return the Swift name."""
        return camel(self.base)

    @property
    def real(self) -> str:
        """Return the Swift float type."""
        return "Float" if self.single else "Double"

    @property
    def cpx(self) -> str:
        """Return the Swift complex type."""
        return "Complex32" if self.single else "Complex"

    @property
    def ccpx(self) -> str:
        """Return the C complex type."""
        return "RmLindbladComplex_f32" if self.single else "RmLindbladComplex"

    @property
    def scalar_out(self) -> Param | None:
        """Return the parameter that becomes the result, if any."""
        found = [p for p in self.params if p.role == "scalar_out"]
        if len(found) > 1:
            message = f"{self.cname} has more than one scalar output"
            raise SystemExit(message)
        return found[0] if found else None

    def result_type(self) -> str:
        """Return the Swift result type."""
        out = self.scalar_out
        if out is None:
            return "Void"
        if out.is_complex:
            return self.cpx
        return "Int" if out.ctype.startswith("size_t") else self.real

    def swift_type(self, param: Param) -> str:
        """Return the Swift type of one public parameter."""
        if param.role == "size":
            return "Int"
        if param.role == "complex":
            return self.cpx
        if param.role == "array":
            prefix = "inout " if "const" not in param.ctype else ""
            return f"{prefix}[{self.real}]"
        return self.real


def classify(ctype: str, cname: str, names: set[str]) -> str:
    """Return the role of one C parameter."""
    if cname == "detail":
        return "detail"
    if cname.endswith("_len") and cname[:-4] in names:
        return "len"
    if "*" in ctype:
        return "array" if cname + "_len" in names else "scalar_out"
    if ctype == "size_t":
        return "size"
    return "complex" if "Complex" in ctype else "real"


def parse_functions() -> list[Func]:
    """Read the numerical functions of the header."""
    found: list[Func] = []
    for comment, cname, params in DECL.findall(HEADER.read_text()):
        # The number forms of this language come with their own task.
        if cname.endswith(("_ratio", "_i64")) and re.search(
            rf"\brm_lindblad_{cname.rsplit('_', 1)[0]}\(", HEADER.read_text()
        ):
            continue
        if cname in HELPERS:
            continue
        pairs = [p.rsplit(" ", 1) for p in params.split(", ")]
        names = {name for _, name in pairs}
        parsed = tuple(
            Param(ctype.strip(), name, classify(ctype, name, names))
            for ctype, name in pairs
        )
        found.append(Func(comment, cname, parsed))
    return found


def public_params(func: Func) -> list[Param]:
    """Return the parameters that the Swift function takes."""
    return [p for p in func.params if p.role in {"size", "real", "complex", "array"}]


def declaration(func: Func) -> str:
    """Render the first line of one Swift function."""
    args = ", ".join(f"_ {p.swift}: {func.swift_type(p)}" for p in public_params(func))
    result = "" if func.result_type() == "Void" else f" -> {func.result_type()}"
    return f"    public static func {func.swift}({args}) throws{result} {{"


def c_argument(func: Func, param: Param) -> str:
    """Render one argument of the C call."""
    name = param.swift
    if param.role == "detail":
        return "&detail"
    if param.role == "len":
        target = next(p for p in func.params if p.cname == param.cname[:-4])
        divisor = " / 2" if target.is_complex else ""
        return f"{target.swift}.count{divisor}"
    if param.role == "array":
        return f"p_{name}.pointer({func.ccpx if param.is_complex else func.real}.self)"
    if param.role == "scalar_out":
        return f"&o_{name}"
    if param.role == "complex":
        return f"{func.ccpx}(re: {name}.re, im: {name}.im)"
    return name


def wrapper(func: Func) -> str:
    """Render one Swift wrapper."""
    lines = ["", f"    /// {func.comment}", declaration(func)]
    lines.append("        var detail = RmLindbladErrorDetail()")
    for param in func.params:
        if param.role == "array":
            if param.is_complex:
                lines.append(f'        try requireEven({param.swift}, "{param.cname}")')
            lines.append(f"        let p_{param.swift} = Native({param.swift})")
        elif param.role == "scalar_out":
            init = (
                f"{func.ccpx}(re: 0, im: 0)" if param.is_complex else f"{func.real}(0)"
            )
            if param.ctype.startswith("size_t"):
                init = "0"
            lines.append(f"        var o_{param.swift} = {init}")
    arguments = ",\n            ".join(c_argument(func, p) for p in func.params)
    lines.extend(
        (
            f"        let code = rm_lindblad_{func.cname}(\n            {arguments})",
            "        try checkStatus(code, detail)",
        )
    )
    lines.extend(
        f"        p_{p.swift}.read(into: &{p.swift})"
        for p in func.params
        if p.role == "array" and "const" not in p.ctype
    )
    out = func.scalar_out
    if out is not None:
        value = f"o_{out.swift}"
        if out.is_complex:
            value = f"{func.cpx}(re: {value}.re, im: {value}.im)"
        lines.append(f"        return {value}")
    lines.append("    }")
    return "\n".join(lines) + "\n"


def library_file(funcs: list[Func], text: ModuleType) -> str:
    """Render the file with the wrappers."""
    body = "".join(wrapper(f) for f in funcs)
    return text.BANNER + text.LINDBLAD_HEAD + body + "}\n"


def dispatch_case(func: Func) -> str:
    """Render one case of the replay dispatch."""
    real = func.real
    inputs = [p for p in func.params if p.is_input]
    lines = [f'    case "{func.base}":']
    for param in func.params:
        name = f"v_{param.swift}"
        if param.role == "size":
            lines.append(f'        let {name} = s.size("{param.cname}")')
        elif param.role == "real":
            lines.append(f"        let {name} = {real}(s.real())")
        elif param.role == "complex":
            lines.append(
                f"        let {name} = {func.cpx}(re: {real}(s.real()), im: {real}(s.real()))"
            )
        elif param.role == "array" and param.is_input:
            rest = param is inputs[-1] and param.cname != "rates"
            kind = "true" if param.is_complex else "false"
            call = f"s.array(complex: {kind}, rest: {str(rest).lower()})"
            lines.append(f"        let {name} = {call}.map {{ {real}($0) }}")
        elif param.role == "array":
            lines.append(
                f'        var {name} = [{real}](repeating: 0, count: s.buffer("{param.cname}"))'
            )
    lines.extend(dispatch_call(func))
    return "\n".join(lines) + "\n"


def dispatch_call(func: Func) -> list[str]:
    """Render the call and the return of one dispatch case."""
    args = ", ".join(
        f"&v_{p.swift}" if p.role == "array" and not p.is_input else f"v_{p.swift}"
        for p in public_params(func)
    )
    out = func.scalar_out
    parts: list[str] = []
    call = f"        try Lindblad.{func.swift}({args})"
    if out is not None:
        call = f"        let v_result = try Lindblad.{func.swift}({args})"
        if out.is_complex:
            parts.append("[Double(v_result.re), Double(v_result.im)]")
        else:
            parts.append("[Double(v_result)]")
    present = {p.cname for p in func.params if p.role == "array"}
    parts.extend(
        f"v_{camel(n)}.map {{ Double($0) }}" for n in RESULT_ARRAYS if n in present
    )
    return [call, "        return " + (" + ".join(parts) if parts else "[]")]


def dispatch_file(funcs: list[Func], text: ModuleType) -> str:
    """Render the replay dispatch for both precisions."""
    chunks = [text.BANNER, text.DISPATCH_HEAD]
    for single, label in ((False, "Double"), (True, "Float")):
        chunks.append(
            f"\nfunc dispatch{label}(_ name: String, _ s: any ArgSource) throws -> [Double] {{\n"
            "    switch name {\n"
        )
        chunks.extend(dispatch_case(f) for f in funcs if f.single == single)
        chunks.append(
            "    default:\n"
            '        throw ReplayFailure(message: "unknown function \\(name)")\n'
            "    }\n}\n"
        )
    return "".join(chunks)


def unit_of(func: Func, param: Param) -> str:
    """Return the unit text of one input."""
    if func.base == "complex_expm" and param.cname == "a":
        return "1/time"
    return INVERSE_TIME.get(param.cname) or TIME.get(param.cname) or "no unit"


def input_text(func: Func) -> str:
    """Describe the inputs of a function with their units."""
    items = [
        f"`{p.swift}` ({unit_of(func, p)})" for p in public_params(func) if p.is_input
    ]
    return "; ".join(items) if items else "none"


def result_text(func: Func) -> str:
    """Describe the result of a function with its unit."""
    unit = RESULT_UNITS.get(func.base, "no unit")
    names = [
        p.swift for p in public_params(func) if p.role == "array" and not p.is_input
    ]
    names = [n for n in names if n != "work"]
    out = func.scalar_out
    shown = ([out.swift] if out else []) + names
    return f"{', '.join(f'`{n}`' for n in shown) or 'nothing'} ({unit})"


def short_call(func: Func) -> str:
    """Render the name and the argument names of a function."""
    names = ", ".join(p.swift for p in public_params(func))
    return f"{func.swift}({names})"


def plain_words() -> dict[str, str]:
    """Read the plain-words paragraph of each function from the functions page."""
    found: dict[str, str] = {}
    for section in SECTION.finditer(FUNCTIONS_PAGE.read_text()):
        para = PLAIN.search(section.group(2))
        if para:
            found[norm(section.group(1))] = para.group(0).strip()
    return found


def section(func: Func, plain: dict[str, str]) -> str:
    """Render the page section of one function."""
    paragraph = plain.get(norm(func.base)) or f"**In plain words:** {func.comment}"
    signature = (
        declaration(func).strip().removesuffix(" {").replace("public static ", "")
    )
    return (
        f"### {func.swift}\n\n`Lindblad.{signature}`\n\n{paragraph}\n\n"
        f"**Inputs:** {input_text(func)}.\n\n**Result:** {result_text(func)}.\n\n"
        "**It fails when:** the library throws `LindbladError`.\n"
    )


def page_region(funcs: list[Func]) -> str:
    """Render the table and the sections of the page."""
    doubles = [f for f in funcs if not f.single]
    rows = [
        "| Function | Inputs and units | Result and unit | What it does |",
        "| --- | --- | --- | --- |",
        "| `version()` | none | text (no unit) | Return the version of the C library. |",
        (
            "| `errorKind(code)` | `code` (no unit) | `LindbladErrorKind` (no unit) "
            "| Return the kind of a status code. |"
        ),
        (
            "| `errorKindName(code)` | `code` (no unit) | text (no unit) "
            "| Return the name of the kind of a status code. |"
        ),
    ]
    rows.extend(
        f"| `{short_call(f)}` | {input_text(f)} | {result_text(f)} | {f.comment} |"
        for f in doubles
    )
    plain = plain_words()
    sections = "\n".join(section(f, plain) for f in doubles)
    return "\n".join(rows) + "\n\n" + sections


def readme_text(funcs: list[Func]) -> str:
    """Return the page with its generated region replaced."""
    text = README.read_text()
    head, _, rest = text.partition(BEGIN)
    _, _, tail = rest.partition(END)
    return f"{head}{BEGIN}\n\n{page_region(funcs)}\n{END}{tail}"


def outputs() -> dict[Path, str]:
    """Render every generated file."""
    text = load_templates()
    funcs = parse_functions()
    return {
        LIB_DIR / "Support.swift": text.BANNER + text.SUPPORT,
        LIB_DIR / "Lindblad.swift": library_file(funcs, text),
        DISPATCH: dispatch_file(funcs, text),
        README: readme_text(funcs),
    }


def extract_example(target: Path) -> None:
    """Write the example and its output from the page."""
    page = README.read_text()
    start = page.index("## Quick start")
    code = re.search(r"```swift\n(.*?)```", page[start:], re.DOTALL)
    shown = re.search(r"```text\n(.*?)```", page[start:], re.DOTALL)
    if code is None or shown is None:
        message = "the page has no example or no output"
        raise SystemExit(message)
    target.mkdir(parents=True, exist_ok=True)
    (target / "example.swift").write_text(code.group(1))
    (target / "expected.txt").write_text(shown.group(1))


def main(args: list[str]) -> None:
    """Run the tool."""
    if args[:1] == ["--extract-example"]:
        extract_example(Path(args[1]))
        return
    for path, content in outputs().items():
        if "--check" in args:
            if not path.exists() or path.read_text() != content:
                message = f"{path.relative_to(ROOT)} differs: run python3 -I tools/gen_swift.py"
                raise SystemExit(message)
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(content)


if __name__ == "__main__":
    main(sys.argv[1:])
