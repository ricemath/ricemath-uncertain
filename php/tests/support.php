<?php

declare(strict_types=1);

// Small helpers for the test programs. A failed check prints a line and the program ends with 1.

error_reporting(E_ALL);
set_error_handler(static function (int $no, string $text, string $file, int $line): bool {
    fwrite(STDERR, "PHP message ($no): $text in $file:$line\n");
    exit(1);
});

require_once dirname(__DIR__) . '/src/autoload.php';

$GLOBALS['rmFailures'] = 0;

function check(bool $condition, string $label): void
{
    if (!$condition) {
        $GLOBALS['rmFailures']++;
        echo "FAIL: $label\n";
    }
}

function near(float $actual, float $expected, float $tolerance, string $label): void
{
    $scale = $expected === 0.0 ? 1.0 : abs($expected);
    check(abs($actual - $expected) / $scale <= $tolerance, "$label: $actual != $expected");
}

function finish(string $name): never
{
    if ($GLOBALS['rmFailures'] > 0) {
        echo "$name: {$GLOBALS['rmFailures']} failure(s)\n";
        exit(1);
    }
    echo "$name ok\n";
    exit(0);
}

/** Run a php file with the same options as this program; return [exit code, output]. */
function runPhp(string $file, array $env = [], array $args = []): array
{
    $command = array_merge([PHP_BINARY, '-d', 'ffi.enable=1', $file], $args);
    $process = proc_open($command, [1 => ['pipe', 'w'], 2 => ['pipe', 'w']], $pipes, null, $env + getenv());
    $output = stream_get_contents($pipes[1]) . stream_get_contents($pipes[2]);
    $code = proc_close($process);

    return [$code, $output];
}
