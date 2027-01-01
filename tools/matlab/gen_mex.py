"""Generate typed MATLAB gateway calls and namespace wrappers from the C header."""

import argparse
import difflib
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
DEST = ROOT / "matlab/generated"
COPYRIGHT = "Copyright (c) 2026 Kevin J. Rice"


def parameters(args: str) -> list[tuple[str, str]]:
    """Split the header's fixed C declaration grammar."""
    return [
        (match[1].strip(), match[2])
        for arg in args.split(",")
        if (match := re.fullmatch(r"(.+?)\s+(\w+)", arg.strip()))
    ]


def emit(
    ctype: str, field: str, index: int, *, buffer: bool, single: bool
) -> tuple[str, str, str]:
    """Return the declaration, C argument and optional MATLAB output."""
    suffix = "_f32" if single else ""
    ctype = ctype.replace("RmLindbladComplex", "RmLindbladComplex" + suffix)
    ctype = ctype.replace("double", "float" if single else "double")
    base = ctype.replace("const ", "").replace("*", "").strip()
    complex_value = "Complex" in base
    if buffer:
        kind = ("COMPLEX" if complex_value else "REAL") + ("32" if single else "64")
        output = (
            f"write_buffer(&{field})"
            if "const" not in ctype and field != "work"
            else ""
        )
        return (
            f"Buffer {field} = read_buffer(args[{index}], {kind});",
            f"({base} *){field}.data",
            output,
        )
    if "*" in ctype:
        re_part, im_part = (
            (field + ".re", field + ".im") if complex_value else (field, "0.0")
        )
        re_part = f"(double){re_part}" if single or base == "size_t" else re_part
        im_part = f"(double){im_part}" if single and complex_value else im_part
        output = f"scalar_output({re_part}, {im_part}, "
        output += f"{int(single and base != 'size_t')}, {int(complex_value)})"
        return f"{base} {field} = {{0}};", "&" + field, output
    reader = "complex_arg" + suffix if complex_value else "real_arg"
    if base == "size_t":
        reader = "size_arg"
    cast = "(float)" if single and base == "float" else ""
    return f"{ctype} {field} = {cast}{reader}(args[{index}]);", field, ""


def adapter(name: str, params: list[tuple[str, str]], *, single: bool) -> str:
    """Generate a typed call, deriving lengths and keeping buffers disjoint."""
    suffix = "_f32" if single else ""
    lines, call, outputs, buffers = [], [], [], []
    index = 0
    fields = {field for _, field in params}
    for ctype, field in params:
        if field == "detail":
            call.append("&detail")
            continue
        if field.endswith("_len"):
            call.append(field.removesuffix("_len") + ".count")
            continue
        buffer = field + "_len" in fields
        declaration, expression, output = emit(
            ctype, field, index, buffer=buffer, single=single
        )
        lines.append("    " + declaration)
        call.append(expression)
        index += int(buffer or "*" not in ctype)
        if buffer:
            buffers.append(field)
        if output:
            outputs.append(output)
    head = (
        f"static void call_{name}{suffix}(int nlhs, mxArray **plhs, int nrhs, "
        "const mxArray **args)\n{\n"
        f"    check_count(nlhs, nrhs, {len(outputs)}, {index});\n"
        "    RmLindbladErrorDetail detail = {0};\n"
    )
    lines.extend(
        (
            f"    const int32_t code = rm_lindblad_{name}{suffix}({', '.join(call)});",
            "    if (code == 0) {",
        )
    )
    lines.extend(
        f"        if (nlhs > {pos}) {{ plhs[{pos}] = {out}; }}"
        for pos, out in enumerate(outputs)
    )
    lines.append("    }")
    lines.extend(f"    mxFree({field}.data);" for field in buffers)
    return head + "\n".join([*lines, "    check_error(code, &detail);", "}", ""])


def generate() -> tuple[dict[str, str], list[str], list[str]]:
    """Generate every numerical form and the fixed helpers from the C header."""
    header = (ROOT / "capi/include/ricemath_lindblad.h").read_text(encoding="utf-8")
    pattern = r"/\* ([^\n]*?) \*/ ([^;\n]+?) rm_lindblad_(\w+)\(([^;]*)\);"
    files = {"miss_hit.cfg": "enable: false\n"}
    bound, adapters = [], []
    for help_text, _result, name, args in re.findall(pattern, header):
        # The number forms of this language come with their own task.
        if name.endswith(("_ratio", "_i64")) and re.search(
            rf"\brm_lindblad_{name.rsplit('_', 1)[0]}\(", header
        ):
            continue
        if name.endswith("_f32"):
            continue
        bound.append(name)
        params = parameters(args)
        fixed = name in {"version", "error_kind", "error_kind_name"}
        if fixed:
            inputs = [] if args == "void" else ["code"]
            scalar_positions = []
        else:
            inputs = [
                n
                for t, n in params
                if n != "detail"
                and not n.endswith("_len")
                and ("*" not in t or any(k == n + "_len" for _, k in params))
            ]
            scalar_positions = [
                inputs.index(n) + 1
                for t, n in params
                if t in {"double", "RmLindbladComplex"}
            ]
            adapters.extend(
                adapter(name, params, single=single) for single in (False, True)
            )
        usage = ", ".join(inputs)
        signature = "result" if fixed else "varargout{1:nargout}"
        positions = " ".join(map(str, scalar_positions))
        dispatch = (
            f"    result = ricemath_lindblad_call('{name}', [], varargin{{:}});"
            if fixed
            else f"    [{signature}] = ricemath_lindblad_call('{name}', "
            f"[{positions}], varargin{{:}});"
        )
        files[f"+ricemath/+lindblad/{name}.m"] = (
            f"function {'result' if fixed else 'varargout'} = {name}(varargin)\n"
            f"    % {name.upper()} {help_text}\n"
            f"    % Usage: result = ricemath.lindblad.{name}({usage});\n"
            "    % Dense single/double arrays; matrices use MATLAB row/column order.\n"
            "    % Lengths are inferred; out and work are caller-sized arrays.\n"
            "    % Returned outputs follow C order, excluding work and error detail.\n"
            "    % Buffers are copied; tails and input arrays are preserved.\n"
            "    % Single inputs select f32; scalar arrays broadcast by singleton expansion.\n"
            "    % Units follow the C API (hbar=1); sizes and indices are dimensionless.\n"
            "    % Errors: ricemath:lindblad:<C error kind>, with field and reason.\n"
            f"    % {COPYRIGHT}\n{dispatch}\nend\n"
        )
    numeric = [
        n for n in bound if n not in {"version", "error_kind", "error_kind_name"}
    ]
    rows = [f'    {{"{n}", call_{n}, call_{n}_f32}},' for n in numeric]
    table = (
        "static const struct { const char *name; "
        "void (*wide)(int, mxArray **, int, const mxArray **); "
        "void (*narrow)(int, mxArray **, int, const mxArray **); } numerical[] = {\n"
        + "\n".join(rows)
        + "\n};\n"
    )
    files["ricemath_lindblad_mex_table.h"] = (
        "/* Generated by tools/matlab/gen_mex.py; do not edit. */\n"
        + "".join(adapters)
        + table
    )
    return files, bound, []


def main() -> int:
    """Write generated files, check for drift, or list bound and skipped names."""
    parser = argparse.ArgumentParser(description=__doc__)
    group = parser.add_mutually_exclusive_group()
    for flag in ("--check", "--list", "--list-skipped"):
        group.add_argument(flag, action="store_true")
    args = parser.parse_args()
    files, bound, skipped = generate()
    if args.list or args.list_skipped:
        selected = skipped if args.list_skipped else bound
        if selected:
            print("\n".join(selected))
        return 0
    existing = {
        str(path.relative_to(DEST)) for path in DEST.rglob("*") if path.is_file()
    }
    bad = False
    for name in sorted(files.keys() | existing):
        path = DEST / name
        old = path.read_text(encoding="utf-8") if path.exists() else ""
        new = files.get(name, "")
        if args.check:
            if old != new or name not in files or not path.exists():
                print(
                    "".join(
                        difflib.unified_diff(
                            old.splitlines(keepends=True),
                            new.splitlines(keepends=True),
                            fromfile=str(path),
                            tofile=f"generated/{name}",
                        )
                    ),
                    end="",
                )
                if name not in files and not old:
                    print(f"--- {path}\n+++ /dev/null (stale empty file)")
                bad = True
        elif name in files:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(new, encoding="utf-8")
        else:
            path.unlink()
    return int(bad)


if __name__ == "__main__":
    raise SystemExit(main())
