"""Fresh oracle points for SVERIF-2: inputs that are not in tests/fixtures/.

Imports the oracle of tools/oracle/formulas.py (not changed) and writes
tests/sverif/generated/fresh_points.tsv. Columns: function, ints, args, oracle (17
significant digits), upstream value or `-`. With `--upstream-src PATH` the upstream
code (route X) is used where it can be imported; otherwise the column is `-`.
Covered: functions with a closed form or a short oracle. The rest is SKIPPED in the report.
"""
import argparse
import importlib
import sys
import types
from pathlib import Path

import mpmath as mp
import numpy as np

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


def points() -> list[tuple[str, list[int], list[float], list[mp.mpf]]]:
    """Return (function, ints, args, oracle) rows."""
    rng = np.random.default_rng(20261206)
    rows = []
    rho = [f32(0.31), 0.0, f32(0.07), f32(-0.11), f32(0.07), f32(0.11), f32(0.69), 0.0]
    # qubit_relaxation: g1, gphi, omega, rho(8), t. Ends: t tiny, g1 = 0, large t; plain.
    for g1, gp, om, t in ((0.37, 0.21, 1.3, 0.9), (0.0, 0.45, -2.1, 1.7), (0.6, 0.0, 0.7, 1e-6),
                          (1.1, 0.3, 4.2, 35.0), (0.0, 0.0, 0.0, 3.0)):
        a = [f32(g1), f32(gp), f32(om), *rho, f32(t)]
        rows.append(("qubit_relaxation", [], a, F.o_relax("-", [], a)))
    # driven_qubit_steady_state: omega_rabi, detuning, g1, gphi. Ends: zero drive, big drive.
    for om, de, g1, gp in ((0.83, -0.41, 0.52, 0.17), (0.0, 0.9, 0.3, 0.1),
                           (25.0, 1.5, 0.2, 0.0), (0.4, 0.0, 1.9, 0.6)):
        a = [f32(om), f32(de), f32(g1), f32(gp)]
        rows.append(("driven_qubit_steady_state", [], a, F.o_driven("-", [], a)))
    # thermal_state: nbar. Ends: d = 1 and 16, nbar tiny, nbar large, regime nbar ~ 1.
    for d, nb in ((1, 0.7), (3, 1e-5), (7, 0.93), (16, 2.5), (16, 3000.0), (5, 0.0)):
        rows.append(("thermal_state", [d], [f32(nb)], F.o_thermal("-", [d], [f32(nb)])))
    # observe: general complex matrices.
    for d in (1, 2, 3, 4):
        m, r = cplx(rng, d * d), cplx(rng, d * d)
        rows.append(("expectation", [d], m + r, F.o_expect("-", [d], m + r)))
        rows.append(("trace_of", [d], m, F.o_trace("-", [d], m)))
        rows.append(("hermiticity_defect", [d], m, F.o_hdefect("-", [d], m)))
        rows.append(("purity_of", [d], m, F.o_purity("-", [d], m)))
    # complex_expm: n, matrix, t. Ends: t = 0, negative t, Jordan block, norm near 4.
    jordan = [f32(v) for v in (2.0, 0.5, 1.0, 0.0, 0.0, 0.0, 2.0, 0.5)]
    for n, mm, t in ((2, jordan, 1.0), (2, cplx(rng, 4), -0.75), (3, cplx(rng, 9), 0.0),
                     (3, cplx(rng, 9), 1.25), (4, cplx(rng, 16, 2.0), 1.0)):
        a = mm + [f32(t)]
        rows.append(("complex_expm", [n], a, F.o_expm("-", [n], a)))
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


def upstream(fn: str, ints: list[int], args: list[float], src: str | None) -> str:
    """Return the route X value of a row, or `-`."""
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
        out.append("\t".join([fn, ints_f, ";".join(repr(float(v)) for v in args),
                              ";".join(str(mp.nstr(v, 17, min_fixed=-30, max_fixed=30)) for v in o),
                              upstream(fn, ints, args, opt.upstream_src)]))
    path = ROOT / "tests" / "sverif" / "generated" / "fresh_points.tsv"
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text("\n".join(out) + "\n")
    print(f"{len(out) - 2} rows; scipy: {SCIPY_NOTE}")


main()
