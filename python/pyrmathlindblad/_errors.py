# Copyright 2026 Kevin J. Rice
"""Independent per-call exceptions decoded from caller-owned C details."""

from enum import IntEnum

from ._native import LIB, Detail


class Kind(IntEnum):
    OK = 0  # noqa: F841, RUF100
    INVALID_INPUT = 1  # noqa: F841, RUF100
    NO_VALUE = 2  # noqa: F841, RUF100
    NULL_POINTER = 3  # noqa: F841, RUF100
    PANIC = 4  # noqa: F841, RUF100
    UNKNOWN_ERROR = 5  # noqa: F841, RUF100



class LindbladError(Exception):
    """A C failure, including only numeric fields marked present in detail."""

    status: int
    kind: Kind
    kind_name: str
    name: str
    reason: str
    position: int | None  # noqa: F841, RUF100
    expected: int | None  # noqa: F841, RUF100
    found: int | None  # noqa: F841, RUF100
    index: int | None
    expected_value: float | None  # noqa: F841, RUF100
    found_value: float | None  # noqa: F841, RUF100

    def __init__(self, status: int, detail: Detail) -> None:
        self.status, self.kind = status, Kind(status & 255)
        self.kind_name = LIB.rm_lindblad_error_kind_name(status).decode()
        self.name, self.reason = detail.field.decode(), detail.reason.decode()
        self.position = (status >> 8) - 1 if status >> 8 else None  # noqa: F841, RUF100, RUF100
        for bit, name in enumerate(["expected", "found", "index", "expected_value", "found_value"]):
            if detail.set & (1 << bit):
                setattr(self, name, getattr(detail, name))
        super().__init__(f"{self.kind_name}: {self.name}: {self.reason}")



class InvalidInputError(LindbladError, ValueError):
    """Invalid input passed to the native library."""


class NoValueError(LindbladError, ArithmeticError):
    """The native library could not produce a value."""


class NullPointerError(LindbladError, ValueError):
    """The native library received a null pointer."""


class PanicError(LindbladError, ArithmeticError):
    """The native library caught a panic."""


class UnknownError(LindbladError, ArithmeticError):
    """The native library returned an unknown error."""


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
