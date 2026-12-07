"""Generate fresh SVERIF oracle points; record unavailable routes in the report."""

import argparse
import importlib
import sys
import types
from pathlib import Path
from typing import Any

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

DATE = "2026-12-06"


def f32(x: float) -> float:
    """Round to f32 so that the input is exact in both types."""
    return float(np.float32(x))


def cplx(rng: np.random.Generator, n: int, scale: float = 1.0) -> list[float]:
    """Draw finite complex entries for numerical probes."""
    return [f32(rng.uniform(-scale, scale)) for _ in range(2 * n)]


def herm(
    rng: np.random.Generator, d: int, lo: float = 0.15, hi: float = 0.4, off: float = 0.03
) -> list[float]:
    """Return a diagonally dominant, hence positive, Hermitian matrix with f32 entries."""
    diag = [f32(rng.uniform(lo, hi)) for _ in range(d)]
    m = [[(0.0, 0.0)] * d for _ in range(d)]
    for i in range(d):
        m[i][i] = (diag[i], 0.0)
        for j in range(i):
            re, im = f32(rng.uniform(-off, off)), f32(rng.uniform(-off, off))
            m[i][j], m[j][i] = (re, im), (re, -im)
    return [v for row in m for z in row for v in z]


def mat(d: int, a: list[float]) -> mp.matrix:
    """Build an mpmath complex matrix from row-major (re, im) pairs."""
    return mp.matrix(
        [[mp.mpc(a[2 * (i * d + j)], a[2 * (i * d + j) + 1]) for j in range(d)] for i in range(d)]
    )


def o_eigvals(_v: str, ints: list[int], a: list[float]) -> list[Any]:
    """Route O: ascending eigenvalues from mpmath's Hermitian solver at 60 digits."""
    w = mp.eigh(mat(ints[0], a), eigvals_only=True)
    return [w[i] for i in range(ints[0])]


def o_entropy(_v: str, ints: list[int], a: list[float]) -> list[Any]:
    """Route O: natural von Neumann entropy from the 60-digit spectrum."""
    return [sum((-v * mp.log(v) for v in o_eigvals("-", ints, a) if v > 0), mp.mpf(0))]


def o_tdist(_v: str, ints: list[int], a: list[float]) -> list[Any]:
    """Route O: half the absolute eigenvalue sum of rho - sigma."""
    d = ints[0]
    diff = [x - y for x, y in zip(a[: 2 * d * d], a[2 * d * d :], strict=True)]
    return [sum((abs(v) for v in o_eigvals("-", ints, diff)), mp.mpf(0)) / 2]


def o_fid(_v: str, ints: list[int], a: list[float]) -> list[Any]:
    """Route O: squared Uhlmann fidelity through sqrt(rho) built from its eigensystem."""
    d = ints[0]
    w, u = mp.eigh(mat(d, a[: 2 * d * d]))
    root = u * mp.diag([mp.sqrt(max(w[i], 0)) for i in range(d)]) * u.H
    m = root * mat(d, a[2 * d * d :]) * root
    mu = mp.eigh((m + m.H) / 2, eigvals_only=True)
    return [sum((mp.sqrt(max(mu[i], 0)) for i in range(d)), mp.mpf(0)) ** 2]


def o_thermal_relax(_v: str, _i: list[int], a: list[float]) -> list[Any]:
    """Route O: exp(L t) of the 4 by 4 Lindblad superoperator with sigma_z = diag(-1, 1)."""
    g1, nb, gp, om, t = (mp.mpf(a[0]), mp.mpf(a[1]), mp.mpf(a[2]), mp.mpf(a[3]), mp.mpf(a[12]))
    z, lo, up = mp.diag([-1, 1]), mp.matrix([[0, 1], [0, 0]]), mp.matrix([[0, 0], [1, 0]])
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


def o_bloch_vec(_v: str, _i: list[int], a: list[float]) -> list[Any]:
    """Route O: (2 Re rho10, 2 Im rho10, rho11 - rho00)."""
    return [2 * mp.mpf(a[4]), 2 * mp.mpf(a[5]), mp.mpf(a[6]) - mp.mpf(a[0])]


def o_bloch_state(_v: str, _i: list[int], a: list[float]) -> list[Any]:
    """Route O: (I + x sigma_x + y sigma_y + z sigma_z) / 2 with sigma_z = diag(-1, 1)."""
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
    "hermitian_eigenvalues": o_eigvals,
    "hermitian_eigensystem": o_eigvals,
    "von_neumann_entropy": o_entropy,
    "trace_distance": o_tdist,
    "state_fidelity": o_fid,
    "qubit_thermal_relaxation": o_thermal_relax,
    "bloch_vector": o_bloch_vec,
    "bloch_state": o_bloch_state,
}


def points() -> list[tuple[str, list[int], list[float], list[Any]]]:
    """Return (function, ints, args, oracle) rows."""
    rng = np.random.default_rng(20261206)
    rows = []
    rho = [f32(0.31), 0.0, f32(0.07), f32(-0.11), f32(0.07), f32(0.11), f32(0.69), 0.0]
    for g1, gp, om, t in (
        (0.37, 0.21, 1.3, 0.9),
        (0.0, 0.45, -2.1, 1.7),
        (0.6, 0.0, 0.7, 1e-6),
        (1.1, 0.3, 4.2, 35.0),
        (0.0, 0.0, 0.0, 3.0),
    ):
        a = [f32(g1), f32(gp), f32(om), *rho, f32(t)]
        rows.append(("qubit_relaxation", [], a, F.o_relax("-", [], a)))
    for om, de, g1, gp in (
        (0.83, -0.41, 0.52, 0.17),
        (0.0, 0.9, 0.3, 0.1),
        (25.0, 1.5, 0.2, 0.0),
        (0.4, 0.0, 1.9, 0.6),
    ):
        a = [f32(om), f32(de), f32(g1), f32(gp)]
        rows.append(("driven_qubit_steady_state", [], a, F.o_driven("-", [], a)))
    for d, nb in ((1, 0.7), (3, 1e-5), (7, 0.93), (16, 2.5), (16, 3000.0), (5, 0.0)):
        rows.append(("thermal_state", [d], [f32(nb)], F.o_thermal("-", [d], [f32(nb)])))
    for d in (1, 2, 3, 4):
        m, r = cplx(rng, d * d), cplx(rng, d * d)
        rows.extend(
            (
                ("expectation", [d], m + r, F.o_expect("-", [d], m + r)),
                ("trace_of", [d], m, F.o_trace("-", [d], m)),
                ("hermiticity_defect", [d], m, F.o_hdefect("-", [d], m)),
                ("purity_of", [d], m, F.o_purity("-", [d], m)),
            )
        )
    jordan = [f32(v) for v in (2.0, 0.5, 1.0, 0.0, 0.0, 0.0, 2.0, 0.5)]
    for n, mm, t in (
        (2, jordan, 1.0),
        (2, cplx(rng, 4), -0.75),
        (3, cplx(rng, 9), 0.0),
        (3, cplx(rng, 9), 1.25),
        (4, cplx(rng, 16, 2.0), 1.0),
    ):
        a = [*mm, f32(t)]
        rows.append(("complex_expm", [n], a, F.o_expm("-", [n], a)))
    rows.extend(spectral_points(np.random.default_rng(20261207)))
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
            for k in range(2)
        ]

    degenerate = [
        2.0,
        0.0,
        1.0,
        0.0,
        0.0,
        0.0,
        1.0,
        0.0,
        2.0,
        0.0,
        0.0,
        0.0,
        0.0,
        0.0,
        0.0,
        0.0,
        1.0,
        0.0,
    ]
    complex_deg = [
        2.0,
        0.0,
        0.0,
        1.0,
        0.0,
        0.0,
        0.0,
        -1.0,
        2.0,
        0.0,
        0.0,
        0.0,
        0.0,
        0.0,
        0.0,
        0.0,
        1.0,
        0.0,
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
        add("qubit_thermal_relaxation", [], [f32(g1), f32(nb), f32(gp), f32(om), *qrho, f32(t)])
    for rho in (
        qrho,
        [1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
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


def fixture_keys() -> set[tuple[str, str, tuple[float, ...]]]:
    """Return the set of (function, ints, args) of tests/fixtures/ rows, rounded to f32."""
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


def key_args(field: str) -> tuple[float, ...]:
    """Round serialized inputs to the shared f32 grid."""
    if field == "-":
        return ()
    return tuple(float(np.float32(float(v))) for v in field.split(";"))


def np_mat(d: int, a: list[float]) -> np.ndarray:
    """Build a numpy complex matrix from row-major (re, im) pairs."""
    z = np.array(a[: 2 * d * d])
    return (z[0::2] + 1j * z[1::2]).reshape(d, d)


def x_eigvals(d: int, a: list[float]) -> list[float]:
    """Route X: numpy eigvalsh."""
    return [float(v) for v in np.linalg.eigvalsh(np_mat(d, a))]


def x_entropy(d: int, a: list[float]) -> list[float]:
    """Route X: entropy from numpy eigvalsh."""
    w = np.linalg.eigvalsh(np_mat(d, a))
    return [float(-sum(v * np.log(v) for v in w if v > 0))]


def x_tdist(d: int, a: list[float]) -> list[float]:
    """Route X: half the 1-norm of the difference through numpy."""
    diff = np_mat(d, a[: 2 * d * d]) - np_mat(d, a[2 * d * d :])
    return [float(np.abs(np.linalg.eigvalsh(diff)).sum() / 2)]


def x_fid(d: int, a: list[float]) -> list[float]:
    """Route X: fidelity from numpy eigh square roots."""
    w, u = np.linalg.eigh(np_mat(d, a[: 2 * d * d]))
    root = (u * np.sqrt(np.maximum(w, 0))) @ u.conj().T
    mu = np.linalg.eigvalsh(root @ np_mat(d, a[2 * d * d :]) @ root)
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
        float(r00n),
        0.0,
        float(c.real),
        float(-c.imag),
        float(c.real),
        float(c.imag),
        float(r11n),
        0.0,
    ]


SIGMA = (np.array([[0, 1], [1, 0]]), np.array([[0, -1j], [1j, 0]]), np.diag([-1, 1]))


def x_bloch_vec(_d: int, a: list[float]) -> list[float]:
    """Route X: Bloch vector by Pauli traces."""
    r = np_mat(2, a)
    return [float(np.trace(r @ s).real) for s in SIGMA]


def x_bloch_state(_d: int, a: list[float]) -> list[float]:
    """Route X: state from the Pauli sum."""
    r = (np.eye(2) + sum(c * s for c, s in zip(a, SIGMA, strict=True))) / 2
    return [float(v) for z in r.reshape(-1) for v in (z.real, z.imag)]


X_ROUTES = {
    "hermitian_eigenvalues": x_eigvals,
    "hermitian_eigensystem": x_eigvals,
    "von_neumann_entropy": x_entropy,
    "trace_distance": x_tdist,
    "state_fidelity": x_fid,
    "qubit_thermal_relaxation": x_thermal,
    "bloch_vector": x_bloch_vec,
    "bloch_state": x_bloch_state,
}


def upstream(fn: str, ints: list[int], args: list[float], src: str | None) -> str:
    """Return the route X value of a row, or `-`."""
    if fn in X_ROUTES:
        return ";".join(f"{v:.17g}" for v in X_ROUTES[fn](ints[0] if ints else 0, args))
    if src is None or fn != "complex_expm":
        return "-"
    if SCIPY_NOTE != "present":
        return "-"
    sl = importlib.import_module("scipy.linalg")
    n = ints[0]
    z = np.array([complex(args[2 * i], args[2 * i + 1]) for i in range(n * n)]).reshape(n, n)
    r = sl.expm(z * args[2 * n * n]).reshape(-1)
    return ";".join(f"{v:.17g}" for c in r for v in (c.real, c.imag))


def main() -> None:
    """Generate fresh reference rows without calling the crate."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--upstream-src", default=None)
    ap.add_argument("--check", action="store_true", help="verify existing rows without writing")
    opt = ap.parse_args()
    mp.workdps(60).__enter__()
    seen = fixture_keys()
    up = "scipy" if opt.upstream_src and SCIPY_NOTE == "present" else "none"
    header = f"# generator: tools/sverif/fresh_points.py {DATE}"
    out = [f"{header} mpmath {mp.__version__} upstream {up}"]
    out.append("function\tints\targs\toracle\tupstream")
    for fn, ints, args, o in points():
        key = (fn, ";".join(map(str, ints)) or "-", tuple(float(np.float32(v)) for v in args))
        assert key not in seen, f"input of {fn} is in the fixtures"
        ints_f = ";".join(map(str, ints)) or "-"
        out.append(
            "\t".join(
                [
                    fn,
                    ints_f,
                    ";".join(repr(v) for v in args),
                    ";".join(str(mp.nstr(v, 17, min_fixed=-30, max_fixed=30)) for v in o),
                    upstream(fn, ints, args, opt.upstream_src),
                ]
            )
        )
    path = ROOT / "tests" / "sverif" / "generated" / "fresh_points.tsv"
    if opt.check:
        existing = path.read_text().splitlines()[2:]
        definitions = ORACLES
        checked_x = 0
        for old in existing:
            fn, int_field, arg_field, oracle_field, _ = old.split("\t")
            ints = [] if int_field == "-" else [int(v) for v in int_field.split(";")]
            args = [float(v) for v in arg_field.split(";")]
            assert (fn, int_field, key_args(arg_field)) not in seen, "fixture input reused"
            oracle = [float(v) for v in definitions[fn]("-", ints, args)]
            reference = [float(v) for v in oracle_field.split(";")]
            scale = max(1.0, *(abs(v) for v in oracle))
            assert len(reference) == len(oracle), "oracle output length changed"
            assert all(
                abs(a - b) <= 2e-16 * scale for a, b in zip(reference, oracle, strict=True)
            ), "oracle digits changed"
            x_field = upstream(fn, ints, args, opt.upstream_src)
            if x_field != "-":
                x = [float(v) for v in x_field.split(";")]
                assert len(x) == len(oracle), "route X output length changed"
                assert all(
                    abs(a - b) <= 64 * np.finfo(float).eps * scale
                    for a, b in zip(x, oracle, strict=True)
                ), "route O/X disagreement"
                checked_x += 1
        old_inputs = [line.split("\t")[:3] for line in existing]
        new_inputs = [line.split("\t")[:3] for line in out[2:]]
        print(f"check: {len(existing)} oracle rows unchanged; {checked_x} route X comparisons")
        print(f"regenerated input sequence matches stored rows: {old_inputs == new_inputs}")
    else:
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text("\n".join(out) + "\n")
    print(f"{len(out) - 2} rows; scipy: {SCIPY_NOTE}")


main()
