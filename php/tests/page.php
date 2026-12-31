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

$page = file_get_contents('php/README.md');
$header = file_get_contents('capi/include/ricemath_lindblad.h');
if ($page === false || $header === false) {
    fail('cannot read the page or the header');
}
if (str_contains($page, '<!-- package: in preparation -->')) {
    fail('the page still says the package is in preparation');
}
foreach (['## Release notes', 'ffi.enable', 'preload', '"type": "path"', '## Example', '## Errors', '## Read a result'] as $need) {
    if (!str_contains($page, $need)) {
        fail("page is missing $need");
    }
}
if (preg_match('~composer require ricemath/(?!lindblad)~', $page)) {
    fail('page tells the user to run composer require ricemath/ without the package name lindblad');
}
if (!preg_match('/## Example\n.*?```php\n(.*?)```.*?```text\n(.*?)```/s', $page, $example)) {
    fail('example section has no php block and text block');
}
if (!preg_match_all('/\brm_lindblad_(\w+)\s*\(/', $header, $found) || $found[1] === []) {
    fail('page check found no function in the C header');
}
$tsv = [];
$lines = file('php/not-in-this-package.tsv', FILE_IGNORE_NEW_LINES) ?: [];
foreach ($lines as $line) {
    if ($line === '' || str_starts_with(ltrim($line), '#')) {
        continue;
    }
    $parts = explode("\t", $line, 2);
    if (count($parts) === 2) {
        $tsv[$parts[0]] = $parts[1];
    }
}
foreach (array_unique($found[1]) as $name) {
    $base = str_ends_with($name, '_f32') ? substr($name, 0, -4) : $name;
    $symbol = 'rm_lindblad_' . $name;
    if (!str_contains($page, '`' . $base . '`') && !isset($tsv[$symbol]) && !isset($tsv[$base])) {
        fail("page has no line for $symbol");
    }
}
echo "PHP page: example present; functions are on the page\n";
