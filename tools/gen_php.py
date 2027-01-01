"""Generate the PHP FFI package from the C header."""

from __future__ import annotations

import importlib.util
import re
import sys
from dataclasses import dataclass
from pathlib import Path
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from types import ModuleType

START = "<!-- php-functions:start -->"
END = "<!-- php-functions:end -->"
FUNC_RE = re.compile(
    r"/\* (?P<comment>[^*]*)\*/\s*"
    r"(?P<ret>(?:const\s+)?[A-Za-z_][\w]*(?:\s*\*)?)\s+"
    r"(?P<name>rm_lindblad_\w+)\((?P<params>[^)]*)\)\s*;",
)
TYPE_RE = re.compile(r"typedef struct \{[^}]*\} \w+;")
SECTION_RE = re.compile(
    r"^### (.+?)\n(.*?)(?=^#{1,3} |\Z)",
    re.MULTILINE | re.DOTALL,
)
PLAIN_RE = re.compile(
    r"^\*\*In plain words:\*\*[ ]*(.*?)(?:\n\n|\Z)",
    re.MULTILINE | re.DOTALL,
)
RESULT_RE = re.compile(r"^\*\*Result:\*\*[ ]*(.+)$", re.MULTILINE)
SPECIAL = frozenset({"version", "error_kind", "error_kind_name"})
SIZES = {
    "lindblad_rhs": "matrix",
    "liouvillian": "super",
    "effective_hamiltonian": "matrix",
    "evolve_adaptive": "matrix+count",
    "normalize_ket": "ket+real",
    "jump_probabilities": "rates+real",
    "apply_jump": "ket",
    "expectation": "complex",
    "trace_of": "complex",
    "hermiticity_defect": "real",
    "purity_of": "real",
    "hermitian_eigenvalues": "reals_d",
    "von_neumann_entropy": "real",
    "trace_distance": "real",
    "hermitian_eigensystem": "eigensystem",
    "state_fidelity": "real",
    "destroy": "matrix",
    "create": "matrix",
    "number_operator": "matrix",
    "thermal_state": "matrix",
    "coherent_ket": "ket",
    "spin_z": "matrix",
    "spin_raise": "matrix",
    "spin_lower": "matrix",
    "spin_x": "matrix",
    "spin_y": "matrix",
    "propagator": "super",
    "evolve_exact": "matrix",
    "two_time_correlation": "complex",
    "correlation_series": "samples",
    "evolve_rk4": "matrix",
    "evolve_rk4_driven": "matrix",
    "steady_state": "matrix",
    "no_jump_evolve": "ket+real",
    "jump_trajectory": "ket+count",
    "qubit_relaxation": "qubit",
    "driven_qubit_steady_state": "qubit",
    "qubit_thermal_relaxation": "qubit",
    "bloch_vector": "bloch",
    "bloch_state": "qubit",
    "complex_expm": "expm",
}
OUT_LEN = {
    "matrix": "$dim * $dim",
    "super": "$dim * $dim * $dim * $dim",
    "ket": "$dim",
    "ket+real": "$dim",
    "ket+count": "$dim",
    "matrix+count": "$dim * $dim",
    "rates+real": "count($rates)",
    "reals_d": "$dim",
    "expm": "$dim * $dim",
    "qubit": "4",
    "bloch": "3",
    "samples": "$samples",
}
UNITS = {
    "d": "count, no unit",
    "n": "count, no unit",
    "h": "rad per unit time",
    "h1": "rad per unit time",
    "jumps": "no unit",
    "rates": "per unit time",
    "rho": "no unit",
    "rho0": "no unit",
    "psi": "no unit",
    "psi0": "no unit",
    "op": "no unit",
    "a": "no unit",
    "b": "no unit",
    "sigma": "no unit",
    "t": "time",
    "tau": "time",
    "dtau": "time",
    "tol": "no unit",
    "nbar": "count, no unit",
    "alpha": "no unit",
    "omega": "rad per unit time",
    "omega_rabi": "rad per unit time",
    "detuning": "rad per unit time",
    "gamma1": "per unit time",
    "gamma_phi": "per unit time",
    "which": "count, no unit",
    "steps": "count, no unit",
    "samples": "count, no unit",
    "uniforms": "no unit",
    "x": "no unit",
    "y": "no unit",
    "z": "no unit",
    "code": "no unit",
}
RESULT_UNITS = {
    "lindblad_rhs": "per unit time",
    "liouvillian": "per unit time",
    "effective_hamiltonian": "rad per unit time",
    "evolve_adaptive": "state, no unit; step count, no unit",
    "normalize_ket": "state, no unit; norm, no unit",
    "jump_probabilities": "per unit time",
    "apply_jump": "no unit",
    "expectation": "the unit of the operator",
    "trace_of": "no unit",
    "hermiticity_defect": "no unit",
    "purity_of": "no unit",
    "hermitian_eigenvalues": "the unit of the matrix",
    "von_neumann_entropy": "nats",
    "trace_distance": "no unit",
    "hermitian_eigensystem": "the unit of the matrix",
    "state_fidelity": "no unit",
    "destroy": "no unit",
    "create": "no unit",
    "number_operator": "no unit",
    "thermal_state": "no unit",
    "coherent_ket": "no unit",
    "spin_z": "no unit (hbar = 1)",
    "spin_raise": "no unit (hbar = 1)",
    "spin_lower": "no unit (hbar = 1)",
    "spin_x": "no unit (hbar = 1)",
    "spin_y": "no unit (hbar = 1)",
    "propagator": "no unit",
    "evolve_exact": "no unit",
    "two_time_correlation": "the unit of the operators",
    "correlation_series": "the unit of the operators",
    "evolve_rk4": "no unit",
    "evolve_rk4_driven": "no unit",
    "steady_state": "no unit",
    "no_jump_evolve": "state, no unit; survival, no unit",
    "jump_trajectory": "state, no unit; jump count, no unit",
    "qubit_relaxation": "no unit",
    "driven_qubit_steady_state": "no unit",
    "qubit_thermal_relaxation": "no unit",
    "bloch_vector": "no unit",
    "bloch_state": "no unit",
    "complex_expm": "no unit",
    "version": "text, no unit",
    "error_kind": "no unit",
    "error_kind_name": "text, no unit",
}


@dataclass(frozen=True)
class Param:
    """One C parameter."""

    typ: str
    name: str


@dataclass(frozen=True)
class Func:
    """One C function."""

    comment: str
    ret: str
    name: str
    params: tuple[Param, ...]
    params_text: str

    @property
    def stem(self) -> str:
        """Return the name without a float or uncertain suffix."""
        return stem_of(self.name)

    @property
    def single(self) -> bool:
        """Return whether this function uses 32-bit floats."""
        if self.name.endswith("_f32"):
            return True
        return any(
            "float" in item.typ or "Complex_f32" in item.typ for item in self.params
        )


@dataclass(frozen=True)
class PageFn:
    """Plain words and the result line from functions.md."""

    header: str
    plain: str
    result: str


def stem_of(name: str) -> str:
    """Return the C name without rm_lindblad_, _f32 or _uncertain."""
    short = name.removeprefix("rm_lindblad_")
    for suffix in ("_f32", "_uncertain"):
        if short.endswith(suffix):
            return short[: -len(suffix)]
    return short


def _load(path: Path, name: str) -> ModuleType:
    """Load a sibling tool file as a module, by its path."""
    spec = importlib.util.spec_from_file_location(name, path)
    if spec is None or spec.loader is None:
        message = f"cannot load {path}"
        raise SystemExit(message)
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


_TOOLS = Path(__file__).resolve().parent
camel = _load(
    _TOOLS.parent / "java" / "tools" / "generate.py", "rm_java_generate"
).camel
norm = _load(_TOOLS / "check_pages.py", "rm_check_pages").norm


def fail(message: str) -> None:
    """Stop the generator."""
    raise SystemExit(message)


def is_ptr(param: Param) -> bool:
    """Return whether the parameter is a pointer."""
    return "*" in param.typ


def is_const(param: Param) -> bool:
    """Return whether the parameter is const."""
    return "const" in param.typ


def has_len(func: Func, param: Param) -> bool:
    """Return whether a pointer has a paired length argument."""
    wanted = param.name + "_len"
    return any(item.name == wanted for item in func.params)


def is_scalar_ptr(func: Func, param: Param) -> bool:
    """Return whether the pointer is one output value."""
    if param.name == "work" or not is_ptr(param) or is_const(param):
        return False
    return not has_len(func, param)


def skip_param(func: Func, param: Param) -> bool:
    """Return whether the parameter stays out of the PHP signature."""
    if param.name in {"detail", "work"} or param.name.endswith("_len"):
        return True
    if not is_ptr(param) or is_const(param):
        return False
    if is_scalar_ptr(func, param):
        return True
    return func.stem in SIZES


def php_type(param: Param) -> str:
    """Return the PHP type of one public parameter."""
    if is_ptr(param):
        return "array"
    bare = param.typ.strip()
    if bare in {"size_t", "int32_t"}:
        return "int"
    if "Complex" in bare:
        return "Complex"
    if bare in {"float", "double"}:
        return "float"
    fail(f"unsupported type {param.typ} {param.name}")
    return "array"


def public_params(func: Func) -> list[tuple[str, str]]:
    """Return the PHP signature of one function."""
    rows = [
        (php_type(item), camel(item.name))
        for item in func.params
        if not skip_param(func, item)
    ]
    if func.stem == "correlation_series":
        rows.append(("int", "samples"))
    return rows


def method_name(func: Func) -> str:
    """Return the PHP method name."""
    short = func.name.removeprefix("rm_lindblad_")
    base = camel(func.stem)
    if short == func.stem:
        return base
    extra = short[len(func.stem) + 1 :]
    return base + "".join(part.capitalize() for part in extra.split("_"))


def flag(func: Func) -> str:
    """Return the PHP boolean for 32-bit floats."""
    if func.single:
        return "true"
    return "false"


def complex_name(func: Func) -> str:
    """Return the C complex struct name."""
    if func.single:
        return "RmLindbladComplex_f32"
    return "RmLindbladComplex"


def ptr_type(func: Func, param: Param) -> str:
    """Return the C pointer type used in a cast."""
    if "Complex" in param.typ:
        return complex_name(func) + "*"
    if "size_t" in param.typ:
        return "size_t*"
    if func.single or "float" in param.typ:
        return "float*"
    return "double*"


def scalar_c_type(func: Func, param: Param) -> str:
    """Return the C type of one scalar output."""
    if "Complex" in param.typ:
        return complex_name(func)
    if "size_t" in param.typ:
        return "size_t"
    if func.single:
        return "float"
    return "double"


def output_len(func: Func, base: str) -> str:
    """Return a PHP expression for one output length."""
    if base == "values":
        return "$dim"
    if base == "vectors":
        return "$dim * $dim"
    kind = SIZES[func.stem]
    if kind not in OUT_LEN:
        fail(f"no out length for {func.stem} {base}")
    return OUT_LEN[kind]


def length_of(func: Func, param: Param) -> str:
    """Return the PHP length expression for one buffer."""
    if param.name == "work":
        return "Native::workLen($dim)"
    if func.stem in SIZES and not is_const(param):
        return output_len(func, param.name)
    var = "$" + camel(param.name)
    if "Complex" in param.typ:
        return f"Native::pairCount({var})"
    return f"count({var})"


def needs_dim(func: Func) -> bool:
    """Return whether the method must compute $dim."""
    if any(item.name == "work" for item in func.params):
        return True
    if func.stem not in SIZES:
        return False
    for param in func.params:
        if is_const(param) or not is_ptr(param) or param.name == "work":
            continue
        if has_len(func, param) and "$dim" in output_len(func, param.name):
            return True
    return False


def dim_source(func: Func) -> str | None:
    """Return the PHP variable that holds the matrix order, if any."""
    for param in func.params:
        if param.name in {"d", "n"} and param.typ.strip() == "size_t":
            return camel(param.name)
    return None


def box_name(param: Param) -> str:
    """Return the PHP variable that holds one output."""
    if param.name == "work":
        return "$work"
    name = camel(param.name)
    if param.name.endswith("_len"):
        return "$" + name
    return f"${name}Buf"


def prepare(func: Func, param: Param) -> list[str]:
    """Return the PHP lines that prepare one argument."""
    lines: list[str] = []
    name = camel(param.name)
    mark = flag(func)
    hidden = param.name == "detail" or param.name.endswith("_len")
    if hidden:
        lines = []
    elif param.name == "work":
        lines = [f"        $work = Native::work($ffi, $dim, {mark});"]
    elif is_ptr(param) and is_const(param) and "Complex" in param.typ:
        lines = [f"        ${name}Native = Native::complexIn($ffi, ${name}, {mark});"]
    elif is_ptr(param) and is_const(param):
        lines = [f"        ${name}Native = Native::realIn($ffi, ${name}, {mark});"]
    elif is_scalar_ptr(func, param):
        ctype = scalar_c_type(func, param)
        lines = [f"        ${name}Box = Native::scalar($ffi, '{ctype}');"]
    elif is_ptr(param) and "Complex" in param.typ:
        length = length_of(func, param)
        target = box_name(param)
        lines = [f"        {target} = Native::complexOut($ffi, {length}, {mark});"]
    elif is_ptr(param):
        length = length_of(func, param)
        target = box_name(param)
        lines = [f"        {target} = Native::realOut($ffi, {length}, {mark});"]
    elif "Complex" in param.typ:
        lines = [
            f"        ${name}Native = Native::complexValue($ffi, ${name}, {mark});"
        ]
    return lines


def one_arg(func: Func, param: Param) -> str:
    """Return one PHP argument expression."""
    expr = "$" + camel(param.name)
    if param.name == "detail":
        expr = r"\FFI::addr($detail)"
    elif param.name.endswith("_len"):
        expr = length_of(func, func_param(func, param.name[:-4]))
    elif param.name == "work":
        expr = f"$ffi->cast('{ptr_type(func, param)}', $work)"
    elif is_scalar_ptr(func, param):
        expr = r"\FFI::addr($" + camel(param.name) + "Box)"
    elif is_ptr(param) and is_const(param):
        var = "$" + camel(param.name) + "Native"
        expr = f"$ffi->cast('{ptr_type(func, param)}', {var})"
    elif is_ptr(param):
        expr = f"$ffi->cast('{ptr_type(func, param)}', {box_name(param)})"
    elif "Complex" in param.typ:
        expr = "$" + camel(param.name) + "Native"
    return expr


def func_param(func: Func, name: str) -> Param:
    """Return the named parameter."""
    for param in func.params:
        if param.name == name:
            return param
    fail(f"missing parameter {name} on {func.name}")
    return func.params[0]


def call_lines(func: Func) -> list[str]:
    """Return the FFI call."""
    args = [one_arg(func, param) for param in func.params]
    head = f"        $code = $ffi->{func.name}("
    if len(args) <= 2:
        return [head + ", ".join(args) + ");"]
    lines = [head]
    lines.extend(f"            {arg}," for arg in args)
    lines.append("        );")
    return lines


def read_part(func: Func, param: Param) -> str:
    """Return one named Result argument."""
    name = camel(param.name)
    piece = ""
    if is_scalar_ptr(func, param) and "Complex" in param.typ:
        piece = f"complex: Native::readComplexScalar(${name}Box)"
    elif is_scalar_ptr(func, param) and "size_t" in param.typ:
        piece = f"count: Native::readSize(${name}Box)"
    elif is_scalar_ptr(func, param):
        reader = "readFloat" if func.single else "readDouble"
        piece = f"real: Native::{reader}(${name}Box)"
    elif param.name == "values":
        length = length_of(func, param)
        piece = f"values: Native::readReal({box_name(param)}, {length})"
    elif param.name == "vectors":
        length = length_of(func, param)
        piece = f"vectors: Native::readComplex({box_name(param)}, {length})"
    elif "Complex" in param.typ:
        length = length_of(func, param)
        piece = f"out: Native::readComplex({box_name(param)}, {length})"
    else:
        length = length_of(func, param)
        piece = f"out: Native::readReal({box_name(param)}, {length})"
    return piece


def result_line(func: Func) -> str:
    """Return the PHP return statement."""
    parts: list[str] = []
    for param in func.params:
        if param.name in {"detail", "work"} or not is_ptr(param) or is_const(param):
            continue
        parts.append(read_part(func, param))
    return "        return new Result(" + ", ".join(parts) + ");"


def setup_lines(func: Func) -> list[str]:
    """Return the lines that build native arguments."""
    lines = ["        $ffi = Library::ffi();"]
    if any(item.name == "detail" for item in func.params):
        lines.append("        $detail = Native::detail($ffi);")
    if needs_dim(func):
        source = dim_source(func)
        if source is None:
            lines.append("        $dim = 2;")
        else:
            lines.append(f"        $dim = ${source};")
    for param in func.params:
        lines.extend(prepare(func, param))
    return lines


def special_method(func: Func) -> str:
    """Return a hand-shaped wrapper for version and error queries."""
    if func.stem == "version":
        return """    /** Return the native library version. */
    public static function version(): string
    {
        $ffi = Library::ffi();
        $text = $ffi->rm_lindblad_version();
        if (is_string($text)) {
            return $text;
        }
        return \\FFI::string($text);
    }
"""
    if func.stem == "error_kind":
        return """    /** Return the kind of a native status code. */
    public static function errorKind(int $code): Kind
    {
        $ffi = Library::ffi();
        return Kind::fromCode($ffi->rm_lindblad_error_kind($code));
    }
"""
    return """    /** Return the native name of a status kind. */
    public static function errorKindName(int $code): string
    {
        $ffi = Library::ffi();
        $text = $ffi->rm_lindblad_error_kind_name($code);
        if (is_string($text)) {
            return $text;
        }
        return \\FFI::string($text);
    }
"""


def render_method(func: Func) -> str:
    """Return one PHP method."""
    if func.stem in SPECIAL:
        return special_method(func)
    comment = func.comment.strip().replace("*/", "* /")
    params = ", ".join(f"{typ} ${name}" for typ, name in public_params(func))
    lines = [
        f"    /** {comment} */",
        f"    public static function {method_name(func)}({params}): Result",
        "    {",
        *setup_lines(func),
        *call_lines(func),
        "        Native::check($code, $detail);",
        result_line(func),
        "    }",
        "",
    ]
    return "\n".join(lines) + "\n"


def php_source(funcs: list[Func]) -> str:
    """Return the generated wrapper class."""
    methods = "".join(render_method(func) for func in funcs)
    return (
        "<?php\n"
        "// DO NOT EDIT. Generated by tools/gen_php.py.\n"
        "declare(strict_types=1);\n"
        "\n"
        "namespace RiceMath\\Lindblad;\n"
        "\n"
        "/** Static wrappers for the C library. */\n"
        "final class Lindblad\n"
        "{\n"
        "    /** Block construction of the static wrapper. */\n"
        "    private function __construct()\n"
        "    {\n"
        "    }\n"
        "\n"
        f"{methods}"
        "}\n"
    )


def split_params(text: str) -> tuple[Param, ...]:
    """Parse a C parameter list."""
    body = text.strip()
    if body in {"", "void"}:
        return ()
    rows: list[Param] = []
    for part in body.split(", "):
        typ, name = part.rsplit(" ", 1)
        rows.append(Param(typ.strip(), name.strip()))
    return tuple(rows)


def parse_funcs(text: str) -> list[Func]:
    """Read every rm_lindblad function from the header."""
    return [
        Func(
            comment=match.group("comment").strip(),
            ret=match.group("ret").strip(),
            name=match.group("name"),
            params=split_params(match.group("params")),
            params_text=match.group("params").strip(),
        )
        for match in FUNC_RE.finditer(text)
        # The number forms of this language come with their own task.
        if not (
            match.group("name").endswith(("_ratio", "_i64"))
            and re.search(rf"\b{match.group('name').rsplit('_', 1)[0]}\(", text)
        )
    ]


def unique_typedefs(text: str) -> list[str]:
    """Return each struct typedef once, in header order."""
    seen: set[str] = set()
    rows: list[str] = []
    for item in TYPE_RE.findall(text):
        if item not in seen:
            seen.add(item)
            rows.append(item)
    return rows


def declarations(typedefs: list[str], funcs: list[Func]) -> str:
    """Return FFI C text with no preprocessor lines."""
    protos = [f"{func.ret} {func.name}({func.params_text});" for func in funcs]
    lines = [
        "/* DO NOT EDIT. Generated by tools/gen_php.py. */",
        "/* FFI declarations. Each struct appears once. No preprocessor lines. */",
        *typedefs,
        *protos,
        "",
    ]
    return "\n".join(lines)


def page_fns(text: str) -> list[PageFn]:
    """Read plain words from docs/pages/functions.md."""
    rows: list[PageFn] = []
    for found in SECTION_RE.finditer(text):
        header = found.group(1).strip()
        if header.startswith("Model"):
            continue
        body = found.group(2)
        plain = PLAIN_RE.search(body)
        if plain is None:
            continue
        result = RESULT_RE.search(body)
        result_text = result.group(1).strip() if result else ""
        rows.append(PageFn(header, plain.group(0).strip(), result_text))
    return rows


def groups(funcs: list[Func]) -> list[tuple[str, list[Func]]]:
    """Group a float form and an uncertain form with the double form."""
    order: list[str] = []
    bucket: dict[str, list[Func]] = {}
    for func in funcs:
        if func.stem not in bucket:
            order.append(func.stem)
            bucket[func.stem] = []
        bucket[func.stem].append(func)
    return [(stem, bucket[stem]) for stem in order]


def cell(text: str) -> str:
    """Keep one markdown table cell on one line."""
    return text.replace("|", "/").replace("\n", " ")


def input_cell(func: Func) -> str:
    """Describe public inputs and their units."""
    parts = [
        f"`{name}` ({UNITS.get(name, 'no unit')})" for _, name in public_params(func)
    ]
    if not parts:
        return "none"
    return "; ".join(parts)


def result_cell(stem: str, page: PageFn | None) -> str:
    """Describe the result and its unit."""
    unit = RESULT_UNITS.get(stem, "no unit")
    if page is not None and page.result:
        return f"{page.result} Unit: {unit}."
    return f"Unit: {unit}."


def function_block(funcs: list[Func], pages: list[PageFn]) -> str:
    """Return plain-words sections and the function table."""
    seen: set[str] = set()
    chunks: list[str] = []
    for page in pages:
        chunks.append(f"### {page.header}\n\n{page.plain}\n")
        seen.add(norm(page.header))
    for stem, grouped in groups(funcs):
        if norm(stem) in seen:
            continue
        chunks.append(f"### {stem}\n\n**In plain words:** {grouped[0].comment}\n")
        seen.add(norm(stem))
    by_norm = {norm(page.header): page for page in pages}
    rows = [
        "Each row is one function. The float form shares the row with the double form.",
        "An uncertain form, when one exists, shares that row too.",
        "",
        "| Function | Inputs | Result |",
        "| --- | --- | --- |",
    ]
    for stem, grouped in groups(funcs):
        names = ", ".join(
            f"`{item.name.removeprefix('rm_lindblad_')}`" for item in grouped
        )
        primary = next((item for item in grouped if not item.single), grouped[0])
        page = by_norm.get(norm(stem))
        rows.append(
            f"| {cell(names)} | {cell(input_cell(primary))} | {cell(result_cell(stem, page))} |",
        )
    return "\n".join(chunks) + "\n" + "\n".join(rows) + "\n"


def splice(text: str, block: str) -> str:
    """Replace the generated region of the PHP page."""
    if START not in text or END not in text:
        fail("php/README.md is missing function markers")
    pre, rest = text.split(START, 1)
    _old, post = rest.split(END, 1)
    return f"{pre}{START}\n{block.rstrip()}\n{END}{post}"


def store(path: Path, text: str, *, check: bool) -> None:
    """Write one file, or fail when --check finds a difference."""
    if check:
        current = path.read_text() if path.is_file() else ""
        if current != text:
            fail(f"out of date: {path}")
        return
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text)


def main() -> None:
    """Write the declarations, the wrappers and the function table."""
    check = "--check" in sys.argv
    root = Path(__file__).resolve().parents[1]
    header = (root / "capi/include/ricemath_lindblad.h").read_text()
    funcs = parse_funcs(header)
    if not funcs:
        fail("the C header has no function")
    pages = page_fns((root / "docs/pages/functions.md").read_text())
    readme_path = root / "php/README.md"
    decl = declarations(unique_typedefs(header), funcs)
    store(root / "php/src/declarations.h", decl, check=check)
    store(root / "php/src/Lindblad.php", php_source(funcs), check=check)
    store(
        readme_path,
        splice(readme_path.read_text(), function_block(funcs, pages)),
        check=check,
    )


if __name__ == "__main__":
    main()
