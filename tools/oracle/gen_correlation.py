"""Generate correlation fixtures from independent O/S/X routes and a float mirror."""

import argparse
import importlib.util
import math
import pathlib
import platform

import mpmath as mp
import numpy as np
import scipy
import scipy.linalg

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parent.parent


def load(name: str):
    """Load an existing oracle helper without changing it."""
    spec = importlib.util.spec_from_file_location(name, HERE / f"{name}.py")
    if spec is None or spec.loader is None:
        msg = "missing oracle helper"
        raise RuntimeError(msg)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


F = load("formulas")
M = load("mirror")
mp.mp.dps = 60


def pairs(a):
    """Encode an array as f32 real/imaginary pairs."""
    return [float(np.float32(w)) for z in np.asarray(a).flat for w in (z.real, z.imag)]


def models():
    """Build decay, driven steady state, oscillator and generic models."""
    sm = np.array([[0, 1], [0, 0]], dtype=complex)
    rng = np.random.default_rng(20261201)
    for d in (2, 2, 4, 3):
        b = np.diag(np.sqrt(np.arange(1, d)), 1).astype(complex)
        h = np.diag(np.arange(d) * 0.5).astype(complex)
        if d != 2:
            h += (b + b.T.conj()) * 0.25
        if d == 3:
            b += (rng.random((d, d)) + 1j * rng.random((d, d))) * 0.125
        yield h, b, np.eye(d, dtype=complex) / d
        if d == 2:
            h = (sm + sm.T.conj()) * 0.25
            hm, bm = F.mat(pairs(h), d), F.mat(pairs(b), d)
            ss = F.steady_of(d, hm, [bm], [mp.mpf(1)])
            rho = np.array(ss.tolist(), dtype=complex)
            yield h, b, rho
            break
    for d in (4, 3):
        b = np.diag(np.sqrt(np.arange(1, d)), 1).astype(complex)
        h = np.diag(np.arange(d) * 0.5) + (b + b.T.conj()) * 0.25
        if d == 3:
            b += (rng.random((d, d)) + 1j * rng.random((d, d))) * 0.125
        yield h, b, np.eye(d, dtype=complex) / d


def values(ints, args, function, ty):
    """Compute oracle, independent checks, scale and mirror-derived k."""
    d, h, ls, g, rest = F.model(ints, args)
    n = d * d
    a, b, rho = (F.mat(rest[start:], d) for start in (0, 2*n, 4*n))
    count = ints[4] if function == "correlation_series" else 1
    time = rest[6*n]
    x0 = F.vec(b * rho)
    scale = float(max(1, F.fro(a) * F.fro(b) * F.fro(rho)))
    routes = []
    for s, method in ((F.liou_o(d, h, ls, g), "taylor"),
                      (F.liou_s(d, h, ls, g), "pade")):
        route = []
        for k in range(count):
            delay = time * k if function == "correlation_series" else time
            y = F.unvec(mp.expm(s * delay, method=method) * x0, d)
            route += F.cflat(sum((a * y)[i, i] for i in range(d)))
        routes.append(route)
    assert max(abs(o-s) for o, s in zip(*routes, strict=True)) < mp.mpf("1e-35") * scale
    o = [float(v) for v in routes[0]]
    nh, nb, nr = (np.array(v.tolist(), dtype=complex) for v in (h, b, rho))
    na = np.array(a.tolist(), dtype=complex)
    ns = F.nliou(d, nh, [np.array(v.tolist(), dtype=complex) for v in ls], list(map(float, g)))
    x = []
    for k in range(count):
        delay = time * k if function == "correlation_series" else time
        y = (scipy.linalg.expm(ns * delay) @ (nb @ nr).reshape(n)).reshape(d, d)
        v = np.trace(na @ y)
        x += [float(v.real), float(v.imag)]
    assert max(abs(v-w) for v, w in zip(o, x, strict=True)) <= 1e-6 * scale
    t = M.Ty(ty)
    _, mh, ml, mg, _ = M.model(t, ints, args)
    ma, mb, mr = (M.cmat(t, rest[start:], d) for start in (0, 2*n, 4*n))
    p = M.expm(t, M.liou(t, d, mh, ml, mg), t.real(time))
    state = M.mm(t, mb, mr).reshape(n)
    if function == "two_time_correlation":
        state = M.mm(t, p, state)
    mirror = []
    for _ in range(count):
        acc = t.ct(0)
        for i in range(d):
            for j in range(d):
                acc = t.ct(acc + t.ct(ma[i, j] * state[j*d+i]))
        mirror += [float(acc.real), float(acc.imag)]
        state = M.mm(t, p, state)
    units = max(abs(v-w) for v, w in zip(o, mirror, strict=True)) / (float(t.eps) * scale)
    k = 2 ** max(5, math.ceil(math.log2(max(1, 8 * units))))
    return [encode(o), repr(scale), str(k), encode(x)]


def encode(items):
    """Serialize numbers separated by semicolons."""
    return ";".join(map(str, items))


def main():
    """Write both precision files; never invoke the crate under test."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    rows = []
    for case, (h, b, rho) in enumerate(models()):
        d = len(h)
        n = d*d
        args = pairs(h) + pairs(b) + [1.0] + pairs(b.T.conj()) + pairs(b) + pairs(rho)
        for delay in (0.0, 0.5, 4.0, 64.0):
            rows.append(("two_time_correlation", str(case), [d,n,n,1,1,4*n*n+2*n], args+[delay], "-"))
        rows.append(("correlation_series", str(case), [d,n,n,1,8,4*n*n+2*n], args+[0.5], "-"))
    fn, _, base_i, base_a, _ = rows[0]
    for name, index, value in (("a", 17, math.nan), ("b", 25, math.inf),
                               ("rho", 33, math.nan), ("tau", 41, -1.0),
                               ("tau", 41, math.nan), ("dtau", 41, -1.0),
                               ("out", -1, 0), ("work", -1, 0)):
        i, a = list(base_i), list(base_a)
        function = "correlation_series" if name in {"dtau", "out"} else fn
        if index >= 0:
            a[index] = value
        else:
            i[4 if name == "out" else 5] = 0
        rows.append((function, name, i, a, f"InvalidInput:{name}"))
    dest = ROOT / "tests" / "data"
    dest.mkdir(exist_ok=True)
    for ty, suffix in (("f64", ""), ("f32", "_f32")):
        lines = [f"# generator: tools/oracle/gen_correlation.py 1.0; python {platform.python_version()};"
                 f" mpmath {mp.__version__}; numpy {np.__version__}; scipy {scipy.__version__}; date {date}",
                 "# O: Taylor; S: Pade; 60 digits; X: scipy float64; inputs rounded to f32.",
                 "# ints: d;hn;jn;rn;count;work_len; args: model;a;b;rho;delay (complex re/im pairs).",
                 "# max component error <= k eps scale; eps: 2^-52 (f64), 2^-23 (f32).",
                 "# scale=max(1,|A|_F |B|_F |rho|_F); k=power of two >= max(32,8*mirror error/(eps*scale)).",
                 "# X check: error <= k eps scale + max|x-o|. Errors: InvalidInput:<argument>.",
                 "function\tvariant\tcase\tints\targs\terror\to\tscale\tk\tx"]
        for function, case, ints, args, error in rows:
            tail = values(ints, args, function, ty) if error == "-" else ["-"] * 4
            lines.append("\t".join([function, "-", case, encode(ints), encode(args), error, *tail]))
        (dest / f"correlation{suffix}.tsv").write_text("\n".join(lines)+"\n", encoding="utf-8")


if __name__ == "__main__":
    main()
