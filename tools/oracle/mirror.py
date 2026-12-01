"""A float32 and float64 mirror (numpy) of the stated methods of ricemath-lindblad.

The mirror follows the method of each function as the crate (or the stub module doc) states
it, in the same type: the sums of the generator, the Taylor scaling and squaring of the
matrix exponential, the RK4 and Dormand-Prince steps, the elimination of the steady state, the
bisection of the jump method. Its error against the oracle sets the tolerance factor k of each
fixture row. It is not code under test, and it is not a validation route.
"""

import math
from collections.abc import Callable

import numpy as np

DP_A = [
    [],
    [(1, 5)],
    [(3, 40), (9, 40)],
    [(44, 45), (-56, 15), (32, 9)],
    [(19372, 6561), (-25360, 2187), (64448, 6561), (-212, 729)],
    [(9017, 3168), (-355, 33), (46732, 5247), (49, 176), (-5103, 18656)],
]
DP_B = [(35, 384), (0, 1), (500, 1113), (125, 192), (-2187, 6784), (11, 84)]
DP_E = [(71, 57600), (0, 1), (-71, 16695), (71, 1920), (-17253, 339200), (22, 525), (-1, 40)]
MAX_ATTEMPTS = 100_000
MAX_JUMPS = 4096


class NoValueError(Exception):
    """The method gives Error::NoValue."""


class InvalidInputError(Exception):
    """The method gives Error::InvalidInput (the name is the message)."""


class Ty:
    """The float type of a mirror run: real and complex numpy types and the epsilon."""

    def __init__(self, name: str) -> None:
        """Set the types of f32 or f64."""
        self.rt = np.float32 if name == "f32" else np.float64
        self.ct = np.complex64 if name == "f32" else np.complex128
        self.eps = self.rt(np.finfo(np.float32 if name == "f32" else np.float64).eps)
        self.q = 8 if name == "f32" else 16

    def real(self, v: float) -> np.floating:
        """Return v in the real type."""
        return self.rt(v)

    def frac(self, pq: tuple[int, int]) -> np.floating:
        """Return the fraction p / q rounded from f64 to the real type (T::from_f64)."""
        return self.rt(pq[0] / pq[1])


def cmat(t: Ty, args: list[float], d: int) -> np.ndarray:
    """Return a d x d complex matrix from re;im pairs in row-major order."""
    a = np.array(args[: 2 * d * d], dtype=t.rt)
    return (a[0::2] + 1j * a[1::2]).astype(t.ct).reshape(d, d)


def cvec(t: Ty, args: list[float], n: int) -> np.ndarray:
    """Return a complex vector of n entries from re;im pairs."""
    a = np.array(args[: 2 * n], dtype=t.rt)
    return (a[0::2] + 1j * a[1::2]).astype(t.ct)


def flat(z: np.ndarray) -> list[float]:
    """Return re;im pairs of a complex array in row-major order."""
    return [float(w) for v in np.asarray(z).reshape(-1) for w in (v.real, v.imag)]


def lower(t: Ty, a: np.ndarray) -> np.ndarray:
    """Return the Hermitian matrix of the lower triangle and the real diagonal of a."""
    w = np.tril(a, -1)
    return (w + w.conj().T + np.diag(a.diagonal().real.astype(t.rt))).astype(t.ct)


def mm(t: Ty, a: np.ndarray, b: np.ndarray) -> np.ndarray:
    """Return the product in the complex type by plain scalar loops (no BLAS).

    The order is that of `product` in src/expm.rs: for each i and j (once for a vector b),
    acc = 0, then for k ascending acc = acc + a[i,k] * b[k,j] with every operation in the
    real type t.rt. The result has the shape of a @ b (1-D for a 1-D b).
    """
    vec = b.ndim == 1
    bb = b.reshape(b.shape[0], 1) if vec else b
    n, m = a.shape
    p = bb.shape[1]
    out = np.zeros((n, p), dtype=t.ct)
    for i in range(n):
        for j in range(p):
            acc_r, acc_i = t.rt(0), t.rt(0)
            for k in range(m):
                ar, ai = t.rt(a[i, k].real), t.rt(a[i, k].imag)
                br, bi = t.rt(bb[k, j].real), t.rt(bb[k, j].imag)
                pr = t.rt(t.rt(ar * br) - t.rt(ai * bi))
                pi = t.rt(t.rt(ar * bi) + t.rt(ai * br))
                acc_r = t.rt(acc_r + pr)
                acc_i = t.rt(acc_i + pi)
            out[i, j] = t.ct(complex(float(acc_r), float(acc_i)))
    return out.reshape(n) if vec else out


def model(t: Ty, ints: list[int], a: list[float]) -> tuple:
    """Split a model row: d, H (Hermitian view), the jumps, the rates and the rest."""
    d, hn, jn, rn = ints[:4]
    h = lower(t, cmat(t, a[: 2 * hn], d))
    off = 2 * hn
    ls = [cmat(t, a[off + 2 * d * d * k:], d) for k in range(jn // (d * d))]
    off += 2 * jn
    g = [t.real(v) for v in a[off: off + rn]]
    return d, h, ls, g, a[off + rn:]


def rhs(t: Ty, h: np.ndarray, ls: list[np.ndarray], g: list, rho: np.ndarray) -> np.ndarray:
    """Return L(rho) by the method of the generator module."""
    out = ((mm(t, h, rho) - mm(t, rho, h)) * t.ct(-1j)).astype(t.ct)
    for lk, gk in zip(ls, g, strict=True):
        p = mm(t, lk, rho)
        a = mm(t, p, lk.conj().T)
        n = mm(t, lk.conj().T, lk)
        b = (mm(t, n, rho) + mm(t, rho, n)).astype(t.ct)
        out = (out + ((a - b * t.real(0.5)) * gk).astype(t.ct)).astype(t.ct)
    return out


def liou(t: Ty, d: int, h: np.ndarray, ls: list[np.ndarray], g: list) -> np.ndarray:
    """Return the Liouvillian by the entries of the generator module."""
    i = np.eye(d, dtype=t.ct)
    s = ((np.kron(h, i) - np.kron(i, h.T)) * t.ct(-1j)).astype(t.ct)
    for lk, gk in zip(ls, g, strict=True):
        n = mm(t, lk.conj().T, lk)
        a = np.kron(lk, lk.conj()).astype(t.ct)
        b = (np.kron(n, i) + np.kron(i, n.T)).astype(t.ct)
        s = (s + ((a - b * t.real(0.5)) * gk).astype(t.ct)).astype(t.ct)
    return s


def heff(t: Ty, h: np.ndarray, ls: list[np.ndarray], g: list) -> np.ndarray:
    """Return H - (i/2) sum gamma L^dagger L."""
    acc = np.zeros_like(h)
    for lk, gk in zip(ls, g, strict=True):
        acc = (acc + mm(t, lk.conj().T, lk) * gk).astype(t.ct)
    return (h + (acc * t.real(0.5)) * t.ct(-1j)).astype(t.ct)


def expm(t: Ty, a: np.ndarray, tt: np.floating) -> np.ndarray:
    """Return exp(tt a) by the method of the expm module."""
    n = a.shape[0]
    b = (a * tt).astype(t.ct)
    with np.errstate(over="ignore", invalid="ignore"):
        v = np.max(np.sum(np.abs(b.real) + np.abs(b.imag), axis=0, dtype=t.rt))
    if not np.isfinite(v):
        msg = "norm overflows"
        raise NoValueError(msg)
    s = 0
    half = t.real(0.5)
    while v > half:
        v = v / t.real(2)
        s += 1
    b = (np.ldexp(b.real, -s).astype(t.rt) + 1j * np.ldexp(b.imag, -s).astype(t.rt)).astype(t.ct)
    eye = np.eye(n, dtype=t.ct)
    p = eye.copy()
    for k in range(t.q, 0, -1):
        w = mm(t, b, p)
        p = (eye + (w / t.real(k)).astype(t.ct)).astype(t.ct)
    for _ in range(s):
        p = mm(t, p, p)
    if not np.all(np.isfinite(p)):
        msg = "the exponential overflows"
        raise NoValueError(msg)
    return p


def norm_scaled(t: Ty, v: np.ndarray) -> tuple[np.ndarray, np.floating] | None:
    """Normalize by the scaled method (None for the zero vector); return (unit, norm)."""
    m = max((max(abs(t.real(z.real)), abs(t.real(z.imag))) for z in v), default=t.real(0))
    if m == 0:
        return None
    e = math.frexp(float(m))[1]
    u = (np.ldexp(v.real.astype(t.rt), -e).astype(t.rt)
         + 1j * np.ldexp(v.imag.astype(t.rt), -e).astype(t.rt)).astype(t.ct)
    r = t.rt(np.sqrt(t.rt(np.sum(u.real.astype(t.rt) ** 2 + u.imag.astype(t.rt) ** 2,
                                 dtype=t.rt))))
    return (u / r).astype(t.ct), t.rt(np.ldexp(r, e))


# ---- functions --------------------------------------------------------------------------------


def _rhs(t: Ty, ints: list[int], a: list[float], _v: str) -> list[float]:
    d, h, ls, g, rest = model(t, ints, a)
    return flat(rhs(t, h, ls, g, cmat(t, rest, d)))


def _liou(t: Ty, ints: list[int], a: list[float], _v: str) -> list[float]:
    d, h, ls, g, _ = model(t, ints, a)
    return flat(liou(t, d, h, ls, g))


def _heff(t: Ty, ints: list[int], a: list[float], _v: str) -> list[float]:
    _, h, ls, g, _ = model(t, ints, a)
    return flat(heff(t, h, ls, g))


def _destroy(t: Ty, ints: list[int], _a: list[float], _v: str) -> list[float]:
    d = ints[0]
    m = np.zeros((d, d), dtype=t.ct)
    for n in range(1, d):
        m[n - 1, n] = np.sqrt(t.real(n))
    return flat(m)


def _create(t: Ty, ints: list[int], _a: list[float], _v: str) -> list[float]:
    d = ints[0]
    m = np.zeros((d, d), dtype=t.ct)
    for n in range(1, d):
        m[n, n - 1] = np.sqrt(t.real(n))
    return flat(m)


def _number(t: Ty, ints: list[int], _a: list[float], _v: str) -> list[float]:
    return flat(np.diag(np.arange(ints[0], dtype=t.rt)).astype(t.ct))


def _thermal(t: Ty, ints: list[int], a: list[float], _v: str) -> list[float]:
    d, nbar = ints[0], t.real(a[0])
    q = t.rt(nbar / t.rt(t.real(1) + nbar))
    w = [t.real(1)]
    for _ in range(1, d):
        w.append(t.rt(w[-1] * q))
    s = t.real(0)
    for x in w:
        s = t.rt(s + x)
    return flat(np.diag([t.rt(x / s) for x in w]).astype(t.ct))


def _coherent(t: Ty, ints: list[int], a: list[float], _v: str) -> list[float]:
    d, al = ints[0], t.ct(complex(t.real(a[0]), t.real(a[1])))
    c = [t.ct(1)]
    for n in range(1, d):
        c.append(t.ct((c[-1] * al) / np.sqrt(t.real(n))))
    res = norm_scaled(t, np.array(c, dtype=t.ct))
    if res is None:
        msg = "zero"
        raise NoValueError(msg)
    return flat(res[0])


def _expect(t: Ty, ints: list[int], a: list[float], _v: str) -> list[float]:
    d = ints[0]
    op, rho = cmat(t, a, d), cmat(t, a[2 * d * d:], d)
    s = t.ct(0)
    for i in range(d):
        for j in range(d):
            s = t.ct(s + op[i, j] * rho[j, i])
    return flat(np.array([s]))


def _trace(t: Ty, ints: list[int], a: list[float], _v: str) -> list[float]:
    m = cmat(t, a, ints[0])
    s = t.ct(0)
    for i in range(ints[0]):
        s = t.ct(s + m[i, i])
    return flat(np.array([s]))


def _hdefect(t: Ty, ints: list[int], a: list[float], _v: str) -> list[float]:
    m = cmat(t, a, ints[0])
    diff = (m - m.conj().T).astype(t.ct)
    return [float(np.max(np.hypot(diff.real, diff.imag).astype(t.rt)))]


def _purity(t: Ty, ints: list[int], a: list[float], _v: str) -> list[float]:
    d = ints[0]
    m = cmat(t, a, d)
    s = t.ct(0)
    for i in range(d):
        for j in range(d):
            s = t.ct(s + m[i, j] * m[j, i])
    return [float(s.real)]


def _expm(t: Ty, ints: list[int], a: list[float], _v: str) -> list[float]:
    n = ints[0]
    return flat(expm(t, cmat(t, a, n), t.real(a[2 * n * n])))


def _rk4(t: Ty, ints: list[int], a: list[float], _v: str) -> list[float]:
    d, h, ls, g, rest = model(t, ints, a)
    y = cmat(t, rest, d)
    tt, steps = t.real(rest[2 * d * d]), ints[4]
    hh = t.rt(tt / t.real(steps))
    h2, h6 = t.rt(hh * t.real(0.5)), t.rt(hh / t.real(6))

    def f(x: np.ndarray) -> np.ndarray:
        return rhs(t, h, ls, g, x)

    for _ in range(steps):
        k = f(y)
        acc = k
        s = (y + k * h2).astype(t.ct)
        k = f(s)
        acc = (acc + (k + k)).astype(t.ct)
        s = (y + k * h2).astype(t.ct)
        k = f(s)
        acc = (acc + (k + k)).astype(t.ct)
        s = (y + k * hh).astype(t.ct)
        k = f(s)
        acc = (acc + k).astype(t.ct)
        y = (y + acc * h6).astype(t.ct)
    return flat(y)


def dp_step(t: Ty, f: Callable, y: np.ndarray, hh: np.floating) -> tuple:
    """Return y5 and the error estimate of one Dormand-Prince step."""
    ks = [f(y)]
    for row in DP_A[1:]:
        acc = np.zeros_like(y)
        for k, c in zip(ks, row, strict=True):
            acc = (acc + k * t.frac(c)).astype(t.ct)
        s = (y + acc * hh).astype(t.ct)
        ks.append(f(s))
    acc = np.zeros_like(y)
    for k, c in zip(ks, DP_B, strict=True):
        acc = (acc + k * t.frac(c)).astype(t.ct)
    y5 = (y + acc * hh).astype(t.ct)
    ks.append(f(y5))
    err = np.zeros_like(y)
    for k, c in zip(ks, DP_E, strict=True):
        err = (err + k * t.frac(c)).astype(t.ct)
    return y5, (err * hh).astype(t.ct)


def _adaptive(t: Ty, ints: list[int], a: list[float], _v: str) -> list[float]:
    d, h, ls, g, rest = model(t, ints, a)
    y = cmat(t, rest, d)
    tt, tol = t.real(rest[2 * d * d]), t.real(rest[2 * d * d + 1])
    if tt == 0:
        return flat(y)

    def f(x: np.ndarray) -> np.ndarray:
        return rhs(t, h, ls, g, x)

    hh, tau, attempts = t.rt(tt / t.real(64)), t.real(0), 0
    while tau < tt:
        if attempts == MAX_ATTEMPTS:
            msg = "step limit"
            raise NoValueError(msg)
        last = hh >= t.rt(tt - tau)
        if last:
            hh = t.rt(tt - tau)
        y5, err = dp_step(t, f, y, hh)
        sc = t.rt(tol * max(t.real(1), np.max(np.hypot(y.real, y.imag).astype(t.rt))))
        r = t.rt(np.max(np.hypot(err.real, err.imag).astype(t.rt)) / sc)
        if r <= 1:
            y = y5
            tau = tt if last else t.rt(tau + hh)
        if r == 0:
            fac = t.real(5)
        else:
            fac = min(t.real(5), max(t.real(0.2), t.rt(t.real(0.9) * np.power(r, t.real(-0.2)))))
        hh = t.rt(hh * fac)
        attempts += 1
    return flat(y)


def _steady(t: Ty, ints: list[int], a: list[float], _v: str) -> list[float]:
    d, h, ls, g, _ = model(t, ints, a)
    n = d * d
    m = liou(t, d, h, ls, g)
    m[0, :] = 0
    for k in range(d):
        m[0, k * d + k] = 1
    b = np.zeros(n, dtype=t.ct)
    b[0] = 1

    def n1(z: np.complexfloating) -> np.floating:
        return t.rt(abs(t.real(z.real)) + abs(t.real(z.imag)))

    amax = max(n1(z) for z in m.reshape(-1))
    tiny = t.rt(t.real(n) * t.eps * amax)
    for c in range(n):
        p = max(range(c, n), key=lambda r: (n1(m[r, c]), -r))
        if n1(m[p, c]) <= tiny:
            msg = "not unique"
            raise NoValueError(msg)
        m[[c, p]] = m[[p, c]]
        b[[c, p]] = b[[p, c]]
        for r in range(c + 1, n):
            f = t.ct(m[r, c] / m[c, c])
            m[r, c + 1:] = (m[r, c + 1:] - f * m[c, c + 1:]).astype(t.ct)
            b[r] = t.ct(b[r] - f * b[c])
    x = np.zeros(n, dtype=t.ct)
    for c in range(n - 1, -1, -1):
        s = b[c]
        for j in range(c + 1, n):
            s = t.ct(s - m[c, j] * x[j])
        x[c] = t.ct(s / m[c, c])
    return flat(x.reshape(d, d))


def _relax(t: Ty, _i: list[int], a: list[float], _v: str) -> list[float]:
    g1, gphi, om = (t.real(v) for v in a[:3])
    rho = lower(t, cmat(t, a[3:11], 2))
    tt = t.real(a[11])
    x = t.rt(g1 * tt)
    e1, m1 = t.rt(np.exp(-x)), t.rt(-np.expm1(-x))
    c = t.rt(np.exp(t.rt(-t.rt(t.rt(g1 / t.real(2)) + gphi) * tt)))
    phi = t.rt(om * tt)
    rot = t.ct(complex(np.cos(phi), -np.sin(phi)))
    out = np.zeros((2, 2), dtype=t.ct)
    out[0, 0] = t.rt(t.real(rho[0, 0].real) + t.rt(t.real(rho[1, 1].real) * m1))
    out[1, 1] = t.rt(t.real(rho[1, 1].real) * e1)
    out[1, 0] = t.ct(t.ct(rho[1, 0] * rot) * c)
    out[0, 1] = np.conj(out[1, 0])
    return flat(out)


def _driven(t: Ty, _i: list[int], a: list[float], _v: str) -> list[float]:
    om, de, g1, gp = (t.real(v) for v in a[:4])
    m = max(abs(om), abs(de), g1, gp)
    e = math.frexp(float(m))[1]
    om, de, g1, gp = (t.rt(np.ldexp(v, -e)) for v in (om, de, g1, gp))
    g2 = t.rt(t.rt(g1 / t.real(2)) + gp)
    q = t.rt(t.rt(g2 * g2) + t.rt(de * de))
    w = t.rt(t.rt(om * om) * g2)
    den = t.rt(t.rt(t.rt(g1 * q) + w) * t.real(2))
    out = np.zeros((2, 2), dtype=t.ct)
    out[1, 1] = t.rt(w / den)
    out[0, 0] = t.rt(t.rt(t.rt(t.rt(g1 * q) * t.real(2)) + w) / den)
    wg = t.rt(om * g1)
    out[1, 0] = t.ct(complex(-t.rt(t.rt(wg * de) / den), -t.rt(t.rt(wg * g2) / den)))
    out[0, 1] = np.conj(out[1, 0])
    return flat(out)


def _normalize(t: Ty, ints: list[int], a: list[float], _v: str) -> list[float]:
    res = norm_scaled(t, cvec(t, a, ints[0]))
    if res is None:
        msg = "zero"
        raise NoValueError(msg)
    return [float(res[1]), *flat(res[0])]


def _jprob(t: Ty, ints: list[int], a: list[float], _v: str) -> list[float]:
    d, _, ls, g, rest = model(t, ints, a)
    psi = cvec(t, rest, d)
    p = []
    for lk, gk in zip(ls, g, strict=True):
        v = mm(t, lk, psi)
        p.append(t.rt(t.rt(np.sum(v.real.astype(t.rt) ** 2 + v.imag.astype(t.rt) ** 2,
                                  dtype=t.rt)) * gk))
    total = t.real(0)
    for x in p:
        total = t.rt(total + x)
    return [float(total), *[float(x) for x in p]]


def _apply(t: Ty, ints: list[int], a: list[float], _v: str) -> list[float]:
    d, _, ls, _, rest = model(t, ints, a)
    res = norm_scaled(t, mm(t, ls[ints[4]], cvec(t, rest, d)))
    if res is None:
        msg = "zero"
        raise NoValueError(msg)
    return flat(res[0])


def _prop(t: Ty, ints: list[int], a: list[float], _v: str) -> list[float]:
    d, h, ls, g, rest = model(t, ints, a)
    return flat(expm(t, liou(t, d, h, ls, g), t.real(rest[0])))


def _exact(t: Ty, ints: list[int], a: list[float], _v: str) -> list[float]:
    d, h, ls, g, rest = model(t, ints, a)
    p = expm(t, liou(t, d, h, ls, g), t.real(rest[2 * d * d]))
    return flat(mm(t, p, cmat(t, rest, d).reshape(-1)).reshape(d, d))


def sq(t: Ty, v: np.ndarray) -> np.floating:
    """Return sum |v_i|^2 in the real type."""
    return t.rt(np.sum(v.real.astype(t.rt) ** 2 + v.imag.astype(t.rt) ** 2, dtype=t.rt))


def _nojump(t: Ty, ints: list[int], a: list[float], _v: str) -> list[float]:
    d, h, ls, g, rest = model(t, ints, a)
    gm = (heff(t, h, ls, g) * t.ct(-1j)).astype(t.ct)
    phi = mm(t, expm(t, gm, t.real(rest[2 * d])), cvec(t, rest, d))
    return [float(sq(t, phi)), *flat(phi)]


def _take(us: list) -> np.floating:
    """Return the next uniform number; NoValue when they ran out."""
    if not us:
        msg = "uniforms ran out"
        raise NoValueError(msg)
    return us.pop(0)


def _unit(t: Ty, v: np.ndarray) -> np.ndarray:
    """Return v / |v| by normalize_into; NoValue for a zero vector."""
    res = norm_scaled(t, v)
    if res is None:
        raise NoValueError
    return res[0]


def _bisect(t: Ty, phi: Callable[[np.floating], np.ndarray], r: np.floating,
            rem: np.floating) -> np.floating:
    """Return the waiting time by the stated bisection (200 steps, width 4 eps rem)."""
    lo, hi = t.real(0), rem
    for _ in range(200):
        if not t.rt(hi - lo) > t.rt(t.rt(t.real(4) * t.eps) * rem):
            break
        mid = t.rt(lo + t.rt(t.rt(hi - lo) / t.real(2)))
        if sq(t, phi(mid)) > r:
            lo = mid
        else:
            hi = mid
    return hi


def _choose(t: Ty, p: list, u: np.floating) -> int:
    """Return the first k with p_0 + ... + p_k > u sum p (the last positive one at the end)."""
    total = t.real(0)
    for v in p:
        total = t.rt(total + v)
    target = t.rt(u * total)
    cum = t.real(0)
    for i, v in enumerate(p):
        cum = t.rt(cum + v)
        if cum > target:
            return i
    return max(i for i, v in enumerate(p) if v > 0)


def _traj(t: Ty, ints: list[int], a: list[float], _v: str) -> list[float]:
    d, h, ls, g, rest = model(t, ints, a)
    gm = (heff(t, h, ls, g) * t.ct(-1j)).astype(t.ct)
    tt = t.real(rest[2 * d])
    us = [t.real(u) for u in rest[2 * d + 1:]]
    res = norm_scaled(t, cvec(t, rest, d))
    if res is None:
        msg = "psi0 is 0"
        raise NoValueError(msg)
    x, tau, jumps = res[0], t.real(0), 0
    while True:
        start = x

        def phi(s: np.floating, start: np.ndarray = start) -> np.ndarray:
            return mm(t, expm(t, gm, s), start)

        r = _take(us)
        rem = t.rt(tt - tau)
        end = phi(rem)
        if sq(t, end) > r:
            return [float(jumps), *flat(_unit(t, end))]
        hi = _bisect(t, phi, r, rem)
        y = _unit(t, phi(hi))
        tau = t.rt(tau + hi)
        p = [t.rt(sq(t, mm(t, lk, y)) * gk) for lk, gk in zip(ls, g, strict=True)]
        k = _choose(t, p, _take(us))
        x = _unit(t, mm(t, ls[k], y))
        jumps += 1
        if jumps == MAX_JUMPS:
            raise NoValueError


MIRRORS = {
    "lindblad_rhs": _rhs,
    "liouvillian": _liou,
    "effective_hamiltonian": _heff,
    "destroy": _destroy,
    "create": _create,
    "number_operator": _number,
    "thermal_state": _thermal,
    "coherent_ket": _coherent,
    "expectation": _expect,
    "trace_of": _trace,
    "hermiticity_defect": _hdefect,
    "purity_of": _purity,
    "complex_expm": _expm,
    "evolve_rk4": _rk4,
    "evolve_adaptive": _adaptive,
    "steady_state": _steady,
    "qubit_relaxation": _relax,
    "driven_qubit_steady_state": _driven,
    "normalize_ket": _normalize,
    "jump_probabilities": _jprob,
    "apply_jump": _apply,
    "propagator": _prop,
    "evolve_exact": _exact,
    "no_jump_evolve": _nojump,
    "jump_trajectory": _traj,
}


def run(name: str, variant: str, ints: list[int], args: list[float], ty: str) -> list[float]:
    """Return the mirror result of one fixture row in the type ty ("f32" or "f64")."""
    t = Ty(ty)
    with np.errstate(divide="ignore", invalid="ignore", over="ignore", under="ignore"):
        return MIRRORS[name](t, ints, args, variant)
