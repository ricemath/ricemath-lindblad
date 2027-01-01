# Copyright 2026 Kevin J. Rice
"""C ABI declarations and deterministic shared-library loading."""

import ctypes as ct
import importlib.util
import os
import re
import sys
from pathlib import Path

from ._number_forms import FORMS


class LibraryNotFoundError(OSError):
    """The configured or repository shared library could not be loaded."""


class Complex(ct.Structure):
    _fields_ = [
        ("re", ct.c_double),
        ("im", ct.c_double),
    ]


class Ratio(ct.Structure):
    """A normalized signed 64-bit ratio passed by value."""

    _fields_ = [("num", ct.c_int64), ("den", ct.c_int64)]


class C32(ct.Structure):
    _fields_ = [
        ("re", ct.c_float),
        ("im", ct.c_float),
    ]


_DETAIL_NAMES = "code set expected found index expected_value found_value field reason"
_DETAIL_TYPES = [ct.c_int32, ct.c_uint32] + [ct.c_uint64] * 3 + [ct.c_double] * 2
_DETAIL_TYPES += [ct.c_char * 32, ct.c_char * 128]


class Detail(ct.Structure):
    code: int
    set: int
    expected: int
    found: int
    index: int
    expected_value: float
    found_value: float
    field: bytes
    reason: bytes

    _fields_ = list(
        zip(_DETAIL_NAMES.split(), _DETAIL_TYPES, strict=True),
    )


# Uppercase pointer kinds carry an adjacent size_t length; M expands the model.
_DECLARATIONS = (
    "complex_expm n:s a:I t:r out:O work:O|lindblad_rhs model:M rho:I out:O work:O|"
    "liouvillian model:M out:O work:O|effective_hamiltonian model:M out:O|"
    "evolve_adaptive model:M rho0:I t:r tol:r out:O work:O steps:u|"
    "normalize_ket d:s psi:I out:O norm:v|jump_probabilities model:M psi:I out:V total:v|"
    "apply_jump model:M which:s psi:I out:O|expectation d:s op:I rho:I out:o|"
    "trace_of d:s a:I out:o|hermiticity_defect d:s a:I out:v|purity_of d:s rho:I out:v|"
    "hermitian_eigenvalues d:s a:I out:V work:O|von_neumann_entropy d:s rho:I work:O out:v|"
    "trace_distance d:s rho:I sigma:I work:O out:v|"
    "hermitian_eigensystem d:s a:I work:O values:V vectors:O|"
    "state_fidelity d:s rho:I sigma:I work:O out:v|destroy d:s out:O|create d:s out:O|"
    "number_operator d:s out:O|thermal_state d:s nbar:r out:O|coherent_ket d:s alpha:z out:O|"
    "spin_z d:s out:O|spin_raise d:s out:O|spin_lower d:s out:O|spin_x d:s out:O|"
    "spin_y d:s out:O|propagator model:M t:r out:O work:O|"
    "evolve_exact model:M rho0:I t:r out:O work:O|"
    "two_time_correlation model:M a:I b:I rho:I tau:r work:O out:o|"
    "correlation_series model:M a:I b:I rho:I dtau:r out:O work:O|"
    "evolve_rk4 model:M rho0:I t:r steps:s out:O work:O|"
    "evolve_rk4_driven model:M h1:I omega:r rho0:I t:r steps:s out:O work:O|"
    "steady_state model:M out:O work:O|"
    "no_jump_evolve model:M psi:I t:r out:O work:O survival:v|"
    "jump_trajectory model:M psi0:I t:r uniforms:V out:O work:O count:u|"
    "qubit_relaxation gamma1:r gamma_phi:r omega:r rho0:I t:r out:O|"
    "driven_qubit_steady_state omega_rabi:r detuning:r gamma1:r gamma_phi:r out:O|"
    "qubit_thermal_relaxation gamma1:r nbar:r gamma_phi:r omega:r rho0:I t:r out:O|"
    "bloch_vector rho:I out:V|bloch_state x:r y:r z:r out:O"
)
PROTOTYPES = _DECLARATIONS.split("|")
FIXED = {
    "error_kind": ([ct.c_int32], ct.c_int32),
    "error_kind_name": ([ct.c_int32], ct.c_char_p),
    "version": ([], ct.c_char_p),
}


def fields(row: str) -> list[tuple[str, str]]:
    """Expand compact declarations into the exact C parameter order."""
    expanded = re.sub(
        r"(\w+):([IOV])",
        lambda m: f"{m[1]}:{m[2].lower()} {m[1]}_len:s",
        row.replace("model:M", "d:s h:I jumps:I rates:V"),
    )
    return [(word.split(":")[0], word.split(":")[1]) for word in expanded.split()[1:]]


def module_file() -> Path | None:
    """Return the file of the pyo3 module without importing it, or None when there is none."""
    try:
        spec = importlib.util.find_spec(f"{__package__}._native_pyo3")
    except (ImportError, ValueError):
        return None
    return Path(spec.origin) if spec is not None and spec.origin else None


def candidates() -> tuple[Path, Path]:
    """Return the installed-wheel library in _lib/, then the repository target/release library."""
    names = {"darwin": "libricemath_lindblad_capi.dylib", "win32": "ricemath_lindblad_capi.dll"}
    filename = names.get(sys.platform, "libricemath_lindblad_capi.so")
    here = Path(__file__).resolve().parent
    return here / "_lib" / filename, here.parents[1] / "target" / "release" / filename


def load() -> ct.CDLL:
    """Load RICEMATH_LINDBLAD_LIB, else _lib/, else target/release, else the pyo3 module file."""
    explicit = os.environ.get("RICEMATH_LINDBLAD_LIB")
    packaged, fallback = candidates()
    if explicit:
        order = [explicit]
    else:
        order = [str(path) for path in (packaged, fallback) if path.is_file()]
        module = module_file()
        if module is not None:
            order.append(str(module))
        order = order or [str(fallback)]
    errors = []
    lib = None
    for selected in order:
        try:
            lib = ct.CDLL(selected)
        except OSError as exc:
            errors.append(f"{selected}: {exc}")
        else:
            break
    if lib is None:
        message = (
            f"RICEMATH_LINDBLAD_LIB={explicit or '(unset)'}; installed library={packaged}; "
            f"repository library={fallback}; pyo3 module file={module_file() or '(none)'}: "
            + "; ".join(errors)
        )
        raise LibraryNotFoundError(message)
    for row in PROTOTYPES:
        for suffix, real, comp in [("", ct.c_double, Complex), ("_f32", ct.c_float, C32)]:
            kinds = {
                "s": ct.c_size_t,
                "r": real,
                "z": comp,
                "i": ct.POINTER(comp),
                "o": ct.POINTER(comp),
                "v": ct.POINTER(real),
                "u": ct.POINTER(ct.c_size_t),
            }
            args = [kinds[kind] for _, kind in fields(row)] + [ct.POINTER(Detail)]
            bind(lib, row.split()[0] + suffix, args, ct.c_int32)
    _bind_ratios(lib)
    for name, (args, result) in FIXED.items():
        bind(lib, name, args, result)
    return lib


def _bind_ratios(lib: ct.CDLL) -> None:
    """Bind generated scalar ratio routes with double precision buffers."""
    for row in PROTOTYPES:
        name = row.split()[0]
        if FORMS[name][1]:
            kinds = {
                "s": ct.c_size_t,
                "r": Ratio,
                "z": Complex,
                "i": ct.POINTER(Complex),
                "o": ct.POINTER(Complex),
                "v": ct.POINTER(ct.c_double),
                "u": ct.POINTER(ct.c_size_t),
            }
            args = [kinds[kind] for _, kind in fields(row)] + [ct.POINTER(Detail)]
            bind(lib, name + "_ratio", args, ct.c_int32)


def bind(lib: ct.CDLL, name: str, args: list, result: type | None) -> None:
    """Replace lib.rm_lindblad_<name> with a typed ctypes prototype of the same symbol."""
    symbol = "rm_lindblad_" + name
    setattr(lib, symbol, ct.CFUNCTYPE(result, *args)((symbol, lib)))


LIB = load()
