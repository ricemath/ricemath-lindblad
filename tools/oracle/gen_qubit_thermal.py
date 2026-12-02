"""Generate thermal-qubit O/X values and C8 bounds from a typed formula mirror."""
import argparse
import math
import pathlib
import platform
from collections.abc import Iterator

import mpmath as mp
import numpy as np
import scipy
from scipy.linalg import expm

ROOT = pathlib.Path(__file__).resolve().parents[2]
THERMAL, VECTOR, STATE = "qubit_thermal_relaxation", "bloch_vector", "bloch_state"


def evaluate(name: str, a: list, real: type) -> list:
    """Evaluate the defining closed form in mpmath or the requested numpy precision."""
    v = [real(x) for x in a]
    if name == STATE:
        x, y, z = v
        return [(1-z)/2, 0, x/2, -y/2, x/2, y/2, (1+z)/2, 0]
    if name == VECTOR:
        return [2*v[4], 2*v[5], v[6]-v[0]]
    g, n, p, w = v[:4]
    r, t = v[4:12], v[12]
    two, one = real(2), real(1)
    rate = real(g*real(two*n+one))
    q = real(n/real(two*n+one))
    decay = real(mp.exp(-rate*t) if real is mp.mpf else np.exp(-rate*t))
    remain = real(-mp.expm1(-rate*t) if real is mp.mpf else -np.expm1(-rate*t))
    envelope = real(mp.exp(-(rate/two+p)*t) if real is mp.mpf else np.exp(-(rate/two+p)*t))
    phase = real(w*t)
    c = real(mp.cos(phase) if real is mp.mpf else np.cos(phase))
    s = real(mp.sin(phase) if real is mp.mpf else np.sin(phase))
    re = real(real(r[4]*c+r[5]*s)*envelope)
    im = real(real(r[5]*c-r[4]*s)*envelope)
    trace = real(r[0]+r[6])
    return [real(r[0]*decay+real(real(trace*(one-q))*remain)), 0, re, -im, re, im,
            real(r[6]*decay+real(real(trace*q)*remain)), 0]


def independent(name: str, a: list) -> list[float]:
    """Use Pauli matrix traces or the row-vectorized two-jump Liouvillian."""
    sx = np.array([[0, 1], [1, 0]])
    sy = np.array([[0, -1j], [1j, 0]])
    sz = np.diag([-1, 1])
    if name == STATE:
        matrix = (np.eye(2)+a[0]*sx+a[1]*sy+a[2]*sz)/2
    else:
        offset = 0 if name == VECTOR else 4
        r = np.array(a[offset:offset+8])
        rho = (r[::2]+1j*r[1::2]).reshape(2, 2)
        if name == VECTOR:
            return [float(np.trace(rho@s).real) for s in (sx, sy, sz)]
        g, n, p, w = a[:4]
        h, eye = w*sz/2, np.eye(2)
        liou = -1j*(np.kron(h, eye)-np.kron(eye, h.T))
        lower = np.array([[0, 1], [0, 0]])
        for jump, rate in ((lower, g*(n+1)), (lower.T, g*n), (sz, p/2)):
            quad = jump.conj().T@jump
            liou += rate*(np.kron(jump, jump.conj())
                          -(np.kron(quad, eye)+np.kron(eye, quad.T))/2)
        matrix = (expm(liou*a[12])@rho.ravel()).reshape(2, 2)
    return np.column_stack((matrix.ravel().real, matrix.ravel().imag)).ravel().tolist()


def cases() -> Iterator[tuple[str, list[int], list, str]]:
    """Cover occupation/time extremes, both Bloch signs and ordered input errors."""
    rho = [0.25, 0, 0.125, -0.25, 0.125, 0.25, 0.75, 0]
    for n in (0, 0.5, 3, 1e6):
        for j, t in enumerate((0, 1e-6, 1, 40)):
            yield THERMAL, [4, 5], [0.75, n, (j % 2)/4, j % 2, *rho, t], "-"
    for xyz in ((0, 0, -1), (0.5, -0.25, 0.75), (2, 3, -4)):
        yield STATE, [0, 5], list(xyz), "-"
        yield VECTOR, [4, 4], list(map(float, evaluate(STATE, xyz, mp.mpf))), "-"
    base = [1, 0.5, 0.25, 1, *rho, 1]
    for index, value, error in ((0, -1, "gamma1"), (1, -1, "nbar"),
                                (2, math.nan, "gamma_phi"), (3, math.inf, "omega"),
                                (6, 1, "rho0"), (12, -1, "t")):
        a = base.copy()
        a[index] = value
        yield THERMAL, [4, 4], a, f"InvalidInput:{error}"
    for a, error in (([math.nan, 0, 0], "x"), ([0, math.inf, 0], "y"),
                     ([0, 0, math.nan], "z")):
        yield STATE, [0, 4], a, f"InvalidInput:{error}"
    yield STATE, [0, 3], [0, 0, 0], "InvalidInput:out"
    yield VECTOR, [3, 3], rho[:6], "InvalidInput:rho"
    yield VECTOR, [4, 2], rho, "InvalidInput:out"
    yield THERMAL, [4, 3], base, "InvalidInput:out"
    yield THERMAL, [4, 4], [2.0**127, 3, *base[2:]], "NoValue"


def main() -> None:
    """Write both generated tables; no library under test is called."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    for dtype, suffix in ((np.float64, ""), (np.float32, "_f32")):
        lines = [(f"# generator: tools/oracle/gen_qubit_thermal.py 1; python {platform.python_version()};"
                 f" mpmath {mp.__version__}; numpy {np.__version__};"
                 f" scipy {scipy.__version__}; date {date}"),
                 "# O: mpmath 60 digits; X: scipy expm / Pauli traces; inputs f32-exact.",
                 "# ints: rho length;out length; args: rates,rho re/im,t; or rho; or x,y,z.",
                 "# Bound: |y-o| <= k eps scale; scale=max(1,|o|,|rho0|); eps of file type.",
                 "# k: power of two >= max(32,8*mirror error/(eps*scale)); X bound adds |x-o|.",
                 "function\tvariant\tcase\tints\targs\terror\to\tscale\tk\tx"]
        for index, (name, sizes, inputs, error) in enumerate(cases()):
            a = [float(np.float32(v)) for v in inputs]
            values = ["-"]*4
            # Combined-rate overflow is precision dependent.
            if error == "NoValue" and dtype is np.float64:
                continue
            if error == "-":
                o = list(map(float, evaluate(name, a, mp.mpf)))
                x = independent(name, a)
                rho = a[4:12] if name == THERMAL else a if name == VECTOR else []
                scale = max(1, *map(abs, o), *map(abs, rho))
                assert max(abs(v-w) for v, w in zip(o, x, strict=True)) <= 1e-6*scale
                y = evaluate(name, a, dtype)
                diff = max(abs(float(v)-w) for v, w in zip(y, o, strict=True))
                units = diff/(np.finfo(dtype).eps*scale)
                k = 2**math.ceil(math.log2(max(32, 8*units)))
                values = [";".join(map(repr, o)), str(scale), str(k), ";".join(map(repr, x))]
            lines.append("\t".join([name, "-", str(index), ";".join(map(str, sizes)),
                                    ";".join(map(repr, a)), error, *values]))
        path = ROOT/"tests/data"/f"qubit_thermal{suffix}.tsv"
        path.write_text("\n".join(lines)+"\n", encoding="utf-8")


if __name__ == "__main__":
    with mp.workdps(60):
        main()
