<?php

declare(strict_types=1);

// The page: no "in preparation" line, a row in the table for each function, and the example runs.

use RiceMath\Uncertain\Uncertain;

require __DIR__ . '/support.php';

$page = (string) file_get_contents(dirname(__DIR__) . '/README.md');
check(!str_contains($page, '<!-- package: in preparation -->'), 'the page still has the in preparation line');
check(str_contains($page, '## Release notes'), 'no Release notes');

foreach (['Maven Central', 'Packagist', 'NuGet', 'Swift package index'] as $index) {
    check(!str_contains($page, $index), "the page names $index");
}

$begin = strpos($page, '<!-- functions:begin -->');
$end = strpos($page, '<!-- functions:end -->');
check($begin !== false && $end !== false && $begin < $end, 'table markers');
$table = substr($page, (int) $begin, (int) $end - (int) $begin);
$methods = (new ReflectionClass(Uncertain::class))->getMethods(ReflectionMethod::IS_STATIC);
foreach ($methods as $method) {
    check(str_contains($table, '`Uncertain::' . $method->getName() . '`'), 'no table line for ' . $method->getName());
}

// The example and its output come from the page.
preg_match('/```php\n(.*?)```\n\s*The program prints:\s*```text\n(.*?)```/s', $page, $found);
check(count($found) === 3, 'the page has an example and its output');
if (count($found) === 3) {
    $dir = dirname(__DIR__, 2) . '/target/php';
    if (!is_dir($dir)) {
        mkdir($dir, 0777, true);
    }
    $file = $dir . '/example.php';
    $code = str_replace("require __DIR__ . '/vendor/autoload.php';", "require '" . dirname(__DIR__) . "/src/autoload.php';", $found[1]);
    file_put_contents($file, $code);
    [$status, $output] = runPhp($file);
    check($status === 0, "the example ended with $status: $output");
    check(trim($output) === trim($found[2]), 'the example output differs from the page: ' . trim($output));
    echo "page: the example ran and its output matches\n";
}
finish('page');
