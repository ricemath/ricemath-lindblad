<?php

declare(strict_types=1);

namespace RiceMath\Lindblad;

/** One complex number. `re` is the real part and `im` is the imaginary part. */
readonly class Complex
{
    public function __construct(
        public float $re,
        public float $im,
    ) {
    }
}
