"""Write the fixtures of ricemath-lindblad and their MANIFEST.

Run from the repository root with the oracle Python (mpmath, numpy, scipy):

    nice -n 10 <python> -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD

Writes tests/fixtures/values.tsv, tests/fixtures/values_f32.tsv and tests/fixtures/MANIFEST.
The MANIFEST also holds the sha256 of each tests/data/*.tsv file; --manifest-only writes only it.
Stops (exit 1) when routes O and S differ, when the float mirror of a stated method gives no
value where the oracle has one (or a value where the oracle has none), or when a decision of a
jump trajectory is too near its edge.
"""

import argparse
import hashlib
import importlib.util
import math
import pathlib
import platform
import types
from dataclasses import dataclass, field

import mpmath as mp
import numpy as np
import scipy

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parent.parent
FIX = ROOT / "tests" / "fixtures"
VERSION = "1.0"
DIGITS = 60
SOURCES = ["tools/oracle/formulas.py", "tools/oracle/mirror.py", "tools/oracle/gen_fixtures.py"]
COLUMNS = ["function", "variant", "case", "ints", "args", "error", "o", "scale", "k", "x"]
S_TOL = 1e-35
X_TOL = 1e-6
K_FACTOR = 8
K_FLOOR = 32
MARGIN = 1e-4
NAN = float("nan")
MODEL_FUNCS = {"lindblad_rhs", "liouvillian", "effective_hamiltonian", "evolve_rk4",
               "evolve_adaptive", "steady_state", "jump_probabilities", "apply_jump",
               "propagator", "evolve_exact", "no_jump_evolve", "jump_trajectory"}


def _load(name: str) -> types.ModuleType:
    spec = importlib.util.spec_from_file_location(name, HERE / f"{name}.py")
    if spec is None or spec.loader is None:
        msg = f"cannot load {name}.py"
        raise SystemExit(msg)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


mp.mp.dps = DIGITS
F = _load("formulas")
M = _load("mirror")
RNG = np.random.default_rng(20261202)


# ---- inputs (every value is an f32 value) ------------------------------------------------------


def r32(v: float) -> float:
    """Round to the nearest f32 value."""
    return float(np.float32(v))


def gargs(m: np.ndarray) -> list[float]:
    """re;im pairs of a general matrix (or vector), rounded to f32."""
    return [r32(w) for z in np.asarray(m).reshape(-1) for w in (z.real, z.imag)]


def hargs(m: np.ndarray) -> list[float]:
    """re;im pairs of an exactly Hermitian f32 matrix from the lower triangle of m."""
    m = np.asarray(m, dtype=np.complex128)
    low = np.tril(m, -1)
    low = np.vectorize(lambda z: complex(r32(z.real), r32(z.imag)))(low) if m.shape[0] > 1 else low
    h = low + low.conj().T + np.diag([r32(x) for x in m.diagonal().real])
    return gargs(h)


def cnormal(*shape: int) -> np.ndarray:
    """Complex standard normal samples."""
    return RNG.normal(size=shape) + 1j * RNG.normal(size=shape)


def state(d: int) -> np.ndarray:
    """Return a generic full-rank state G G^dagger / Tr with G of size d x 2d."""
    g = cnormal(d, 2 * d)
    r = g @ g.conj().T
    return r / np.trace(r).real


def hermitian(d: int) -> np.ndarray:
    """Return a generic Hermitian matrix (G + G^dagger) / 4."""
    g = cnormal(d, d)
    return (g + g.conj().T) / 4


def unit_ket(d: int) -> np.ndarray:
    """Return a generic normalized ket."""
    v = cnormal(d)
    return v / np.linalg.norm(v)


SZ = np.diag([-1.0, 1.0]).astype(complex)
SM = np.array([[0, 1], [0, 0]], dtype=complex)
SX = np.array([[0, 1], [1, 0]], dtype=complex)


def destroy(d: int) -> np.ndarray:
    """Return the truncated annihilation operator."""
    return np.diag(np.sqrt(np.arange(1, d)), 1).astype(complex)


@dataclass
class Mdl:
    """A model as fixture arguments."""

    ints: list[int]
    args: list[float]


def mdl(h: np.ndarray, ls: list[np.ndarray], rates: list[float]) -> Mdl:
    """Return the ints [d, hn, jn, rn] and the args of a model."""
    d = h.shape[0]
    args = hargs(h)
    for lk in ls:
        args += gargs(lk)
    args += [r32(g) for g in rates]
    return Mdl([d, d * d, len(ls) * d * d, len(rates)], args)


def qubit() -> Mdl:
    """Return a driven qubit with decay and dephasing (dyadic entries)."""
    return mdl(0.5 * SZ + 0.25 * SX, [SM, SZ], [0.75, 0.125])


def decay() -> Mdl:
    """Return a qubit with decay only."""
    return mdl(0.5 * SZ, [SM], [1.0])


def oscillator(d: int, nth: float = 0.25) -> Mdl:
    """Return a driven damped oscillator at the thermal occupation nth."""
    a = destroy(d)
    h = a.conj().T @ a + 0.25 * (a + a.conj().T)
    return mdl(h, [a, a.conj().T], [0.5 * (1 + nth), 0.5 * nth])


def generic(d: int, m: int = 2, scale: int = 0) -> Mdl:
    """Return a generic model; H and the rates scaled by 2^scale."""
    h = hermitian(d)
    ls = [cnormal(d, d) / 2 for _ in range(m)]
    rates = [float(np.ldexp(r32(0.1 + 0.9 * RNG.random()), scale)) for _ in range(m)]
    hh = np.array(hargs(h))
    hh = np.ldexp(hh, scale)
    hm = (hh[0::2] + 1j * hh[1::2]).reshape(d, d)
    return mdl(hm, ls, rates)


def two_qubits() -> Mdl:
    """Two coupled qubits, each with its own decay."""
    i2 = np.eye(2)
    h = 0.5 * np.kron(SZ, i2) + 0.375 * np.kron(i2, SZ) + 0.125 * np.kron(SX, SX)
    return mdl(h, [np.kron(SM, i2), np.kron(i2, SM)], [0.5, 0.25])


def dephasing(d: int) -> Mdl:
    """Pure dephasing: every diagonal state is steady."""
    return mdl(np.diag(np.arange(d) * 0.5).astype(complex),
               [np.diag(np.arange(d)).astype(complex)], [0.5])


def nan_at(args: list[float], i: int) -> list[float]:
    """Args with a NaN at index i."""
    out = list(args)
    out[i] = NAN
    return out


@dataclass
class Case:
    """One fixture row before the routes run."""

    function: str
    variant: str
    case: str
    ints: list[int]
    args: list[float]
    error: str = "-"
    o: list[float] = field(default_factory=list)
    scale: float = 1.0
    x: list[float] | None = None
    k: dict[str, int] = field(default_factory=dict)


CASES: list[Case] = []


def add(key: str, ints: list[int], args: list[float], error: str = "-") -> None:
    """Add a row; key is "function case" (the variant is '-')."""
    function, case = key.split()
    CASES.append(Case(function, "-", case, ints, args, error))


def addm(key: str, m: Mdl, extra_ints: list[int], rest: list[float], error: str = "-") -> None:
    """Add a model row: ints [d, hn, jn, rn, *extra], args model + rest."""
    add(key, m.ints + extra_ints, m.args + rest, error)


def model_errors(fn: str, extra_ints: list[int], rest: list[float]) -> None:
    """Add the error rows of Model::new for a model function."""
    q = qubit()
    add(f"{fn} error", [0, 0, 0, 0, *extra_ints], rest, "InvalidInput:d")
    add(f"{fn} error", [17, 0, 0, 0, *extra_ints], rest, "InvalidInput:d")
    bad = list(q.args)
    bad[2] = r32(bad[2] + 0.5)
    add(f"{fn} error", q.ints + extra_ints, bad + rest, "InvalidInput:h")
    add(f"{fn} error", [2, 4, 3, 1, *extra_ints], q.args[:8] + q.args[8:14] + [0.5] + rest,
        "InvalidInput:jumps")
    add(f"{fn} error", q.ints + extra_ints, nan_at(q.args, 9) + rest, "InvalidInput:jumps")
    neg = list(q.args)
    neg[-1] = -0.125
    add(f"{fn} error", q.ints + extra_ints, neg + rest, "InvalidInput:rates")


def rho_of(d: int) -> list[float]:
    """Return a generic state."""
    return hargs(state(d))


# ---- cases --------------------------------------------------------------------------------


def generator_cases() -> None:
    """Rows of lindblad_rhs, liouvillian, effective_hamiltonian."""
    fn = "lindblad_rhs"
    for d, m in ((1, 1), (2, 2), (3, 2), (4, 3), (8, 2), (16, 2)):
        addm(f"{fn} generic", generic(d, m), [], gargs(cnormal(d, d) / 2))
    addm(f"{fn} state", generic(4, 2), [], rho_of(4))
    addm(f"{fn} exact", qubit(), [], hargs(np.array([[0.625, 0.125 - 0.25j],
                                                    [0.125 + 0.25j, 0.375]])))
    addm(f"{fn} oscillator", oscillator(6), [], rho_of(6))
    addm(f"{fn} closed", mdl(hermitian(3), [], []), [], rho_of(3))
    addm(f"{fn} zero_rate", mdl(hermitian(2), [SM], [0.0]), [], rho_of(2))
    for sc in (40, -40):
        addm(f"{fn} scaled", generic(3, 2, sc), [], rho_of(3))
    q = qubit()
    ss = F.steady_of(2, *F.model(q.ints, q.args)[1:4])
    addm(f"{fn} steady", q, [], hargs(np.array([[complex(ss[i, j]) for j in range(2)]
                                                for i in range(2)])))
    o = oscillator(4)
    ss = F.steady_of(4, *F.model(o.ints, o.args)[1:4])
    addm(f"{fn} steady", o, [], hargs(np.array([[complex(ss[i, j]) for j in range(4)]
                                                for i in range(4)])))
    model_errors(fn, [], rho_of(2))
    addm(f"{fn} error", qubit(), [], rho_of(2)[:6], "InvalidInput:rho")
    addm(f"{fn} error", qubit(), [], nan_at(rho_of(2), 3), "InvalidInput:rho")
    for fn in ("liouvillian", "effective_hamiltonian"):
        for d, m in ((1, 1), (2, 2), (3, 2), (4, 2)):
            addm(f"{fn} generic", generic(d, m), [], [])
        if fn == "effective_hamiltonian":
            addm(f"{fn} generic", generic(8, 3), [], [])
            addm(f"{fn} generic", generic(16, 1), [], [])
        addm(f"{fn} exact", qubit(), [], [])
        addm(f"{fn} oscillator", oscillator(3), [], [])
        addm(f"{fn} two_qubits", two_qubits(), [], [])
        addm(f"{fn} closed", mdl(hermitian(3), [], []), [], [])
        for sc in (40, -40):
            addm(f"{fn} scaled", generic(2, 2, sc), [], [])
        model_errors(fn, [], [])


def operator_cases() -> None:
    """Rows of the ladder operators and oscillator states."""
    for fn in ("destroy", "create", "number_operator"):
        for d in (1, 2, 3, 5, 8, 16):
            add(f"{fn} exact", [d], [])
        add(f"{fn} error", [0], [], "InvalidInput:d")
        add(f"{fn} error", [17], [], "InvalidInput:d")
    fn = "thermal_state"
    for d in (1, 2, 4, 8, 16):
        for nbar in (0.0, 0.25, 1.0, 3.5):
            add(f"{fn} generic", [d], [nbar])
    add(f"{fn} small", [8], [r32(1e-6)])
    add(f"{fn} large", [16], [1e6])
    add(f"{fn} large", [4], [r32(1e30)])
    add(f"{fn} error", [4], [NAN], "InvalidInput:nbar")
    add(f"{fn} error", [4], [-0.25], "InvalidInput:nbar")
    add(f"{fn} error", [0], [1.0], "InvalidInput:d")
    fn = "coherent_ket"
    for d in (1, 4, 8, 16):
        for al in ((0.0, 0.0), (0.5, 0.25), (2.0, -1.0), (-3.0, 4.0)):
            add(f"{fn} generic", [d], list(al))
    add(f"{fn} large", [16], [40.0, 30.0])
    add(f"{fn} large", [16], [64.0, 0.0])
    add(f"{fn} large", [16], [0.0, -48.0])
    add(f"{fn} error", [4], [65.0, 0.0], "InvalidInput:alpha")
    add(f"{fn} error", [4], [NAN, 0.0], "InvalidInput:alpha")
    add(f"{fn} error", [0], [1.0, 0.0], "InvalidInput:d")


def observe_cases() -> None:
    """Rows of expectation, trace_of, hermiticity_defect, purity_of."""
    for d in (1, 2, 3, 4, 8, 16):
        add("expectation generic", [d], gargs(cnormal(d, d)) + gargs(cnormal(d, d)))
        add("expectation state", [d], hargs(hermitian(d)) + rho_of(d))
    add("expectation exact", [2], hargs(SZ) + hargs(np.array([[0.25, 0.5], [0.5, 0.75]])))
    add("expectation error", [0], [], "InvalidInput:d")
    add("expectation error", [2], nan_at(gargs(SZ), 6) + hargs(SZ), "InvalidInput:op")
    add("expectation error", [2], gargs(SZ) + nan_at(hargs(SZ), 1), "InvalidInput:rho")
    for fn in ("trace_of", "hermiticity_defect", "purity_of"):
        for d in (1, 2, 3, 4, 8, 16):
            add(f"{fn} generic", [d], gargs(cnormal(d, d)))
        for d in (2, 4):
            add(f"{fn} state", [d], rho_of(d))
        add(f"{fn} exact", [2], hargs(np.array([[0.25, 0.5j], [-0.5j, 0.75]])))
        add(f"{fn} error", [0], [], "InvalidInput:d")
        add(f"{fn} error", [2], [1.0] * 6, "InvalidInput:a" if fn != "purity_of"
            else "InvalidInput:rho")
        add(f"{fn} error", [2], nan_at([0.5] * 8, 0), "InvalidInput:a" if fn != "purity_of"
            else "InvalidInput:rho")


def liou_args(m: Mdl) -> tuple[int, list[float]]:
    """Return the Liouvillian of a model as complex_expm arguments (rounded to f32)."""
    d, h, ls, g, _ = F.model(m.ints, m.args)
    s = F.liou_o(d, h, ls, g)
    return d * d, [r32(float(v)) for v in F.flat(s)]


def expm_cases() -> None:
    """Rows of complex_expm."""
    fn = "complex_expm"
    for n in (1, 2, 3, 4, 8, 16):
        add(f"{fn} generic", [n], [*gargs(cnormal(n, n) / 2), 1.0])
    add(f"{fn} generic", [32], [*gargs(cnormal(32, 32) / 4), 0.5])
    add(f"{fn} zero_t", [3], [*gargs(cnormal(3, 3)), 0.0])
    add(f"{fn} negative_t", [3], [*gargs(cnormal(3, 3) / 2), -1.5])
    add(f"{fn} zero", [3], [0.0] * 18 + [2.0])
    nil = np.triu(cnormal(4, 4), 1)
    add(f"{fn} nilpotent", [4], [*gargs(nil), 1.0])
    add(f"{fn} unitary", [4], [*gargs(-1j * np.array(hermitian(4))), 64.0])
    n, s = liou_args(qubit())
    add(f"{fn} liouvillian", [n], [*s, 3.0])
    n, s = liou_args(mdl(0.5 * SZ, [SM], [64.0]))
    add(f"{fn} stiff", [n], [*s, 1.0])
    n, s = liou_args(oscillator(3))
    add(f"{fn} liouvillian", [n], [*s, 2.0])
    add(f"{fn} large_norm", [2], [*gargs(np.array([[-3, 1], [0.5, -2]])), 16.0])
    add(f"{fn} error", [0], [1.0], "InvalidInput:n")
    add(f"{fn} error", [257], [1.0], "InvalidInput:n")
    add(f"{fn} error", [2], [*nan_at(gargs(cnormal(2, 2)), 2), 1.0], "InvalidInput:a")
    add(f"{fn} error", [2], [*gargs(cnormal(2, 2))[:6], 1.0], "InvalidInput:a")
    add(f"{fn} error", [2], [*gargs(cnormal(2, 2)), math.inf], "InvalidInput:t")
    add(f"{fn} overflow", [1], [1000.0, 0.0, 1.0], "NoValue")


def evolve_cases() -> None:
    """Rows of evolve_rk4, evolve_adaptive, propagator, evolve_exact."""
    fn = "evolve_rk4"
    for steps in (1, 10, 100):
        addm(f"{fn} qubit", qubit(), [steps], [*rho_of(2), 2.0])
    addm(f"{fn} oscillator", oscillator(4), [50], [*rho_of(4), 3.0])
    addm(f"{fn} generic", generic(3, 2), [20], [*gargs(cnormal(3, 3) / 2), 1.0])
    addm(f"{fn} two_qubits", two_qubits(), [40], [*rho_of(4), 4.0])
    addm(f"{fn} negative_t", qubit(), [10], [*rho_of(2), -0.5])
    addm(f"{fn} zero_t", qubit(), [3], [*rho_of(2), 0.0])
    model_errors(fn, [5], [*rho_of(2), 1.0])
    addm(f"{fn} error", qubit(), [5], [*nan_at(rho_of(2), 0), 1.0], "InvalidInput:rho0")
    addm(f"{fn} error", qubit(), [5], [*rho_of(2), NAN], "InvalidInput:t")
    addm(f"{fn} error", qubit(), [0], [*rho_of(2), 1.0], "InvalidInput:steps")
    fn = "evolve_adaptive"
    for tol in (2.0**-10, 2.0**-16):
        addm(f"{fn} qubit", qubit(), [], [*rho_of(2), 5.0, tol])
        addm(f"{fn} oscillator", oscillator(4), [], [*rho_of(4), 2.0, tol])
        addm(f"{fn} generic", generic(3, 2), [], [*rho_of(3), 1.5, tol])
        addm(f"{fn} stiff", mdl(0.5 * SZ + 0.25 * SX, [SM], [1024.0]), [], [*rho_of(2), 1.0, tol])
    addm(f"{fn} zero_t", qubit(), [], [*rho_of(2), 0.0, 2.0 ** (-10)])
    model_errors(fn, [], [*rho_of(2), 1.0, 2.0**-10])
    addm(f"{fn} error", qubit(), [], [*rho_of(2)[:4], 1.0, 2.0 ** (-10)], "InvalidInput:rho0")
    addm(f"{fn} error", qubit(), [], [*rho_of(2), -1.0, 2.0 ** (-10)], "InvalidInput:t")
    addm(f"{fn} error", qubit(), [], [*rho_of(2), 1.0, r32(1e-30)], "InvalidInput:tol")
    addm(f"{fn} error", qubit(), [], [*rho_of(2), 1.0, 0.5], "InvalidInput:tol")
    fn = "propagator"
    addm(f"{fn} qubit", qubit(), [], [1.0])
    addm(f"{fn} qubit", decay(), [], [3.0])
    addm(f"{fn} generic", generic(3, 2), [], [0.75])
    addm(f"{fn} negative_t", qubit(), [], [-0.5])
    addm(f"{fn} zero_t", generic(2, 1), [], [0.0])
    addm(f"{fn} stiff", mdl(0.5 * SZ, [SM], [256.0]), [], [4.0])
    model_errors(fn, [], [1.0])
    addm(f"{fn} error", qubit(), [], [NAN], "InvalidInput:t")
    fn = "evolve_exact"
    addm(f"{fn} qubit", qubit(), [], [*rho_of(2), 2.0])
    addm(f"{fn} oscillator", oscillator(4), [], [*rho_of(4), 3.0])
    addm(f"{fn} generic", generic(3, 2), [], [*gargs(cnormal(3, 3)), 1.0])
    addm(f"{fn} two_qubits", two_qubits(), [], [*rho_of(4), 2.5])
    addm(f"{fn} stiff", mdl(0.5 * SZ + 0.25 * SX, [SM], [256.0]), [], [*rho_of(2), 4.0])
    addm(f"{fn} negative_t", qubit(), [], [*rho_of(2), -0.25])
    model_errors(fn, [], [*rho_of(2), 1.0])
    addm(f"{fn} error", qubit(), [], [*nan_at(rho_of(2), 5), 1.0], "InvalidInput:rho0")
    addm(f"{fn} error", qubit(), [], [*rho_of(2), math.inf], "InvalidInput:t")


def steady_cases() -> None:
    """Rows of steady_state."""
    fn = "steady_state"
    addm(f"{fn} qubit", qubit(), [], [])
    addm(f"{fn} qubit", decay(), [], [])
    for d in (4, 6):
        addm(f"{fn} oscillator", oscillator(d), [], [])
    addm(f"{fn} thermal", mdl(destroy(5).conj().T @ destroy(5),
                              [destroy(5), destroy(5).conj().T], [0.75, 0.25]), [], [])
    for d in (2, 3, 4):
        addm(f"{fn} generic", generic(d, 2), [], [])
    addm(f"{fn} two_qubits", two_qubits(), [], [])
    addm(f"{fn} ratio", mdl(0.5 * SZ + 0.25 * SX, [SM, SZ], [2.0**10, 2.0**-10]), [], [])
    addm(f"{fn} not_unique", dephasing(3), [], [], "NoValue")
    addm(f"{fn} not_unique", mdl(np.diag([0.0, 1.0, 3.0]).astype(complex), [], []), [], [],
         "NoValue")
    model_errors(fn, [], [])


def qubit_cases() -> None:
    """Rows of qubit_relaxation and driven_qubit_steady_state."""
    fn = "qubit_relaxation"
    for g1, gp, om, t in ((0.5, 0.25, 1.0, 2.0), (1.0, 0.0, 3.0, 0.5), (0.0, 0.5, -2.0, 1.0),
                          (0.125, 0.0625, 10.0, 4.0)):
        add(f"{fn} generic", [], [g1, gp, om, *rho_of(2), t])
    add(f"{fn} small", [], [r32(1e-6), r32(1e-7), 1.0, *rho_of(2), 0.5])
    add(f"{fn} long", [], [1.0, 1.0, 1.0, *rho_of(2), 60.0])
    add(f"{fn} fast_phase", [], [0.5, 0.0, 1000.0, *rho_of(2), 3.0])
    add(f"{fn} zero_t", [], [0.5, 0.25, 1.0, *rho_of(2), 0.0])
    good = rho_of(2)
    add(f"{fn} error", [], [-0.5, 0.25, 1.0, *good, 1.0], "InvalidInput:gamma1")
    add(f"{fn} error", [], [0.5, NAN, 1.0, *good, 1.0], "InvalidInput:gamma_phi")
    add(f"{fn} error", [], [0.5, 0.25, math.inf, *good, 1.0], "InvalidInput:omega")
    bad = list(good)
    bad[2] = r32(bad[2] + 0.25)
    add(f"{fn} error", [], [0.5, 0.25, 1.0, *bad, 1.0], "InvalidInput:rho0")
    add(f"{fn} error", [], [0.5, 0.25, 1.0, *good, -1.0], "InvalidInput:t")
    fn = "driven_qubit_steady_state"
    drives = ((1.0, 0.0, 1.0, 0.0), (0.5, 0.25, 1.0, 0.125), (4.0, -2.0, 0.5, 0.25),
              (0.0, 1.0, 1.0, 0.5), (r32(0.01), 3.0, 1.0, 0.0), (100.0, 1.0, 0.25, 0.0))
    for om, de, g1, gp in drives:
        add(f"{fn} generic", [], [om, de, g1, gp])
    for e in (70, -70):
        add(f"{fn} scaled", [], [float(np.ldexp(v, e)) for v in (0.75, -0.5, 1.0, 0.25)])
    add(f"{fn} error", [], [NAN, 0.0, 1.0, 0.0], "InvalidInput:omega_rabi")
    add(f"{fn} error", [], [1.0, math.inf, 1.0, 0.0], "InvalidInput:detuning")
    add(f"{fn} error", [], [1.0, 0.0, 0.0, 0.5], "InvalidInput:gamma1")
    add(f"{fn} error", [], [1.0, 0.0, 1.0, -0.5], "InvalidInput:gamma_phi")


def jump_cases() -> None:
    """Rows of normalize_ket, jump_probabilities, apply_jump."""
    fn = "normalize_ket"
    for d in (1, 2, 4, 16):
        add(f"{fn} generic", [d], gargs(cnormal(d)))
    add(f"{fn} tiny", [3], [float(v) for v in np.ldexp(np.array(gargs(cnormal(3))), -100)])
    add(f"{fn} huge", [3], [float(v) for v in np.ldexp(np.array(gargs(cnormal(3))), 100)])
    add(f"{fn} exact", [2], [3.0, 0.0, 0.0, 4.0])
    add(f"{fn} zero", [3], [0.0] * 6, "NoValue")
    add(f"{fn} error", [0], [], "InvalidInput:d")
    add(f"{fn} error", [2], [1.0, 0.0, NAN, 0.0], "InvalidInput:psi")
    add(f"{fn} error", [2], [1.0, 0.0], "InvalidInput:psi")
    for fn in ("jump_probabilities", "apply_jump"):
        cases = [("qubit", qubit(), unit_ket(2)), ("oscillator", oscillator(4), unit_ket(4)),
                 ("generic", generic(3, 2), cnormal(3)), ("generic", generic(8, 3), unit_ket(8))]
        for case, m, psi in cases:
            for which in range(m.ints[3]) if fn == "apply_jump" else [None]:
                extra = [] if which is None else [which]
                addm(f"{fn} {case}", m, extra, gargs(psi))
        extra = [] if fn == "jump_probabilities" else [0]
        model_errors(fn, extra, gargs(unit_ket(2)))
        addm(f"{fn} error", qubit(), extra, gargs(unit_ket(2))[:2], "InvalidInput:psi")
    addm("apply_jump zero", decay(), [0], [1.0, 0.0, 0.0, 0.0], "NoValue")
    addm("apply_jump error", qubit(), [2], gargs(unit_ket(2)), "InvalidInput:which")


def trajectory_cases() -> None:
    """Rows of no_jump_evolve and jump_trajectory."""
    fn = "no_jump_evolve"
    addm(f"{fn} qubit", qubit(), [], [*gargs(unit_ket(2)), 1.5])
    addm(f"{fn} qubit", decay(), [], [0.0, 0.0, 1.0, 0.0, 2.0])
    addm(f"{fn} oscillator", oscillator(4), [], [*gargs(unit_ket(4)), 2.0])
    addm(f"{fn} generic", generic(3, 2), [], [*gargs(cnormal(3)), 0.75])
    addm(f"{fn} zero_t", qubit(), [], [*gargs(unit_ket(2)), 0.0])
    addm(f"{fn} long", decay(), [], [0.0, 0.0, 0.625, 0.75, 30.0])
    model_errors(fn, [], [*gargs(unit_ket(2)), 1.0])
    addm(f"{fn} error", qubit(), [], [*gargs(unit_ket(2))[:2], 1.0], "InvalidInput:psi")
    addm(f"{fn} error", qubit(), [], [*gargs(unit_ket(2)), NAN], "InvalidInput:t")
    fn = "jump_trajectory"
    excited = [0.0, 0.0, 1.0, 0.0]
    addm(f"{fn} no_jump", decay(), [], [*excited, 0.5, 0.25])
    addm(f"{fn} one_jump", decay(), [], [*excited, 3.0, 0.5, 0.375, 0.75])
    addm(f"{fn} qubit", qubit(), [], [*gargs(unit_ket(2)), 4.0, 0.625, 0.3125, 0.4375, 0.8125,
                                      0.5625, 0.6875, 0.1875, 0.9375])
    addm(f"{fn} oscillator", oscillator(4), [],
         [*gargs(unit_ket(4)), 3.0, *[r32(v) for v in (0.71, 0.33, 0.52, 0.91, 0.44, 0.27,
                                                          0.66, 0.13, 0.58, 0.39)]])
    addm(f"{fn} generic", generic(3, 2), [],
         [*gargs(unit_ket(3)), 2.0, *[r32(v) for v in (0.6, 0.2, 0.45, 0.8, 0.35, 0.55, 0.7,
                                                          0.15, 0.62, 0.48, 0.31, 0.77)]])
    addm(f"{fn} two_qubits", two_qubits(), [],
         [*gargs(unit_ket(4)), 5.0, *[r32(v) for v in (0.42, 0.61, 0.23, 0.38, 0.87, 0.54,
                                                          0.29, 0.72, 0.36, 0.64)]])
    addm(f"{fn} ran_out", decay(), [], [*excited, 3.0, 0.5], "NoValue")
    addm(f"{fn} zero_psi", decay(), [], [0.0, 0.0, 0.0, 0.0, 1.0, 0.5], "NoValue")
    model_errors(fn, [], [*excited, 1.0, 0.5])
    addm(f"{fn} error", decay(), [], [*excited, -1.0, 0.5], "InvalidInput:t")
    addm(f"{fn} error", decay(), [], [*excited, 1.0, 0.0], "InvalidInput:uniforms")
    addm(f"{fn} error", decay(), [], [*excited, 1.0, 0.5, 1.0], "InvalidInput:uniforms")
    addm(f"{fn} error", decay(), [], [*nan_at(excited, 1), 1.0, 0.5], "InvalidInput:psi0")


# ---- routes, scales, tolerance factors -------------------------------------------------------


def fro2(a: list[float]) -> float:
    """Return the sum of squares."""
    return math.fsum(v * v for v in a)


def model_term_size(f: str, a: list[float], i: list[int]) -> float:
    """Return the term size of a row of a model function (design point C8 of PLAN.md)."""
    d, hn, jn, rn = i[:4]
    h = a[: 2 * hn]
    ls = [a[2 * hn + 2 * d * d * k: 2 * hn + 2 * d * d * (k + 1)] for k in range(jn // (d * d))]
    g = a[2 * hn + 2 * jn: 2 * hn + 2 * jn + rn]
    rest = a[2 * hn + 2 * jn + rn:]
    jump_part = math.fsum(gk * fro2(lk) for lk, gk in zip(ls, g, strict=True))
    gen = math.sqrt(fro2(h)) + jump_part
    sizes = {
        "lindblad_rhs": gen * math.sqrt(fro2(rest)),
        "liouvillian": gen,
        "effective_hamiltonian": gen,
        "jump_probabilities": jump_part * fro2(rest),
    }
    if f in {"evolve_rk4", "evolve_adaptive", "evolve_exact"}:
        return math.sqrt(fro2(rest[: 2 * d * d]))
    return sizes.get(f, 0.0)


def term_size(c: Case) -> float:
    """Return the size of the terms of a row (design point C8 of PLAN.md)."""
    f, a, i = c.function, c.args, c.ints
    if f in MODEL_FUNCS:
        return model_term_size(f, a, i)
    d = i[0] if i else 0
    if f == "expectation":
        return math.sqrt(fro2(a[: 2 * d * d]) * fro2(a[2 * d * d:]))
    if f == "purity_of":
        return fro2(a)
    if f in {"trace_of", "hermiticity_defect"}:
        return math.sqrt(fro2(a))
    return 0.0


def scale_of(c: Case, o: list[float]) -> float:
    """Return max(1, max |o_i|, the term size of the row)."""
    return max([1.0, term_size(c), *[abs(v) for v in o]])


def mirror_error(c: Case, ty: str) -> float:
    """Return the largest error of the mirror in units of eps * scale; stop when it has no value."""
    try:
        m = M.run(c.function, c.variant, c.ints, c.args, ty)
    except (M.NoValueError, M.InvalidInputError) as e:
        msg = f"mirror {ty} gives no value: {c.function} {c.case} {c.ints}: {e!r}"
        raise SystemExit(msg) from e
    if len(m) != len(c.o) or not all(math.isfinite(v) for v in m):
        msg = f"mirror {ty} result has the wrong shape or no finite value: {c.function} {c.case}"
        raise SystemExit(msg)
    if c.function == "jump_trajectory" and m[0] != c.o[0]:
        msg = f"mirror {ty} gives {m[0]} jumps, oracle {c.o[0]}: {c.case}"
        raise SystemExit(msg)
    eps = float(np.finfo(np.float32 if ty == "f32" else np.float64).eps)
    return max(abs(a - b) for a, b in zip(m, c.o, strict=True)) / (eps * c.scale)


def check_error_row(c: Case) -> None:
    """Stop when a NoValue row has an oracle value or the mirror gives another outcome."""
    if c.error != "NoValue":
        return
    o_fn, _ = F.ROUTES[c.function]
    try:
        o_fn(c.variant, c.ints, c.args)
    except F.NoValueError:
        pass
    except (ValueError, ZeroDivisionError):
        if c.function != "complex_expm":
            raise
    else:
        if c.function != "complex_expm":
            msg = f"{c.function}: NoValue row has an oracle value"
            raise SystemExit(msg)
    for ty in ("f32", "f64"):
        try:
            M.run(c.function, c.variant, c.ints, c.args, ty)
        except M.NoValueError:
            continue
        msg = f"{c.function} {c.case}: mirror {ty} gives a value, row says NoValue"
        raise SystemExit(msg)


def run_case(c: Case) -> float:
    """Compute o, x and the scale of a value row; return the O-S difference / scale."""
    o_fn, s_fn = F.ROUTES[c.function]
    F.Margins.smallest = mp.mpf(1)
    ov = o_fn(c.variant, c.ints, c.args)
    if c.function == "jump_trajectory" and F.Margins.smallest < MARGIN:
        msg = f"jump_trajectory {c.case}: a decision is {F.Margins.smallest} from its edge"
        raise SystemExit(msg)
    sv = s_fn(c.variant, c.ints, c.args)
    c.o = [float(v) for v in ov]
    c.scale = scale_of(c, c.o)
    diff = max(abs(mp.mpf(a) - mp.mpf(b)) for a, b in zip(ov, sv, strict=True)) / c.scale
    if len(ov) != len(sv) or diff > S_TOL:
        msg = f"routes O and S differ: {c.function} {c.case} {c.ints}: {diff}"
        raise SystemExit(msg)
    x_fn = F.XROUTES.get(c.function)
    x = x_fn(c.variant, c.ints, c.args) if x_fn else None
    if x is not None and len(x) == len(c.o) and max(
            abs(a - b) for a, b in zip(x, c.o, strict=True)) <= X_TOL * c.scale:
        c.x = x
    return float(diff)


def pow2_at_least(v: float) -> int:
    """Return the smallest power of two at least v (at least K_FLOOR)."""
    k = K_FLOOR
    while k < v:
        k *= 2
    return k


@dataclass
class Stats:
    """Numbers for the fixture header."""

    os_diff: float = 0.0
    x_dropped: int = 0
    worst: dict[str, dict[str, tuple[float, str]]] = field(default_factory=dict)


def tolerance_factors(stats: Stats) -> None:
    """Set k per (function, variant, case) and type from the mirror errors."""
    groups: dict[tuple[str, str, str], list[Case]] = {}
    for c in CASES:
        if c.error == "-":
            groups.setdefault((c.function, c.variant, c.case), []).append(c)
    for ty in ("f32", "f64"):
        worst = stats.worst.setdefault(ty, {})
        for key, rows in groups.items():
            err = max(mirror_error(c, ty) for c in rows)
            k = pow2_at_least(K_FACTOR * err)
            for c in rows:
                c.k[ty] = k
            if err > worst.get(key[0], (-1.0, ""))[0]:
                worst[key[0]] = (err, key[2])


def fmt(v: float) -> str:
    """Shortest round-trip text of a float."""
    return repr(float(v))


def row_text(c: Case, ty: str) -> str:
    """One data line."""
    ints = ";".join(str(i) for i in c.ints) or "-"
    args = ";".join(fmt(v) for v in c.args) or "-"
    if c.error != "-":
        return f"{c.function}\t{c.variant}\t{c.case}\t{ints}\t{args}\t{c.error}\t-\t-\t-\t-"
    x = ";".join(fmt(v) for v in c.x) if c.x is not None else "-"
    return "\t".join([c.function, c.variant, c.case, ints, args, "-",
                      ";".join(fmt(v) for v in c.o), fmt(c.scale), str(c.k[ty]), x])


def header(ty: str, n: int, date: str, stats: Stats) -> list[str]:
    """Return the header lines of a fixture file."""
    eps = "2^-23" if ty == "f32" else "2^-52"
    worst = ", ".join(f"{f} {e:.1f} ({case})" for f, (e, case) in sorted(stats.worst[ty].items()))
    return [
        (f"# generator: tools/oracle/gen_fixtures.py {VERSION}; python {platform.python_version()};"
         f" mpmath {mp.__version__}; numpy {np.__version__}; scipy {scipy.__version__};"
         f" date {date}"),
        f"# file: {ty} values of every function of the plan; {n} rows; eps = {eps}",
        ("# inputs: every argument is an f32 value (both files hold the same inputs); route O:"
         f" mpmath {mp.__version__} at {DIGITS} digits; an oracle value is the nearest binary64"
         " value"),
        ("# columns: ints: the integer arguments (';' between them, '-': none); a model function"
         " has ints d;hn;jn;rn first (the complex entries of h and of jumps, the number of"
         " rates), then its own integers (steps, which); args: the float arguments in the order"
         " of the signature, a model as h, jumps, rates first, a complex matrix or vector as"
         " re;im pairs in row-major order; variant: '-'; case: the input family"),
        ("# error: '-' (a value), NoValue (Error::NoValue) or InvalidInput:<name>; o: the oracle"
         " values ';' between them (a complex result as re;im pairs in row-major order;"
         " normalize_ket: the norm, then the ket; jump_probabilities: the sum, then each rate;"
         " no_jump_evolve: |phi|^2, then phi; jump_trajectory: the number of jumps, then the"
         " ket)"),
        ("# route O check: max over i of |y_i - o_i| <= k * eps * scale. scale: max(1, max |o_i|,"
         " the term size: lindblad_rhs |H||rho| + sum gamma |L|^2 |rho|; liouvillian,"
         " effective_hamiltonian |H| + sum gamma |L|^2; jump_probabilities sum gamma |L|^2"
         " |psi|^2; evolve_* |rho0|; expectation |op||rho|; purity_of |rho|^2; trace_of,"
         " hermiticity_defect |a|; other functions 0; |.| the Frobenius norm)"),
        (f"# k: the smallest power of two >= {K_FACTOR} * (largest error of the float mirror of"
         " the stated method in this type, tools/oracle/mirror.py, in units of eps * scale) per"
         f" function, variant and case, at least {K_FLOOR}"),
        ("# x (route X): numpy and scipy in float64 ('-': none, or dropped: farther than"
         f" {X_TOL} * scale from o); check max |y_i - x_i| <= k * eps * scale + max |x_i - o_i|"),
        f"# largest difference of routes O and S (units of scale): {stats.os_diff:.3g}",
        f"# largest error of the float mirror per function (units of eps * scale; case): {worst}",
        f"# x values dropped: {stats.x_dropped}",
    ]


def sha(path: pathlib.Path) -> str:
    """sha256 of a file."""
    return hashlib.sha256(path.read_bytes()).hexdigest()


def check_tableau() -> None:
    """Stop when the Dormand-Prince weights of the mirror are not consistent."""
    b = [mp.mpf(p) / q for p, q in M.DP_B]
    e = [mp.mpf(p) / q for p, q in M.DP_E]
    bstar = [*b, mp.mpf(0)]
    bstar = [x - y for x, y in zip(bstar, e, strict=True)]
    rows = [mp.fsum(mp.mpf(p) / q for p, q in r) for r in M.DP_A[1:]]
    c = [mp.mpf(1) / 5, mp.mpf(3) / 10, mp.mpf(4) / 5, mp.mpf(8) / 9, mp.mpf(1)]
    if (abs(mp.fsum(b) - 1) > S_TOL or abs(mp.fsum(bstar) - 1) > S_TOL
            or any(abs(x - y) > S_TOL for x, y in zip(rows, c, strict=True))):
        msg = "Dormand-Prince tableau is not consistent"
        raise SystemExit(msg)


def write_manifest(counts: dict[str, int]) -> None:
    """Write the MANIFEST: the fixtures, the generator sources and the files of tests/data."""
    manifest = [("# sha256 of each fixture file, generator source and tests/data file; rows = data"
                 " rows (0 for a source or tests/data file). Written by"
                 " tools/oracle/gen_fixtures.py; checked by tools/check_fixtures.py.")]
    manifest += [f"{sha(FIX / n)}  {r}  tests/fixtures/{n}" for n, r in counts.items()]
    data = [p.relative_to(ROOT).as_posix() for p in sorted((ROOT / "tests/data").glob("*.tsv"))]
    manifest += [f"{sha(ROOT / s)}  0  {s}" for s in (*SOURCES, *data)]
    (FIX / "MANIFEST").write_text("\n".join(manifest) + "\n", encoding="utf-8")


def listed_counts() -> dict[str, int]:
    """Row counts of the fixtures in the MANIFEST; stop when a fixture differs from its hash."""
    counts = {}
    for line in (FIX / "MANIFEST").read_text(encoding="utf-8").splitlines():
        if line.startswith("#"):
            continue
        digest, rows, rel = line.split(None, 2)
        if rel.startswith("tests/fixtures/"):
            if sha(ROOT / rel) != digest:
                msg = f"{rel} differs from MANIFEST: run the full generator"
                raise SystemExit(msg)
            counts[rel.removeprefix("tests/fixtures/")] = int(rows)
    return counts


def main() -> int:
    """Build the rows, run the routes, write the files."""
    parser = argparse.ArgumentParser()
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--date", help="write the fixtures and the MANIFEST")
    mode.add_argument("--manifest-only", action="store_true",
                      help="write the MANIFEST again; the fixtures stay as they are")
    args = parser.parse_args()
    if args.manifest_only:
        write_manifest(listed_counts())
        return 0
    date = args.date
    check_tableau()
    generator_cases()
    operator_cases()
    observe_cases()
    expm_cases()
    evolve_cases()
    steady_cases()
    qubit_cases()
    jump_cases()
    trajectory_cases()
    stats = Stats()
    for c in CASES:
        if c.error == "-":
            stats.os_diff = max(stats.os_diff, run_case(c))
            stats.x_dropped += c.x is None
        else:
            check_error_row(c)
    tolerance_factors(stats)
    FIX.mkdir(parents=True, exist_ok=True)
    counts = {}
    for ty, name in (("f64", "values.tsv"), ("f32", "values_f32.tsv")):
        lines = [*header(ty, len(CASES), date, stats), "\t".join(COLUMNS)]
        lines += [row_text(c, ty) for c in CASES]
        (FIX / name).write_text("\n".join(lines) + "\n", encoding="utf-8")
        counts[name] = len(CASES)
    write_manifest(counts)
    print(f"wrote {len(CASES)} rows per file; O-S {stats.os_diff:.3g};"
          f" x dropped {stats.x_dropped}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
