"""Generate squared-fidelity references and typed Jacobi accumulation bounds."""
from __future__ import annotations

import argparse
import pathlib
import platform
import runpy
from types import SimpleNamespace
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from collections.abc import Iterable

    import numpy as numpy_types

ROOT = pathlib.Path(__file__).resolve().parents[2]
F = SimpleNamespace(**runpy.run_path(str(ROOT / "tools/oracle/formulas.py")))
mp, np = F.mp, F.np
E, S = "hermitian_eigensystem", "state_fidelity"


def mirror(matrix: numpy_types.ndarray, real: type) -> tuple[numpy_types.ndarray, numpy_types.ndarray]:
    """Accumulate V U independently using typed numpy matrix products."""
    a = np.array(matrix, dtype=np.complex64 if real is np.float32 else np.complex128)
    d = len(a)
    v = np.eye(d, dtype=a.dtype)
    scale = real(max(np.max(abs(a.real)), np.max(abs(a.imag)))) or real(1)
    a /= scale
    norm = np.linalg.norm(a)
    for _ in range(65):
        if np.linalg.norm(np.triu(a, 1))*np.sqrt(real(2)) <= np.finfo(real).eps*norm:
            order = np.argsort(a.diagonal().real)
            return a.diagonal().real[order]*scale, v[:, order]
        for p in range(d):
            for q in range(p+1, d):
                b = np.hypot(a[p, q].real, a[p, q].imag)
                if b == 0:
                    continue
                phase = a.dtype.type(complex(a[p, q].real/b, a[p, q].imag/b))
                app, aqq = a[p, p].real, a[q, q].real
                delta = real((aqq-app)*real(0.5))
                t = real(b/(abs(delta)+np.hypot(delta, b)))
                t = -t if delta < 0 else t
                c = real(1)/np.hypot(real(1), t)
                s = real(t*c)
                u = np.array([[c, s*phase], [-s*phase.conjugate(), c]], dtype=a.dtype)
                a[:, [p, q]] = a[:, [p, q]] @ u
                a[[p, q], :] = u.conjugate().T @ a[[p, q], :]
                v[:, [p, q]] = v[:, [p, q]] @ u
                a[p, p], a[q, q] = app-t*b, aqq+t*b
                a[p, q] = a[q, p] = 0
    raise F.NoValueError


def cases() -> Iterable[tuple[str, str, numpy_types.ndarray, numpy_types.ndarray | None, str]]:
    """Eighteen full-rank cases and eight invalid arguments, all dimensions through 16."""
    for d in (1, 2, 3, 4, 8, 16):
        grid = np.arange(d*d).reshape(d, d)
        v = np.sin(grid+1)+1j*np.cos(2*grid+1)
        rho = v @ v.conjugate().T
        rho = (rho/np.trace(rho)+np.eye(d)/d)/2
        sigma = np.diag(1+np.arange(d)/d)
        sigma /= np.trace(sigma)
        yield E, "dense", rho, None, ""
        yield S, "thermal_mixed", rho, sigma, ""
    for d in (2, 3, 8):
        a = (np.eye(d)+np.ones((d, d))/d)/(d+1)
        yield S, "equal", a, a, ""
    for d in (2, 4, 16):
        a = np.eye(d)/d
        yield S, "commuting", a, np.diag(1+np.arange(d)/d)/((3*d-1)/2), ""
    for name, bad in ((E, "d"), (E, "a"), (E, "values"), (E, "vectors"),
                      (E, "work"), (S, "rho"), (S, "sigma"), (S, "work")):
        yield name, "error", np.eye(2), np.eye(2) if name == S else None, bad


def main() -> None:
    """Write independent O/X references with C8 bounds from the typed method."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    for dtype, suffix in ((np.float64, ""), (np.float32, "_f32")):
        lines = [("# generator: tools/oracle/gen_fidelity.py 1;"
                 f" python {platform.python_version()};"
                 f" mpmath {mp.__version__}; numpy {np.__version__};"
                 f" scipy {F.scipy.__version__}; date {date}"),
                 "# O: mpmath eighe at 60 digits; X: numpy eigh/scipy sqrtm; inputs f32-exact.",
                 "# ints: d;rho len;sigma len;values len;vectors len;work len; args: re;im pairs.",
                 "# O: max |y-o| <= k eps scale; scale=max(1, |rho|_F, |sigma|_F).",
                 "# k: power of two >= max(32, 8*typed mirror error/(eps*scale)); X adds |x-o|.",
                 "function\tvariant\tcase\tints\targs\terror\to\tscale\tk\tx"]
        for name, label, sa, sb, bad in cases():
            a = sa.astype(np.complex64).astype(np.complex128)
            b = sb.astype(np.complex64).astype(np.complex128) if sb is not None else None
            d = len(a)
            sizes = [d, d*d, 0 if b is None else d*d, d, d*d, (1 if name == E else 4)*d*d]
            if bad in {"d", "values", "vectors", "work"}:
                index = {"d": 0, "values": 3, "vectors": 4, "work": 5}[bad]
                sizes[index] = 0 if bad == "d" else sizes[index]-1
            elif bad:
                target = b if bad == "sigma" else a
                assert target is not None
                target[0, 1] = 1j
            args = F.flat(mp.matrix((a if b is None else np.concatenate((a, b))).tolist()))
            prefix = [name, "-", label, ";".join(map(str, sizes)),
                      ";".join(str(float(x)) for x in args),
                      f"InvalidInput:{bad}" if bad else "-"]
            values = ["-"]*4
            if not bad:
                assert np.linalg.eigvalsh(a).min() >= 1/64
                if b is not None:
                    assert np.linalg.eigvalsh(b).min() >= 1/64
                ma = mp.matrix(a.tolist())
                lam, v = mp.eighe(ma)
                yl, yv = mirror(a, dtype)
                x = np.linalg.eigh(a)[0]
                o = [float(z) for z in lam]
                y = yl
                if name == S:
                    assert b is not None
                    r = v*mp.diag([mp.sqrt(max(z, 0)) for z in lam])*v.H
                    mu = mp.eighe(r*mp.matrix(b.tolist())*r, eigvals_only=True)
                    o = [float(sum(mp.sqrt(max(z, 0)) for z in mu)**2)]
                    xr = F.scipy.linalg.sqrtm(a)
                    x = [float(np.trace(F.scipy.linalg.sqrtm(xr @ b @ xr)).real**2)]
                    yr = (yv*np.sqrt(np.maximum(yl, 0))) @ yv.conjugate().T
                    mu = mirror(yr @ b.astype(yv.dtype) @ yr, dtype)[0]
                    y = [float(np.sum(np.sqrt(np.maximum(mu, 0)), dtype=dtype)**2)]
                scale = max(1.0, float(np.linalg.norm(a)),
                            0 if b is None else float(np.linalg.norm(b)))
                assert max(abs(ov-xv) for ov, xv in zip(o, x, strict=True)) <= 1e-6*scale
                diff = max(abs(yv-ov) for yv, ov in zip(y, o, strict=True))
                units = diff/(np.finfo(dtype).eps*scale)
                k = 2**F.math.ceil(F.math.log2(max(32.0, 8*units)))
                values = [";".join(map(repr, o)), repr(scale), str(k),
                          ";".join(str(float(z)) for z in x)]
            lines.append("\t".join([*prefix, *values]))
        path = ROOT / "tests/data" / f"fidelity{suffix}.tsv"
        path.write_text("\n".join(lines)+"\n", encoding="utf-8")


if __name__ == "__main__":
    with mp.workdps(60):
        main()
