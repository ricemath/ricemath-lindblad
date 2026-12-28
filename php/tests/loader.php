<?php

declare(strict_types=1);

error_reporting(E_ALL);
ini_set('display_errors', '1');
set_error_handler(static function (int $severity, string $message, string $file, int $line): never {
    fwrite(STDERR, "PHP message: $message in $file:$line\n");
    exit(1);
});

function fail(string $message): never
{
    fwrite(STDERR, $message . "\n");
    exit(1);
}

function runTry(array $env): array
{
    $cmd = [PHP_BINARY, '-d', 'ffi.enable=1', '-d', 'error_reporting=E_ALL', __FILE__, 'try'];
    $spec = [0 => ['pipe', 'r'], 1 => ['pipe', 'w'], 2 => ['pipe', 'w']];
    $proc = proc_open($cmd, $spec, $pipes, null, $env);
    if (!is_resource($proc)) {
        fail('cannot start php');
    }
    fclose($pipes[0]);
    $out = stream_get_contents($pipes[1]);
    $err = stream_get_contents($pipes[2]);
    fclose($pipes[1]);
    fclose($pipes[2]);
    $code = proc_close($proc);
    return [$code, is_string($out) ? $out : '', is_string($err) ? $err : ''];
}

if (($argv[1] ?? '') === 'try') {
    require 'php/src/bootstrap.php';
    try {
        echo RiceMath\Lindblad\Lindblad::version();
        exit(0);
    } catch (Throwable $error) {
        fwrite(STDERR, $error->getMessage());
        exit(1);
    }
}

$base = ['PATH' => getenv('PATH') ?: '', 'LD_LIBRARY_PATH' => '', 'HOME' => getenv('HOME') ?: ''];
$missing = '/no/such/ricemath-lindblad.so';
[$code, $out, $err] = runTry($base + ['RICEMATH_LINDBLAD_LIB' => $missing]);
if ($code === 0) {
    fail("loader accepted a missing file: $out");
}
if (!str_contains($err, $missing) || !str_contains($err, 'php/lib') || !str_contains($err, 'system search')) {
    fail("loader exception does not name what it tried: $err");
}
$lib = getcwd() . '/target/release/libricemath_lindblad_capi.so';
if (!is_file($lib)) {
    fail("built library is absent: $lib");
}
[$code, $out, $err] = runTry($base + ['RICEMATH_LINDBLAD_LIB' => $lib]);
if ($code !== 0 || $out === '') {
    fail("loader did not open the built library: $err");
}
echo "PHP loader: missing file names the search; built library loads\n";
