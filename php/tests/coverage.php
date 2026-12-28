<?php

declare(strict_types=1);

// Each function of the C headers needs a call in the wrapper or a line in not-in-this-package.tsv.

require __DIR__ . '/support.php';

$root = dirname(__DIR__, 2);
$names = [];
foreach (glob($root . '/capi/include/*.h') ?: [] as $header) {
    $text = preg_replace('~/\*.*?\*/~s', '', (string) file_get_contents($header));
    preg_match_all('/\b(rm_uncertain_[a-z0-9_]+)\s*\(/', (string) $text, $found);
    foreach ($found[1] as $name) {
        $names[$name] = true;
    }
}
check(count($names) > 0, 'the headers have no function name');

$wrapper = (string) file_get_contents(dirname(__DIR__) . '/src/Uncertain.php');
preg_match_all('/->(rm_uncertain_[a-z0-9_]+)\(/', $wrapper, $called);
$wrapped = array_flip($called[1]);

$excused = [];
foreach (file(dirname(__DIR__) . '/not-in-this-package.tsv', FILE_IGNORE_NEW_LINES | FILE_SKIP_EMPTY_LINES) ?: [] as $line) {
    $parts = explode("\t", $line);
    check(count($parts) === 2 && trim($parts[1]) !== '', "bad line in not-in-this-package.tsv: $line");
    $excused[$parts[0]] = true;
}

foreach (array_keys($names) as $name) {
    check(isset($wrapped[$name]) || isset($excused[$name]), "no PHP call and no reason for $name");
}
foreach (array_keys($excused) as $name) {
    check(isset($names[$name]), "not-in-this-package.tsv names $name, which is not in the headers");
    check(!isset($wrapped[$name]), "$name has a call and a line in not-in-this-package.tsv");
}
echo 'coverage: ' . count($names) . " names in the headers, " . count($excused) . " left out\n";
finish('coverage');
