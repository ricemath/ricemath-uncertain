<?php

declare(strict_types=1);

namespace RiceMath\Uncertain;

use FFI;

/** Loads the C library one time and gives the FFI object. */
final class Library
{
    public const ENVIRONMENT = 'RICEMATH_UNCERTAIN_LIB';
    public const NAME = 'ricemath_uncertain_capi';

    private static ?FFI $ffi = null;

    /** Give the file name of the library for this system. */
    public static function fileName(): string
    {
        return match (PHP_OS_FAMILY) {
            'Windows' => self::NAME . '.dll',
            'Darwin' => 'lib' . self::NAME . '.dylib',
            default => 'lib' . self::NAME . '.so',
        };
    }

    /**
     * List the places to try, in order: the variable, the folder php/lib/, the system search.
     *
     * @return list<array{string, string}> a label and a path for each place
     */
    public static function candidates(?string $variable, string $libFolder): array
    {
        $list = [];
        if ($variable !== null && $variable !== '') {
            $list[] = [self::ENVIRONMENT . ' = ' . $variable, $variable];
        }
        $local = $libFolder . DIRECTORY_SEPARATOR . self::fileName();
        $list[] = ['folder ' . $libFolder, $local];
        $list[] = ['system search for ' . self::fileName(), self::fileName()];

        return $list;
    }

    /** Give the FFI object. The first call loads the library. */
    public static function ffi(): FFI
    {
        if (self::$ffi === null) {
            $variable = getenv(self::ENVIRONMENT);
            self::$ffi = self::load(
                self::candidates($variable === false ? null : $variable, dirname(__DIR__) . '/lib'),
            );
        }

        return self::$ffi;
    }

    /**
     * Load the library from the first place that works.
     *
     * @param list<array{string, string}> $candidates
     */
    public static function load(array $candidates): FFI
    {
        $declarations = file_get_contents(__DIR__ . '/declarations.h');
        if ($declarations === false) {
            throw UncertainException::notLoaded('the file declarations.h cannot be read');
        }
        $tried = [];
        foreach ($candidates as [$label, $path]) {
            if (str_contains($path, DIRECTORY_SEPARATOR) && !is_file($path)) {
                $tried[] = $label . ' (no such file: ' . $path . ')';
                continue;
            }
            try {
                return FFI::cdef($declarations, $path);
            } catch (\Throwable $e) {
                $tried[] = $label . ' (' . $e->getMessage() . ')';
            }
        }

        throw UncertainException::notLoaded(implode('; ', $tried));
    }
}
