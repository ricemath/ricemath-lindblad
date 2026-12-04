# Copyright 2026 Kevin J. Rice
"""Independent per-call exceptions decoded from caller-owned C details."""

from enum import IntEnum

from ._native import LIB, Detail

Kind = IntEnum("Kind", "OK INVALID_INPUT NO_VALUE NULL_POINTER PANIC UNKNOWN_ERROR", start=0)


class LindbladError(Exception):
    """A C failure, including only numeric fields marked present in detail."""

    def __init__(self, status: int, detail: Detail) -> None:
        self.status, self.kind = status, Kind(status & 255)
        self.kind_name = LIB.rm_lindblad_error_kind_name(status).decode()
        self.name, self.reason = detail.field.decode(), detail.reason.decode()
        self.position = (status >> 8) - 1 if status >> 8 else None
        for bit, name in enumerate(["expected", "found", "index", "expected_value", "found_value"]):
            if detail.set & (1 << bit):
                setattr(self, name, getattr(detail, name))
        super().__init__(f"{self.kind_name}: {self.name}: {self.reason}")


InvalidInputError = type("InvalidInputError", (LindbladError, ValueError), {})
NoValueError = type("NoValueError", (LindbladError, ArithmeticError), {})
NullPointerError = type("NullPointerError", (LindbladError, ValueError), {})
PanicError = type("PanicError", (LindbladError, ArithmeticError), {})
UnknownError = type("UnknownError", (LindbladError, ArithmeticError), {})


def check(code: int, detail: Detail) -> None:
    """Raise the matching exception for a nonzero return code."""
    if code:
        raise {
            1: InvalidInputError,
            2: NoValueError,
            3: NullPointerError,
            4: PanicError,
            5: UnknownError,
        }.get(code & 255, UnknownError)(code, detail)
