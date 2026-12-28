<?php

declare(strict_types=1);

foreach ([
    'Kind.php',
    'Complex.php',
    'ErrorDetail.php',
    'LindbladException.php',
    'Result.php',
    'Library.php',
    'Native.php',
    'Lindblad.php',
] as $name) {
    require_once __DIR__ . '/' . $name;
}
