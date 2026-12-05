#!/usr/bin/env python3
# Copyright 2026 Kevin J. Rice
"""Print the same calculations and formats as the C99 example."""

import sys

import ricemath_lindblad as rm

ladder = [0j] * 9
rm.destroy_f32(3, ladder)
sys.stdout.write(f"destroy_f32: a[1,2] = {ladder[5].real:.6g}\n")
rho = [0.75 + 0j, 0j, 0j, 0.25 + 0j]
sys.stdout.write(f"purity: {rm.purity_of(2, rho):.15g}\n")
ket = [0j] * 2
norm = rm.normalize_ket(2, [3 + 0j, 4 + 0j], ket)
sys.stdout.write(f"normalize: norm = {norm:.15g}, ket = ({ket[0].real:.15g}, {ket[1].real:.15g})\n")
exponential = [0j]
rm.complex_expm(1, [-1 + 0j], 1.0, exponential, [0j] * 2)
sys.stdout.write(f"expm: {exponential[0].real:.15g}\n")
relaxed = [0j] * 4
rm.qubit_relaxation(1.0, 0.0, 0.0, rho, 1.0, relaxed)
sys.stdout.write(f"relaxation: excited = {relaxed[3].real:.15g}\n")
try:
    rm.destroy(0, relaxed)
except rm.InvalidInputError as error:
    sys.stdout.write(
        f"error: code = {error.status}, kind = {int(error.kind)} ({error.kind_name}), "
        f"position = {error.position}, field = {error.name}, reason = {error.reason}\n",
    )
