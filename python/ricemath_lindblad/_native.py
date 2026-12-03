# Copyright 2026 Kevin J. Rice
"""C ABI declarations and deterministic shared-library loading."""

import ctypes as ct
import os
import sys
from pathlib import Path


class LibraryNotFoundError(OSError):
    """The configured or repository shared library could not be loaded."""


Complex = type("Complex", (ct.Structure,), {"_fields_": [("re", ct.c_double), ("im", ct.c_double)]})
C32 = type(
    "C32",
    (ct.Structure,),
    {"_fields_": [("re", ct.c_float), ("im", ct.c_float)]},
)
Detail = type(
    "Detail",
    (ct.Structure,),
    {
        "_fields_": list(
            zip(
                [
                    "code",
                    "set",
                    "expected",
                    "found",
                    "index",
                    "expected_value",
                    "found_value",
                    "field",
                    "reason",
                ],
                [
                    ct.c_int32,
                    ct.c_uint32,
                    *([ct.c_uint64] * 3),
                    *([ct.c_double] * 2),
                    ct.c_char * 32,
                    ct.c_char * 128,
                ],
                strict=True,
            ),
        ),
    },
)
# Uppercase pointer kinds carry an adjacent size_t length; M expands the model.
PROTOTYPES = (
    "complex_expm n:s a:I t:r out:O work:O",
    "lindblad_rhs model:M rho:I out:O work:O",
    "liouvillian model:M out:O work:O",
    "effective_hamiltonian model:M out:O",
    "evolve_adaptive model:M rho0:I t:r tol:r out:O work:O steps:u",
    "normalize_ket d:s psi:I out:O norm:v",
    "jump_probabilities model:M psi:I out:V total:v",
    "apply_jump model:M which:s psi:I out:O",
    "expectation d:s op:I rho:I out:o",
    "trace_of d:s a:I out:o",
    "hermiticity_defect d:s a:I out:v",
    "purity_of d:s rho:I out:v",
    "hermitian_eigenvalues d:s a:I out:V work:O",
    "von_neumann_entropy d:s rho:I work:O out:v",
    "trace_distance d:s rho:I sigma:I work:O out:v",
    "hermitian_eigensystem d:s a:I work:O values:V vectors:O",
    "state_fidelity d:s rho:I sigma:I work:O out:v",
    "destroy d:s out:O",
    "create d:s out:O",
    "number_operator d:s out:O",
    "thermal_state d:s nbar:r out:O",
    "coherent_ket d:s alpha:z out:O",
    "spin_z d:s out:O",
    "spin_raise d:s out:O",
    "spin_lower d:s out:O",
    "spin_x d:s out:O",
    "spin_y d:s out:O",
    "propagator model:M t:r out:O work:O",
    "evolve_exact model:M rho0:I t:r out:O work:O",
    "two_time_correlation model:M a:I b:I rho:I tau:r work:O out:o",
    "correlation_series model:M a:I b:I rho:I dtau:r out:O work:O",
    "evolve_rk4 model:M rho0:I t:r steps:s out:O work:O",
    "evolve_rk4_driven model:M h1:I omega:r rho0:I t:r steps:s out:O work:O",
    "steady_state model:M out:O work:O",
    "no_jump_evolve model:M psi:I t:r out:O work:O survival:v",
    "jump_trajectory model:M psi0:I t:r uniforms:V out:O work:O count:u",
    "qubit_relaxation gamma1:r gamma_phi:r omega:r rho0:I t:r out:O",
    "driven_qubit_steady_state omega_rabi:r detuning:r gamma1:r gamma_phi:r out:O",
    "qubit_thermal_relaxation gamma1:r nbar:r gamma_phi:r omega:r rho0:I t:r out:O",
    "bloch_vector rho:I out:V",
    "bloch_state x:r y:r z:r out:O",
)
FIXED = {
    "error_kind": ([ct.c_int32], ct.c_int32),
    "error_kind_name": ([ct.c_int32], ct.c_char_p),
    "version": ([], ct.c_char_p),
}


def fields(row: str) -> list[tuple[str, str]]:
    """Expand compact declarations into the exact C parameter order."""
    expanded = row.replace("model:M", "d:s h:I jumps:I rates:V").split()[1:]
    return [
        (name, kind)
        for word in expanded
        for name, kind in [word.split(":")]
        for name, kind in (
            [(name, kind.lower()), (name + "_len", "s")] if kind.isupper() else [(name, kind)]
        )
    ]


def load() -> ct.CDLL:
    """Load an explicit path, or the platform library under target/release."""
    suffix = {"darwin": ".dylib", "win32": ".dll"}.get(sys.platform, ".so")
    fallback = (
        Path(__file__).resolve().parents[2]
        / "target/release"
        / ("libricemath_lindblad_capi" + suffix)
    )
    selected = os.environ.get("RICEMATH_LINDBLAD_LIB", str(fallback))
    try:
        lib = ct.CDLL(selected)
    except OSError as exc:
        message = f"RICEMATH_LINDBLAD_LIB={selected}; repository library={fallback}: {exc}"
        raise LibraryNotFoundError(message) from exc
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
            function = getattr(lib, "rm_lindblad_" + row.split()[0] + suffix)
            function.argtypes = [kinds[kind] for _, kind in fields(row)] + [ct.POINTER(Detail)]
            function.restype = ct.c_int32
    for name, (args, result) in FIXED.items():
        function = getattr(lib, "rm_lindblad_" + name)
        function.argtypes, function.restype = args, result
    return lib


LIB = load()
