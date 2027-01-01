"""Generate Java declarations from this repository's C header, without dependencies."""

import re
from dataclasses import dataclass, field
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
HEADER = ROOT / "capi/include/ricemath_lindblad.h"
DEST = ROOT / "java/src/main/java/com/ricemath/lindblad/Lindblad.java"


def camel(text: str) -> str:
    """Convert one C operation name to Java spelling."""
    first, *rest = text.split("_")
    return first + "".join(part.title() for part in rest)


JAVA_PREAMBLE = """package com.ricemath.lindblad;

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


@dataclass
class Wrapper:
    """Accumulate one wrapper's Java arguments and native invocation."""

    single: bool
    public: list[tuple[str, str]] = field(default_factory=list)
    native: list[str] = field(default_factory=list)
    signature: str = ""
    setup: list[str] = field(default_factory=list)
    result: str = "void"
    retval: str = ""

    @property
    def real(self) -> str:
        """Java floating point type for this precision."""
        return "float" if self.single else "double"

    @property
    def complex_type(self) -> str:
        """Java complex record type for this precision."""
        return "Complex32" if self.single else "Complex"

    def scalar_output(self, typ: str, name: str) -> None:
        """Allocate and decode one caller-owned scalar output."""
        if "Complex" in typ:
            layout = "c.complexLayout()"
            self.result = self.complex_type
            reader = "complex32" if self.single else "complex"
            self.retval = f"c.{reader}({name})"
        elif "size_t" in typ:
            layout = "NativeCall.SIZE"
            self.result = "long"
            self.retval = f"c.readSize({name})"
        else:
            layout = "c.realLayout()"
            self.result = self.real
            cast = "(float) " if self.single else ""
            self.retval = f"{cast}c.readReal({name})"
        self.setup.append(f"MemorySegment {name} = c.allocate({layout});")
        self.native.append(name)

    def pointer_argument(self, typ: str, pname: str, types: dict[str, str]) -> None:
        """Marshal a scalar output or a Java array argument."""
        name = camel(pname)
        if pname + "_len" not in types:
            self.scalar_output(typ, name)
            return
        self.public.append((self.real + "[]", name))
        writable = str("const" not in typ).lower()
        complex_type = str("Complex" in typ).lower()
        self.native.append(f"c.array({name}, {writable}, {complex_type})")

    def argument(self, typ: str, pname: str, types: dict[str, str]) -> None:
        """Classify a C parameter and append its native signature entry."""
        name = camel(pname)
        if pname == "detail":
            self.signature += "p"
            self.native.append("c.detail()")
        elif pname.endswith("_len"):
            arr = pname[:-4]
            divisor = " / 2" if "Complex" in types[arr] else ""
            self.native.append(f"(long) {camel(arr)}.length{divisor}")
            self.signature += "s"
        elif "*" in typ:
            self.signature += "p"
            self.pointer_argument(typ, pname, types)
        elif typ == "size_t":
            self.public.append(("long", name))
            self.native.append(f"c.size({name})")
            self.signature += "s"
        elif "Complex" in typ:
            self.public.append((self.complex_type, name))
            self.native.append(f"c.value({name}.re(), {name}.im())")
            self.signature += "z"
        else:
            self.public.append((self.real, name))
            self.native.append(name)
            self.signature += "r"


def parameter_label(name: str) -> str:
    """Describe a public array or input parameter in Javadoc."""
    if name == "work":
        return "scratch array"
    if name in {"out", "values", "vectors"}:
        return "output array"
    return "input " + name


def documentation(comment: str, wrapper: Wrapper) -> str:
    """Render the documentation for one public wrapper."""
    docs = [
        f"    /** {comment}",
        "     * Arrays use row order; complex entries are real/imaginary pairs.",
    ]
    for _, name in wrapper.public:
        docs.append(f"     * @param {name} {parameter_label(name)}")
    if wrapper.result != "void":
        result = (
            "complex value"
            if wrapper.result.startswith("Complex")
            else "scalar or count"
        )
        docs.append("     * @return computed " + result)
    docs += [
        "     * @throws LindbladException if native input validation or computation fails",
        "     */",
    ]
    return "\n".join(docs)


def render_wrapper(comment: str, name: str, params: str) -> str:
    """Render one header declaration as a Java method."""
    wrapper = Wrapper(single=name.endswith("_f32"))
    parsed = [param.rsplit(" ", 1) for param in params.split(", ")]
    types = {p: t for t, p in parsed}
    for typ, pname in parsed:
        wrapper.argument(typ, pname, types)
    base = name.removesuffix("_f32")
    arguments = ", ".join(t + " " + p for t, p in wrapper.public)
    chunks = [
        documentation(comment, wrapper),
        f"\n    public static {wrapper.result} {camel(base)}({arguments}) {{\n",
        f"        try (NativeCall c = new NativeCall({str(wrapper.single).lower()})) {{\n",
    ]
    chunks.extend("            " + line + "\n" for line in wrapper.setup)
    chunks.append(
        f'            c.invoke("rm_lindblad_{name}", "{wrapper.signature}", '
        + ", ".join(wrapper.native)
        + ");\n"
    )
    if wrapper.result != "void":
        chunks.append("            return " + wrapper.retval + ";\n")
    chunks.append("        }\n    }\n")
    return "".join(chunks)


def generate() -> str:
    """Render the public wrappers, deriving every native signature from the header."""
    chunks = [JAVA_PREAMBLE]
    for comment, name, params in re.findall(
        r"/\* ([^\n]*?) \*/ int32_t rm_lindblad_(\w+)\(([^;]+)\);", HEADER.read_text()
    ):
        # The number forms of this language come with their own task.
        if name.endswith(("_ratio", "_i64")) and re.search(
            rf"\brm_lindblad_{name.rsplit('_', 1)[0]}\(", HEADER.read_text()
        ):
            continue
        if name in {"error_kind", "error_kind_name", "version"}:
            continue
        chunks.append(render_wrapper(comment, name, params))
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
