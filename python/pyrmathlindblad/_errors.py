# Copyright 2026 Kevin J. Rice
"""Independent per-call exceptions decoded from caller-owned C details."""

from enum import IntEnum

from ._native import LIB, Detail


class Kind(IntEnum):
    OK = 0
    INVALID_INPUT = 1
    NO_VALUE = 2
    NULL_POINTER = 3
    PANIC = 4
    UNKNOWN_ERROR = 5

    # Public enum members are intentionally consumed by package users.
    __vulture_ignore__ = OK, INVALID_INPUT, NO_VALUE, NULL_POINTER, PANIC, UNKNOWN_ERROR


class LindbladError(Exception):
    """A C failure, including only numeric fields marked present in detail."""

    status: int
    kind: Kind
    kind_name: str
    name: str
    reason: str
    position: int | None
    expected: int | None
    found: int | None
    index: int | None
    expected_value: float | None
    found_value: float | None

    def __init__(self, status: int, detail: Detail) -> None:
        self.status, self.kind = status, Kind(status & 255)
        self.kind_name = LIB.rm_lindblad_error_kind_name(status).decode()
        self.name, self.reason = detail.field.decode(), detail.reason.decode()
        self.position = (status >> 8) - 1 if status >> 8 else None
        for bit, name in enumerate(["expected", "found", "index", "expected_value", "found_value"]):
            if detail.set & (1 << bit):
                setattr(self, name, getattr(detail, name))
        super().__init__(f"{self.kind_name}: {self.name}: {self.reason}")

    # These fields are populated from native error details and form public API.
    __vulture_ignore__ = position, expected, found, index, expected_value, found_value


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
