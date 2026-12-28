<?php

declare(strict_types=1);

namespace RiceMath\Lindblad;

/** A failed native call, or a failure to load the C library. */
final class LindbladException extends \RuntimeException
{
    public function __construct(
        public readonly Kind $kind,
        public readonly ErrorDetail $detail,
    ) {
        parent::__construct($kind->label() . ': ' . $detail->field . ': ' . $detail->reason);
    }

    /** Build the exception used when the loader cannot open the C library. */
    public static function loader(string $tried): self
    {
        return new self(
            Kind::UnknownError,
            new ErrorDetail(5, 0, 0, 0, 0, 0.0, 0.0, 'library', $tried),
        );
    }
}
