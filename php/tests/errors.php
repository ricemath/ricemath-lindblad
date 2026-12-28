<?php

declare(strict_types=1);

error_reporting(E_ALL);
ini_set('display_errors', '1');
set_error_handler(static function (int $severity, string $message, string $file, int $line): never {
    fwrite(STDERR, "PHP message: $message in $file:$line\n");
    exit(1);
});
require 'php/src/bootstrap.php';

use RiceMath\Lindblad\Kind;
use RiceMath\Lindblad\Lindblad;
use RiceMath\Lindblad\LindbladException;

function fail(string $message): never
{
    fwrite(STDERR, $message . "\n");
    exit(1);
}

$version = Lindblad::version();
if ($version === '') {
    fail('version is empty');
}
try {
    Lindblad::destroy(0);
    fail('destroy(0) did not throw');
} catch (LindbladException $error) {
    if ($error->kind !== Kind::InvalidInput) {
        fail('kind ' . $error->kind->label());
    }
    if ($error->detail->field !== 'd' || $error->detail->reason !== 'is outside its range') {
        fail($error->getMessage());
    }
    if ($error->detail->code !== 257) {
        fail('detail code ' . $error->detail->code);
    }
    $decoded = Lindblad::errorKind($error->detail->code);
    if ($decoded !== Kind::InvalidInput) {
        fail('errorKind decoded ' . $decoded->label());
    }
    $name = Lindblad::errorKindName($error->detail->code);
    if ($name === '') {
        fail('errorKindName is empty');
    }
}
echo "PHP errors: destroy(0) rejected; version $version\n";
