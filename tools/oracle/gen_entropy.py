"""Generate entropy references from eighe/eigvalsh and a typed Jacobi tolerance mirror."""

from __future__ import annotations

import argparse
import importlib.metadata
import importlib.util
import math
import pathlib
import platform
from typing import TYPE_CHECKING, Any

import numpy as np

if TYPE_CHECKING:
    from collections.abc import Iterable

VERSION = "1"
ROOT = pathlib.Path(__file__).resolve().parents[2]
# Load the shared oracle by path so the documented isolated-Python invocation works.
FORMULAS_SPEC = importlib.util.spec_from_file_location(
    "formulas", ROOT / "tools" / "oracle" / "formulas.py",
)
if FORMULAS_SPEC is None or FORMULAS_SPEC.loader is None:
    msg = "cannot load the shared oracle formulas"
    raise SystemExit(msg)
F = importlib.util.module_from_spec(FORMULAS_SPEC)
FORMULAS_SPEC.loader.exec_module(F)
mp = F.mp


def mirror(matrix: np.ndarray, dtype: type) -> np.ndarray:
    """Evaluate cyclic rotations in the requested precision, independently of Rust."""
    real = dtype
    a = np.array(matrix, dtype=np.complex64 if real is np.float32 else np.complex128)
    d = len(a)
    scale = real(max(np.max(np.abs(a.real)), np.max(np.abs(a.imag))))
    if scale == 0:
        return np.zeros(d, dtype=real)
    a /= scale
    norm = np.hypot.reduce(np.hypot(a.real, a.imag).ravel(), initial=real(0))
    for _ in range(65):
        off = np.hypot.reduce(
            np.hypot(a.real, a.imag)[~np.eye(d, dtype=bool)], initial=real(0),
        )
        if off <= np.finfo(real).eps * norm:
            return np.sort(a.diagonal().real * scale)
        for p in range(d):
            for q in range(p + 1, d):
                b = np.hypot(a[p, q].real, a[p, q].imag)
                if b == 0:
                    continue
                phase = a[p, q] / b
                app, aqq = a[p, p].real, a[q, q].real
                delta = real((aqq - app) * real(0.5))
                t = real(b / (abs(delta) + np.hypot(delta, b)))
                if delta < 0:
                    t = -t
                c = real(1) / np.hypot(real(1), t)
                s = real(t * c)
                for k in range(len(a)):
                    if k not in (p, q):
                        x, y = a[k, p], a[k, q]
                        a[k, p] = c*x - s*y*phase.conjugate()
                        a[k, q] = s*x*phase + c*y
                        a[p, k], a[q, k] = a[k, p].conjugate(), a[k, q].conjugate()
                a[p, p], a[q, q] = app-t*b, aqq+t*b
                a[p, q] = a[q, p] = 0
    msg = "mirror did not converge"
    raise ArithmeticError(msg)


def reduce_values(name: str, eigenvalues: Iterable[Any]) -> list[float]:
    """Apply the defining spectral function in high precision or numpy arithmetic."""
    if name == "hermitian_eigenvalues":
        return [float(v) for v in eigenvalues]
    if name == "trace_distance":
        return [float(sum(abs(v)*0.5 for v in eigenvalues))]
    return [float(-sum(v*mp.log(v) if isinstance(v, mp.mpf) else v*np.log(v)
                       for v in eigenvalues if v > 0))]


def cases() -> list[tuple[str, str, np.ndarray, np.ndarray | None, str, str]]:
    """Build f32-exact inputs including complex states, degeneracy, scales and errors."""
    rows = []
    for d in (1, 2, 3, 4, 8, 16):
        v = np.array([1j**i for i in range(d)])
        pure = np.outer(v, v.conjugate()) / d
        mixed = np.eye(d) / d
        thermal = np.diag(2.0**-np.arange(d))
        thermal /= np.trace(thermal)
        for name, label, a, b in (
            ("hermitian_eigenvalues", "pure", pure, None),
            ("von_neumann_entropy", "thermal", thermal, None),
            ("trace_distance", "mixed", pure, mixed),
        ):
            rows.append((name, label, a, b, "-", "-"))
    for d in (3, 8, 16):
        grid = np.arange(d*d).reshape(d, d)
        v = np.sin(grid+1) + 1j*np.cos(2*grid+1)
        rho = v @ v.conjugate().T
        rho /= np.trace(rho)
        rows.extend((
            ("hermitian_eigenvalues", "dense", rho, None, "-", "-"),
            ("von_neumann_entropy", "dense", rho, None, "-", "-"),
        ))
    a = np.array([[1, 0.25-0.5j], [0.25+0.5j, -0.5]])
    rows.extend(("hermitian_eigenvalues", f"scale{e}", a*2.0**e, None, "-", "-")
                for e in (-40, 40))
    rows.extend([
        ("hermitian_eigenvalues", "repeated", np.eye(4), None, "-", "-"),
        ("trace_distance", "equal", a, a, "-", "-"),
    ])
    for name, arg in (("hermitian_eigenvalues", "d"), ("hermitian_eigenvalues", "a"),
                      ("hermitian_eigenvalues", "out"), ("hermitian_eigenvalues", "work"),
                      ("von_neumann_entropy", "rho"), ("von_neumann_entropy", "work"),
                      ("trace_distance", "sigma"), ("trace_distance", "work")):
        rows.append((name, "error", np.eye(2), np.eye(2), f"InvalidInput:{arg}", arg))
    return rows


def main() -> None:
    """Write the paired tables; never import or call the implementation under test."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    tables = {np.float64: [], np.float32: []}
    for name, label, source_a, source_b, error, bad in cases():
        a = source_a.astype(np.complex64).astype(np.complex128)
        b = source_b.astype(np.complex64).astype(np.complex128) if source_b is not None else None
        d = len(a)
        wn = d*d + (0 if name == "hermitian_eigenvalues" else d)
        ints = [d, d*d, d*d if b is not None else 0, d, wn]
        if bad in {"d", "out", "work"}:
            index, length = {"d": (0, 0), "out": (3, d-1), "work": (4, ints[4]-1)}[bad]
            ints[index] = length
        elif bad in {"a", "rho", "sigma"}:
            invalid = b if bad == "sigma" else a
            assert invalid is not None
            invalid[0, 1] = 1
        args = [float(x) for z in (a.flat if b is None else np.concatenate((a, b)).flat)
                for x in (z.real, z.imag)]
        prefix = [name, "-", label, ";".join(map(str, ints)), ";".join(map(repr, args)), error]
        if error != "-":
            for table in tables.values():
                table.append("\t".join([*prefix, "-", "-", "-", "-"]))
            continue
        matrix = a
        if name == "trace_distance":
            assert b is not None
            matrix = a-b
        m = F.mat([float(x) for z in matrix.flat for x in (z.real, z.imag)], d)
        o = reduce_values(name, mp.eighe(m, eigvals_only=True))
        x = reduce_values(name, np.linalg.eigvalsh(matrix))
        scale = max(1.0, float(np.linalg.norm(matrix)))
        assert max(abs(ov-xv) for ov, xv in zip(o, x, strict=True)) <= 1e-6*scale
        for dtype, table in tables.items():
            y = reduce_values(name, mirror(matrix, dtype))
            diff = max(abs(yv-ov) for yv, ov in zip(y, o, strict=True))
            units = diff / (np.finfo(dtype).eps*scale)
            k = 2**math.ceil(math.log2(max(32.0, 8*units)))
            table.append("\t".join([*prefix, ";".join(map(repr, o)), repr(scale), str(k),
                                    ";".join(map(repr, x))]))
    for dtype, table in tables.items():
        suffix = "_f32" if dtype is np.float32 else ""
        header = [(f"# generator: tools/oracle/gen_entropy.py {VERSION};"
                   f" python {platform.python_version()}; mpmath {mp.__version__};"
                   f" numpy {np.__version__}; scipy {importlib.metadata.version('scipy')};"
                   f" date {date}"),
                  "# O: mpmath eighe, 60 digits; X: numpy eigvalsh float64; inputs f32-exact.",
                  "# ints: d;rho len;sigma len;out len;work len; args: row-major re;im pairs.",
                  "# O: max |y-o| <= k eps scale; eps of file type; scale=max(1, Frobenius norm).",
                  "# k: power of two >= max(32, 8*typed Jacobi mirror error/(eps*scale)).",
                  "# X: |y-x| <= k eps scale + |x-o|. Errors name first invalid argument.",
                  "function\tvariant\tcase\tints\targs\terror\to\tscale\tk\tx"]
        path = ROOT / "tests" / "data" / f"entropy{suffix}.tsv"
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text("\n".join([*header, *table])+"\n", encoding="utf-8")


if __name__ == "__main__":
    with mp.workdps(60):
        main()
