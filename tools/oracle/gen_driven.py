"""Generate periodic-drive RK4 values from independent O/X routes and a float mirror."""

import argparse
import importlib.util
import math
import pathlib
import platform
import types

import mpmath as mp
import numpy as np
import scipy

HERE = pathlib.Path(__file__).resolve().parent


def load(name: str) -> types.ModuleType:
    """Load the existing oracle helpers without changing them."""
    spec = importlib.util.spec_from_file_location(name, HERE / f"{name}.py")
    if spec is None or spec.loader is None:
        msg = f"cannot load {name}"
        raise SystemExit(msg)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


F, M = load("formulas"), load("mirror")


def cases() -> list[tuple]:
    """Build eight value and eight invalid-input cases, with exactly f32 inputs."""
    rows = []
    for name, d, omega, time, steps in [
        ("resonant", 2, 1, 4, 64), ("detuned", 2, 1.5, 8, 256),
        ("long", 2, 1, 16, 1024), ("three", 3, 0.75, 2, 128),
        ("zero_drive", 2, 1, 4, 64), ("static", 2, 0, 4, 128),
        ("backward", 3, -0.75, -0.5, 64), ("zero_time", 2, 1, 0, 64),
    ]:
        h = np.diag([-0.5, 0.5] if d == 2 else [-0.5, 0.25, 0.75])
        drive = np.zeros((d, d), dtype=complex)
        drive[0, 1], drive[1, 0] = 0.25 - 0.125j, 0.25 + 0.125j
        if d == 2:
            drive[0, 1] = drive[1, 0] = 0.25
        else:
            drive[1, 2], drive[2, 1] = 0.125j, -0.125j
        if name == "zero_drive":
            drive *= 0
        jump = np.zeros((d, d)); jump[0, 1] = 1
        rho = np.full((d, d), 0.125, dtype=complex)
        np.fill_diagonal(rho, [0.5, 0.5] if d == 2 else [0.5, 0.25, 0.25])
        a = [*M.flat(h), *M.flat(jump), 0.125, *M.flat(drive), omega,
             *M.flat(rho), time]
        rows.append((name, [d, d*d, d*d, 1, steps, d*d, d*d, d*d, 5*d*d], a, "-"))
    for name in ["h1_short", "h1_hermitian", "omega", "rho0", "t", "steps", "out", "work"]:
        _, ints, args, _ = rows[0]
        i, a = ints.copy(), args.copy()
        offset = 2 * (i[1] + i[2]) + i[3]
        if name == "h1_short":
            i[5] -= 1
            del a[offset + 6:offset + 8]
        elif name == "h1_hermitian":
            a[offset + 2] = 1
        elif name in {"omega", "t"}:
            a[offset + 8 if name == "omega" else -1] = float("nan")
        elif name == "rho0":
            i[6] -= 1
            del a[-3:-1]
        else:
            i[{"steps": 4, "out": 7, "work": 8}[name]] = 0
        rows.append((name, i, a, "InvalidInput:" + name.split("_")[0]))
    return rows


def calculate(i: list[int], a: list[float], ty: str) -> tuple:
    """Compute O at 60 digits, X by a Kronecker generator, and the typed mirror."""
    d, h, ls, g, rest = F.nmodel(i, a)
    drive, omega = F.nmat(rest, d), rest[2*d*d]
    rho, time = F.nmat(rest[2*d*d+1:], d), rest[-1]
    hh, steps = mp.mpf(time) / i[4], i[4]
    mh, ml, mg = mp.matrix(h.tolist()), [mp.matrix(v.tolist()) for v in ls], list(map(mp.mpf, g))
    md = mp.matrix(drive.tolist())
    yo, yx = mp.matrix(rho.tolist()), rho.reshape(-1).copy()
    base = F.nliou(d, h, ls, g)
    delta = -1j * (np.kron(drive, np.eye(d)) - np.kron(np.eye(d), drive.T))
    t = M.Ty(ty)
    th, td, yr = h.astype(t.ct), drive.astype(t.ct), rho.astype(t.ct)
    tls, tg = [v.astype(t.ct) for v in ls], [t.real(v) for v in g]
    rh = t.real(t.real(time) / t.real(steps))

    def oracle(s: mp.mpf, y: mp.matrix) -> mp.matrix:
        return F.rhs_o(mh, ml, mg, y) - mp.j * mp.cos(mp.mpf(omega)*s) * (md*y-y*md)

    def mirror(s: np.floating, y: np.ndarray) -> np.ndarray:
        drive_rhs = (M.mm(t, td, y) - M.mm(t, y, td)) * t.ct(-1j)
        return M.rhs(t, th, tls, tg, y) + drive_rhs * t.real(np.cos(t.real(omega)*s))

    for n in range(steps):
        # Each route has its own state, arithmetic, derivative and exact step-index time.
        for route in ("o", "x", "mirror"):
            step = hh if route == "o" else float(hh) if route == "x" else rh
            state = yo if route == "o" else yx if route == "x" else yr
            now = n*step if route != "mirror" else t.real(n)*step
            half, sixth = step/2, step/6
            if route == "mirror":
                half, sixth = t.real(step*t.real(0.5)), t.real(step/t.real(6))
            def rhs(s: object, y: object, route: str = route) -> object:
                if route == "o":
                    return oracle(s, y)
                if route == "x":
                    return (base + math.cos(omega*s)*delta) @ y
                return mirror(s, y)
            k1 = rhs(now, state)
            k2 = rhs(now+half, state+k1*half)
            k3 = rhs(now+half, state+k2*half)
            k4 = rhs(now+step, state+k3*step)
            value = state + (((k1+(k2+k2))+(k3+k3))+k4)*sixth
            if route == "o":
                yo = value
            elif route == "x":
                yx = value
            else:
                yr = value
    return [float(v) for v in F.flat(yo)], M.flat(yx), M.flat(yr), float(np.linalg.norm(rho))


def main() -> None:
    """Write both files; derive k solely from the independent float mirror (C8)."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    mp.mp.dps = 60
    dest = HERE.parents[1] / "tests" / "data"
    dest.mkdir(exist_ok=True)
    for ty in ("f64", "f32"):
        lines = [f"# gen_driven.py 1.0; date {date}; Python {platform.python_version()}; "
                 f"mpmath {mp.__version__}; numpy {np.__version__}; scipy {scipy.__version__}; 60 digits",
                 "# O: discrete RK4; X: row-major Kronecker RK4; bound k*eps*scale.",
                 "# scale=max(1,max|o_i|,||rho0||F); k=power of two >=max(32,8*mirror error/(eps*scale)).",
                 "function\tvariant\tcase\tints\targs\terror\to\tscale\tk\tx"]
        for name, i, a, error in cases():
            o, x, scale, k = [], [], 1.0, 32
            if error == "-":
                o, x, mirror, norm = calculate(i, a, ty)
                scale = max(1.0, norm, *map(abs, o))
                err = max(abs(v-w) for v, w in zip(o, mirror, strict=True))
                while k * float(M.Ty(ty).eps) * scale < 8*err:
                    k *= 2
                if max(abs(v-w) for v, w in zip(o, x, strict=True)) > 1e-6*scale:
                    msg = f"O/X disagreement: {name}"
                    raise SystemExit(msg)
            def field(values: list) -> str:
                return ";".join(map(str, values)) or "-"
            lines.append("\t".join(["evolve_rk4_driven", "-", name, field(i), field(a),
                                    error, field(o), str(scale), str(k), field(x)]))
        suffix = "_f32" if ty == "f32" else ""
        (dest / f"driven{suffix}.tsv").write_text("\n".join(lines)+"\n", encoding="utf-8")


if __name__ == "__main__":
    main()
