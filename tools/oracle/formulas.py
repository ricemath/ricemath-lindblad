"""The oracle of ricemath-lindblad: routes O, S and X of every function.

Route O: the definition of each quantity in mpmath at 60 digits (the commutator form of the
master equation, mpmath expm with the Taylor method, the bordered linear system of the steady
state, the closed forms of one qubit, the stated discrete methods of evolve_rk4 and
jump_trajectory with exact roots). Route S: an independent mpmath calculation (the Kronecker
form of the Liouvillian, mpmath expm with the Pade method, the null eigenvector of mpmath eig,
the propagator of a model for a closed form, the Illinois root finder). Route X: numpy and
scipy in float64 (a coarse check). No route calls the code under test.

Each function takes (variant, ints, args) as the fixture row holds them and returns a list of
values (complex values as re, im pairs in row-major order). A row that has no value raises
NoValueError.
"""

import math
from collections.abc import Callable

import mpmath as mp
import numpy as np
import scipy.linalg
import scipy.optimize

Args = list[float]
Vals = list[mp.mpf]
TINY = mp.mpf(10) ** -30
BISECT = 220
DIGITS_WORK = 60


class NoValueError(Exception):
    """The quantity has no finite or unique value (Error::NoValue)."""


# ---- mpmath helpers --------------------------------------------------------------------------


def cpairs(args: Args, n: int) -> list[mp.mpc]:
    """Return n complex values from re;im pairs."""
    return [mp.mpc(args[2 * i], args[2 * i + 1]) for i in range(n)]


def mat(args: Args, d: int) -> mp.matrix:
    """Return the d x d complex matrix of the re;im pairs (row-major), as given."""
    z = cpairs(args, d * d)
    m = mp.matrix(d, d)
    for i in range(d):
        for j in range(d):
            m[i, j] = z[i * d + j]
    return m


def vecm(args: Args, n: int) -> mp.matrix:
    """Return a complex column vector of n entries."""
    z = cpairs(args, n)
    v = mp.matrix(n, 1)
    for i in range(n):
        v[i] = z[i]
    return v


def herm(args: Args, d: int) -> mp.matrix:
    """Return the Hermitian matrix of the lower triangle and the real diagonal."""
    m = mat(args, d)
    for i in range(d):
        m[i, i] = mp.mpc(m[i, i].real, 0)
        for j in range(i + 1, d):
            m[i, j] = mp.conj(m[j, i])
    return m


def eye(d: int) -> mp.matrix:
    """Return the identity matrix."""
    return mp.eye(d) * mp.mpc(1, 0)


def adj(m: mp.matrix) -> mp.matrix:
    """Return the conjugate transpose."""
    return m.transpose_conj()


def flat(m: mp.matrix) -> Vals:
    """Return re, im pairs of a matrix (row-major) or of a column vector."""
    out = []
    for i in range(m.rows):
        for j in range(m.cols):
            z = mp.mpc(m[i, j])
            out += [z.real, z.imag]
    return out


def cflat(z: mp.mpc) -> Vals:
    """Return re, im of one complex value."""
    z = mp.mpc(z)
    return [z.real, z.imag]


def kronm(a: mp.matrix, b: mp.matrix) -> mp.matrix:
    """Return the Kronecker product."""
    out = mp.matrix(a.rows * b.rows, a.cols * b.cols)
    for i in range(a.rows):
        for j in range(a.cols):
            for k in range(b.rows):
                for m in range(b.cols):
                    out[i * b.rows + k, j * b.cols + m] = a[i, j] * b[k, m]
    return out


def conjm(m: mp.matrix) -> mp.matrix:
    """Return the entrywise conjugate."""
    out = mp.matrix(m.rows, m.cols)
    for i in range(m.rows):
        for j in range(m.cols):
            out[i, j] = mp.conj(m[i, j])
    return out


def vec(m: mp.matrix) -> mp.matrix:
    """Return the row-major vectorization of m: entry i d + j is m_ij."""
    d = m.rows
    v = mp.matrix(d * d, 1)
    for i in range(d):
        for j in range(d):
            v[i * d + j] = m[i, j]
    return v


def unvec(v: mp.matrix, d: int) -> mp.matrix:
    """Return the d x d matrix of a row-major vectorization."""
    m = mp.matrix(d, d)
    for i in range(d):
        for j in range(d):
            m[i, j] = v[i * d + j]
    return m


def fro(m: mp.matrix) -> mp.mpf:
    """Return the Frobenius norm."""
    return mp.sqrt(mp.fsum(abs(m[i, j]) ** 2 for i in range(m.rows) for j in range(m.cols)))


def model(ints: list[int], a: Args) -> tuple[int, mp.matrix, list[mp.matrix], Vals, Args]:
    """Split a model row: ints [d, hn, jn, rn, ...]; args h, jumps, rates, the rest."""
    d, hn, jn, rn = ints[:4]
    h = herm(a[: 2 * hn], d)
    off = 2 * hn
    ls = [mat(a[off + 2 * d * d * k:], d) for k in range(jn // (d * d))]
    off += 2 * jn
    rates = [mp.mpf(v) for v in a[off: off + rn]]
    return d, h, ls, rates, a[off + rn:]


def rhs_o(h: mp.matrix, ls: list[mp.matrix], g: Vals, rho: mp.matrix) -> mp.matrix:
    """Return L(rho) by the commutator form."""
    out = (h * rho - rho * h) * mp.mpc(0, -1)
    for lk, gk in zip(ls, g, strict=True):
        n = adj(lk) * lk
        out += (lk * rho * adj(lk) - (n * rho + rho * n) / 2) * gk
    return out


def liou_o(d: int, h: mp.matrix, ls: list[mp.matrix], g: Vals) -> mp.matrix:
    """Return the Liouvillian by the Kronecker form (row-major vec: A X B -> A x B^T)."""
    i = eye(d)
    s = (kronm(h, i) - kronm(i, h.T)) * mp.mpc(0, -1)
    for lk, gk in zip(ls, g, strict=True):
        n = adj(lk) * lk
        s += (kronm(lk, conjm(lk)) - kronm(n, i) / 2 - kronm(i, n.T) / 2) * gk
    return s


def liou_s(d: int, h: mp.matrix, ls: list[mp.matrix], g: Vals) -> mp.matrix:
    """Return the Liouvillian column by column from the commutator form."""
    n = d * d
    s = mp.matrix(n, n)
    for k in range(d):
        for m in range(d):
            e = mp.matrix(d, d)
            e[k, m] = 1
            col = vec(rhs_o(h, ls, g, e))
            for r in range(n):
                s[r, k * d + m] = col[r]
    return s


def heff(h: mp.matrix, ls: list[mp.matrix], g: Vals) -> mp.matrix:
    """Return H - (i/2) sum gamma L^dagger L."""
    out = h.copy()
    for lk, gk in zip(ls, g, strict=True):
        out -= adj(lk) * lk * (mp.mpc(0, gk) / 2)
    return out


def expm(m: mp.matrix, method: str) -> mp.matrix:
    """Return exp(m) by mpmath (method 'taylor' or 'pade')."""
    return mp.expm(m, method=method)


# ---- generator --------------------------------------------------------------------------------


def o_rhs(_v: str, ints: list[int], a: Args) -> Vals:
    """Return route O (the oracle) of lindblad_rhs."""
    d, h, ls, g, rest = model(ints, a)
    return flat(rhs_o(h, ls, g, mat(rest, d)))


def s_rhs(_v: str, ints: list[int], a: Args) -> Vals:
    """Return route S (the independent mpmath route) of lindblad_rhs."""
    d, h, ls, g, rest = model(ints, a)
    return flat(unvec(liou_o(d, h, ls, g) * vec(mat(rest, d)), d))


def o_liou(_v: str, ints: list[int], a: Args) -> Vals:
    """Return route O (the oracle) of liouvillian."""
    d, h, ls, g, _ = model(ints, a)
    return flat(liou_o(d, h, ls, g))


def s_liou(_v: str, ints: list[int], a: Args) -> Vals:
    """Return route S (the independent mpmath route) of liouvillian."""
    d, h, ls, g, _ = model(ints, a)
    return flat(liou_s(d, h, ls, g))


def o_heff(_v: str, ints: list[int], a: Args) -> Vals:
    """Return route O (the oracle) of effective_hamiltonian."""
    _, h, ls, g, _ = model(ints, a)
    return flat(heff(h, ls, g))


def s_heff(_v: str, ints: list[int], a: Args) -> Vals:
    """Return route S (the independent mpmath route) of effective_hamiltonian."""
    d, h, ls, g, _ = model(ints, a)
    out = mp.matrix(d, d)
    for i in range(d):
        for j in range(d):
            acc = mp.fsum(gk * mp.conj(lk[q, i]) * lk[q, j]
                          for lk, gk in zip(ls, g, strict=True) for q in range(d))
            out[i, j] = h[i, j] - mp.mpc(0, 1) * acc / 2
    return flat(out)


# ---- operators --------------------------------------------------------------------------------


def destroy_m(d: int) -> mp.matrix:
    """Return the truncated annihilation operator."""
    m = mp.matrix(d, d)
    for n in range(1, d):
        m[n - 1, n] = mp.sqrt(n)
    return m


def o_destroy(_v: str, ints: list[int], _a: Args) -> Vals:
    """Return route O (the oracle) of destroy."""
    return flat(destroy_m(ints[0]))


def s_destroy(_v: str, ints: list[int], _a: Args) -> Vals:
    """Return route S (the independent mpmath route) of destroy."""
    d = ints[0]
    m = mp.matrix(d, d)
    for i in range(d):
        for j in range(d):
            m[i, j] = mp.sqrt(mp.factorial(j) / mp.factorial(i)) if j == i + 1 else 0
    return flat(m)


def o_create(_v: str, ints: list[int], _a: Args) -> Vals:
    """Return route O (the oracle) of create."""
    return flat(destroy_m(ints[0]).T)


def s_create(_v: str, ints: list[int], _a: Args) -> Vals:
    """Return route S (the independent mpmath route) of create."""
    d = ints[0]
    m = mp.matrix(d, d)
    for i in range(1, d):
        m[i, i - 1] = mp.sqrt(mp.gamma(i + 1) / mp.gamma(i))
    return flat(m)


def o_number(_v: str, ints: list[int], _a: Args) -> Vals:
    """Return route O (the oracle) of number_operator."""
    d = ints[0]
    m = mp.matrix(d, d)
    for n in range(d):
        m[n, n] = n
    return flat(m)


def s_number(_v: str, ints: list[int], _a: Args) -> Vals:
    """Return route S (the independent mpmath route) of number_operator."""
    a = destroy_m(ints[0])
    return flat(a.T * a)


def o_thermal(_v: str, ints: list[int], a: Args) -> Vals:
    """Return route O (the oracle) of thermal_state."""
    d, nbar = ints[0], mp.mpf(a[0])
    m = mp.matrix(d, d)
    if nbar == 0:
        m[0, 0] = 1
        return flat(m)
    with mp.workdps(3 * DIGITS_WORK):
        q = nbar / (1 + nbar)
        for n in range(d):
            m[n, n] = q**n * (1 - q) / (1 - q**d)
    return flat(m)


def s_thermal(_v: str, ints: list[int], a: Args) -> Vals:
    """Return route S (the independent mpmath route) of thermal_state."""
    d, nbar = ints[0], mp.mpf(a[0])
    m = mp.matrix(d, d)
    if nbar == 0:
        m[0, 0] = 1
        return flat(m)
    beta = mp.log(1 + 1 / nbar)
    w = [mp.exp(-beta * n) for n in range(d)]
    z = mp.fsum(w)
    for n in range(d):
        m[n, n] = w[n] / z
    return flat(m)


def o_coherent(_v: str, ints: list[int], a: Args) -> Vals:
    """Return route O (the oracle) of coherent_ket."""
    d, al = ints[0], mp.mpc(a[0], a[1])
    c = [al**n / mp.sqrt(mp.factorial(n)) for n in range(d)]
    r = mp.sqrt(mp.fsum(abs(z) ** 2 for z in c))
    return [v for z in c for v in cflat(z / r)]


def s_coherent(_v: str, ints: list[int], a: Args) -> Vals:
    """Return route S (the independent mpmath route) of coherent_ket."""
    d, al = ints[0], mp.mpc(a[0], a[1])
    if al == 0:
        return [v for n in range(d) for v in (mp.mpf(n == 0), mp.mpf(0))]
    c = [mp.exp(n * mp.log(al) - mp.loggamma(n + 1) / 2) for n in range(d)]
    r = mp.sqrt(mp.fsum(abs(z) ** 2 for z in c))
    return [v for z in c for v in cflat(z / r)]


# ---- observe ----------------------------------------------------------------------------------


def two(a: Args, d: int) -> tuple[mp.matrix, mp.matrix]:
    """Return two general d x d matrices."""
    return mat(a, d), mat(a[2 * d * d:], d)


def o_expect(_v: str, ints: list[int], a: Args) -> Vals:
    """Return route O (the oracle) of expectation."""
    d = ints[0]
    op, rho = two(a, d)
    return cflat(mp.fsum(op[i, j] * rho[j, i] for i in range(d) for j in range(d)))


def s_expect(_v: str, ints: list[int], a: Args) -> Vals:
    """Return route S (the independent mpmath route) of expectation."""
    d = ints[0]
    op, rho = two(a, d)
    p = rho * op
    return cflat(mp.fsum(p[i, i] for i in range(d)))


def o_trace(_v: str, ints: list[int], a: Args) -> Vals:
    """Return route O (the oracle) of trace_of."""
    m = mat(a, ints[0])
    return cflat(mp.fsum(m[i, i] for i in range(ints[0])))


def s_trace(_v: str, ints: list[int], a: Args) -> Vals:
    """Return route S (the independent mpmath route) of trace_of."""
    d = ints[0]
    m = mat(a, d)
    return cflat((vec(eye(d)).T * vec(m))[0, 0])


def o_hdefect(_v: str, ints: list[int], a: Args) -> Vals:
    """Return route O (the oracle) of hermiticity_defect."""
    d = ints[0]
    m = mat(a, d)
    return [max(abs(m[i, j] - mp.conj(m[j, i])) for i in range(d) for j in range(d))]


def s_hdefect(_v: str, ints: list[int], a: Args) -> Vals:
    """Return route S (the independent mpmath route) of hermiticity_defect."""
    d = ints[0]
    m = mat(a, d)
    diff = m - adj(m)
    return [max(mp.sqrt(diff[i, j].real ** 2 + diff[i, j].imag ** 2)
                for i in range(d) for j in range(d))]


def o_purity(_v: str, ints: list[int], a: Args) -> Vals:
    """Return route O (the oracle) of purity_of."""
    d = ints[0]
    m = mat(a, d)
    return [mp.re(mp.fsum(m[i, j] * m[j, i] for i in range(d) for j in range(d)))]


def s_purity(_v: str, ints: list[int], a: Args) -> Vals:
    """Return route S (the independent mpmath route) of purity_of."""
    d = ints[0]
    m = mat(a, d)
    p = m * m
    return [mp.re(mp.fsum(p[i, i] for i in range(d)))]


# ---- expm, evolution, steady state ------------------------------------------------------------


def o_expm(_v: str, ints: list[int], a: Args) -> Vals:
    """Return route O (the oracle) of complex_expm."""
    n = ints[0]
    return flat(expm(mat(a, n) * mp.mpf(a[2 * n * n]), "taylor"))


def s_expm(_v: str, ints: list[int], a: Args) -> Vals:
    """Return route S (the independent mpmath route) of complex_expm."""
    n = ints[0]
    return flat(expm(mat(a, n) * mp.mpf(a[2 * n * n]), "pade"))


def rk4(f: Callable[[mp.matrix], mp.matrix], y: mp.matrix, t: mp.mpf, steps: int) -> mp.matrix:
    """Return the classical RK4 approximation after steps equal steps."""
    h = t / steps
    for _ in range(steps):
        k1 = f(y)
        k2 = f(y + k1 * (h / 2))
        k3 = f(y + k2 * (h / 2))
        k4 = f(y + k3 * h)
        y = y + (k1 + 2 * k2 + 2 * k3 + k4) * (h / 6)
    return y


def o_rk4(_v: str, ints: list[int], a: Args) -> Vals:
    """Return route O (the oracle) of evolve_rk4."""
    d, h, ls, g, rest = model(ints, a)
    rho0, t = mat(rest, d), mp.mpf(rest[2 * d * d])
    return flat(rk4(lambda y: rhs_o(h, ls, g, y), rho0, t, ints[4]))


def s_rk4(_v: str, ints: list[int], a: Args) -> Vals:
    """Return route S (the independent mpmath route) of evolve_rk4."""
    d, h, ls, g, rest = model(ints, a)
    rho0, t = vec(mat(rest, d)), mp.mpf(rest[2 * d * d])
    s = liou_o(d, h, ls, g)
    return flat(unvec(rk4(lambda y: s * y, rho0, t, ints[4]), d))


def exact_evolve(ints: list[int], a: Args, method: str) -> Vals:
    """Return rho(t) = unvec(exp(S t) vec(rho0))."""
    d, h, ls, g, rest = model(ints, a)
    rho0, t = mat(rest, d), mp.mpf(rest[2 * d * d])
    p = expm(liou_o(d, h, ls, g) * t, method)
    return flat(unvec(p * vec(rho0), d))


def o_adaptive(_v: str, ints: list[int], a: Args) -> Vals:
    """Return route O (the oracle) of evolve_adaptive."""
    return exact_evolve(ints, a, "taylor")


def s_adaptive(_v: str, ints: list[int], a: Args) -> Vals:
    """Return route S (the independent mpmath route) of evolve_adaptive."""
    return exact_evolve(ints, a, "pade")


def bordered(d: int, s: mp.matrix) -> mp.matrix:
    """Return S with row 0 replaced by the trace row."""
    b = s.copy()
    for c in range(d * d):
        b[0, c] = 1 if c % (d + 1) == 0 else 0
    return b


def steady_of(d: int, h: mp.matrix, ls: list[mp.matrix], g: Vals) -> mp.matrix:
    """Return the unique steady state (NoValueError when it is not unique)."""
    b = bordered(d, liou_o(d, h, ls, g))
    sv = mp.svd_c(b, compute_uv=False)
    if min(abs(x) for x in sv) <= TINY * max(abs(x) for x in sv):
        msg = "steady state not unique"
        raise NoValueError(msg)
    rhs = mp.matrix(d * d, 1)
    rhs[0] = 1
    return unvec(mp.lu_solve(b, rhs), d)


def o_steady(_v: str, ints: list[int], a: Args) -> Vals:
    """Return route O (the oracle) of steady_state."""
    d, h, ls, g, _ = model(ints, a)
    return flat(steady_of(d, h, ls, g))


def s_steady(_v: str, ints: list[int], a: Args) -> Vals:
    """Return route S (the independent mpmath route) of steady_state."""
    d, h, ls, g, _ = model(ints, a)
    e, er = mp.eig(liou_o(d, h, ls, g))
    k = min(range(len(e)), key=lambda i: abs(e[i]))
    v = mp.matrix(d * d, 1)
    for r in range(d * d):
        v[r] = er[r, k]
    rho = unvec(v, d)
    tr = mp.fsum(rho[i, i] for i in range(d))
    return flat(rho / tr)


# ---- qubit closed forms -----------------------------------------------------------------------


SZ = [[-1, 0], [0, 1]]
SM = [[0, 1], [0, 0]]
SX = [[0, 1], [1, 0]]


def m2(rows: list[list[float]]) -> mp.matrix:
    """Return a 2 x 2 complex matrix."""
    return mp.matrix(rows) * mp.mpc(1, 0)


def qubit_model(omega: mp.mpf, drive: mp.mpf, g1: mp.mpf, gphi: mp.mpf) -> tuple:
    """Return H, the jumps and the rates of the qubit model of the module qubit."""
    h = m2(SZ) * (omega / 2) + m2(SX) * (drive / 2)
    return h, [m2(SM), m2(SZ)], [g1, gphi / 2]


def o_relax(_v: str, _i: list[int], a: Args) -> Vals:
    """Return route O (the oracle) of qubit_relaxation."""
    g1, gphi, om = (mp.mpf(v) for v in a[:3])
    rho, t = herm(a[3:11], 2), mp.mpf(a[11])
    out = mp.matrix(2, 2)
    out[1, 1] = rho[1, 1].real * mp.exp(-g1 * t)
    out[0, 0] = rho[0, 0].real + rho[1, 1].real * (1 - mp.exp(-g1 * t))
    out[1, 0] = rho[1, 0] * mp.exp(-(g1 / 2 + gphi) * t) * mp.exp(mp.mpc(0, -om * t))
    out[0, 1] = mp.conj(out[1, 0])
    return flat(out)


def s_relax(_v: str, _i: list[int], a: Args) -> Vals:
    """Return route S (the independent mpmath route) of qubit_relaxation."""
    g1, gphi, om = (mp.mpf(v) for v in a[:3])
    rho, t = herm(a[3:11], 2), mp.mpf(a[11])
    h, ls, g = qubit_model(om, mp.mpf(0), g1, gphi)
    p = expm(liou_o(2, h, ls, g) * t, "pade")
    return flat(unvec(p * vec(rho), 2))


def o_driven(_v: str, _i: list[int], a: Args) -> Vals:
    """Return route O (the oracle) of driven_qubit_steady_state."""
    om, de, g1, gphi = (mp.mpf(v) for v in a[:4])
    g2 = g1 / 2 + gphi
    q = g2 * g2 + de * de
    den = 2 * g1 * q + 2 * om * om * g2
    out = mp.matrix(2, 2)
    out[1, 1] = om * om * g2 / den
    out[0, 0] = 1 - out[1, 1]
    out[1, 0] = -om * g1 * mp.mpc(de, g2) / den
    out[0, 1] = mp.conj(out[1, 0])
    return flat(out)


def s_driven(_v: str, _i: list[int], a: Args) -> Vals:
    """Return route S (the independent mpmath route) of driven_qubit_steady_state."""
    om, de, g1, gphi = (mp.mpf(v) for v in a[:4])
    sc = max(abs(om), abs(de), g1, gphi)
    h, ls, g = qubit_model(de / sc, om / sc, g1 / sc, gphi / sc)
    return flat(steady_of(2, h, ls, g))


# ---- jumps ------------------------------------------------------------------------------------


def o_normalize(_v: str, ints: list[int], a: Args) -> Vals:
    """Return route O (the oracle) of normalize_ket."""
    d = ints[0]
    psi = vecm(a, d)
    r = mp.norm(psi)
    if r == 0:
        msg = "zero vector"
        raise NoValueError(msg)
    return [r, *flat(psi / r)]


def s_normalize(_v: str, ints: list[int], a: Args) -> Vals:
    """Return route S (the independent mpmath route) of normalize_ket."""
    d = ints[0]
    psi = vecm(a, d)
    r = mp.sqrt(mp.re((adj(psi) * psi)[0, 0]))
    return [r, *flat(psi * (1 / r))]


def o_jprob(_v: str, ints: list[int], a: Args) -> Vals:
    """Return route O (the oracle) of jump_probabilities."""
    d, _, ls, g, rest = model(ints, a)
    psi = vecm(rest, d)
    p = [gk * mp.norm(lk * psi) ** 2 for lk, gk in zip(ls, g, strict=True)]
    return [mp.fsum(p), *p]


def s_jprob(_v: str, ints: list[int], a: Args) -> Vals:
    """Return route S (the independent mpmath route) of jump_probabilities."""
    d, _, ls, g, rest = model(ints, a)
    psi = vecm(rest, d)
    p = [gk * mp.re((adj(psi) * adj(lk) * lk * psi)[0, 0]) for lk, gk in zip(ls, g, strict=True)]
    return [mp.fsum(p), *p]


def o_apply(_v: str, ints: list[int], a: Args) -> Vals:
    """Return route O (the oracle) of apply_jump."""
    d, _, ls, _, rest = model(ints, a)
    v = ls[ints[4]] * vecm(rest, d)
    r = mp.norm(v)
    if r <= TINY:
        msg = "L psi is 0"
        raise NoValueError(msg)
    return flat(v / r)


def s_apply(_v: str, ints: list[int], a: Args) -> Vals:
    """Return route S (the independent mpmath route) of apply_jump."""
    d, _, ls, _, rest = model(ints, a)
    psi = vecm(rest, d)
    lk = ls[ints[4]]
    r = mp.sqrt(mp.re((adj(psi) * adj(lk) * lk * psi)[0, 0]))
    return flat(lk * psi * (1 / r))


# ---- propagate --------------------------------------------------------------------------------


def o_prop(_v: str, ints: list[int], a: Args) -> Vals:
    """Return route O (the oracle) of propagator."""
    d, h, ls, g, rest = model(ints, a)
    return flat(expm(liou_o(d, h, ls, g) * mp.mpf(rest[0]), "taylor"))


def s_prop(_v: str, ints: list[int], a: Args) -> Vals:
    """Return route S (the independent mpmath route) of propagator."""
    d, h, ls, g, rest = model(ints, a)
    return flat(expm(liou_s(d, h, ls, g) * mp.mpf(rest[0]), "pade"))


def o_exact(_v: str, ints: list[int], a: Args) -> Vals:
    """Return route O (the oracle) of evolve_exact."""
    return exact_evolve(ints, a, "taylor")


def s_exact(_v: str, ints: list[int], a: Args) -> Vals:
    """Return route S (the independent mpmath route) of evolve_exact."""
    return exact_evolve(ints, a, "pade")


# ---- trajectory -------------------------------------------------------------------------------


def o_nojump(_v: str, ints: list[int], a: Args) -> Vals:
    """Return route O (the oracle) of no_jump_evolve."""
    d, h, ls, g, rest = model(ints, a)
    psi, t = vecm(rest, d), mp.mpf(rest[2 * d])
    phi = expm(heff(h, ls, g) * mp.mpc(0, -t), "taylor") * psi
    return [mp.norm(phi) ** 2, *flat(phi)]


def s_nojump(_v: str, ints: list[int], a: Args) -> Vals:
    """Return route S (the independent mpmath route) of no_jump_evolve."""
    d, h, ls, g, rest = model(ints, a)
    psi, t = vecm(rest, d), mp.mpf(rest[2 * d])
    phi = expm(heff(h, ls, g) * mp.mpc(0, -t), "pade") * psi
    return [mp.re((adj(phi) * phi)[0, 0]), *flat(phi)]


class Margins:
    """The smallest relative distance of a trajectory decision from its edge."""

    smallest = mp.mpf(1)


def _take(us: list[mp.mpf]) -> mp.mpf:
    """Return the next uniform number; NoValue when they ran out."""
    if not us:
        msg = "uniforms ran out"
        raise NoValueError(msg)
    return us.pop(0)


def _wait(q: Callable[[mp.mpf], mp.mpf], r: mp.mpf, rem: mp.mpf, method: str) -> mp.mpf:
    """Return the waiting time s with q(s) = r in (0, rem): bisection (O) or Illinois (S)."""
    if method == "taylor":
        lo, hi = mp.mpf(0), rem
        for _ in range(BISECT):
            mid = (lo + hi) / 2
            if q(mid) > r:
                lo = mid
            else:
                hi = mid
        return hi
    return mp.findroot(lambda v: q(v) - r, (mp.mpf(0), rem), solver="illinois")


def _choose(p: list[mp.mpf], target: mp.mpf) -> int:
    """Return the first jump k with p_0 + ... + p_k > target; record the margins."""
    cum, k = mp.mpf(0), None
    for i, pk in enumerate(p):
        Margins.smallest = min(Margins.smallest, abs(cum + pk - target) / mp.fsum(p))
        cum += pk
        if k is None and cum > target:
            k = i
    return k


def trajectory(ints: list[int], a: Args, method: str) -> Vals:
    """Run the jump trajectory of the module trajectory with exact waiting times."""
    d, h, ls, g, rest = model(ints, a)
    psi0, t = vecm(rest, d), mp.mpf(rest[2 * d])
    us = [mp.mpf(u) for u in rest[2 * d + 1:]]
    gm = heff(h, ls, g) * mp.mpc(0, -1)
    if mp.norm(psi0) == 0:
        msg = "psi0 is 0"
        raise NoValueError(msg)
    x = psi0 / mp.norm(psi0)
    tau, jumps = mp.mpf(0), 0
    while True:
        start = x

        def q(s: mp.mpf, start: mp.matrix = start) -> mp.mpf:
            return mp.norm(expm(gm * s, method) * start) ** 2

        r = _take(us)
        rem = t - tau
        qe = q(rem)
        Margins.smallest = min(Margins.smallest, abs(qe - r))
        if qe > r:
            phi = expm(gm * rem, method) * x
            return [mp.mpf(jumps), *flat(phi / mp.norm(phi))]
        s = _wait(q, r, rem, method)
        phi = expm(gm * s, method) * x
        y = phi / mp.norm(phi)
        tau += s
        p = [gk * mp.norm(lk * y) ** 2 for lk, gk in zip(ls, g, strict=True)]
        k = _choose(p, _take(us) * mp.fsum(p))
        v = ls[k] * y
        x = v / mp.norm(v)
        jumps += 1


def o_traj(_v: str, ints: list[int], a: Args) -> Vals:
    """Return route O (the oracle) of jump_trajectory."""
    return trajectory(ints, a, "taylor")


def s_traj(_v: str, ints: list[int], a: Args) -> Vals:
    """Return route S (the independent mpmath route) of jump_trajectory."""
    return trajectory(ints, a, "pade")


# ---- route X: numpy and scipy in float64 ------------------------------------------------------


def nmat(a: Args, d: int) -> np.ndarray:
    """Return a d x d complex128 matrix of re;im pairs."""
    v = np.array(a[: 2 * d * d], dtype=np.float64)
    return (v[0::2] + 1j * v[1::2]).reshape(d, d)


def nherm(a: Args, d: int) -> np.ndarray:
    """Return the Hermitian matrix of the lower triangle (complex128)."""
    m = nmat(a, d)
    low = np.tril(m, -1)
    return low + low.conj().T + np.diag(m.diagonal().real)


def nflat(z: np.ndarray) -> list[float]:
    """Return re;im pairs of a complex array."""
    return [float(w) for v in np.asarray(z).reshape(-1) for w in (v.real, v.imag)]


def nmodel(ints: list[int], a: Args) -> tuple:
    """Split a model row in float64."""
    d, hn, jn, rn = ints[:4]
    h = nherm(a[: 2 * hn], d)
    off = 2 * hn
    ls = [nmat(a[off + 2 * d * d * k:], d) for k in range(jn // (d * d))]
    off += 2 * jn
    return d, h, ls, list(a[off: off + rn]), a[off + rn:]


def nliou(d: int, h: np.ndarray, ls: list[np.ndarray], g: list[float]) -> np.ndarray:
    """Return the Liouvillian in float64 (numpy kron)."""
    i = np.eye(d)
    s = -1j * (np.kron(h, i) - np.kron(i, h.T))
    for lk, gk in zip(ls, g, strict=True):
        n = lk.conj().T @ lk
        s = s + gk * (np.kron(lk, lk.conj()) - 0.5 * np.kron(n, i) - 0.5 * np.kron(i, n.T))
    return s


def nheff(h: np.ndarray, ls: list[np.ndarray], g: list[float]) -> np.ndarray:
    """Return H_eff in float64."""
    return h - 0.5j * sum((gk * (lk.conj().T @ lk) for lk, gk in zip(ls, g, strict=True)),
                          np.zeros_like(h))


def x_rhs(_v: str, ints: list[int], a: Args) -> list[float]:
    """Return route X (numpy and scipy, float64) of lindblad_rhs."""
    d, h, ls, g, rest = nmodel(ints, a)
    rho = nmat(rest, d)
    return nflat((nliou(d, h, ls, g) @ rho.reshape(-1)).reshape(d, d))


def x_liou(_v: str, ints: list[int], a: Args) -> list[float]:
    """Return route X (numpy and scipy, float64) of liouvillian."""
    d, h, ls, g, _ = nmodel(ints, a)
    return nflat(nliou(d, h, ls, g))


def x_heff(_v: str, ints: list[int], a: Args) -> list[float]:
    """Return route X (numpy and scipy, float64) of effective_hamiltonian."""
    _, h, ls, g, _ = nmodel(ints, a)
    return nflat(nheff(h, ls, g))


def x_destroy(_v: str, ints: list[int], _a: Args) -> list[float]:
    """Return route X (numpy and scipy, float64) of destroy."""
    return nflat(np.diag(np.sqrt(np.arange(1, ints[0])), 1).astype(complex))


def x_create(_v: str, ints: list[int], _a: Args) -> list[float]:
    """Return route X (numpy and scipy, float64) of create."""
    return nflat(np.diag(np.sqrt(np.arange(1, ints[0])), -1).astype(complex))


def x_number(_v: str, ints: list[int], _a: Args) -> list[float]:
    """Return route X (numpy and scipy, float64) of number_operator."""
    return nflat(np.diag(np.arange(ints[0])).astype(complex))


def x_thermal(_v: str, ints: list[int], a: Args) -> list[float]:
    """Return route X (numpy and scipy, float64) of thermal_state."""
    d, nbar = ints[0], a[0]
    w = np.array([(nbar / (1 + nbar)) ** n for n in range(d)])
    return nflat(np.diag(w / w.sum()).astype(complex))


def x_coherent(_v: str, ints: list[int], a: Args) -> list[float]:
    """Return route X (numpy and scipy, float64) of coherent_ket."""
    d, al = ints[0], complex(a[0], a[1])
    c = np.array([al**n / math.sqrt(math.factorial(n)) for n in range(d)])
    return nflat(c / np.linalg.norm(c))


def x_expect(_v: str, ints: list[int], a: Args) -> list[float]:
    """Return route X (numpy and scipy, float64) of expectation."""
    d = ints[0]
    return nflat(np.trace(nmat(a, d) @ nmat(a[2 * d * d:], d)))


def x_trace(_v: str, ints: list[int], a: Args) -> list[float]:
    """Return route X (numpy and scipy, float64) of trace_of."""
    return nflat(np.trace(nmat(a, ints[0])))


def x_hdefect(_v: str, ints: list[int], a: Args) -> list[float]:
    """Return route X (numpy and scipy, float64) of hermiticity_defect."""
    m = nmat(a, ints[0])
    return [float(np.max(np.abs(m - m.conj().T)))]


def x_purity(_v: str, ints: list[int], a: Args) -> list[float]:
    """Return route X (numpy and scipy, float64) of purity_of."""
    m = nmat(a, ints[0])
    return [float(np.trace(m @ m).real)]


def x_expm(_v: str, ints: list[int], a: Args) -> list[float]:
    """Return route X (numpy and scipy, float64) of complex_expm."""
    n = ints[0]
    return nflat(scipy.linalg.expm(nmat(a, n) * a[2 * n * n]))


def x_evolve(_v: str, ints: list[int], a: Args) -> list[float]:
    """Return route X (numpy and scipy, float64) of evolve_rk4 and evolve_adaptive."""
    d, h, ls, g, rest = nmodel(ints, a)
    p = scipy.linalg.expm(nliou(d, h, ls, g) * rest[2 * d * d])
    return nflat((p @ nmat(rest, d).reshape(-1)).reshape(d, d))


def x_steady(_v: str, ints: list[int], a: Args) -> list[float]:
    """Return route X (numpy and scipy, float64) of steady_state."""
    d, h, ls, g, _ = nmodel(ints, a)
    b = nliou(d, h, ls, g)
    b[0, :] = np.eye(d).reshape(-1)
    e0 = np.zeros(d * d, dtype=complex)
    e0[0] = 1
    return nflat(np.linalg.solve(b, e0).reshape(d, d))


def x_relax(_v: str, _i: list[int], a: Args) -> list[float]:
    """Return route X (numpy and scipy, float64) of qubit_relaxation."""
    g1, gphi, om = a[:3]
    h = np.diag([-om / 2, om / 2]).astype(complex)
    ls = [np.array([[0, 1], [0, 0]], dtype=complex), np.diag([-1.0, 1.0]).astype(complex)]
    p = scipy.linalg.expm(nliou(2, h, ls, [g1, gphi / 2]) * a[11])
    return nflat((p @ nherm(a[3:11], 2).reshape(-1)).reshape(2, 2))


def x_driven(_v: str, _i: list[int], a: Args) -> list[float]:
    """Return route X (numpy and scipy, float64) of driven_qubit_steady_state."""
    om, de, g1, gphi = a[:4]
    sc = max(abs(om), abs(de), g1, gphi)
    h = (np.diag([-de, de]) + om * np.array([[0, 1], [1, 0]])).astype(complex) / (2 * sc)
    ls = [np.array([[0, 1], [0, 0]], dtype=complex), np.diag([-1.0, 1.0]).astype(complex)]
    b = nliou(2, h, ls, [g1 / sc, gphi / (2 * sc)])
    b[0, :] = [1, 0, 0, 1]
    return nflat(np.linalg.solve(b, np.array([1, 0, 0, 0], dtype=complex)).reshape(2, 2))


def x_normalize(_v: str, ints: list[int], a: Args) -> list[float]:
    """Return route X (numpy and scipy, float64) of normalize_ket."""
    d = ints[0]
    psi = np.array(a[0: 2 * d: 2]) + 1j * np.array(a[1: 2 * d: 2])
    r = float(np.linalg.norm(psi))
    return [r, *nflat(psi / r)]


def x_jprob(_v: str, ints: list[int], a: Args) -> list[float]:
    """Return route X (numpy and scipy, float64) of jump_probabilities."""
    d, _, ls, g, rest = nmodel(ints, a)
    psi = np.array(rest[0: 2 * d: 2]) + 1j * np.array(rest[1: 2 * d: 2])
    p = [gk * float(np.linalg.norm(lk @ psi)) ** 2 for lk, gk in zip(ls, g, strict=True)]
    return [math.fsum(p), *p]


def x_apply(_v: str, ints: list[int], a: Args) -> list[float]:
    """Return route X (numpy and scipy, float64) of apply_jump."""
    d, _, ls, _, rest = nmodel(ints, a)
    psi = np.array(rest[0: 2 * d: 2]) + 1j * np.array(rest[1: 2 * d: 2])
    v = ls[ints[4]] @ psi
    return nflat(v / np.linalg.norm(v))


def x_prop(_v: str, ints: list[int], a: Args) -> list[float]:
    """Return route X (numpy and scipy, float64) of propagator."""
    d, h, ls, g, rest = nmodel(ints, a)
    return nflat(scipy.linalg.expm(nliou(d, h, ls, g) * rest[0]))


def x_nojump(_v: str, ints: list[int], a: Args) -> list[float]:
    """Return route X (numpy and scipy, float64) of no_jump_evolve."""
    d, h, ls, g, rest = nmodel(ints, a)
    psi = np.array(rest[0: 2 * d: 2]) + 1j * np.array(rest[1: 2 * d: 2])
    phi = scipy.linalg.expm(-1j * nheff(h, ls, g) * rest[2 * d]) @ psi
    return [float(np.linalg.norm(phi)) ** 2, *nflat(phi)]


def x_traj(_v: str, ints: list[int], a: Args) -> list[float] | None:
    """Return route X (numpy and scipy, float64) of jump_trajectory."""
    d, h, ls, g, rest = nmodel(ints, a)
    psi = np.array(rest[0: 2 * d: 2]) + 1j * np.array(rest[1: 2 * d: 2])
    t, us = rest[2 * d], list(rest[2 * d + 1:])
    gm = -1j * nheff(h, ls, g)
    x = psi / np.linalg.norm(psi)
    tau, jumps = 0.0, 0
    while us:
        r = us.pop(0)
        rem = t - tau

        def q(s: float, r: float = r, x: np.ndarray = x) -> float:
            return float(np.linalg.norm(scipy.linalg.expm(gm * s) @ x)) ** 2 - r

        if q(rem) > 0:
            phi = scipy.linalg.expm(gm * rem) @ x
            return [float(jumps), *nflat(phi / np.linalg.norm(phi))]
        s = scipy.optimize.brentq(q, 0.0, rem, xtol=1e-15, rtol=1e-15)
        phi = scipy.linalg.expm(gm * s) @ x
        y = phi / np.linalg.norm(phi)
        tau += s
        p = np.array([gk * np.linalg.norm(lk @ y) ** 2 for lk, gk in zip(ls, g, strict=True)])
        if not us:
            return None
        k = int(np.argmax(np.cumsum(p) > us.pop(0) * p.sum()))
        v = ls[k] @ y
        x = v / np.linalg.norm(v)
        jumps += 1
    return None


ROUTES: dict[str, tuple[Callable[..., Vals], Callable[..., Vals]]] = {
    "lindblad_rhs": (o_rhs, s_rhs),
    "liouvillian": (o_liou, s_liou),
    "effective_hamiltonian": (o_heff, s_heff),
    "destroy": (o_destroy, s_destroy),
    "create": (o_create, s_create),
    "number_operator": (o_number, s_number),
    "thermal_state": (o_thermal, s_thermal),
    "coherent_ket": (o_coherent, s_coherent),
    "expectation": (o_expect, s_expect),
    "trace_of": (o_trace, s_trace),
    "hermiticity_defect": (o_hdefect, s_hdefect),
    "purity_of": (o_purity, s_purity),
    "complex_expm": (o_expm, s_expm),
    "evolve_rk4": (o_rk4, s_rk4),
    "evolve_adaptive": (o_adaptive, s_adaptive),
    "steady_state": (o_steady, s_steady),
    "qubit_relaxation": (o_relax, s_relax),
    "driven_qubit_steady_state": (o_driven, s_driven),
    "normalize_ket": (o_normalize, s_normalize),
    "jump_probabilities": (o_jprob, s_jprob),
    "apply_jump": (o_apply, s_apply),
    "propagator": (o_prop, s_prop),
    "evolve_exact": (o_exact, s_exact),
    "no_jump_evolve": (o_nojump, s_nojump),
    "jump_trajectory": (o_traj, s_traj),
}

XROUTES: dict[str, Callable[..., list[float] | None]] = {
    "lindblad_rhs": x_rhs,
    "liouvillian": x_liou,
    "effective_hamiltonian": x_heff,
    "destroy": x_destroy,
    "create": x_create,
    "number_operator": x_number,
    "thermal_state": x_thermal,
    "coherent_ket": x_coherent,
    "expectation": x_expect,
    "trace_of": x_trace,
    "hermiticity_defect": x_hdefect,
    "purity_of": x_purity,
    "complex_expm": x_expm,
    "evolve_rk4": x_evolve,
    "evolve_adaptive": x_evolve,
    "steady_state": x_steady,
    "qubit_relaxation": x_relax,
    "driven_qubit_steady_state": x_driven,
    "normalize_ket": x_normalize,
    "jump_probabilities": x_jprob,
    "apply_jump": x_apply,
    "propagator": x_prop,
    "evolve_exact": x_evolve,
    "no_jump_evolve": x_nojump,
    "jump_trajectory": x_traj,
}
