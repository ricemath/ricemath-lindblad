<?php

declare(strict_types=1);

namespace RiceMath\Lindblad;

/**
 * One successful call.
 * `out` is an array. A complex array stores the real part, then the imaginary part.
 * `real` is one real number. `complex` is one complex number. `count` is a whole number.
 * `values` and `vectors` hold a Hermitian eigensystem.
 * This library does not return a standard deviation, so a result has no uncertainty note.
 */
readonly class Result
{
    /**
     * @param list<float> $out
     * @param list<float> $values
     * @param list<float> $vectors
     */
    public function __construct(
        public array $out = [],
        public array $values = [],
        public array $vectors = [],
        public ?float $real = null,
        public ?int $count = null,
        public ?Complex $complex = null,
    ) {
    }
}
