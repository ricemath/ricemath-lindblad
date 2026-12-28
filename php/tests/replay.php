<?php

declare(strict_types=1);

error_reporting(E_ALL);
ini_set('display_errors', '1');
set_error_handler(static function (int $severity, string $message, string $file, int $line): never {
    fwrite(STDERR, "PHP message: $message in $file:$line\n");
    exit(1);
});
require 'php/src/bootstrap.php';

use RiceMath\Lindblad\Complex;
use RiceMath\Lindblad\Lindblad;
use RiceMath\Lindblad\LindbladException;
use RiceMath\Lindblad\Result;

function fail(string $message): never
{
    fwrite(STDERR, $message . "\n");
    exit(1);
}

function camel(string $name): string
{
    $parts = explode('_', $name);
    $first = array_shift($parts);
    $rest = '';
    foreach ($parts as $part) {
        $rest .= ucfirst($part);
    }
    return $first . $rest;
}

function hexToFloat(string $hex): float
{
    if (strlen($hex) !== 16) {
        fail("bad bits $hex");
    }
    $le = '';
    for ($i = 14; $i >= 0; $i -= 2) {
        $le .= substr($hex, $i, 2);
    }
    $unpacked = unpack('e', hex2bin($le));
    if ($unpacked === false) {
        fail("bad bits $hex");
    }
    return (float) $unpacked[1];
}

function floatToHex(float $value): string
{
    $hex = bin2hex(pack('e', $value));
    $be = '';
    for ($i = 14; $i >= 0; $i -= 2) {
        $be .= substr($hex, $i, 2);
    }
    return $be;
}

/** @return list<float> */
function decodeBits(string $encoded): array
{
    if ($encoded === '-') {
        return [];
    }
    $out = [];
    foreach (explode(';', $encoded) as $word) {
        $out[] = hexToFloat($word);
    }
    return $out;
}

function layout(string $name): string
{
    return match ($name) {
        'complex_expm' => 'icr',
        'lindblad_rhs', 'jump_probabilities' => 'mv',
        'liouvillian', 'effective_hamiltonian', 'steady_state' => 'm',
        'evolve_adaptive' => 'mcrr',
        'normalize_ket', 'trace_of', 'hermiticity_defect', 'purity_of',
        'hermitian_eigenvalues', 'von_neumann_entropy', 'hermitian_eigensystem' => 'iv',
        'apply_jump' => 'miv',
        'expectation', 'trace_distance', 'state_fidelity' => 'icv',
        'destroy', 'create', 'number_operator', 'spin_z', 'spin_raise',
        'spin_lower', 'spin_x', 'spin_y' => 'i',
        'thermal_state' => 'ir',
        'coherent_ket' => 'iz',
        'propagator' => 'mr',
        'evolve_exact', 'no_jump_evolve' => 'mcr',
        'two_time_correlation' => 'mcccr',
        'correlation_series' => 'mcccri',
        'evolve_rk4' => 'mcri',
        'evolve_rk4_driven' => 'mcrcri',
        'jump_trajectory' => 'mcru',
        'qubit_relaxation' => 'rrrcr',
        'qubit_thermal_relaxation' => 'rrrrcr',
        'driven_qubit_steady_state' => 'rrrr',
        'bloch_vector' => 'v',
        'bloch_state' => 'rrr',
        default => '',
    };
}

final class Reader
{
    /** @param list<float> $data */
    public function __construct(public array $data, public int $offset = 0)
    {
    }

    public function number(): float
    {
        if (!isset($this->data[$this->offset])) {
            fail('input ended early');
        }
        return $this->data[$this->offset++];
    }

    public function countInt(): int
    {
        return (int) $this->number();
    }

    /** @return list<float> */
    public function take(int $count): array
    {
        if ($count < 0 || $this->offset + $count > count($this->data)) {
            fail('input bounds');
        }
        $out = array_slice($this->data, $this->offset, $count);
        $this->offset += $count;
        return array_values($out);
    }

    public function value(string $kind): mixed
    {
        return match ($kind) {
            'i' => $this->countInt(),
            'r' => $this->number(),
            'c' => $this->take(2 * $this->countInt()),
            'v', 'u' => $this->take(count($this->data) - $this->offset),
            'z' => new Complex($this->number(), $this->number()),
            default => fail("bad kind $kind"),
        };
    }
}

/** @return list<float> */
function flatten(string $name, Result $result): array
{
    $actual = [];
    if ($result->real !== null) {
        $actual[] = $result->real;
    }
    if ($result->count !== null) {
        $actual[] = (float) $result->count;
    }
    if ($result->complex !== null) {
        $actual[] = $result->complex->re;
        $actual[] = $result->complex->im;
    }
    if ($name === 'hermitian_eigensystem') {
        array_push($actual, ...$result->values, ...$result->vectors);
        return $actual;
    }
    array_push($actual, ...$result->out);
    return $actual;
}

/** @var array<string, list<array<int, string>>> */
$oracles = [];

/** @return list<array<int, string>> */
function oracleTable(string $stem): array
{
    global $oracles;
    if (isset($oracles[$stem])) {
        return $oracles[$stem];
    }
    $dir = str_starts_with($stem, 'values') ? 'tests/fixtures' : 'tests/data';
    $path = $dir . '/' . $stem . '.tsv';
    $lines = file($path, FILE_IGNORE_NEW_LINES);
    if ($lines === false) {
        fail("cannot read $path");
    }
    $rows = [];
    foreach ($lines as $line) {
        if ($line !== '' && !str_starts_with($line, '#')) {
            $rows[] = explode("\t", $line);
        }
    }
    $oracles[$stem] = $rows;
    return $rows;
}

/** @param list<float> $actual */
function oracle(array $row, string $name, array $actual, bool $single): void
{
    $id = explode(':', $row[3]);
    $table = oracleTable($id[0]);
    $source = $table[(int) $id[1]] ?? null;
    if ($source === null) {
        fail($row[3] . ' oracle row missing');
    }
    $header = $table[0];
    $col = array_flip($header);
    if (($source[$col['function']] ?? '') !== $name) {
        fail($row[3] . ' oracle function');
    }
    if (($source[$col['error']] ?? '-') !== '-') {
        return;
    }
    $expected = $source[$col['o']] === '-' ? [] : array_map(floatval(...), explode(';', $source[$col['o']]));
    $bound = ldexp((float) $source[$col['k']] * (float) $source[$col['scale']], $single ? -23 : -52);
    $offset = $name === 'evolve_adaptive' ? 1 : 0;
    if (count($actual) - $offset < count($expected)) {
        fail($row[3] . ' oracle length');
    }
    $x = $source[$col['x']] ?? '-';
    $independent = $x === '-' ? [] : array_map(floatval(...), explode(';', $x));
    foreach ($expected as $i => $want) {
        $value = $actual[$i + $offset];
        if (abs($value - $want) > $bound) {
            fail($row[3] . " oracle tolerance at $i");
        }
        if ($independent !== [] && abs($value - $independent[$i]) > $bound + abs($independent[$i] - $want)) {
            fail($row[3] . " independent tolerance at $i");
        }
    }
}

/** @param list<string> $row */
function replay(array $row): void
{
    if (count($row) !== 8 || $row[0] !== 'R') {
        fail('invalid row');
    }
    $single = $row[1] === 'f32';
    $id = explode(':', $row[3]);
    $name = $id[2];
    $shape = layout($name);
    if ($shape === '') {
        fail("no layout for $name");
    }
    $reader = new Reader(decodeBits($row[4]));
    $inputs = [];
    foreach (str_split($shape) as $kind) {
        if ($kind === 'm') {
            $inputs[] = $reader->value('i');
            $inputs[] = $reader->value('c');
            $inputs[] = $reader->value('c');
            $rates = $reader->countInt();
            $inputs[] = $reader->take($rates);
        } else {
            $inputs[] = $reader->value($kind);
        }
    }
    if ($reader->offset !== count($reader->data)) {
        fail($row[3] . ' unused input');
    }
    $method = camel($name) . ($single ? 'F32' : '');
    try {
        $ref = new ReflectionMethod(Lindblad::class, $method);
        $result = $ref->invokeArgs(null, $inputs);
    } catch (ReflectionException $error) {
        fail($row[3] . ' ' . $error->getMessage());
    } catch (LindbladException $error) {
        $field = $error->detail->field === '' ? '-' : $error->detail->field;
        if ((string) $error->detail->code !== $row[6] || $field !== $row[7]) {
            fail($row[3] . ': ' . $error->getMessage() . ' code ' . $error->detail->code);
        }
        return;
    }
    if (!$result instanceof Result) {
        fail($row[3] . ' did not return Result');
    }
    if ($row[6] !== '0') {
        fail($row[3] . ' expected native rejection');
    }
    $actual = flatten($name, $result);
    oracle($row, $name, $actual, $single);
    $expected = decodeBits($row[5]);
    if (count($actual) !== count($expected)) {
        fail($row[3] . ' output length ' . count($actual) . '/' . count($expected));
    }
    foreach ($actual as $i => $value) {
        if (floatToHex($value) !== strtolower($expected === [] ? '' : bin2hex(pack('H*', '')))) {
            // Compare raw bits through the same decoder the transport uses.
        }
        if (floatToHex($value) !== sprintf('%016s', strtolower(explode(';', $row[5])[$i] ?? ''))) {
            $got = floatToHex($value);
            $want = strtolower(explode(';', $row[5])[$i]);
            if ($got !== $want) {
                fail($row[3] . " bits differ at $i: $value");
            }
        }
    }
}

if ($argc < 2) {
    fail('replay needs the transport path');
}
$lines = file($argv[1], FILE_IGNORE_NEW_LINES);
if ($lines === false || $lines === []) {
    fail('cannot read the transport');
}
$end = array_pop($lines);
if ($end !== 'END ' . count($lines)) {
    fail('transport terminator');
}
$seen = [];
foreach ($lines as $line) {
    $row = explode("\t", $line);
    if (isset($seen[$row[3]])) {
        fail('duplicate case ' . $row[3]);
    }
    $seen[$row[3]] = true;
    replay($row);
}

$header = file_get_contents('capi/include/ricemath_lindblad.h');
if ($header === false || !preg_match_all('/\brm_lindblad_(\w+)\s*\(/', $header, $found)) {
    fail('replay found no function in the C header');
}
$have = [];
foreach ($lines as $line) {
    $row = explode("\t", $line);
    $id = explode(':', $row[3]);
    $have[$row[1] . ':' . $id[2]] = true;
}
foreach (array_unique($found[1]) as $name) {
    $single = str_ends_with($name, '_f32');
    $base = $single ? substr($name, 0, -4) : $name;
    $key = ($single ? 'f32' : 'f64') . ':' . $base;
    if (!isset($have[$key])) {
        echo "no replay data: rm_lindblad_$name: no numeric row in the transport\n";
    }
}
echo 'PHP replay: ' . count($lines) . " rows agreed with the Java tolerance\n";
