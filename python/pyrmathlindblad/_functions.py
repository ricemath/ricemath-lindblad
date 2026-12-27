# Copyright 2026 Kevin J. Rice
"""Table-created Rust-shaped calls with separate native buffers per invocation."""

import ctypes as ct
from collections.abc import Callable, Sequence
from dataclasses import dataclass
from functools import partial
from inspect import Parameter, Signature

from ._errors import check
from ._native import C32, LIB, PROTOTYPES, Complex, Detail, fields


__all__ = ["Model"]


@dataclass(frozen=True)
class Model:
    """Row-major Hamiltonian, consecutive jump matrices and their rates."""

    d: int
    h: Sequence[complex]
    jumps: Sequence[complex]
    rates: Sequence[float]

    # Native calls consume each field through ctypes at runtime.
    __vulture_ignore__ = d, h, jumps, rates


FUNCTIONS = {row.split()[0]: row for row in PROTOTYPES[:17]}


def factory(row: str, suffix: str) -> Callable[..., object]:
    """Build a callable with the Rust parameter names and buffer semantics."""
    name, *params = row.split()
    names = [word.split(":")[0] for word in params if word[-1] not in "ovu"]
    if name == "hermitian_eigensystem":
        names = ["d", "a", "values", "vectors", "work"]
    signature = Signature([Parameter(n, Parameter.POSITIONAL_OR_KEYWORD) for n in names])

    attributes = {
        "__name__": name + suffix,
        "__doc__": f"Call {name}; write caller buffers on success.",
        "__signature__": signature,
    }
    return type(name + suffix, (partial,), attributes)(invoke, row, suffix, signature)


def invoke(row: str, suffix: str, signature: Signature, *args: object, **kwargs: object) -> object:
    """Marshal one call and copy successful outputs back to caller buffers."""
    name = row.split(maxsplit=1)[0]
    comp, real = (C32, ct.c_float) if suffix else (Complex, ct.c_double)
    declaration = fields(row)
    bound = signature.bind(*args, **kwargs).arguments
    if "model" in bound:
        model = bound.pop("model")
        bound.update((key, getattr(model, key)) for key in ("d", "h", "jumps", "rates"))
    native, copies = marshal(declaration, bound, comp, real)
    detail = Detail()
    code = getattr(LIB, "rm_lindblad_" + name + suffix)(
        *(native[key] for key, _ in declaration),
        ct.byref(detail),
    )
    check(code, detail)
    for values, buffer, kind in copies:
        new = [v if kind == "v" else complex(v.re, v.im) for v in buffer][: len(values)]
        for index, entry in enumerate(new):
            values[index] = entry
    results = [
        native[key] for key, _ in declaration if key not in bound and not key.endswith("_len")
    ]
    value = next(iter(results), None)
    return complex(value.re, value.im) if isinstance(value, comp) else getattr(value, "value", None)


def marshal(
    declaration: list[tuple[str, str]],
    bound: dict,
    comp: type[ct.Structure],
    real: type[ct.c_float] | type[ct.c_double],
) -> tuple:
    """Build native arguments and record caller buffers to copy after success."""
    native, copies = {}, []
    for key, kind in declaration:
        native[key] = marshal_argument(key, kind, bound, comp, real)
        if key in bound and kind in {"o", "v"} and key not in {"h", "jumps", "rates", "uniforms"}:
            copies.append((bound[key], native[key], kind))
    return native, copies


def marshal_argument(
    key: str,
    kind: str,
    bound: dict,
    comp: type[ct.Structure],
    real: type[ct.c_float] | type[ct.c_double],
) -> object:
    """Convert one declared argument to its native scalar or owned buffer."""
    if key.endswith("_len"):
        return len(bound[key[:-4]])
    if kind in {"s", "r"}:
        value = bound[key]
        if kind == "s" and (not isinstance(value, int) or value < 0):
            message = f"{key} must be a nonnegative integer"
            raise ValueError(message)
        return value
    if kind == "z":
        value = complex(bound[key])
        return comp(value.real, value.imag)
    if key not in bound:
        return (ct.c_size_t if kind == "u" else real if kind == "v" else comp)()
    element = real if kind == "v" else comp
    entries = [v if kind == "v" else comp(complex(v).real, complex(v).imag) for v in bound[key]]
    return (element * max(1, len(entries)))(*entries)
