<?php

declare(strict_types=1);

// Errors, and known answers for the functions that the oracle cases do not cover.

use RiceMath\Uncertain\ErrorKind;
use RiceMath\Uncertain\LineBayesOptions;
use RiceMath\Uncertain\RatioKind;
use RiceMath\Uncertain\Uncertain as U;
use RiceMath\Uncertain\UncertainException;

require __DIR__ . '/support.php';

function kindOf(callable $call): ?UncertainException
{
    try {
        $call();
    } catch (UncertainException $e) {
        return $e;
    }
    return null;
}

$e = kindOf(static fn () => U::newInput(1.0, -0.5));
check($e !== null && $e->kind === ErrorKind::InvalidStdDev, 'negative std dev gives InvalidStdDev');
check($e !== null && $e->function === 'rm_uncertain_new' && $e->statusName === 'invalid_std_dev', 'error names function and status');
check($e !== null && $e->status === 1 && $e->errKind === null, 'status 1, no parse detail');

$p53 = U::exactI64(1 << 53);
check(U::nominal($p53) === (float) (1 << 53) && U::stdDev($p53) === 0.0, '2^53 is exact');
$e = kindOf(static fn () => U::exactI64((1 << 53) + 1));
check($e !== null && $e->kind === ErrorKind::InexactInteger && $e->statusName === 'inexact_integer', '2^53 + 1 gives InexactInteger');

$e = kindOf(static fn () => U::fitLineWeighted([0.0, 1.0], [1.0], [0.1, 0.1], false));
check($e !== null && $e->kind === ErrorKind::DimensionMismatch, 'lists of different length give DimensionMismatch');
$e = kindOf(static fn () => U::correlatedValues([1.0, 2.0], [[1.0, 0.5], [0.4, 2.0]]));
check($e !== null && $e->kind === ErrorKind::NotSymmetric, 'covariance not symmetric');
$e = kindOf(static fn () => U::parse('1.2.3', 0));
check($e !== null && $e->kind === ErrorKind::ParseError && $e->errKind === 2 && $e->errPos !== null, 'parse error has a kind and a position');
$e = kindOf(static fn () => U::fitLineWeighted([1.0], [1.0], [0.1], false));
check($e !== null && $e->kind === ErrorKind::FitTooFewPoints, 'one point gives FitTooFewPoints');
check(U::statusName(1) === 'invalid_std_dev', 'statusName');

$x = U::newInput(4.0, 0.02);
$y = U::newInput(3.0, 0.01);
$area = U::mul($x, $y);
near(U::nominal($area), 12.0, 1e-13, 'area');
near(U::stdDev($area), sqrt(0.0052), 1e-12, 'area std dev');
near(U::variance($area), U::stdDev($area) ** 2, 1e-12, 'variance');
check(is_nan(U::nominal(U::ln(U::exact(-1.0)))), 'ln of a negative number is NaN, no exception');
near(U::covariance($area, $x), 0.0004 * 3.0, 1e-9, 'covariance of the area and x');
near(U::correlation($x, $x), 1.0, 1e-13, 'correlation with itself');
check(U::agreesWithin(1.0, 0.1, 1.05, 0.1, 0.0, 2.0), 'agreesWithin');

$fit = U::fitLineWeighted([0.0, 1.0, 2.0, 3.0], [1.0, 3.0, 5.0, 7.0], [0.1, 0.1, 0.1, 0.1], false);
near($fit->params[0], 1.0, 1e-9, 'fit a');
near($fit->params[1], 2.0, 1e-9, 'fit b');
check($fit->stats->dof === 2, 'fit dof');
$poly = U::fitPolynomial([0.0, 1.0, 2.0, 3.0], [1.0, 3.0, 5.0, 7.0], [0.1, 0.1, 0.1, 0.1], 1, false);
near($poly->params[1], 2.0, 1e-9, 'polynomial slope');
$model = U::fitLinearModel([[1.0, 0.0], [1.0, 1.0], [1.0, 2.0], [1.0, 3.0]], 2, [1.0, 3.0, 5.0, 7.0], [0.1, 0.1, 0.1, 0.1], false);
near($model->params[1], 2.0, 1e-9, 'linear model slope');
$york = U::fitLineYork([0.0, 1.0, 2.0, 3.0], [1.0, 3.0, 5.0, 7.0], [0.1, 0.1, 0.1, 0.1], [0.1, 0.1, 0.1, 0.1], null, false);
near($york->params[1], 2.0, 1e-6, 'york slope');
$point = U::linePredict($fit->params, $fit->cov, 1.5);
near($point->value, 4.0, 1e-9, 'line value at 1.5');
$parameters = U::fitParameters($fit->params, $fit->cov);
near(U::nominal($parameters[1]), 2.0, 1e-9, 'fit parameter');
near(U::stdDev($parameters[1]), sqrt($fit->cov[3]), 1e-9, 'fit parameter std dev');

check(U::format(0.2, 0.01, null) === '0.200+/-0.010', 'format');
$parsed = U::parse('1.23(4)', 0);
near($parsed->value, 1.23, 1e-12, 'parse value');
near($parsed->uncertainty, 0.04, 1e-12, 'parse uncertainty');
$mean = U::weightedMean([1.0, 1.2], [0.1, 0.1]);
near($mean->mean, 1.1, 1e-12, 'weighted mean');
near(array_sum(U::weightsOfMean([0.1, 0.2, 0.3])), 1.0, 1e-12, 'weights sum to 1');
near(U::weightedMeanCorrelated([1.0, 1.2], [[0.01, 0.0], [0.0, 0.01]])->mean, 1.1, 1e-12, 'correlated mean');
near(U::nominal(U::weightedMeanOf([U::newInput(1.0, 0.1), U::newInput(1.2, 0.1)])->value), 1.1, 1e-12, 'mean of values');
$ratio = U::ratioInterval(10.0, 0.5, 4.0, 0.8, 0.0, 1.96);
check($ratio->kind === RatioKind::Bounded && $ratio->low < 2.5 && $ratio->high > 2.5, 'ratio interval is bounded');
check(U::ratioIntervalOf($x, $y, 2.0)->kind === RatioKind::Bounded, 'ratioIntervalOf');
$trial = U::monteCarlo([$x, $y], static fn (array $v): float => $v[0] * $v[1], 2000, 7);
near($trial->mean, 12.0, 1e-2, 'monte carlo mean');
check($trial->samples === 2000, 'monte carlo samples');
check(U::fitWorkLenNormal(3) > 0 && U::combineWorkLen(3) > 0, 'work lengths');
check(count(U::covarianceMatrix([$x, $y])) === 2, 'covariance matrix has 2 rows');

$xs = range(0.0, 11.0);
$ys = array_map(static fn (float $v): float => 1.0 + 2.0 * $v + (fmod($v, 2.0) === 0.0 ? 0.1 : -0.1), $xs);
$sig = array_fill(0, 12, 0.5);
$bayes = U::fitLineBayes($xs, $ys, $sig, $sig, null, null, new LineBayesOptions(2, 100, 200, 1, 3), true);
near($bayes->params[1], 2.0, 0.2, 'bayes slope');
check(count($bayes->chain ?? []) === 600, 'bayes chain length');
$bces = U::fitLineBces($xs, $ys, $sig, $sig, null, 0);
near($bces->params[1], 2.0, 0.1, 'bces slope');
check(U::fitLineScatter($xs, $ys, $sig, $sig, null)->stats->intrinsicSd >= 0.0, 'scatter');
check(is_float(U::fitLineScatterMl($xs, $ys, $sig, $sig, null)->stats->lnLikelihood), 'scatter ml');
check(U::lineChi2($xs, $ys, $sig, $sig, null, [1.0, 2.0], 0.0) >= 0.0, 'lineChi2');
check(U::lineLnLikelihood($xs, $ys, $sig, $sig, null, [1.0, 2.0], 0.0) < 0.0, 'lineLnLikelihood');

check(U::version() !== '', 'version');
finish('errors');
