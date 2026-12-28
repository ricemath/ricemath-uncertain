<?php

declare(strict_types=1);

// The loader tries the variable, then php/lib/, then the system search, and names what it tried.

use RiceMath\Uncertain\ErrorKind;
use RiceMath\Uncertain\Library;
use RiceMath\Uncertain\UncertainException;

require __DIR__ . '/support.php';

if (($argv[1] ?? '') === 'child') {
    echo RiceMath\Uncertain\Uncertain::version() . "\n";
    exit(0);
}

$list = Library::candidates('/nowhere/lib.so', '/some/folder');
check(count($list) === 3, 'three places');
check(str_contains($list[0][0], Library::ENVIRONMENT) && $list[0][1] === '/nowhere/lib.so', 'the variable comes first');
check($list[1][1] === '/some/folder' . DIRECTORY_SEPARATOR . Library::fileName(), 'then the folder php/lib/');
check($list[2][1] === Library::fileName(), 'then the system search');
check(count(Library::candidates(null, '/x')) === 2 && count(Library::candidates('', '/x')) === 2, 'an empty variable is not used');

try {
    Library::load([['the variable /nowhere/lib.so', '/nowhere/lib.so'], ['folder /x', '/x/none.so']]);
    check(false, 'a library that is not there must give an exception');
} catch (UncertainException $e) {
    check($e->kind === ErrorKind::LibraryNotLoaded, 'kind LibraryNotLoaded');
    check(str_contains($e->getMessage(), '/nowhere/lib.so') && str_contains($e->getMessage(), '/x/none.so'), 'the text names each place');
}

$good = (string) getenv(Library::ENVIRONMENT);
check($good !== '' && is_file($good), 'the gate sets ' . Library::ENVIRONMENT);
[$code, $out] = runPhp(__FILE__, [Library::ENVIRONMENT => $good], ['child']);
check($code === 0 && trim($out) !== '', 'child with the variable loads the library: ' . $out);

[$code, $out] = runPhp(__FILE__, [Library::ENVIRONMENT => '/nowhere/lib.so'], ['child']);
check($code !== 0 && str_contains($out, '/nowhere/lib.so'), 'child with a wrong variable names the path it tried');
finish('loader');
