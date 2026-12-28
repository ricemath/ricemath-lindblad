<?php

declare(strict_types=1);

namespace RiceMath\Lindblad;

/** Native status kind. The low byte of a C status selects the case. */
enum Kind: int
{
    case Ok = 0;
    case InvalidInput = 1;
    case NoValue = 2;
    case NullPointer = 3;
    case Panic = 4;
    case UnknownError = 5;

    /** Map a native status code to a kind. */
    public static function fromCode(int $code): self
    {
        return self::tryFrom($code & 255) ?? self::UnknownError;
    }

    /** Return the C name of this kind. */
    public function label(): string
    {
        return match ($this) {
            self::Ok => 'OK',
            self::InvalidInput => 'INVALID_INPUT',
            self::NoValue => 'NO_VALUE',
            self::NullPointer => 'NULL_POINTER',
            self::Panic => 'PANIC',
            self::UnknownError => 'UNKNOWN_ERROR',
        };
    }
}
