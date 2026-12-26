"""Generate fresh SVERIF oracle points; record unavailable routes in the report."""

import argparse
import importlib
import platform
import sys
import types
from functools import partial
from itertools import combinations
from pathlib import Path
from typing import Any, TypeAlias

import numpy as np

mp = importlib.import_module("mpmath")
ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools" / "oracle"))
SCIPY_NOTE = "present"
try:
    importlib.import_module("scipy.linalg")
    importlib.import_module("scipy.optimize")
except ImportError:
    SCIPY_NOTE = "SKIPPED: scipy not installed"
    for name in ("scipy", "scipy.linalg", "scipy.optimize"):
        sys.modules[name] = types.ModuleType(name)
F = importlib.import_module("formulas")
M = importlib.import_module("mirror")

DATE = "2026-12-26"
Mat: TypeAlias = Any


def f32(x: float) -> float:
    """Round to f32 so that the input is exact in both types."""
    return float(np.float32(x))


def cplx(rng: np.random.Generator, n: int, scale: float = 1.0) -> list[float]:
    """Draw finite complex entries for numerical probes."""
    return [f32(rng.uniform(-scale, scale)) for _ in range(2 * n)]


def herm(
    rng: np.random.Generator,
    d: int,
    lo: float = 0.15,
    hi: float = 0.4,
    off: float = 0.03,
) -> list[float]:
    """Return a diagonally dominant, hence positive, Hermitian f32 matrix."""
    diag = [f32(rng.uniform(lo, hi)) for _ in range(d)]
    m = [[(0.0, 0.0)] * d for _ in range(d)]
    for i in range(d):
        m[i][i] = (diag[i], 0.0)
        for j in range(i):
            re, im = f32(rng.uniform(-off, off)), f32(rng.uniform(-off, off))
            m[i][j], m[j][i] = (re, im), (re, -im)
    return [v for row in m for z in row for v in z]


MpMatrix = Any


def mat(d: int, a: list[float]) -> MpMatrix:
    """Build an mpmath complex matrix from row-major (re, im) pairs."""
    return mp.matrix(
        [
            [mp.mpc(a[2 * (i * d + j)], a[2 * (i * d + j) + 1]) for j in range(d)]
            for i in range(d)
        ]
    )


def o_spectral(kind: str, _v: str, ints: list[int], a: list[float]) -> list[Any]:
    """Route O: 60-digit eigenvalues, entropy, trace distance or Uhlmann fidelity."""
    d, n = ints[0], 2 * ints[0] ** 2
    if kind == "tdist":
        a = [x - y for x, y in zip(a[:n], a[n:], strict=True)]
    w, u = mp.eigh(mat(d, a[:n]))
    spec = [w[i] for i in range(d)]
    if kind == "eig":
        return spec
    if kind == "entropy":
        return [sum((-v * mp.log(v) for v in spec if v > 0), mp.mpf(0))]
    if kind == "tdist":
        return [sum((abs(v) for v in spec), mp.mpf(0)) / 2]
    root = u * mp.diag([mp.sqrt(max(v, 0)) for v in spec]) * u.H
    m = root * mat(d, a[n:]) * root
    mu = mp.eigh((m + m.H) / 2, eigvals_only=True)
    return [sum((mp.sqrt(max(mu[i], 0)) for i in range(d)), mp.mpf(0)) ** 2]


def o_thermal_relax(_v: str, _i: list[int], a: list[float]) -> list[Any]:
    """Route O: exp(L t), 4 by 4 Lindblad superoperator, with sigma_z diag(-1, 1)."""
    g1, nb, gp, om, t = (
        mp.mpf(a[0]),
        mp.mpf(a[1]),
        mp.mpf(a[2]),
        mp.mpf(a[3]),
        mp.mpf(a[12]),
    )
    z, lo, up = (
        mp.diag([-1, 1]),
        mp.matrix([[0, 1], [0, 0]]),
        mp.matrix([[0, 0], [1, 0]]),
    )
    jumps = [(g1 * (nb + 1), lo), (g1 * nb, up), (gp / 2, z)]
    liou = mp.zeros(4, 4)
    for col in range(4):
        x = mp.zeros(2, 2)
        x[col // 2, col % 2] = 1
        h = om / 2 * z
        y = -1j * (h * x - x * h)
        for rate, op in jumps:
            y += rate * (op * x * op.H - (op.H * op * x + x * op.H * op) / 2)
        for row in range(4):
            liou[row, col] = y[row // 2, row % 2]
    v0 = mp.matrix([mp.mpc(a[4 + 2 * k], a[5 + 2 * k]) for k in range(4)])
    v = mp.expm(liou * t) * v0
    return [c for k in range(4) for c in (v[k].real, v[k].imag)]


def o_bloch(kind: str, _v: str, _i: list[int], a: list[float]) -> list[Any]:
    """Route O: Bloch vector (2 Re rho10, 2 Im rho10, rho11 - rho00), or its inverse."""
    if kind == "vec":
        return [2 * mp.mpf(a[4]), 2 * mp.mpf(a[5]), mp.mpf(a[6]) - mp.mpf(a[0])]
    x, y, z = (mp.mpf(v) for v in a)
    return [(1 - z) / 2, 0, x / 2, -y / 2, x / 2, y / 2, (1 + z) / 2, 0]


ORACLES = {
    "qubit_relaxation": F.o_relax,
    "driven_qubit_steady_state": F.o_driven,
    "thermal_state": F.o_thermal,
    "expectation": F.o_expect,
    "trace_of": F.o_trace,
    "hermiticity_defect": F.o_hdefect,
    "purity_of": F.o_purity,
    "complex_expm": F.o_expm,
    "hermitian_eigenvalues": partial(o_spectral, "eig"),
    "hermitian_eigensystem": partial(o_spectral, "eig"),
    "von_neumann_entropy": partial(o_spectral, "entropy"),
    "trace_distance": partial(o_spectral, "tdist"),
    "state_fidelity": partial(o_spectral, "fid"),
    "qubit_thermal_relaxation": o_thermal_relax,
    "bloch_vector": partial(o_bloch, "vec"),
    "bloch_state": partial(o_bloch, "state"),
}


def points() -> list[tuple[str, list[int], list[float], list[Any]]]:
    """Return (function, ints, args, oracle) rows."""
    rng = np.random.default_rng(20261206)
    rows = []
    rho = [f32(0.31), 0.0, f32(0.07), f32(-0.11), f32(0.07), f32(0.11), f32(0.69), 0.0]
    for g1, gp, om, t in ((0.37, 0.21, 1.3, 0.9), (0.0, 0.45, -2.1, 1.7), (0.6, 0.0, 0.7, 1e-6),
                          (1.1, 0.3, 4.2, 35.0), (0.0, 0.0, 0.0, 3.0)):
        a = [f32(g1), f32(gp), f32(om), *rho, f32(t)]
        rows.append(("qubit_relaxation", [], a, F.o_relax("-", [], a)))
    for om, de, g1, gp in ((0.83, -0.41, 0.52, 0.17), (0.0, 0.9, 0.3, 0.1),
                           (25.0, 1.5, 0.2, 0.0), (0.4, 0.0, 1.9, 0.6)):
        a = [f32(om), f32(de), f32(g1), f32(gp)]
        rows.append(("driven_qubit_steady_state", [], a, F.o_driven("-", [], a)))
    for d, nb in ((1, 0.7), (3, 1e-5), (7, 0.93), (16, 2.5), (16, 3000.0), (5, 0.0)):
        rows.append(("thermal_state", [d], [f32(nb)], F.o_thermal("-", [d], [f32(nb)])))
    for d in (1, 2, 3, 4):
        m, r = cplx(rng, d * d), cplx(rng, d * d)
        rows.extend((
            ("expectation", [d], m + r, F.o_expect("-", [d], m + r)),
            ("trace_of", [d], m, F.o_trace("-", [d], m)),
            ("hermiticity_defect", [d], m, F.o_hdefect("-", [d], m)),
            ("purity_of", [d], m, F.o_purity("-", [d], m)),
        ))
    jordan = [f32(v) for v in (2.0, 0.5, 1.0, 0.0, 0.0, 0.0, 2.0, 0.5)]
    for n, mm, t in ((2, jordan, 1.0), (2, cplx(rng, 4), -0.75), (3, cplx(rng, 9), 0.0),
                     (3, cplx(rng, 9), 1.25), (4, cplx(rng, 16, 2.0), 1.0)):
        a = [*mm, f32(t)]
        rows.append(("complex_expm", [n], a, F.o_expm("-", [n], a)))
    rows.extend(spectral_points(np.random.default_rng(20261207)))
    rows.extend(dynamics_points(rng))
    rows.extend(op_points())
    return rows


def spectral_points(
    rng: np.random.Generator,
) -> list[tuple[str, list[int], list[float], list[Any]]]:
    """Return spectral and qubit rows: D3 edges and random noncommuting probes."""
    rows: list[tuple[str, list[int], list[float], list[Any]]] = []

    def add(fn: str, ints: list[int], a: list[float]) -> None:
        rows.append((fn, ints, a, ORACLES[fn]("-", ints, a)))

    def diag(*v: float) -> list[float]:
        d = len(v)
        return [
            f32(v[i]) if i == j and k == 0 else 0.0
            for i in range(d)
            for j in range(d)
            for k in (0, 1)
        ]

    degenerate = [
        float(v) for v in (2, 0, 1, 0, 0, 0, 1, 0, 2, 0, 0, 0, 0, 0, 0, 0, 1, 0)
    ]
    complex_deg = [
        float(v) for v in (2, 0, 0, 1, 0, 0, 0, -1, 2, 0, 0, 0, 0, 0, 0, 0, 1, 0)
    ]
    spectra = [
        (1, diag(0.75)),
        (2, herm(rng, 2)),
        (3, herm(rng, 3)),
        (4, herm(rng, 4)),
        (3, degenerate),
        (3, complex_deg),
        (4, diag(0.25, 0.25, 0.25, 0.25)),
        (2, diag(f32(1 - 1e-6), f32(1e-6))),
        (3, diag(0.5, 0.5, 0.0)),
    ]
    for fn in ("hermitian_eigenvalues", "hermitian_eigensystem", "von_neumann_entropy"):
        for d, m in spectra:
            add(fn, [d], m)
    plus = [1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]
    half = [0.5, 0.0, 0.5, 0.0, 0.5, 0.0, 0.5, 0.0]
    m3 = herm(rng, 3)
    pairs = [
        (2, plus, half),
        (2, herm(rng, 2), herm(rng, 2)),
        (3, herm(rng, 3), herm(rng, 3)),
        (4, herm(rng, 4), herm(rng, 4)),
        (3, diag(0.5, 0.5, 0.0), diag(0.0, 0.5, 0.5)),
        (1, diag(1.0), diag(1.0)),
        (3, m3, m3),
    ]
    for fn in ("trace_distance", "state_fidelity"):
        for d, r, s in pairs:
            add(fn, [d], r + s)
    qrho = [f32(v) for v in (0.31, 0.0, 0.07, -0.11, 0.07, 0.11, 0.69, 0.0)]
    for g1, nb, gp, om, t in (
        (0.37, 0.6, 0.21, 1.3, 0.9),
        (0.0, 1.5, 0.45, -2.1, 1.7),
        (0.6, 0.0, 0.0, 0.7, 1e-6),
        (1.1, 3.0, 0.3, 4.2, 35.0),
        (0.5, 0.25, 0.0, 0.0, 0.0),
        (0.8, 2.0, 0.1, 1.9, 0.4),
    ):
        add(
            "qubit_thermal_relaxation",
            [],
            [f32(g1), f32(nb), f32(gp), f32(om), *qrho, f32(t)],
        )
    for rho in (
        qrho,
        [1.0, *[0.0] * 7],
        [0.0] * 6 + [1.0, 0.0],
        half,
        [0.5, 0.0, 0.0, 0.5, 0.0, -0.5, 0.5, 0.0],
    ):
        add("bloch_vector", [], rho)
    for x, y, z in (
        (0.0, 0.0, -1.0),
        (0.0, 0.0, 1.0),
        (0.6, -0.48, 0.3),
        (1.0, 0.0, 0.0),
        (0.0, -1.0, 0.0),
        (0.25, 0.125, -0.5),
    ):
        add("bloch_state", [], [f32(x), f32(y), f32(z)])
    return rows



def zmat(d: int) -> Mat:
    """Return a d x d zero matrix."""
    return mp.matrix(d, d)


def flat_c(m: Mat) -> list[Any]:
    """Return row-major re, im pairs of a complex matrix."""
    return [
        v
        for i in range(m.rows)
        for j in range(m.cols)
        for v in (mp.re(m[i, j]), mp.im(m[i, j]))
    ]


def spin_parts(d: int) -> tuple[Mat, Mat]:
    """Return J_z and J_+ from the magnetic quantum numbers m = -j..j (ascending)."""
    j = mp.mpf(d - 1) / 2
    jz, jp = zmat(d), zmat(d)
    for k in range(d):
        m = k - j
        jz[k, k] = m
        if k + 1 < d:
            jp[k + 1, k] = mp.sqrt(j * (j + 1) - m * (m + 1))
    return jz, jp


def _ladder(d: int, sub: int) -> Mat:
    """Return the annihilation (sub=1) or creation (sub=-1) matrix."""
    m = zmat(d)
    for n in range(1, d):
        if sub == 1:
            m[n - 1, n] = mp.sqrt(mp.mpf(n))
        else:
            m[n, n - 1] = mp.sqrt(mp.mpf(n))
    return m


def _number(d: int) -> Mat:
    """Return the number operator."""
    m = zmat(d)
    for n in range(d):
        m[n, n] = n
    return m


def _coherent(d: int, args: list[float]) -> list[Any]:
    """Return the normalised coherent ket as re, im pairs."""
    al = mp.mpc(args[0], args[1])
    c = [al**n / mp.sqrt(mp.factorial(n)) for n in range(d)]
    r = mp.sqrt(mp.fsum(abs(z) ** 2 for z in c))
    return [v for z in c for v in (mp.re(z / r), mp.im(z / r))]


def _spin(fn: str, d: int) -> Mat:
    """Return the spin matrix named by fn."""
    jz, jp = spin_parts(d)
    jm = jp.T
    table = {
        "spin_z": jz,
        "spin_raise": jp,
        "spin_lower": jm,
        "spin_x": (jp + jm) / 2,
        "spin_y": (jp - jm) / mp.mpc(0, 2),
    }
    return table[fn]


def o_ops(fn: str, ints: list[int], args: list[float]) -> list[Any]:
    """Return the route O value of an operator function (own mpmath code, no crate)."""
    d = ints[0]
    if fn == "coherent_ket":
        return _coherent(d, args)
    if fn == "destroy":
        return flat_c(_ladder(d, 1))
    if fn == "create":
        return flat_c(_ladder(d, -1))
    if fn == "number_operator":
        return flat_c(_number(d))
    if fn.startswith("spin_"):
        return flat_c(_spin(fn, d))
    raise KeyError(fn)


OPS = (
    "destroy",
    "create",
    "number_operator",
    "coherent_ket",
    "spin_z",
    "spin_raise",
    "spin_lower",
    "spin_x",
    "spin_y",
)


def x_ops(fn: str, ints: list[int], args: list[float]) -> str:
    """Return the route X value (numpy, float64) of an operator function."""
    d = ints[0]
    j = (d - 1) / 2
    ms = np.arange(d) - j
    sub = np.sqrt(j * (j + 1) - ms[:-1] * (ms[:-1] + 1))
    jp = np.diag(sub, -1).astype(complex)
    if fn == "destroy":
        r = np.diag(np.sqrt(np.arange(1, d)), 1).astype(complex)
    elif fn == "create":
        r = np.diag(np.sqrt(np.arange(1, d)), -1).astype(complex)
    elif fn == "number_operator":
        r = np.diag(np.arange(d)).astype(complex)
    elif fn == "coherent_ket":
        al = complex(args[0], args[1])
        c = np.array(
            [
                np.exp(n * np.log(al) - 0.5 * float(mp.loggamma(n + 1)))
                if al != 0
                else float(n == 0)
                for n in range(d)
            ],
            dtype=complex,
        )
        r = c / np.linalg.norm(c)
    elif fn == "spin_z":
        r = np.diag(ms).astype(complex)
    elif fn == "spin_raise":
        r = jp
    elif fn == "spin_lower":
        r = jp.T
    elif fn == "spin_x":
        r = (jp + jp.T) / 2
    else:
        r = (jp - jp.T) / 2j
    return ";".join(f"{v:.17g}" for c in r.reshape(-1) for v in (c.real, c.imag))


def op_points() -> list[tuple[str, list[int], list[float], list[Any]]]:
    """Return operator, spin and coherent rows: d = 1..16 and coherent magnitude boundaries."""
    rows = []
    fixture_d = {1, 2, 3, 5, 8, 16}
    for fn in OPS[:3] + OPS[4:]:
        for d in range(1, 17):
            if fn in OPS[:3] and d in fixture_d:
                continue
            rows.append((fn, [d], [], o_ops(fn, [d], [])))
    for d, re, im in (
        (1, 0.3, 0.4),
        (2, 0.0, 0.0),
        (3, -1.5, 0.75),
        (5, 0.0, -2.5),
        (8, 1e-3, 0.0),
        (8, 4.0, 3.0),
        (16, 3.0, -4.0),
        (16, -64.0, 0.0),
        (16, 0.0, -64.0),
        (12, 45.25, 45.25),
        (4, 1e-30, 0.0),
    ):
        a = [f32(re), f32(im)]
        rows.append(("coherent_ket", [d], a, o_ops("coherent_ket", [d], a)))
    return rows


def fixture_keys() -> set[tuple[str, str, tuple[float, ...]]]:
    """Return the set of (function, ints, args) of fixture rows, rounded to f32."""
    keys = set()
    for name in ("values.tsv", "values_f32.tsv"):
        header = None
        for line in (ROOT / "tests" / "fixtures" / name).read_text().splitlines():
            if line.startswith("#") or not line:
                continue
            cols = line.split("\t")
            if header is None:
                header = cols
                continue
            row = dict(zip(header, cols, strict=True))
            keys.add((row["function"], row["ints"], key_args(row["args"])))
    return keys


def data_keys() -> set[tuple[str, str, tuple[float, ...]]]:
    """Return the keys of the later fixture sets in tests/data.

    Their ints column also carries buffer lengths, so an input with arguments is keyed by the
    arguments alone, and an input without arguments by its dimension.
    """
    keys = set()
    for path in sorted((ROOT / "tests" / "data").glob("*.tsv")):
        lines = [v for v in path.read_text().splitlines() if v and not v.startswith("#")]
        header = lines[0].split("\t")
        for line in lines[1:]:
            row = dict(zip(header, line.split("\t"), strict=True))
            args = key_args(row["args"])
            keys.add((row["function"], "" if args else row["ints"].split(";")[0], args))
    return keys


def pade_check(fn: str, ints: list[int], args: list[float], o: list[Any]) -> int:
    """Compare route O (Taylor) of complex_expm with route S (Pade); return rows compared."""
    if fn != "complex_expm":
        return 0
    s = F.s_expm("-", ints, args)
    limit = mp.mpf("1e-40") * max(1, *(abs(v) for v in o))
    assert max(abs(v - w) for v, w in zip(o, s, strict=True)) <= limit, "O/S: complex_expm"
    return 1


def key_args(field: str) -> tuple[float, ...]:
    """Round serialized inputs to the shared f32 grid."""
    if field == "-":
        return ()
    return tuple(float(np.float32(float(v))) for v in field.split(";"))


def np_mat(d: int, a: list[float]) -> np.ndarray:
    """Build a numpy complex matrix from row-major (re, im) pairs."""
    z = np.array(a[: 2 * d * d])
    return (z[0::2] + 1j * z[1::2]).reshape(d, d)


def x_spectral(kind: str, d: int, a: list[float]) -> list[float]:
    """Route X: numpy eigenvalues, entropy, trace distance or fidelity."""
    n = 2 * d * d
    rho = np_mat(d, a[:n])
    w, u = np.linalg.eigh(rho)
    if kind == "eig":
        return [float(v) for v in w]
    if kind == "entropy":
        return [float(-sum(v * np.log(v) for v in w if v > 0))]
    sigma = np_mat(d, a[n:])
    if kind == "tdist":
        return [float(np.abs(np.linalg.eigvalsh(rho - sigma)).sum() / 2)]
    root = (u * np.sqrt(np.maximum(w, 0))) @ u.conj().T
    mu = np.linalg.eigvalsh(root @ sigma @ root)
    return [float(np.sqrt(np.maximum(mu, 0)).sum() ** 2)]


def x_thermal(_d: int, a: list[float]) -> list[float]:
    """Route X: closed-form float64 qubit thermal relaxation."""
    g1, nb, gp, om, t = a[0], a[1], a[2], a[3], a[12]
    rate, q = g1 * (2 * nb + 1), nb / (2 * nb + 1)
    r00, r11, r10 = a[4], a[10], complex(a[8], a[9])
    tr = r00 + r11
    decay = float(np.exp(-rate * t))
    r00n = r00 * decay + tr * (1 - q) * (1 - decay)
    r11n = r11 * decay + tr * q * (1 - decay)
    c = r10 * np.exp(-1j * om * t) * np.exp(-(rate / 2 + gp) * t)
    return [
        r00n,
        0.0,
        float(c.real),
        float(-c.imag),
        float(c.real),
        float(c.imag),
        r11n,
        0.0,
    ]


SIGMA = (np.array([[0, 1], [1, 0]]), np.array([[0, -1j], [1j, 0]]), np.diag([-1, 1]))


def x_bloch(kind: str, _d: int, a: list[float]) -> list[float]:
    """Route X: Bloch vector by Pauli traces, or the state from the Pauli sum."""
    if kind == "vec":
        r = np_mat(2, a)
        return [float(np.trace(r @ s).real) for s in SIGMA]
    r = (np.eye(2) + sum(c * s for c, s in zip(a, SIGMA, strict=True))) / 2
    return [float(v) for z in r.reshape(-1) for v in (z.real, z.imag)]


X_ROUTES = {
    "hermitian_eigenvalues": partial(x_spectral, "eig"),
    "hermitian_eigensystem": partial(x_spectral, "eig"),
    "von_neumann_entropy": partial(x_spectral, "entropy"),
    "trace_distance": partial(x_spectral, "tdist"),
    "state_fidelity": partial(x_spectral, "fid"),
    "qubit_thermal_relaxation": x_thermal,
    "bloch_vector": partial(x_bloch, "vec"),
    "bloch_state": partial(x_bloch, "state"),
}


BATCH_WIDTH = {"bloch_state_batch": 3, "bloch_vector_batch": 8, "driven_qubit_steady_state_batch": 4}


def lanes_of(fn: str, args: list[float]) -> list[list[float]]:
    """Split the lane-major argument list of a batch row into one list per lane."""
    w = BATCH_WIDTH[fn]
    return [args[k : k + w] for k in range(0, len(args), w)]


def batch_oracle(fn: str, args: list[float]) -> list[Any]:
    """Route O of a batch row: the closed form (mpmath, 60 digits) of each lane, in lane order."""
    one = {
        "bloch_state_batch": ORACLES["bloch_state"],
        "bloch_vector_batch": ORACLES["bloch_vector"],
        "driven_qubit_steady_state_batch": F.o_driven,
    }[fn]
    return [v for lane in lanes_of(fn, args) for v in one("-", [], lane)]


def batch_x(fn: str, _d: int, args: list[float]) -> list[float]:
    """Route X of a batch row: Pauli sums and traces (numpy) or the scipy closed form, per lane."""
    one = {
        "bloch_state_batch": partial(x_bloch, "state", 2),
        "bloch_vector_batch": partial(x_bloch, "vec", 2),
        "driven_qubit_steady_state_batch": partial(F.XROUTES["driven_qubit_steady_state"], "-", []),
    }[fn]
    return [v for lane in lanes_of(fn, args) for v in one(lane)]


for _name in BATCH_WIDTH:
    X_ROUTES[_name] = partial(batch_x, _name)


def bloch_rho(x: float, y: float, z: float) -> list[float]:
    """Row-major rho of a Bloch point, each entry rounded to f32 and exactly Hermitian."""
    return [f32((1 - z) / 2), 0.0, f32(x / 2), f32(-y / 2), f32(x / 2), f32(y / 2),
            f32((1 + z) / 2), 0.0]


def batch_points() -> list[tuple[str, list[int], list[float], list[Any]]]:
    """Fresh multi-lane rows: random lanes in range, near each range end, each side of a regime."""
    rng = np.random.default_rng(20261226)
    ball: list[tuple[float, float, float]] = []
    for _ in range(14):
        v = rng.normal(size=3)
        ball.append(tuple(f32(float(c)) for c in v / np.linalg.norm(v) * rng.uniform(0.05, 0.95)))
    ends = [(0.0, 0.0, 1.0), (0.0, 0.0, -1.0), (1.0, 0.0, 0.0), (0.0, -1.0, 0.0),
            (f32(0.6), f32(0.8), 0.0), (f32(1e-7), f32(-1e-7), f32(1 - 1e-6)),
            (f32(0.0013), f32(-0.0021), f32(-0.9999))]
    drive: list[tuple[float, ...]] = []
    for _ in range(12):
        om, de = rng.uniform(-6, 6, size=2)
        g1, gp = rng.uniform(0.05, 2.0, size=2)
        drive.append(tuple(f32(float(c)) for c in (om, de, g1, gp)))
    # Regime changes: weak against strong drive (om^2 against g1 g2), g1 = 0, gp = 0, large rates.
    drive += [tuple(f32(c) for c in r) for r in (
        (0.0013, 0.31, 0.97, 0.43), (41.0, -0.7, 0.9, 0.2), (0.0, 1.7, 0.6, 0.0),
        (2.3, 0.0, 1e-3, 0.37), (-1.9, 3.1, 1e-4, 1e-4), (0.77, -0.29, 480.0, 310.0),
        (f32(1.3), f32(0.41), f32(0.11), 0.0))]
    seen = {k[2] for k in fixture_keys()}
    rows: list[tuple[str, list[int], list[float], list[Any]]] = []

    def add(fn: str, lanes: list[list[float]]) -> None:
        for lane in lanes:
            assert tuple(lane) not in seen, f"fixture input reused: {fn}"
        flat = [v for lane in lanes for v in lane]
        rows.append((fn, [len(lanes)], flat, batch_oracle(fn, flat)))

    pts = [list(p) for p in ball + ends]
    for k in range(0, len(pts), 3):
        add("bloch_state_batch", pts[k : k + 3])
        add("bloch_vector_batch", [bloch_rho(*p) for p in pts[k : k + 3]])
    add("bloch_state_batch", pts[:7])
    add("bloch_vector_batch", [bloch_rho(*p) for p in pts[7:14]])
    lanes = [list(r) for r in drive]
    for k in range(0, len(lanes), 3):
        add("driven_qubit_steady_state_batch", lanes[k : k + 3])
    add("driven_qubit_steady_state_batch", lanes[:8])
    add("driven_qubit_steady_state_batch", lanes[8:])
    return rows


def driven_oracle(ints: list[int], args: list[float], *, route_x: bool = False) -> list[Any]:
    """Discrete RK4: O uses commutators, X composes stage matrices on vec(rho)."""
    d, h, ls, g, rest = F.model(ints, args)
    n = 2 * d * d
    drive, omega = F.herm(rest, d), mp.mpf(rest[n])
    y, time = F.mat(rest[n + 1 :], d), mp.mpf(rest[-1])
    step = time / ints[4]
    if route_x:
        _, nh, nl, ng, nr = F.nmodel(ints, args)
        base = F.nliou(d, nh, nl, ng)
        nd = F.nherm(nr, d)
        delta = -1j * (np.kron(nd, np.eye(d)) - np.kron(np.eye(d), nd.T))
        result = np.eye(d * d, dtype=complex)
        ident = result.copy()
        dt = float(step)
        for k in range(ints[4]):
            a0, am, a1 = [base + np.cos(float(omega) * (k + v) * dt) * delta for v in (0, 0.5, 1)]
            k1 = a0
            k2 = am @ (ident + dt * k1 / 2)
            k3 = am @ (ident + dt * k2 / 2)
            k4 = a1 @ (ident + dt * k3)
            result = (ident + dt * (k1 + 2 * k2 + 2 * k3 + k4) / 6) @ result
        return F.nflat(result @ F.nmat(nr[n + 1 :], d).reshape(-1))
    for k in range(ints[4]):
        now = k * step
        k1 = F.rhs_o(h + mp.cos(omega * now) * drive, ls, g, y)
        k2 = F.rhs_o(h + mp.cos(omega * (now + step / 2)) * drive, ls, g, y + step * k1 / 2)
        k3 = F.rhs_o(h + mp.cos(omega * (now + step / 2)) * drive, ls, g, y + step * k2 / 2)
        k4 = F.rhs_o(h + mp.cos(omega * (now + step)) * drive, ls, g, y + step * k3)
        y += step * (k1 + 2 * k2 + 2 * k3 + k4) / 6
    return F.flat(y)


def correlation_oracle(
    fn: str, ints: list[int], args: list[float], *, route_x: bool = False
) -> list[Any]:
    """O uses Taylor/commutator columns; X uses scipy/Kronecker at each delay."""
    d, h, ls, g, rest = F.model(ints, args)
    n = 2 * d * d
    a, b, rho = [F.mat(rest[k * n :], d) for k in range(3)]
    time = mp.mpf(rest[3 * n])
    delays = [time] if fn == "two_time_correlation" else [k * time for k in range(ints[4])]
    out = []
    if route_x:
        sl = importlib.import_module("scipy.linalg")
        _, nh, nl, ng, nr = F.nmodel(ints, args)
        na, nb, density = [F.nmat(nr[k * n :], d) for k in range(3)]
        generator = F.nliou(d, nh, nl, ng)
        for delay in delays:
            evolved = sl.expm(generator * float(delay)) @ (nb @ density).reshape(-1)
            z = np.trace(na @ evolved.reshape(d, d))
            out.extend((float(z.real), float(z.imag)))
    else:
        generator = F.liou_s(d, h, ls, g)
        for delay in delays:
            evolved = F.unvec(mp.expm(generator * delay, method="taylor") * F.vec(b * rho), d)
            out.extend(F.cflat(mp.fsum((a * evolved)[k, k] for k in range(d))))
    return out


def oracle(fn: str, ints: list[int], args: list[float]) -> list[Any]:
    """Evaluate a fresh row without importing or calling the Rust crate."""
    if fn == "evolve_rk4_driven":
        return driven_oracle(ints, args)
    if fn in {"two_time_correlation", "correlation_series"}:
        return correlation_oracle(fn, ints, args)
    return F.ROUTES[fn][0]("-", ints, args)


def dynamics_points(
    rng: np.random.Generator,
) -> list[tuple[str, list[int], list[float], list[Any]]]:
    """Fresh multichannel, complex models, signed times, and separated trajectory decisions."""
    rows = []

    def add(fn: str, ints: list[int], args: list[float]) -> None:
        args = [f32(v) for v in args]
        rows.append((fn, ints, args, oracle(fn, ints, args)))

    for d in (2, 3):
        z = np.array(cplx(rng, d * d)).reshape(-1, 2)
        matrix = (z[:, 0] + 1j * z[:, 1]).reshape(d, d)
        h = F.nflat((matrix + matrix.conj().T) / 4)
        jumps = cplx(rng, 2 * d * d, 0.4)
        model = [*h, *jumps, f32(0.43), f32(0.19)]
        ints = [d, d * d, 2 * d * d, 2]
        rho = F.nflat(np.eye(d) / d)
        rho[2] = f32(0.07)
        rho[2 * d] = f32(0.07)
        psi = cplx(rng, d, 0.6)
        for fn in ("lindblad_rhs", "liouvillian", "effective_hamiltonian", "steady_state"):
            add(fn, ints, model + (rho if fn == "lindblad_rhs" else []))
        for time in (0.0, 0.37, -0.23):
            add("propagator", ints, [*model, time])
            add("evolve_exact", ints, model + rho + [time])
            add("evolve_rk4", [*ints, 24], model + rho + [time])
            if time >= 0:
                add("evolve_adaptive", ints, model + rho + [time])
                add("no_jump_evolve", ints, model + psi + [time])
        general = cplx(rng, d * d)
        add("evolve_exact", ints, model + general + [0.17])
        add("lindblad_rhs", ints, model + general)
        add("evolve_rk4", [*ints, 1], model + rho + [0.37])
        add("normalize_ket", [d], psi)
        add("jump_probabilities", ints, model + psi)
        for which in (0, 1):
            add("apply_jump", [*ints, which], model + psi)
        drive = [v * 0.375 for v in h]
        for omega, time in ((-1.3, 0.61), (0.0, -0.31), (0.9, 0.0)):
            add("evolve_rk4_driven", [*ints, 24], model + drive + [omega] + rho + [time])
        a, b = cplx(rng, d * d), cplx(rng, d * d)
        for delay in (0.0, 0.29):
            add("two_time_correlation", ints, model + a + b + rho + [delay])
            add("correlation_series", [*ints, 4], model + a + b + rho + [delay])
    # Lowering/raising channels and zero Hamiltonian give robust zero/one/multiple jumps.
    model = (
        [0.0] * 8
        + [0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0]
        + [0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0]
        + [0.75, 0.5]
    )
    for time, uniforms in ((0.4, [0.2]), (1.0, [0.8, 0.3, 0.1]), (3.0, [0.8, 0.3, 0.8, 0.7, 0.1])):
        add("jump_trajectory", [2, 4, 8, 2], [*model, 0.0, 0.0, 1.0, 0.0, time, *uniforms])
    return rows


def upstream(fn: str, ints: list[int], args: list[float], src: str | None) -> list[float] | None:
    """Return route X values: numpy-only spectral/qubit routes, else scipy routes or None."""
    if fn in X_ROUTES:
        return X_ROUTES[fn](ints[0] if ints else 0, args)
    if src is None or SCIPY_NOTE != "present":
        return None
    return scipy_upstream(fn, ints, args)


def scipy_upstream(fn: str, ints: list[int], args: list[float]) -> list[float]:
    """Independent numpy/scipy values; RK4 uses its matrix polynomial, not continuous expm."""
    if fn in OPS:
        return [float(v) for v in x_ops(fn, ints, args).split(";")]
    if fn == "evolve_rk4_driven":
        return driven_oracle(ints, args, route_x=True)
    if fn in {"two_time_correlation", "correlation_series"}:
        return correlation_oracle(fn, ints, args, route_x=True)
    if fn == "evolve_rk4":
        d, h, ls, g, rest = F.nmodel(ints, args)
        z = F.nliou(d, h, ls, g) * rest[2 * d * d] / ints[4]
        ident = np.eye(d * d)
        polynomial = ident + z + z @ z / 2 + z @ z @ z / 6 + z @ z @ z @ z / 24
        return F.nflat(np.linalg.matrix_power(polynomial, ints[4]) @ F.nmat(rest, d).reshape(-1))
    return F.XROUTES[fn]("-", ints, args)


def metadata(fn: str, ints: list[int], args: list[float], o: list[Any]) -> list[str]:
    """Predeclared bounds, independent of crate results; include continuous RK4 discrepancy."""
    scale = max(1.0, *(float(abs(v)) for v in o))
    if len(ints) >= 4:
        _d, h, ls, g, _rest = F.model(ints, args)
        terms = float(
            mp.norm(h, 1)
            + sum(rate * mp.norm(jump, 1) ** 2 for jump, rate in zip(ls, g, strict=True))
        )
        scale = max(scale, terms)
    k = (
        512
        if fn in {"evolve_rk4", "evolve_rk4_driven", "jump_trajectory", "correlation_series"}
        else 128
    )
    method64, method32 = (8e-12, 8e-5) if fn == "evolve_adaptive" else (0.0, 0.0)
    gap = 0.0
    if fn == "evolve_rk4":
        continuous = F.x_evolve("-", ints, args)
        gap = max(abs(float(v) - w) for v, w in zip(o, continuous, strict=True))
    margin = 1.0
    if fn == "jump_trajectory":
        F.Margins.smallest = mp.mpf(1)
        F.o_traj("-", ints, args)
        margin = float(F.Margins.smallest)
        assert margin > 0.01, "trajectory decision too close to an edge"
    return [repr(scale), str(k), str(k), repr(method64), repr(method32), repr(gap), repr(margin)]


def dopri(rhs: Mat, y: Mat, size: Mat, t: Mat, tol: Mat) -> tuple[int, int, Mat, float]:
    """Replay the tableau and controller of the adaptive spec; also return the decision margin."""
    num = type(t)

    def mix(row: list[tuple[int, int]], k: list[Mat]) -> Mat:
        terms = (num(p) / q * v for (p, q), v in zip(row, k, strict=True))
        return sum(terms, next(terms))

    h, tau, accepted, rejected, margin = t / 64, num(0), 0, 0, 1.0
    while tau < t:
        last = h >= t - tau
        h = t - tau if last else h
        k = [rhs(y)]
        for row in M.DP_A[1:]:
            k.append(rhs(y + h * mix(row, k)))
        y5 = y + h * mix(M.DP_B, k)
        k.append(rhs(y5))
        r = size(h * mix(M.DP_E, k)) / (tol * max(1, size(y)))
        margin = min(margin, float(abs(r - 1)))
        if r <= 1:
            y, tau, accepted = y5, t if last else tau + h, accepted + 1
        else:
            rejected += 1
        h *= num(5) if r == 0 else min(5, max(num(1) / 5, num(9) / 10 * r ** (-num(1) / 5)))
    return accepted, rejected, y, margin


def jacobi_replay(a: Mat, eps: Mat) -> list[Mat]:
    """Replay the cyclic Jacobi rule of the entropy spec with full rotation matrices."""
    d, v, norm = a.rows, mp.eye(a.rows), F.fro(a)
    for _sweep in range(65):
        off = [a[i, j] for i in range(d) for j in range(d) if i != j]
        if mp.sqrt(sum(abs(z) ** 2 for z in off)) <= eps * norm:
            break
        for p, q in combinations(range(d), 2):
            b = abs(a[p, q])
            if b == 0:
                continue
            z = (a[q, q].real - a[p, p].real) / (2 * b)
            t = mp.mpf(1) if z == 0 else mp.sign(z) / (abs(z) + mp.hypot(1, z))
            j = mp.eye(d)
            j[p, p] = j[q, q] = 1 / mp.hypot(1, t)
            j[p, q] = t * j[p, p] * a[p, q] / b
            j[q, p] = -mp.conj(j[p, q])
            a, v = j.H * a * j, v * j
            a[p, q] = a[q, p] = 0
    else:
        raise AssertionError
    order = sorted(range(d), key=lambda i: a[i, i].real)
    vectors = [part for r in range(d) for i in order for part in (v[r, i].real, v[r, i].imag)]
    return [a[i, i].real for i in order] + vectors


def route_row(key: tuple, o: list, x: list, m32: float = 0.0, margin: float = 1.0) -> tuple:
    """Pack one method route row; X may cover only the leading values of O."""
    scale = max(1.0, *(float(abs(v)) for v in o[: len(x)]))
    gap = max(abs(float(v) - w) for v, w in zip(o, x, strict=False))
    assert gap <= 512 * 2.0**-52 * scale, key[0]
    return *key, o, x, [repr(scale), "512", "512", "0.0", repr(m32), "0.0", repr(margin)]


def adaptive_route(ints: list[int], args: list[float]) -> tuple:
    """D2.7: accepted count and state; O is 60-digit commutators, X is numpy Kronecker."""
    d, h, ls, g, rest = F.model(ints, args)
    t, tol = rest[-2:]
    count, rejected, y, margin = dopri(
        lambda m: F.rhs_o(h, ls, g, m),
        F.mat(rest, d),
        lambda m: max(abs(m[i, j]) for i in range(d) for j in range(d)),
        mp.mpf(t),
        mp.mpf(tol),
    )
    _, nh, nl, ng, nr = F.nmodel(ints, args)
    liou = F.nliou(d, nh, nl, ng)
    xcount, _, xy, _ = dopri(
        lambda v: liou @ v,
        F.nmat(nr, d).reshape(-1),
        lambda v: float(np.max(np.abs(v))),
        float(t),
        float(tol),
    )
    assert xcount == count, "adaptive O/X counts differ"
    assert margin > 0.01, f"adaptive decision too close: {margin}"
    key = "route_adaptive", [*ints, rejected], args
    o, x = [mp.mpf(count), *F.flat(y)], [float(xcount), *F.nflat(xy)]
    return route_row(key, o, x, 1e-05, margin)


def steady_route(ints: list[int], args: list[float]) -> tuple:
    """D2.8: normalized null eigenvector; O is a 60-digit eigensolve, X a numpy SVD."""
    d, h, ls, g, _ = F.model(ints, args)
    values, vectors = mp.eig(F.liou_s(d, h, ls, g))
    first, second = sorted(range(d * d), key=lambda i: abs(values[i]))[:2]
    assert abs(values[first]) < 1e-45
    assert abs(values[second]) > 1e-6
    rho = F.unvec(vectors[:, first], d)
    rho /= sum(rho[i, i] for i in range(d))
    _, nh, nl, ng, _ = F.nmodel(ints, args)
    null = np.linalg.svd(F.nliou(d, nh, nl, ng))[2][-1].conj().reshape(d, d)
    return route_row(("route_steady", ints, args), F.flat(rho), F.nflat(null / np.trace(null)))


def jacobi_route(d: int, args: list[float]) -> tuple:
    """D2.14: eigenpairs at the f64, then the f32 stop; X (eigh) has eigenvalues only."""
    o = [v for bits in (52, 23) for v in jacobi_replay(F.herm(args, d), mp.mpf(2) ** -bits)]
    x = [float(z) for z in np.linalg.eigh(F.nherm(args, d))[0]]
    return route_row(("route_jacobi", [d], args), o, x)


def route_points() -> list[tuple]:
    """Independent method routes for adaptive, steady and Jacobi results."""
    rng = np.random.default_rng(20261209)
    rows = []
    for d, time in ((2, 2.5), (3, 4.0)):
        z = np.array(cplx(rng, d * d)).reshape(-1, 2)
        matrix = (z[:, 0] + 1j * z[:, 1]).reshape(d, d)
        h = F.nflat((matrix + matrix.conj().T) / 4)
        model = [f32(v) for v in (*h, *cplx(rng, 2 * d * d, 0.6), 0.71, 0.33)]
        ints = [d, d * d, 2 * d * d, 2]
        rho = [1.0] + [0.0] * (2 * d * d - 1)
        rows.extend(
            (
                adaptive_route(ints, [*model, *rho, time, 2.0**-10]),
                steady_route(ints, model),
                jacobi_route(d + 1, herm(rng, d + 1)),
            )
        )
    # A fast decay from the excited level: the controller must reject steps here.
    stiff = [0.0] * 8 + [0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0] + [64.0]
    rho = [0.0] * 6 + [1.0, 0.0]
    rows.append(adaptive_route([2, 4, 4, 1], [*stiff, *rho, 1.0, 2.0**-10]))
    rows.extend(
        jacobi_route(2, [1.0, 0.0, off, 0.0, off, 0.0, 1.0, 0.0])
        for off in (2.0**-60, 2.0**-40, 2.0**-20)
    )
    return rows


def append_batch() -> None:
    """Keep the stored rows; replace the batch rows (lines of `*_batch` functions) and the header."""
    path = ROOT / "tests" / "sverif" / "generated" / "fresh_points.tsv"
    old = path.read_text().splitlines()
    keep = [ln for ln in old[1:] if ln.split("\t", 1)[0] not in BATCH_WIDTH]
    head = (
        f"# generator: tools/sverif/fresh_points.py {DATE} mpmath {mp.__version__} "
        f"numpy {np.__version__} Python {platform.python_version()} precision 60 "
        f"scipy {importlib.import_module('scipy').__version__}"
    )
    seen = {k[2] for k in fixture_keys()}
    new = []
    for fn, ints, args, o in batch_points():
        x = batch_x(fn, 0, args)
        assert len(x) == len(o)
        scale = max(1.0, *(float(abs(v)) for v in o))
        assert max(abs(float(v) - w) for v, w in zip(o, x, strict=True)) <= 512 * np.finfo(
            float
        ).eps * scale, f"O/X: {fn}"
        assert all(tuple(lane) not in seen for lane in lanes_of(fn, args))
        ser = ";".join(mp.nstr(v, 17, min_fixed=-30, max_fixed=30) for v in o)
        xs = ";".join(mp.nstr(v, 17, min_fixed=-30, max_fixed=30) for v in x)
        fields = [repr(scale), "128", "128", "0.0", "0.0", "0.0", "1.0"]
        new.append("\t".join([fn, ";".join(map(str, ints)), ";".join(repr(v) for v in args),
                              ser, xs, *fields]))
    text = "\n".join([head, *keep, *new]) + "\n"
    path.write_text(text)
    print(f"{len(new)} batch rows; {len(keep) - 1} kept rows")


def main() -> None:
    """Generate or check all values, scales and bounds reproducibly."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--upstream-src", default=None)
    ap.add_argument("--check", action="store_true")
    ap.add_argument("--batch", action="store_true", help="append the batch rows to the stored table")
    opt = ap.parse_args()
    if opt.batch:
        append_batch()
        return
    seen = fixture_keys()
    later = data_keys()
    pade = 0
    scipy_version = (
        importlib.import_module("scipy").__version__ if SCIPY_NOTE == "present" else SCIPY_NOTE
    )
    out = [
        (
            f"# generator: tools/sverif/fresh_points.py {DATE} mpmath {mp.__version__} "
            f"numpy {np.__version__} Python {platform.python_version()} precision 60 "
            f"scipy {scipy_version}"
        ),
        "function\tints\targs\toracle\tupstream\tscale\tk64\tk32\tmethod64\tmethod32\tcontinuous_gap\tdecision_margin",
    ]

    def serial(values: list[Any]) -> str:
        return ";".join(mp.nstr(v, 17, min_fixed=-30, max_fixed=30) for v in values)

    for fn, ints, args, o in points():
        int_field = ";".join(map(str, ints)) or "-"
        assert (fn, int_field, tuple(args)) not in seen, f"fixture input reused: {fn}"
        if (fn, "" if args else int_field, tuple(args)) in later:
            continue
        pade += pade_check(fn, ints, args, o)
        x = upstream(fn, ints, args, opt.upstream_src)
        fields = metadata(fn, ints, args, o)
        if x is not None:
            assert len(x) == len(o)
            assert max(abs(float(v) - w) for v, w in zip(o, x, strict=True)) <= 512 * np.finfo(
                float
            ).eps * float(fields[0]), f"O/X: {fn}"
        out.append(
            "\t".join(
                [
                    fn,
                    int_field,
                    ";".join(repr(v) for v in args) or "-",
                    serial(o),
                    "-" if x is None else serial(x),
                    *fields,
                ]
            )
        )
    for fn, ints, args, o, x, fields in route_points():
        head = [fn, ";".join(map(str, ints)), ";".join(repr(v) for v in args)]
        out.append("\t".join([*head, serial(o), serial(x), *fields]))
    path = ROOT / "tests" / "sverif" / "generated" / "fresh_points.tsv"
    text = "\n".join(out) + "\n"
    if opt.check:
        assert path.read_text() == text, "regeneration differs from stored artifact"
    else:
        path.write_text(text)
    print(
        f"{len(out) - 2} rows; reproducible check: {opt.check}; scipy: {SCIPY_NOTE}; "
        f"O/S pade: {pade}"
    )


if __name__ == "__main__":
    with mp.workdps(60):
        main()
