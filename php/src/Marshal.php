<?php

declare(strict_types=1);

namespace RiceMath\Uncertain;

use FFI\CData;

/** Helpers that move numbers between PHP arrays and C memory. */
final class Marshal
{
    /** Copy a list of numbers to a new C array. A null gives null. */
    public static function doubles(?array $values): ?CData
    {
        if ($values === null) {
            return null;
        }
        $array = self::zeros(count($values));
        $i = 0;
        foreach ($values as $value) {
            $array[$i++] = (float) $value;
        }

        return $array;
    }

    /** Make a C array of n numbers, all zero. */
    public static function zeros(int $n): CData
    {
        return Library::ffi()->new('double[' . max($n, 1) . ']');
    }

    /** Copy n numbers of a C array to a PHP list. */
    public static function read(CData $array, int $n): array
    {
        $list = [];
        for ($i = 0; $i < $n; $i++) {
            $list[] = $array[$i];
        }

        return $list;
    }

    /** Make one list of the rows of a table, row by row. */
    public static function flat(array $rows): array
    {
        $list = [];
        foreach ($rows as $row) {
            foreach ($row as $value) {
                $list[] = (float) $value;
            }
        }

        return $list;
    }

    /** Cut a flat list into rows of the given width. */
    public static function rows(array $flat, int $width): array
    {
        return $width === 0 ? [] : array_chunk($flat, $width);
    }

    /** Throw the exception of the package when a status is not zero. */
    public static function check(int $status, string $function, ?int $errKind = null, ?int $errPos = null): void
    {
        if ($status === 0) {
            return;
        }
        $ffi = Library::ffi();
        $name = \FFI::string($ffi->rm_uncertain_status_name($status));
        throw new UncertainException(
            ErrorKind::fromStatus($status),
            $function,
            $status,
            $name,
            '',
            $errKind,
            $errPos,
        );
    }

    /** Give the work length that a C function wrote to a size_t. */
    public static function workLength(int $status, string $function, CData $out): int
    {
        self::check($status, $function);

        return (int) $out[0];
    }
}
