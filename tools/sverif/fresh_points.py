"""Generate fresh SVERIF oracle points; record unavailable routes in the report."""

import argparse
import importlib
import platform
import sys
import types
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

DATE = "2026-12-06"
Mat: TypeAlias = Any


def f32(x: float) -> float:
    """Round to f32 so that the input is exact in both types."""
    return float(np.float32(x))


def cplx(rng: np.random.Generator, n: int, scale: float = 1.0) -> list[float]:
    """Draw finite complex entries for numerical probes."""
    return [f32(rng.uniform(-scale, scale)) for _ in range(2 * n)]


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
<<<<<<< HEAD
    rows.extend(dynamics_points(rng))
=======
    rows.extend(op_points())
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
>>>>>>> origin/dev-001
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


<<<<<<< HEAD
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
    """Independent numpy/scipy values; RK4 uses its matrix polynomial, not continuous expm."""
    if src is None or SCIPY_NOTE != "present":
        return None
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
=======
def upstream(fn: str, ints: list[int], args: list[float], src: str | None) -> str:
    """Return the route X value of a row, or `-`."""
    if src is None:
        return "-"
    if fn in OPS:
        return x_ops(fn, ints, args)
    if fn != "complex_expm":
        return "-"
    if SCIPY_NOTE != "present":
        return "-"
    sl = importlib.import_module("scipy.linalg")
    n = ints[0]
    z = np.array([complex(args[2 * i], args[2 * i + 1]) for i in range(n * n)]).reshape(
        n, n
    )
    r = sl.expm(z * args[2 * n * n]).reshape(-1)
    return ";".join(f"{v:.17g}" for c in r for v in (c.real, c.imag))
>>>>>>> origin/dev-001


def main() -> None:
    """Generate or check all values, scales and bounds reproducibly."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--upstream-src", default=None)
<<<<<<< HEAD
    ap.add_argument("--check", action="store_true")
=======
    ap.add_argument(
        "--check", action="store_true", help="verify existing rows without writing"
    )
>>>>>>> origin/dev-001
    opt = ap.parse_args()
    seen = fixture_keys()
<<<<<<< HEAD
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
        x = upstream(fn, ints, args, opt.upstream_src)
        fields = metadata(fn, ints, args, o)
        if x is not None:
            assert len(x) == len(o)
            assert max(abs(float(v) - w) for v, w in zip(o, x, strict=True)) <= 512 * np.finfo(
                float
            ).eps * float(fields[0]), f"O/X: {fn}"
=======
    up = (
        "none"
        if not opt.upstream_src
        else ("scipy" if SCIPY_NOTE == "present" else "numpy")
    )
    header = f"# generator: tools/sverif/fresh_points.py {DATE}"
    out = [f"{header} mpmath {mp.__version__} upstream {up}"]
    out.append("function\tints\targs\toracle\tupstream")
    done: set = set()
    for fn, ints, args, o in points():
        key = (
            fn,
            ";".join(map(str, ints)) or "-",
            tuple(float(np.float32(v)) for v in args),
        )
        assert key not in done, f"duplicate input of {fn}"
        done.add(key)
        assert key not in seen, f"input of {fn} is in the fixtures"
        ints_f = ";".join(map(str, ints)) or "-"
>>>>>>> origin/dev-001
        out.append(
            "\t".join(
                [
                    fn,
<<<<<<< HEAD
                    int_field,
                    ";".join(repr(v) for v in args),
                    serial(o),
                    "-" if x is None else serial(x),
                    *fields,
=======
                    ints_f,
                    ";".join(repr(v) for v in args) or "-",
                    ";".join(
                        str(mp.nstr(v, 17, min_fixed=-30, max_fixed=30)) for v in o
                    ),
                    upstream(fn, ints, args, opt.upstream_src),
>>>>>>> origin/dev-001
                ]
            )
        )
    path = ROOT / "tests" / "sverif" / "generated" / "fresh_points.tsv"
    text = "\n".join(out) + "\n"
    if opt.check:
<<<<<<< HEAD
        assert path.read_text() == text, "regeneration differs from stored artifact"
=======
        existing = path.read_text().splitlines()[2:]
        definitions = {
            "qubit_relaxation": F.o_relax,
            "driven_qubit_steady_state": F.o_driven,
            "thermal_state": F.o_thermal,
            "expectation": F.o_expect,
            "trace_of": F.o_trace,
            "hermiticity_defect": F.o_hdefect,
            "purity_of": F.o_purity,
            "complex_expm": F.o_expm,
            **dict.fromkeys(OPS, o_ops),
        }
        checked_x = 0
        for old in existing:
            fn, int_field, arg_field, oracle_field, _ = old.split("\t")
            ints = [] if int_field == "-" else [int(v) for v in int_field.split(";")]
            args = [] if arg_field == "-" else [float(v) for v in arg_field.split(";")]
            assert (fn, int_field, key_args(arg_field)) not in seen, (
                "fixture input reused"
            )
            oracle = [
                float(v)
                for v in (
                    o_ops(fn, ints, args)
                    if fn in OPS
                    else definitions[fn]("-", ints, args)
                )
            ]
            reference = [float(v) for v in oracle_field.split(";")]
            scale = max(1.0, *(abs(v) for v in oracle))
            assert len(reference) == len(oracle), "oracle output length changed"
            assert all(
                abs(a - b) <= 2e-16 * scale
                for a, b in zip(reference, oracle, strict=True)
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
        print(
            f"check: {len(existing)} oracle rows unchanged; {checked_x} route X comparisons"
        )
        print(
            f"regenerated input sequence matches stored rows: {old_inputs == new_inputs}"
        )
>>>>>>> origin/dev-001
    else:
        path.write_text(text)
    print(f"{len(out) - 2} rows; reproducible check: {opt.check}; scipy: {SCIPY_NOTE}")


if __name__ == "__main__":
    with mp.workdps(60):
        main()
