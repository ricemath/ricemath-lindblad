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

/** @param array<string, string> $tsv */
function missing(array $names, string $src, array $tsv): array
{
    $bad = [];
    foreach ($names as $name) {
        $symbol = str_starts_with($name, 'rm_lindblad_') ? $name : 'rm_lindblad_' . $name;
        $short = substr($symbol, strlen('rm_lindblad_'));
        $call = str_contains($src, $symbol . '(');
        $listed = isset($tsv[$symbol]) || isset($tsv[$short]);
        if (!$call && !$listed) {
            $bad[] = $symbol;
        }
    }
    return $bad;
}

/** @return array<string, string> */
function readTsv(string $path): array
{
    if (!is_file($path)) {
        return [];
    }
    $rows = [];
    $lines = file($path, FILE_IGNORE_NEW_LINES);
    if ($lines === false) {
        fail("cannot read $path");
    }
    foreach ($lines as $line) {
        if ($line === '' || str_starts_with(ltrim($line), '#')) {
            continue;
        }
        $parts = explode("\t", $line, 2);
        if (count($parts) !== 2 || $parts[0] === '' || $parts[1] === '') {
            fail("bad line in $path: $line");
        }
        $rows[$parts[0]] = $parts[1];
    }
    return $rows;
}

$fake = missing(['not_a_real_call'], 'nothing', []);
if ($fake !== ['rm_lindblad_not_a_real_call']) {
    fail('self-check did not name the missing function');
}
$excused = missing(['not_a_real_call'], '', ['rm_lindblad_not_a_real_call' => 'outside this package']);
if ($excused !== []) {
    fail('self-check ignored a tsv reason');
}

$headerPath = 'capi/include/ricemath_lindblad.h';
$header = file_get_contents($headerPath);
if ($header === false) {
    fail("cannot read $headerPath");
}
if (!preg_match_all('/\brm_lindblad_(\w+)\s*\(/', $header, $found) || $found[1] === []) {
    fail('coverage found no function in the C header');
}
$src = '';
foreach (glob('php/src/*.php') ?: [] as $file) {
    $text = file_get_contents($file);
    if ($text === false) {
        fail("cannot read $file");
    }
    $src .= $text;
}
$tsv = readTsv('php/not-in-this-package.tsv');
$bad = missing($found[1], $src, $tsv);
if ($bad !== []) {
    fail('no PHP call and no not-in-this-package line for ' . implode(', ', $bad));
}
echo 'PHP coverage: ' . count(array_unique($found[1])) . " C functions\n";
