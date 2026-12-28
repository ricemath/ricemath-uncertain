<?php

declare(strict_types=1);

namespace RiceMath\Uncertain;

/**
 * The one exception of the package.
 *
 * It names the kind of error, the C function that failed and the text of the C library.
 * `errKind` and `errPos` have a value only for a text that `parse` could not read.
 */
final class UncertainException extends \RuntimeException
{
    public function __construct(
        public readonly ErrorKind $kind,
        public readonly string $function,
        public readonly int $status,
        public readonly string $statusName,
        string $detail = '',
        public readonly ?int $errKind = null,
        public readonly ?int $errPos = null,
    ) {
        $text = $function . ' failed: ' . $kind->name . ' (status ' . $status . ', ' . $statusName . ')';
        parent::__construct($detail === '' ? $text : $text . '. ' . $detail, $status);
    }

    /** Make the exception for a library that could not be loaded. */
    public static function notLoaded(string $tried): self
    {
        return new self(
            ErrorKind::LibraryNotLoaded,
            'load',
            -1,
            'library_not_loaded',
            'The C library ricemath_uncertain_capi was not loaded. Tried: ' . $tried,
        );
    }
}
