<?php

declare(strict_types=1);

namespace RiceMath\Lindblad;

/**
 * Every field of the C error detail.
 * `set` bits 1, 2, 4, 8 and 16 mark expected, found, index, expectedValue and foundValue.
 */
readonly class ErrorDetail
{
    public function __construct(
        public int $code,
        public int $set,
        public int $expected,
        public int $found,
        public int $index,
        public float $expectedValue,
        public float $foundValue,
        public string $field,
        public string $reason,
    ) {
    }
}
