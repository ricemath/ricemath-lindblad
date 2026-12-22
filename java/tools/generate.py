"""Generate Java declarations from this repository's C header, without dependencies."""

import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
HEADER = ROOT / "capi/include/ricemath_lindblad.h"
DEST = ROOT / "java/src/main/java/com/ricemath/lindblad/Lindblad.java"


def camel(text):
    """Convert one C operation name to Java spelling."""
    first, *rest = text.split("_")
    return first + "".join(part.title() for part in rest)


def generate():
    """Render the public wrappers, deriving every native signature from the header."""
    chunks = [
        """package com.ricemath.lindblad;

import java.lang.foreign.MemorySegment;

/** Dense open quantum systems, with hbar equal to one.
 * Complex arrays contain interleaved real and imaginary parts in row order.
 * Every call owns its native memory until it returns. Callers must not mutate
 * an array concurrently with a call that uses it.
 */
public final class Lindblad {
    private Lindblad() {}

    /** A double precision complex number.
     * @param re real part
     * @param im imaginary part
     */
    public record Complex(double re, double im) {}

    /** A single precision complex number.
     * @param re real part
     * @param im imaginary part
     */
    public record Complex32(float re, float im) {}

    /** Get the native library version.
     * @return native version string
     */
    public static String version() { return NativeCall.text("rm_lindblad_version"); }

    /** Decode a native status kind.
     * @param code encoded native status
     * @return error kind
     */
    public static LindbladException.Kind errorKind(int code) {
        return LindbladException.Kind.fromCode(NativeCall.integer("rm_lindblad_error_kind", code));
    }

    /** Get the native name of a status kind.
     * @param code encoded native status
     * @return native kind name
     */
    public static String errorKindName(int code) {
        return NativeCall.text("rm_lindblad_error_kind_name", code);
    }
"""
    ]
    for comment, name, params in re.findall(
        r"/\* ([^\n]*?) \*/ int32_t rm_lindblad_(\w+)\(([^;]+)\);", HEADER.read_text()
    ):
        if name in {"error_kind", "error_kind_name", "version"}:
            continue
        single = name.endswith("_f32")
        base = name.removesuffix("_f32")
        real = "float" if single else "double"
        ctype = "Complex32" if single else "Complex"
        parsed = []
        for param in params.split(", "):
            typ, pname = param.rsplit(" ", 1)
            parsed.append((typ, pname))
        public, native, sig, pre, post = [], [], "", [], []
        result, retval = "void", ""
        types = {p: t for t, p in parsed}
        for typ, pname in parsed:
            jname = camel(pname)
            pointer = "*" in typ
            complex_type = "Complex" in typ
            if pname == "detail":
                sig += "p"
                native.append("c.detail()")
            elif pname.endswith("_len"):
                arr = pname[:-4]
                divisor = " / 2" if "Complex" in types[arr] else ""
                native.append(f"(long) {camel(arr)}.length{divisor}")
                sig += "s"
            elif pointer:
                sig += "p"
                scalar = pname + "_len" not in types
                if scalar:
                    pre.append(
                        f"MemorySegment {jname} = c.allocate({'c.complexLayout()' if complex_type else 'NativeCall.SIZE' if 'size_t' in typ else 'c.realLayout()'});"
                    )
                    result = (
                        ctype if complex_type else "long" if "size_t" in typ else real
                    )
                    retval = (
                        f"c.{'complex32' if single else 'complex'}({jname})"
                        if complex_type
                        else f"c.readSize({jname})"
                        if "size_t" in typ
                        else f"{'(float) ' if single else ''}c.readReal({jname})"
                    )
                    native.append(jname)
                else:
                    public.append((real + "[]", jname))
                    native.append(
                        f"c.array({jname}, {str('const' not in typ).lower()}, {str(complex_type).lower()})"
                    )
            elif typ == "size_t":
                public.append(("long", jname))
                native.append(f"c.size({jname})")
                sig += "s"
            elif complex_type:
                public.append((ctype, jname))
                native.append(f"c.value({jname}.re(), {jname}.im())")
                sig += "z"
            else:
                public.append((real, jname))
                native.append(jname)
                sig += "r"
        docs = [
            f"    /** {comment}",
            "     * Arrays use row order; complex entries are real/imaginary pairs.",
        ]
        for typ, pname in public:
            label = (
                "scratch array"
                if pname == "work"
                else "output array"
                if pname in {"out", "values", "vectors"}
                else "input " + pname
            )
            docs.append(f"     * @param {pname} {label}")
        if result != "void":
            docs.append(
                "     * @return computed "
                + (
                    "complex value"
                    if result.startswith("Complex")
                    else "scalar or count"
                )
            )
        docs += [
            "     * @throws LindbladException if native input validation or computation fails",
            "     */",
        ]
        chunks.append(
            "\n".join(docs)
            + f"\n    public static {result} {camel(base)}("
            + ", ".join(t + " " + p for t, p in public)
            + ") {\n"
        )
        chunks.append(
            f"        try (NativeCall c = new NativeCall({str(single).lower()})) {{\n"
        )
        for line in pre + post:
            chunks.append("            " + line + "\n")
        chunks.append(
            f'            c.invoke("rm_lindblad_{name}", "{sig}", '
            + ", ".join(native)
            + ");\n"
        )
        if result != "void":
            chunks.append("            return " + retval + ";\n")
        chunks.append("        }\n    }\n")
    chunks.append("}\n")
    return "".join(chunks)


if __name__ == "__main__":
    import sys

    rendered = generate()
    if "--check" in sys.argv:
        if DEST.read_text() != rendered:
            sys.exit(
                "Java declarations differ from the C header; run java/tools/generate.py"
            )
    else:
        DEST.write_text(rendered)
