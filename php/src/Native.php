<?php

declare(strict_types=1);

namespace RiceMath\Lindblad;

/** Copy PHP values to C buffers and read them back. Use the FFI object, not static new/cast/type. */
final class Native
{
    /** Allocate a zeroed error detail. */
    public static function detail(\FFI $ffi): \FFI\CData
    {
        return $ffi->new('RmLindbladErrorDetail');
    }

    /** Throw when the native status is not ok. */
    public static function check(int $code, \FFI\CData $detail): void
    {
        if (($code & 255) === 0) {
            return;
        }
        $ffi = Library::ffi();
        $stored = (int) $detail->code;
        if ($stored === 0) {
            $stored = $code;
        }
        throw new LindbladException(
            Kind::fromCode($stored),
            new ErrorDetail(
                $stored,
                (int) $detail->set,
                self::wide($detail, 'expected'),
                self::wide($detail, 'found'),
                self::wide($detail, 'index'),
                (float) $detail->expected_value,
                (float) $detail->found_value,
                self::text($ffi, $detail->field),
                self::text($ffi, $detail->reason),
            ),
        );
    }

    /** Copy an interleaved complex array into a C buffer. */
    public static function complexIn(\FFI $ffi, array $values, bool $single): \FFI\CData
    {
        $count = self::pairCount($values);
        $buf = self::complexOut($ffi, $count, $single);
        for ($i = 0; $i < $count; $i++) {
            $buf[$i]->re = (float) $values[2 * $i];
            $buf[$i]->im = (float) $values[2 * $i + 1];
        }
        return $buf;
    }

    /** Allocate a complex buffer. A zero count still allocates one slot. */
    public static function complexOut(\FFI $ffi, int $count, bool $single): \FFI\CData
    {
        $kind = $single ? 'RmLindbladComplex_f32' : 'RmLindbladComplex';
        $n = $count > 0 ? $count : 1;
        return $ffi->new(\FFI::arrayType($ffi->type($kind), [$n]));
    }

    /** Copy a real array into a C buffer. */
    public static function realIn(\FFI $ffi, array $values, bool $single): \FFI\CData
    {
        $count = count($values);
        $buf = self::realOut($ffi, $count, $single);
        for ($i = 0; $i < $count; $i++) {
            $buf[$i] = (float) $values[$i];
        }
        return $buf;
    }

    /** Allocate a real buffer. A zero count still allocates one slot. */
    public static function realOut(\FFI $ffi, int $count, bool $single): \FFI\CData
    {
        $kind = $single ? 'float' : 'double';
        $n = $count > 0 ? $count : 1;
        return $ffi->new(\FFI::arrayType($ffi->type($kind), [$n]));
    }

    /** Allocate scratch for a matrix order. */
    public static function work(\FFI $ffi, int $dim, bool $single): \FFI\CData
    {
        return self::complexOut($ffi, self::workLen($dim), $single);
    }

    /**
     * Return a scratch length that covers the Java replay buffers for order <= 16.
     * Larger orders use the matrix-exponential minimum of 2 * n * n.
     */
    public static function workLen(int $dim): int
    {
        if ($dim < 1) {
            return 4;
        }
        $order = $dim > 256 ? 256 : $dim;
        $n = $order * $order;
        if ($order > 16) {
            return 2 * $n + 64;
        }
        return 4 * $n * $n + 12 * $n + 4 * $order;
    }

    /** @return list<float> */
    public static function readComplex(\FFI\CData $buf, int $count): array
    {
        $out = [];
        for ($i = 0; $i < $count; $i++) {
            $out[] = (float) $buf[$i]->re;
            $out[] = (float) $buf[$i]->im;
        }
        return $out;
    }

    /** @return list<float> */
    public static function readReal(\FFI\CData $buf, int $count): array
    {
        $out = [];
        for ($i = 0; $i < $count; $i++) {
            $out[] = (float) $buf[$i];
        }
        return $out;
    }

    /** Allocate one scalar. */
    public static function scalar(\FFI $ffi, string $ctype): \FFI\CData
    {
        return $ffi->new($ctype);
    }

    /** Read a double scalar. */
    public static function readDouble(\FFI\CData $box): float
    {
        return (float) $box->cdata;
    }

    /** Read a float scalar promoted to a PHP float. */
    public static function readFloat(\FFI\CData $box): float
    {
        return (float) $box->cdata;
    }

    /** Read a size_t scalar. */
    public static function readSize(\FFI\CData $box): int
    {
        return (int) $box->cdata;
    }

    /** Build a complex value that the call passes by value. */
    public static function complexValue(\FFI $ffi, Complex $value, bool $single): \FFI\CData
    {
        $data = $ffi->new($single ? 'RmLindbladComplex_f32' : 'RmLindbladComplex');
        $data->re = $value->re;
        $data->im = $value->im;
        return $data;
    }

    /** Read one complex scalar. */
    public static function readComplexScalar(\FFI\CData $box): Complex
    {
        return new Complex((float) $box->re, (float) $box->im);
    }

    /** Return the number of complex entries in an interleaved array. */
    public static function pairCount(array $values): int
    {
        return intdiv(count($values), 2);
    }

    /** Read a C char array as a PHP string. */
    public static function text(\FFI $ffi, \FFI\CData $field): string
    {
        $pointer = $ffi->cast('char*', \FFI::addr($field[0]));
        return \FFI::string($pointer);
    }

    /** Read one unsigned 64-bit field as an int. */
    private static function wide(\FFI\CData $detail, string $field): int
    {
        $value = $detail->{$field};
        if (is_int($value)) {
            return $value;
        }
        return (int) $value;
    }
}
