#!/usr/bin/env python3
# Copyright 2026 Kevin J. Rice
"""Concurrent native calls preserve serial result bits and error identities."""

import struct
from concurrent.futures import ThreadPoolExecutor
from time import monotonic

import ricemath_lindblad as rm
from test_replay import FUNCTIONS, Row, arguments, read_rows, require

TIME_LIMIT = 20


def snapshot(row: Row) -> tuple:
    """Call with fresh buffers and retain result bits or the precise failure identity."""
    function, args, kwargs = arguments(row)
    if row.name == "complex_expm":
        # The exponential needs two matrices, not the helper's general workspace.
        kwargs["work"] = kwargs["work"][: 2 * len(kwargs["out"])]
    try:
        result = function(*args, **kwargs)
    except rm.LindbladError as error:
        return type(error), error.status, error.name
    values = [] if result is None else [result]
    values += (
        kwargs["values"] + kwargs["vectors"]
        if row.name == "hermitian_eigensystem"
        else kwargs.get("out", [])
    )
    return tuple(
        struct.pack(">d", part)
        for value in values
        for part in ((value.real, value.imag) if isinstance(value, complex) else (value,))
    )


def test_threads_equal_serial_bits() -> None:
    """Given eight workers, when every row runs four times, then serial bits match in 20 s."""
    start = monotonic()
    rows, count = read_rows()
    require(len(rows) == count and count > 0, "END count")
    require({row.name for row in rows} == set(FUNCTIONS), "every operation must be present")
    require({row.precision for row in rows} == {"f32", "f64"}, "both precisions")
    serial = [snapshot(row) for row in rows]
    # The C library has no state; each call owns its detail struct and buffers.
    # ctypes.CDLL releases the Python interpreter lock during the native call.
    with ThreadPoolExecutor(max_workers=8) as pool:
        concurrent = list(pool.map(snapshot, rows * 4))
    require(concurrent == serial * 4, "concurrent results differ from serial bits or errors")
    require(monotonic() - start < TIME_LIMIT, "thread replay exceeds 20 seconds")
