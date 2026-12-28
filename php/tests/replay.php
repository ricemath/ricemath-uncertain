<?php

declare(strict_types=1);

// Replays the oracle cases of the repository, with the tolerances of the Java replay test.

use RiceMath\Uncertain\Uncertain as U;
use RiceMath\Uncertain\Value;

require __DIR__ . '/support.php';

$used = [];

function num(mixed $o): float
{
    if (is_float($o) || is_int($o)) {
        return (float) $o;
    }
    return match (strtolower((string) $o)) {
        'nan' => NAN,
        'inf', 'infinity' => INF,
        '-inf', '-infinity' => -INF,
        default => (float) $o,
    };
}

function nums(array $list): array
{
    return array_map('num', $list);
}

function evaluate(array $node, array $inputs): Value
{
    global $used;
    if (isset($node['input'])) {
        return U::copy($inputs[(int) $node['input']]);
    }
    if (isset($node['constant'])) {
        return U::exact(num($node['constant']));
    }
    $op = (string) $node['op'];
    $a = evaluate($node['args'][0], $inputs);
    if (count($node['args']) === 1) {
        $method = lcfirst(str_replace('_', '', ucwords($op, '_')));
        $used[$method] = true;
        return U::$method($a);
    }
    $second = $node['args'][1];
    $b = evaluate($second, $inputs);
    $used[$op === 'powi' ? 'powi' : $op] = true;
    return match ($op) {
        'add', 'sub', 'mul', 'div', 'pow', 'atan2', 'hypot' => U::$op($a, $b),
        'log' => U::log($a, U::nominal($b)),
        'powf' => U::powf($a, U::nominal($b)),
        'powi' => U::powi($a, (int) num($second['constant'])),
        default => throw new RuntimeException("unknown operation $op"),
    };
}

function replay(string $cases, string $results): int
{
    $root = dirname(__DIR__, 2);
    $document = json_decode((string) file_get_contents("$root/tools/oracle/$cases"), true, 512, JSON_THROW_ON_ERROR);
    $list = $document['cases'];
    $lines = file("$root/tests/fixtures/$results", FILE_IGNORE_NEW_LINES);
    $header = json_decode($lines[0], true, 512, JSON_THROW_ON_ERROR);
    $tolerance = num($header['tolerance_rel']);
    $byFunction = $header['tolerance_rel_by_function'] ?? [];
    check(count($lines) - 1 === count($list), "case counts differ in $cases");
    $compared = 0;
    foreach ($list as $i => $case) {
        $row = json_decode($lines[$i + 1], true, 512, JSON_THROW_ON_ERROR);
        check((int) $row['id'] === (int) $case['id'], "row id differs at $i");
        if (isset($row['o_outcome']) && $row['o_outcome'] !== 'values') {
            continue;
        }
        $tol = isset($case['function'], $byFunction[$case['function']]) ? num($byFunction[$case['function']]) : $tolerance;
        $label = "$cases case {$case['id']}";
        $nominals = nums($case['nominals']);
        $cov = array_map('nums', $case['covariance']);
        $values = U::correlatedValues($nominals, $cov);
        $value = evaluate($case['expression'], $values);
        near(U::nominal($value), num($row['nominal']), $tol, "$label nominal");
        near(U::stdDev($value), num($row['std_dev']), $tol, "$label std_dev");
        $independent = array_map(static fn (float $n): Value => U::newInput($n, 1.0), $nominals);
        $value = evaluate($case['expression'], $independent);
        $expected = nums($row['derivatives']);
        foreach ($independent as $j => $input) {
            try {
                $actual = U::derivative($value, $input);
            } catch (RiceMath\Uncertain\UncertainException) {
                $actual = 0.0;
            }
            near($actual, $expected[$j], $tol, "$label derivative $j");
        }
        $compared++;
    }
    return $compared;
}

$arith = replay('cases_arith.json', 'arith_o.jsonl');
$math = replay('cases_math.json', 'math_o.jsonl');
check($arith > 0 && $math > 0, 'no case was compared');
echo "replay (double): $arith arithmetic cases, $math function cases\n";

// The C library has no float form, except the text of a float. Compare it with the double form.
$text = U::format(0.5, 0.25, null);
check(U::formatF32(0.5, 0.25, null) === $text, 'formatF32 and format differ for numbers that float holds exactly');
echo "replay (float): no float replay data; the library has one float call, formatF32, checked above\n";

$reason = 'the oracle cases have only arithmetic and math expressions';
$methods = (new ReflectionClass(U::class))->getMethods(ReflectionMethod::IS_STATIC);
$none = [];
foreach ($methods as $method) {
    if (!isset($used[$method->getName()])) {
        $none[] = $method->getName();
    }
}
echo 'NO REPLAY DATA (' . $reason . '): ' . implode(', ', $none) . "\n";
finish('replay');
