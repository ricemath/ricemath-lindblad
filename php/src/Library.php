<?php

declare(strict_types=1);

namespace RiceMath\Lindblad;

/** Load the C library once per process. */
final class Library
{
    private static ?\FFI $ffi = null;

    /** Return the loaded FFI object. */
    public static function ffi(): \FFI
    {
        if (self::$ffi instanceof \FFI) {
            return self::$ffi;
        }
        self::$ffi = self::load();
        return self::$ffi;
    }

    /** Open the library. The search order is the environment, php/lib, then the system. */
    public static function load(): \FFI
    {
        $decls = self::declarations();
        $tried = [];
        $errors = [];
        $env = getenv('RICEMATH_LINDBLAD_LIB');
        if (is_string($env) && $env !== '') {
            $tried[] = $env;
            $loaded = self::attempt($decls, $env, $errors);
            if ($loaded instanceof \FFI) {
                return $loaded;
            }
        }
        $dir = dirname(__DIR__) . '/lib';
        foreach (self::fileNames() as $name) {
            $path = $dir . '/' . $name;
            $tried[] = $path;
            if (!is_file($path)) {
                continue;
            }
            $loaded = self::attempt($decls, $path, $errors);
            if ($loaded instanceof \FFI) {
                return $loaded;
            }
        }
        $system = self::systemName();
        $tried[] = $system . ' (system search)';
        $loaded = self::attempt($decls, $system, $errors);
        if ($loaded instanceof \FFI) {
            return $loaded;
        }
        $reason = 'Cannot load the C library. Tried: ' . implode('; ', $tried);
        if ($errors !== []) {
            $reason .= '. First error: ' . $errors[0];
        }
        throw LindbladException::loader($reason);
    }

    /** Read the generated C declarations. */
    private static function declarations(): string
    {
        $path = __DIR__ . '/declarations.h';
        $text = file_get_contents($path);
        if ($text === false || $text === '') {
            throw LindbladException::loader('Cannot read ' . $path);
        }
        return $text;
    }

    /** Try one library path. Return null when it does not load. */
    private static function attempt(string $decls, string $path, array &$errors): ?\FFI
    {
        try {
            return \FFI::cdef($decls, $path);
        } catch (\Throwable $error) {
            $errors[] = $path . ': ' . $error->getMessage();
            return null;
        }
    }

    /** @return list<string> */
    private static function fileNames(): array
    {
        return [
            'libricemath_lindblad_capi.so',
            'libricemath_lindblad_capi.dylib',
            'ricemath_lindblad_capi.dll',
        ];
    }

    /** Return the file name used for the system search. */
    private static function systemName(): string
    {
        if (PHP_OS_FAMILY === 'Windows') {
            return 'ricemath_lindblad_capi.dll';
        }
        if (PHP_OS_FAMILY === 'Darwin') {
            return 'libricemath_lindblad_capi.dylib';
        }
        return 'libricemath_lindblad_capi.so';
    }
}
