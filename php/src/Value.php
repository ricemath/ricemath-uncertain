<?php

declare(strict_types=1);

namespace RiceMath\Uncertain;

use FFI\CData;

/**
 * A value with an uncertainty. It owns one handle of the C library and frees it at the end.
 *
 * Make a value with `Uncertain::newInput` or `Uncertain::exact`. The functions of the class
 * `Uncertain` take and give values. A value never changes.
 */
final class Value
{
    /** @internal */
    public function __construct(public readonly CData $ptr)
    {
    }

    public function __destruct()
    {
        Library::ffi()->rm_uncertain_free($this->ptr);
    }
}
