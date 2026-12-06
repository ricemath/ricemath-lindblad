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


def adapter(name: str, params: list[tuple[str, str]], *, single: bool) -> str:
    """Generate a typed call, deriving lengths and keeping buffers disjoint."""
    suffix = "_f32" if single else ""
    real = "float" if single else "double"
    comp = "RmLindbladComplex" + suffix
    lines, call, outputs, buffers = [], [], [], []
    index = 0
    for declared_type, field in params:
        ctype = declared_type.replace("RmLindbladComplex", comp).replace("double", real)
        if field == "detail":
            call.append("&detail")
        elif field.endswith("_len"):
            call.append(field.removesuffix("_len") + ".count")
        elif "*" in ctype:
            base = ctype.replace("const ", "").replace("*", "").strip()
            is_buffer = any(n == field + "_len" for _, n in params)
            if is_buffer:
                kind = ("COMPLEX" if "Complex" in base else "REAL") + ("32" if single else "64")
                lines.append(f"    Buffer {field} = read_buffer(args[{index}], {kind});")
                index += 1
                buffers.append(field)
                call.append(f"({base} *){field}.data")
                if "const" not in ctype and field != "work":
                    outputs.append(f"write_buffer(&{field})")
            else:
                lines.append(f"    {base} {field} = {{0}};")
                call.append("&" + field)
                re_part = field + ".re" if "Complex" in base else field
                im_part = field + ".im" if "Complex" in base else "0.0"
                re_part = f"(double){re_part}" if single or base == "size_t" else re_part
                im_part = f"(double){im_part}" if single and "Complex" in base else im_part
                outputs.append(
                    f"scalar_output({re_part}, {im_part}, "
                    f"{int(single and base != 'size_t')}, {int('Complex' in base)})"
                )
        else:
            if ctype == "size_t":
                expression = f"size_arg(args[{index}])"
            elif "Complex" in ctype:
                expression = f"complex_arg{suffix}(args[{index}])"
            else:
                cast = "(float)" if single else ""
                expression = f"{cast}real_arg(args[{index}])"
            lines.append(f"    {ctype} {field} = {expression};")
            call.append(field)
            index += 1
    head = (
        f"static void call_{name}{suffix}(int nlhs, mxArray **plhs, int nrhs, "
        "const mxArray **args)\n{\n"
        f"    check_count(nlhs, nrhs, {len(outputs)}, {index});\n"
        "    RmLindbladErrorDetail detail = {0};\n"
    )
    lines.append(f"    const int32_t code = rm_lindblad_{name}{suffix}({', '.join(call)});")
    lines.append("    if (code == 0) {")
    for pos, output in enumerate(outputs):
        lines.append(f"        if (nlhs > {pos}) {{ plhs[{pos}] = {output}; }}")
    lines.append("    }")
    lines.extend(f"    mxFree({field}.data);" for field in buffers)
    lines.append("    check_error(code, &detail);")
    return head + "\n".join(lines) + "\n}\n"


def generate() -> tuple[dict[str, str], list[str], list[str]]:
    """Generate every numerical form and the fixed helpers from the C header."""
    header = (ROOT / "capi/include/ricemath_lindblad.h").read_text(encoding="utf-8")
    pattern = r"/\* ([^\n]*?) \*/ ([^;\n]+?) rm_lindblad_(\w+)\(([^;]*)\);"
    files = {"miss_hit.cfg": "enable: false\n"}
    bound, skipped, entries, adapters = [], [], [], []
    for help_text, _result, name, args in re.findall(pattern, header):
        if name.endswith("_f32"):
            continue
        bound.append(name)
        params = parameters(args)
        fixed = name in {"version", "error_kind", "error_kind_name"}
        if fixed:
            entries.append(f'    {{"{name}", rm_lindblad_{name}}},')
            inputs = [] if args == "void" else ["code"]
            scalar_positions = []
            outputs = "result"
        else:
            inputs = [
                n
                for t, n in params
                if n != "detail"
                and not n.endswith("_len")
                and ("*" not in t or any(k == n + "_len" for _, k in params))
            ]
            scalar_positions = [
                inputs.index(n) + 1 for t, n in params if t in {"double", "RmLindbladComplex"}
            ]
            outputs = "varargout"
            adapters.extend(adapter(name, params, single=single) for single in (False, True))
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
            f"function {outputs} = {name}(varargin)\n"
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
    tables = []
    for ctype, label, names in (
        ("const char *(*call)(void)", "versions", ["version"]),
        ("int32_t (*call)(int32_t)", "kinds", ["error_kind"]),
        ("const char *(*call)(int32_t)", "kind_names", ["error_kind_name"]),
    ):
        rows = [entry for entry in entries if any(f'"{name}"' in entry for name in names)]
        tables.append(
            f"static const struct {{ const char *name; {ctype}; }} {label}[] = {{\n"
            + "\n".join(rows)
            + "\n};\n"
        )
    numeric = [n for n in bound if n not in {"version", "error_kind", "error_kind_name"}]
    rows = [f'    {{"{n}", call_{n}, call_{n}_f32}},' for n in numeric]
    tables.append(
        "static const struct { const char *name; "
        "void (*wide)(int, mxArray **, int, const mxArray **); "
        "void (*narrow)(int, mxArray **, int, const mxArray **); } numerical[] = {\n"
        + "\n".join(rows)
        + "\n};\n"
    )
    files["ricemath_lindblad_mex_table.h"] = (
        "/* Generated by tools/matlab/gen_mex.py; do not edit. */\n" + "".join(adapters + tables)
    )
    return files, bound, skipped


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
    existing = {str(path.relative_to(DEST)) for path in DEST.rglob("*") if path.is_file()}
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
