"""Generate spin-j O/X references and typed rounding bounds from definitions."""

from __future__ import annotations

import argparse
import math
import pathlib
import platform
import runpy
from types import SimpleNamespace

ROOT = pathlib.Path(__file__).resolve().parents[2]
F = SimpleNamespace(**runpy.run_path(str(ROOT / "tools/oracle/formulas.py")))
mp, np = F.mp, F.np
NAMES = ("spin_z", "spin_raise", "spin_lower", "spin_x", "spin_y")


if __name__ == "__main__":
    mp.mp.dps = 60
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    # Precompute the independent O/X definitions and typed mirrors for reuse by each row.
    matrices = {}
    for d in (1, 2, 3, 6, 16):
        j = mp.mpf(d-1)/2
        z, p = mp.matrix(d), mp.matrix(d)
        for k in range(d):
            z[k, k] = k-j
        for k in range(d-1):
            p[k+1, k] = mp.sqrt((k+1)*(d-1-k))
        matrices[d, None] = [z, p, p.T, (p+p.T)/2, (p-p.T)/(2j)]
        for dtype in (np.float64, np.float32):
            j = dtype(d-1)*dtype(0.5)
            z = np.diag(np.arange(d, dtype=dtype)-j).astype(complex)
            p = np.zeros((d, d), dtype=complex)
            for k in range(d-1):
                m = dtype(k)-j
                radicand = (
                    j*(j+dtype(1))-m*(m+dtype(1))
                    if dtype is np.float64 else dtype((k+1)*(d-1-k))
                )
                p[k+1, k] = np.sqrt(radicand)
            matrices[d, dtype] = [z, p, p.T, (p+p.T)*0.5, (p-p.T)/2j]
    for dtype, suffix in ((np.float64, ""), (np.float32, "_f32")):
        lines = [(f"# generator: tools/oracle/gen_spin.py 1; python {platform.python_version()};"
                  f" mpmath {mp.__version__}; numpy {np.__version__};"
                  f" scipy {F.scipy.__version__}; date {date}; precision 60 digits"),
                 "# O: mpmath sqrt((k+1)(d-1-k)); X: numpy float64 sqrt(j(j+1)-m(m+1)).",
                 "# ints: d;out length; ascending m=k-(d-1)/2; output row-major re;im pairs.",
                 "# max |y-o| <= k eps scale; scale=max(1,max |o|); eps of file type.",
                 "# k: power of two >= max(32,8*typed mirror error/(eps*scale)).",
                 "# X: |y-x| <= k eps scale + |x-o|; errors name first invalid argument.",
                 "function\tvariant\tcase\tints\targs\terror\to\tscale\tk\tx"]
        for index, name in enumerate(NAMES):
            for d, size, bad in [(d, d*d+1, "") for d in (1, 2, 3, 6, 16)] + [
                    (0, 0, "d"), (17, 0, "d"), (2, 3, "out")]:
                values = ["-"]*4
                if not bad:
                    o = F.flat(matrices[d, None][index])
                    x = F.flat(mp.matrix(matrices[d, np.float64][index].tolist()))
                    y = F.flat(mp.matrix(matrices[d, dtype][index].tolist()))
                    scale = max(mp.mpf(1), *(abs(v) for v in o))
                    error = max(abs(a-b) for a, b in zip(y, o, strict=True))
                    units = error/(float(np.finfo(dtype).eps)*scale)
                    k = 2**math.ceil(math.log2(max(32, 8*float(units))))
                    assert max(abs(a-b) for a, b in zip(x, o, strict=True)) <= mp.mpf("1e-6")*scale
                    values = [";".join(mp.nstr(v, 60) for v in o), str(float(scale)), str(k),
                              ";".join(str(float(v)) for v in x)]
                lines.append("\t".join([name, "-", bad or f"d{d}", f"{d};{size}", "-",
                                        f"InvalidInput:{bad}" if bad else "-", *values]))
        path = ROOT / "tests/data" / f"spin{suffix}.tsv"
        path.write_text("\n".join(lines)+"\n", encoding="utf-8")

