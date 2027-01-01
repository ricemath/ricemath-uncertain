<?php

// DO NOT EDIT. Made by tools/gen_php.py from capi/include/ricemath_uncertain.h.

declare(strict_types=1);

namespace RiceMath\Uncertain;

/** One static method for each function of the C library. */
final class Uncertain
{
    /** Give the text of a status number. */
    public static function statusName(int $status): string
    {
        return (string) Library::ffi()->rm_uncertain_status_name($status);
    }

    /** Independent input. */
    public static function newInput(float $nominal, float $stdDev): Value
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_uncertain *[1]');
        $status = $ffi->rm_uncertain_new($nominal, $stdDev, $out);
        Marshal::check($status, 'rm_uncertain_new');
        return new Value($out[0]);
    }

    /** Value with zero uncertainty. */
    public static function exact(float $value): Value
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_uncertain *[1]');
        $status = $ffi->rm_uncertain_exact($value, $out);
        Marshal::check($status, 'rm_uncertain_exact');
        return new Value($out[0]);
    }

    /** Exact whole number; status 33 inexact_integer when an f64 would round it. */
    public static function exactI64(int $value): Value
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_uncertain *[1]');
        $status = $ffi->rm_uncertain_exact_i64($value, $out);
        Marshal::check($status, 'rm_uncertain_exact_i64');
        return new Value($out[0]);
    }

    /** Clone retaining correlations. */
    public static function copy(Value $x): Value
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_uncertain *[1]');
        $status = $ffi->rm_uncertain_clone($x->ptr, $out);
        Marshal::check($status, 'rm_uncertain_clone');
        return new Value($out[0]);
    }

    /** Negates a value. */
    public static function neg(Value $x): Value
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_uncertain *[1]');
        $status = $ffi->rm_uncertain_neg($x->ptr, $out);
        Marshal::check($status, 'rm_uncertain_neg');
        return new Value($out[0]);
    }

    /** Adds values. */
    public static function add(Value $a, Value $b): Value
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_uncertain *[1]');
        $status = $ffi->rm_uncertain_add($a->ptr, $b->ptr, $out);
        Marshal::check($status, 'rm_uncertain_add');
        return new Value($out[0]);
    }

    /** Subtracts b from a. */
    public static function sub(Value $a, Value $b): Value
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_uncertain *[1]');
        $status = $ffi->rm_uncertain_sub($a->ptr, $b->ptr, $out);
        Marshal::check($status, 'rm_uncertain_sub');
        return new Value($out[0]);
    }

    /** Multiplies values. */
    public static function mul(Value $a, Value $b): Value
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_uncertain *[1]');
        $status = $ffi->rm_uncertain_mul($a->ptr, $b->ptr, $out);
        Marshal::check($status, 'rm_uncertain_mul');
        return new Value($out[0]);
    }

    /** Divides a by b. */
    public static function div(Value $a, Value $b): Value
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_uncertain *[1]');
        $status = $ffi->rm_uncertain_div($a->ptr, $b->ptr, $out);
        Marshal::check($status, 'rm_uncertain_div');
        return new Value($out[0]);
    }

    /** Nominal value. */
    public static function nominal(Value $x): float
    {
        $ffi = Library::ffi();
        $out = $ffi->new('double[1]');
        $status = $ffi->rm_uncertain_nominal($x->ptr, $out);
        Marshal::check($status, 'rm_uncertain_nominal');
        return $out[0];
    }

    /** Standard deviation. */
    public static function stdDev(Value $x): float
    {
        $ffi = Library::ffi();
        $out = $ffi->new('double[1]');
        $status = $ffi->rm_uncertain_std_dev($x->ptr, $out);
        Marshal::check($status, 'rm_uncertain_std_dev');
        return $out[0];
    }

    /** Variance. */
    public static function variance(Value $x): float
    {
        $ffi = Library::ffi();
        $out = $ffi->new('double[1]');
        $status = $ffi->rm_uncertain_variance($x->ptr, $out);
        Marshal::check($status, 'rm_uncertain_variance');
        return $out[0];
    }

    /** d value / d input; input needs exactly one independent input, else status 10. */
    public static function derivative(Value $value, Value $input): float
    {
        $ffi = Library::ffi();
        $out = $ffi->new('double[1]');
        $status = $ffi->rm_uncertain_derivative($value->ptr, $input->ptr, $out);
        Marshal::check($status, 'rm_uncertain_derivative');
        return $out[0];
    }

    /** Covariance. */
    public static function covariance(Value $a, Value $b): float
    {
        $ffi = Library::ffi();
        $out = $ffi->new('double[1]');
        $status = $ffi->rm_uncertain_covariance($a->ptr, $b->ptr, $out);
        Marshal::check($status, 'rm_uncertain_covariance');
        return $out[0];
    }

    /** Correlation; NaN for zero deviation. */
    public static function correlation(Value $a, Value $b): float
    {
        $ffi = Library::ffi();
        $out = $ffi->new('double[1]');
        $status = $ffi->rm_uncertain_correlation($a->ptr, $b->ptr, $out);
        Marshal::check($status, 'rm_uncertain_correlation');
        return $out[0];
    }

    /** Natural exponential. */
    public static function exp(Value $x): Value
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_uncertain *[1]');
        $status = $ffi->rm_uncertain_exp($x->ptr, $out);
        Marshal::check($status, 'rm_uncertain_exp');
        return new Value($out[0]);
    }

    /** Base-two exponential. */
    public static function exp2(Value $x): Value
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_uncertain *[1]');
        $status = $ffi->rm_uncertain_exp2($x->ptr, $out);
        Marshal::check($status, 'rm_uncertain_exp2');
        return new Value($out[0]);
    }

    /** exp(x) minus one. */
    public static function expM1(Value $x): Value
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_uncertain *[1]');
        $status = $ffi->rm_uncertain_exp_m1($x->ptr, $out);
        Marshal::check($status, 'rm_uncertain_exp_m1');
        return new Value($out[0]);
    }

    /** Natural logarithm. */
    public static function ln(Value $x): Value
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_uncertain *[1]');
        $status = $ffi->rm_uncertain_ln($x->ptr, $out);
        Marshal::check($status, 'rm_uncertain_ln');
        return new Value($out[0]);
    }

    /** Natural log of one plus x. */
    public static function ln1p(Value $x): Value
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_uncertain *[1]');
        $status = $ffi->rm_uncertain_ln_1p($x->ptr, $out);
        Marshal::check($status, 'rm_uncertain_ln_1p');
        return new Value($out[0]);
    }

    /** Base-ten logarithm. */
    public static function log10(Value $x): Value
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_uncertain *[1]');
        $status = $ffi->rm_uncertain_log10($x->ptr, $out);
        Marshal::check($status, 'rm_uncertain_log10');
        return new Value($out[0]);
    }

    /** Base-two logarithm. */
    public static function log2(Value $x): Value
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_uncertain *[1]');
        $status = $ffi->rm_uncertain_log2($x->ptr, $out);
        Marshal::check($status, 'rm_uncertain_log2');
        return new Value($out[0]);
    }

    /** Square root. */
    public static function sqrt(Value $x): Value
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_uncertain *[1]');
        $status = $ffi->rm_uncertain_sqrt($x->ptr, $out);
        Marshal::check($status, 'rm_uncertain_sqrt');
        return new Value($out[0]);
    }

    /** Cube root. */
    public static function cbrt(Value $x): Value
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_uncertain *[1]');
        $status = $ffi->rm_uncertain_cbrt($x->ptr, $out);
        Marshal::check($status, 'rm_uncertain_cbrt');
        return new Value($out[0]);
    }

    /** Sine. */
    public static function sin(Value $x): Value
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_uncertain *[1]');
        $status = $ffi->rm_uncertain_sin($x->ptr, $out);
        Marshal::check($status, 'rm_uncertain_sin');
        return new Value($out[0]);
    }

    /** Cosine. */
    public static function cos(Value $x): Value
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_uncertain *[1]');
        $status = $ffi->rm_uncertain_cos($x->ptr, $out);
        Marshal::check($status, 'rm_uncertain_cos');
        return new Value($out[0]);
    }

    /** Tangent. */
    public static function tan(Value $x): Value
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_uncertain *[1]');
        $status = $ffi->rm_uncertain_tan($x->ptr, $out);
        Marshal::check($status, 'rm_uncertain_tan');
        return new Value($out[0]);
    }

    /** Inverse sine. */
    public static function asin(Value $x): Value
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_uncertain *[1]');
        $status = $ffi->rm_uncertain_asin($x->ptr, $out);
        Marshal::check($status, 'rm_uncertain_asin');
        return new Value($out[0]);
    }

    /** Inverse cosine. */
    public static function acos(Value $x): Value
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_uncertain *[1]');
        $status = $ffi->rm_uncertain_acos($x->ptr, $out);
        Marshal::check($status, 'rm_uncertain_acos');
        return new Value($out[0]);
    }

    /** Inverse tangent. */
    public static function atan(Value $x): Value
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_uncertain *[1]');
        $status = $ffi->rm_uncertain_atan($x->ptr, $out);
        Marshal::check($status, 'rm_uncertain_atan');
        return new Value($out[0]);
    }

    /** Hyperbolic sine. */
    public static function sinh(Value $x): Value
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_uncertain *[1]');
        $status = $ffi->rm_uncertain_sinh($x->ptr, $out);
        Marshal::check($status, 'rm_uncertain_sinh');
        return new Value($out[0]);
    }

    /** Hyperbolic cosine. */
    public static function cosh(Value $x): Value
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_uncertain *[1]');
        $status = $ffi->rm_uncertain_cosh($x->ptr, $out);
        Marshal::check($status, 'rm_uncertain_cosh');
        return new Value($out[0]);
    }

    /** Hyperbolic tangent. */
    public static function tanh(Value $x): Value
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_uncertain *[1]');
        $status = $ffi->rm_uncertain_tanh($x->ptr, $out);
        Marshal::check($status, 'rm_uncertain_tanh');
        return new Value($out[0]);
    }

    /** Inverse hyperbolic sine. */
    public static function asinh(Value $x): Value
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_uncertain *[1]');
        $status = $ffi->rm_uncertain_asinh($x->ptr, $out);
        Marshal::check($status, 'rm_uncertain_asinh');
        return new Value($out[0]);
    }

    /** Inverse hyperbolic cosine. */
    public static function acosh(Value $x): Value
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_uncertain *[1]');
        $status = $ffi->rm_uncertain_acosh($x->ptr, $out);
        Marshal::check($status, 'rm_uncertain_acosh');
        return new Value($out[0]);
    }

    /** Inverse hyperbolic tangent. */
    public static function atanh(Value $x): Value
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_uncertain *[1]');
        $status = $ffi->rm_uncertain_atanh($x->ptr, $out);
        Marshal::check($status, 'rm_uncertain_atanh');
        return new Value($out[0]);
    }

    /** Absolute value. */
    public static function abs(Value $x): Value
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_uncertain *[1]');
        $status = $ffi->rm_uncertain_abs($x->ptr, $out);
        Marshal::check($status, 'rm_uncertain_abs');
        return new Value($out[0]);
    }

    /** Error function. */
    public static function erf(Value $x): Value
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_uncertain *[1]');
        $status = $ffi->rm_uncertain_erf($x->ptr, $out);
        Marshal::check($status, 'rm_uncertain_erf');
        return new Value($out[0]);
    }

    /** Complementary error function. */
    public static function erfc(Value $x): Value
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_uncertain *[1]');
        $status = $ffi->rm_uncertain_erfc($x->ptr, $out);
        Marshal::check($status, 'rm_uncertain_erfc');
        return new Value($out[0]);
    }

    /** Gamma function. */
    public static function gamma(Value $x): Value
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_uncertain *[1]');
        $status = $ffi->rm_uncertain_gamma($x->ptr, $out);
        Marshal::check($status, 'rm_uncertain_gamma');
        return new Value($out[0]);
    }

    /** Logarithm in base. */
    public static function log(Value $x, float $base): Value
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_uncertain *[1]');
        $status = $ffi->rm_uncertain_log($x->ptr, $base, $out);
        Marshal::check($status, 'rm_uncertain_log');
        return new Value($out[0]);
    }

    /** Real power. */
    public static function powf(Value $x, float $exponent): Value
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_uncertain *[1]');
        $status = $ffi->rm_uncertain_powf($x->ptr, $exponent, $out);
        Marshal::check($status, 'rm_uncertain_powf');
        return new Value($out[0]);
    }

    /** Integer power. */
    public static function powi(Value $x, int $exponent): Value
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_uncertain *[1]');
        $status = $ffi->rm_uncertain_powi($x->ptr, $exponent, $out);
        Marshal::check($status, 'rm_uncertain_powi');
        return new Value($out[0]);
    }

    /** Uncertain power. */
    public static function pow(Value $a, Value $b): Value
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_uncertain *[1]');
        $status = $ffi->rm_uncertain_pow($a->ptr, $b->ptr, $out);
        Marshal::check($status, 'rm_uncertain_pow');
        return new Value($out[0]);
    }

    /** atan2(a, b). */
    public static function atan2(Value $a, Value $b): Value
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_uncertain *[1]');
        $status = $ffi->rm_uncertain_atan2($a->ptr, $b->ptr, $out);
        Marshal::check($status, 'rm_uncertain_atan2');
        return new Value($out[0]);
    }

    /** Hypotenuse. */
    public static function hypot(Value $a, Value $b): Value
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_uncertain *[1]');
        $status = $ffi->rm_uncertain_hypot($a->ptr, $b->ptr, $out);
        Marshal::check($status, 'rm_uncertain_hypot');
        return new Value($out[0]);
    }

    /** Make values from n nominals and a covariance table. Gives a list of Value. */
    public static function correlatedValues(array $nominals, array $cov): array
    {
        $ffi = Library::ffi();
        $n = count($nominals);
        Marshal::same('rm_uncertain_correlated_values', $n * $n, Marshal::flat($cov));
        $out = $ffi->new('rm_uncertain *[' . max($n, 1) . ']');
        $status = $ffi->rm_uncertain_correlated_values(Marshal::doubles($nominals), Marshal::doubles(Marshal::flat($cov)), $n, $out);
        Marshal::check($status, 'rm_uncertain_correlated_values');
        return Marshal::values($out, $n);
    }

    /** Give the covariance table of a list of Value, as rows. */
    public static function covarianceMatrix(array $values): array
    {
        $ffi = Library::ffi();
        $n = count($values);
        $out = Marshal::zeros($n * $n);
        $status = $ffi->rm_uncertain_covariance_matrix(Marshal::handles($values), $n, $out);
        Marshal::check($status, 'rm_uncertain_covariance_matrix');
        return Marshal::rows(Marshal::read($out, $n * $n), $n);
    }

    /** Run a Monte Carlo trial of f over a list of Value. f gets a list of numbers. */
    public static function monteCarlo(array $inputs, callable $f, int $samples, int $seed): McResult
    {
        $ffi = Library::ffi();
        $n = count($inputs);
        $out = $ffi->new('rm_uncertain_mc_result[1]');
        $callback = static fn ($x, $size, $user): float => (float) $f(Marshal::read($x, $size));
        $status = $ffi->rm_uncertain_monte_carlo(Marshal::handles($inputs), $n, $callback, null, $samples, $seed, $out);
        Marshal::check($status, 'rm_uncertain_monte_carlo');
        return McResult::fromC($out[0]);
    }

    /** p*p doubles of work. */
    public static function fitWorkLenNormal(int $p): int
    {
        $ffi = Library::ffi();
        $out = $ffi->new('size_t[1]');
        $status = $ffi->rm_uncertain_fit_work_len_normal($p, $out);
        Marshal::check($status, 'rm_uncertain_fit_work_len_normal');
        return (int) $out[0];
    }

    /** n*n + n*p + n + p*p doubles. */
    public static function fitWorkLenGls(int $n, int $p): int
    {
        $ffi = Library::ffi();
        $out = $ffi->new('size_t[1]');
        $status = $ffi->rm_uncertain_fit_work_len_gls($n, $p, $out);
        Marshal::check($status, 'rm_uncertain_fit_work_len_gls');
        return (int) $out[0];
    }

    /** Fit y = a + b x when only y has an uncertainty. */
    public static function fitLineWeighted(array $x, array $y, array $sy, bool $scale): FitResult
    {
        $ffi = Library::ffi();
        $n = count($x);
        Marshal::same('rm_uncertain_fit_line_weighted', $n, $y, $sy);
        $params = Marshal::zeros(2);
        $cov = Marshal::zeros(4);
        $out = $ffi->new('rm_uncertain_fit_stats[1]');
        $status = $ffi->rm_uncertain_fit_line_weighted(Marshal::doubles($x), Marshal::doubles($y), Marshal::doubles($sy), $n, (int) $scale, $params, $cov, $out);
        Marshal::check($status, 'rm_uncertain_fit_line_weighted');
        return new FitResult(Marshal::read($params, 2), Marshal::read($cov, 4), FitStats::fromC($out[0]));
    }

    /** Fit a line; the result has params, cov and the statistics. */
    public static function fitLineYork(array $x, array $y, array $sx, array $sy, ?array $rho, bool $scale): FitResult
    {
        $ffi = Library::ffi();
        $n = count($x);
        Marshal::same('rm_uncertain_fit_line', $n, $y, $sx, $sy, $rho);
        $cx = Marshal::doubles($x);
        $cy = Marshal::doubles($y);
        $csx = Marshal::doubles($sx);
        $csy = Marshal::doubles($sy);
        $crho = Marshal::doubles($rho);
        $params = Marshal::zeros(2);
        $cov = Marshal::zeros(4);
        $out = $ffi->new('rm_uncertain_fit_stats[1]');
        $status = $ffi->rm_uncertain_fit_line_york($cx, $cy, $csx, $csy, $crho, $n, (int) $scale, $params, $cov, $out);
        Marshal::check($status, 'rm_uncertain_fit_line_york');
        return new FitResult(Marshal::read($params, 2), Marshal::read($cov, 4), FitStats::fromC($out[0]));
    }

    /** Fit a model; the result has params, cov and the statistics. */
    public static function fitPolynomial(array $x, array $y, array $sy, int $degree, bool $scale): FitResult
    {
        $ffi = Library::ffi();
        $p = $degree + 1;
        Marshal::same('rm_uncertain_fit_polynomial', count($x), $y, $sy);
        $workLen = Marshal::workLength($ffi->rm_uncertain_fit_work_len_normal($p, $w = $ffi->new('size_t[1]')), 'rm_uncertain_fit_work_len_normal', $w);
        $cwork = Marshal::zeros($workLen);
        $cparams = Marshal::zeros($p);
        $ccov = Marshal::zeros($p * $p);
        $out = $ffi->new('rm_uncertain_fit_stats[1]');
        $status = $ffi->rm_uncertain_fit_polynomial(Marshal::doubles($x), Marshal::doubles($y), Marshal::doubles($sy), count($x), $degree, (int) $scale, $cparams, $ccov, $cwork, $workLen, $out);
        Marshal::check($status, 'rm_uncertain_fit_polynomial');
        return new FitResult(Marshal::read($cparams, $p), Marshal::read($ccov, $p * $p), FitStats::fromC($out[0]));
    }

    /** Fit a model; the result has params, cov and the statistics. */
    public static function fitLinearModel(array $design, int $p, array $y, array $sy, bool $scale): FitResult
    {
        $ffi = Library::ffi();
        Marshal::same('rm_uncertain_fit_linear_model', count($y), $sy);
        Marshal::same('rm_uncertain_fit_linear_model', count($y) * $p, Marshal::flat($design));
        $workLen = Marshal::workLength($ffi->rm_uncertain_fit_work_len_normal($p, $w = $ffi->new('size_t[1]')), 'rm_uncertain_fit_work_len_normal', $w);
        $cwork = Marshal::zeros($workLen);
        $cparams = Marshal::zeros($p);
        $ccov = Marshal::zeros($p * $p);
        $out = $ffi->new('rm_uncertain_fit_stats[1]');
        $status = $ffi->rm_uncertain_fit_linear_model(Marshal::doubles(Marshal::flat($design)), $p, Marshal::doubles($y), Marshal::doubles($sy), count($y), (int) $scale, $cparams, $ccov, $cwork, $workLen, $out);
        Marshal::check($status, 'rm_uncertain_fit_linear_model');
        return new FitResult(Marshal::read($cparams, $p), Marshal::read($ccov, $p * $p), FitStats::fromC($out[0]));
    }

    /** Fit a model; the result has params, cov and the statistics. */
    public static function fitGls(array $design, int $p, array $y, array $covY, bool $scale): FitResult
    {
        $ffi = Library::ffi();
        Marshal::same('rm_uncertain_fit_gls', count($y) * $p, Marshal::flat($design));
        Marshal::same('rm_uncertain_fit_gls', count($y) * count($y), Marshal::flat($covY));
        $workLen = Marshal::workLength($ffi->rm_uncertain_fit_work_len_gls(count($y), $p, $w = $ffi->new('size_t[1]')), 'rm_uncertain_fit_work_len_gls', $w);
        $cwork = Marshal::zeros($workLen);
        $cparams = Marshal::zeros($p);
        $ccov = Marshal::zeros($p * $p);
        $out = $ffi->new('rm_uncertain_fit_stats[1]');
        $status = $ffi->rm_uncertain_fit_gls(Marshal::doubles(Marshal::flat($design)), $p, Marshal::doubles($y), Marshal::doubles(Marshal::flat($covY)), count($y), (int) $scale, $cparams, $ccov, $cwork, $workLen, $out);
        Marshal::check($status, 'rm_uncertain_fit_gls');
        return new FitResult(Marshal::read($cparams, $p), Marshal::read($ccov, $p * $p), FitStats::fromC($out[0]));
    }

    /** Give the value and the standard deviation of a fitted line at x. */
    public static function linePredict(array $params, array $cov, float $x): LinePrediction
    {
        $ffi = Library::ffi();
        Marshal::same('rm_uncertain_line_predict', 2, $params);
        Marshal::same('rm_uncertain_line_predict', 4, $cov);
        $out = Marshal::zeros(2);
        $status = $ffi->rm_uncertain_line_predict(Marshal::doubles($params), Marshal::doubles(Marshal::flat([$cov])), $x, $out, $out + 1);
        Marshal::check($status, 'rm_uncertain_line_predict');
        return new LinePrediction($out[0], $out[1]);
    }

    /** Make one correlated Value for each fitted parameter. Gives a list of Value. */
    public static function fitParameters(array $params, array $cov): array
    {
        $ffi = Library::ffi();
        $p = count($params);
        Marshal::same('rm_uncertain_fit_parameters', $p * $p, $cov);
        $out = $ffi->new('rm_uncertain *[' . max($p, 1) . ']');
        $status = $ffi->rm_uncertain_fit_parameters(Marshal::doubles($params), Marshal::doubles(Marshal::flat([$cov])), $p, $out);
        Marshal::check($status, 'rm_uncertain_fit_parameters');
        return Marshal::values($out, $p);
    }

    /** Write a value with its uncertainty as text. Null options give the defaults. */
    public static function format(float $value, float $uncertainty, ?FormatOptions $options): string
    {
        $ffi = Library::ffi();
        $opt = $options?->toC() ?? FormatOptions::defaults()->toC();
        $needed = $ffi->new('size_t[1]');
        $status = $ffi->rm_uncertain_format($value, $uncertainty, $opt, null, 0, $needed);
        Marshal::check($status, 'rm_uncertain_format');
        $cap = (int) $needed[0] + 1;
        $buf = $ffi->new('uint8_t[' . $cap . ']');
        $status = $ffi->rm_uncertain_format($value, $uncertainty, $opt, $buf, $cap, $needed);
        Marshal::check($status, 'rm_uncertain_format');
        return \FFI::string($buf, (int) $needed[0]);
    }

    /** Write a value with its uncertainty as text. Null options give the defaults. */
    public static function formatF32(float $value, float $uncertainty, ?FormatOptions $options): string
    {
        $ffi = Library::ffi();
        $opt = $options?->toC() ?? FormatOptions::defaults()->toC();
        $needed = $ffi->new('size_t[1]');
        $status = $ffi->rm_uncertain_format_f32($value, $uncertainty, $opt, null, 0, $needed);
        Marshal::check($status, 'rm_uncertain_format_f32');
        $cap = (int) $needed[0] + 1;
        $buf = $ffi->new('uint8_t[' . $cap . ']');
        $status = $ffi->rm_uncertain_format_f32($value, $uncertainty, $opt, $buf, $cap, $needed);
        Marshal::check($status, 'rm_uncertain_format_f32');
        return \FFI::string($buf, (int) $needed[0]);
    }

    /** Read a value and its uncertainty from text. */
    public static function parse(string $text, int $impliedLastDigit): ParseResult
    {
        $ffi = Library::ffi();
        $len = strlen($text);
        $buf = $ffi->new('uint8_t[' . max($len, 1) . ']');
        \FFI::memcpy($buf, $text, $len);
        $value = $ffi->new('double[1]');
        $uncertainty = $ffi->new('double[1]');
        $kind = $ffi->new('int32_t[1]');
        $pos = $ffi->new('size_t[1]');
        $status = $ffi->rm_uncertain_parse($buf, $len, $impliedLastDigit, $value, $uncertainty, $kind, $pos);
        Marshal::check($status, 'rm_uncertain_parse', (int) $kind[0], (int) $pos[0]);
        return new ParseResult($value[0], $uncertainty[0]);
    }

    /** Quotes u_internal * birge_ratio. */
    public static function weightedMean(array $values, array $u): CombineResult
    {
        $ffi = Library::ffi();
        $cValues = Marshal::doubles($values);
        Marshal::same('rm_uncertain_weighted_mean', count($values), $u);
        $cU = Marshal::doubles($u);
        $out = $ffi->new('rm_uncertain_combine_result[1]');
        $status = $ffi->rm_uncertain_weighted_mean($cValues, $cU, count($values), $out);
        Marshal::check($status, 'rm_uncertain_weighted_mean');
        return new CombineResult($out[0]->mean, $out[0]->u_internal, $out[0]->chi2, (int) $out[0]->dof, $out[0]->birge_ratio, $out[0]->u_external);
    }

    /** Quotes u_internal * max(1, birge_ratio). */
    public static function weightedMeanScaled(array $values, array $u): CombineResult
    {
        $ffi = Library::ffi();
        $cValues = Marshal::doubles($values);
        Marshal::same('rm_uncertain_weighted_mean_scaled', count($values), $u);
        $cU = Marshal::doubles($u);
        $out = $ffi->new('rm_uncertain_combine_result[1]');
        $status = $ffi->rm_uncertain_weighted_mean_scaled($cValues, $cU, count($values), $out);
        Marshal::check($status, 'rm_uncertain_weighted_mean_scaled');
        return new CombineResult($out[0]->mean, $out[0]->u_internal, $out[0]->chi2, (int) $out[0]->dof, $out[0]->birge_ratio, $out[0]->u_external);
    }

    /** n*n + 2*n doubles. */
    public static function combineWorkLen(int $n): int
    {
        $ffi = Library::ffi();
        $out = $ffi->new('size_t[1]');
        $status = $ffi->rm_uncertain_combine_work_len($n, $out);
        Marshal::check($status, 'rm_uncertain_combine_work_len');
        return (int) $out[0];
    }

    /** Give the weighted mean of values that are correlated; cov is a table of rows. */
    public static function weightedMeanCorrelated(array $values, array $cov): CombineResult
    {
        $ffi = Library::ffi();
        $n = count($values);
        Marshal::same('rm_uncertain_weighted_mean_correlated', $n * $n, Marshal::flat($cov));
        $w = $ffi->new('size_t[1]');
        $workLen = Marshal::workLength($ffi->rm_uncertain_combine_work_len($n, $w), 'rm_uncertain_combine_work_len', $w);
        $out = $ffi->new('rm_uncertain_combine_result[1]');
        $status = $ffi->rm_uncertain_weighted_mean_correlated(Marshal::doubles($values), Marshal::doubles(Marshal::flat($cov)), $n, Marshal::zeros($workLen), $workLen, $out);
        Marshal::check($status, 'rm_uncertain_weighted_mean_correlated');
        return CombineResult::fromC($out[0]);
    }

    /** Give the weights of the mean; they sum to 1. */
    public static function weightsOfMean(array $u): array
    {
        $n = count($u);
        $out = Marshal::zeros($n);
        $status = Library::ffi()->rm_uncertain_weights_of_mean(Marshal::doubles($u), $n, $out);
        Marshal::check($status, 'rm_uncertain_weights_of_mean');
        return Marshal::read($out, $n);
    }

    /** 1 when within k sigma. */
    public static function agreesWithin(float $a, float $uA, float $b, float $uB, float $correlation, float $k): bool
    {
        $ffi = Library::ffi();
        $out = $ffi->new('int32_t[1]');
        $status = $ffi->rm_uncertain_agrees_within($a, $uA, $b, $uB, $correlation, $k, $out);
        Marshal::check($status, 'rm_uncertain_agrees_within');
        return $out[0] !== 0;
    }

    /** Give the weighted mean of a list of Value, with the statistics. */
    public static function weightedMeanOf(array $values): MeanOfValues
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_uncertain *[1]');
        $stats = $ffi->new('rm_uncertain_combine_result[1]');
        $status = $ffi->rm_uncertain_weighted_mean_of(Marshal::handles($values), count($values), $out, $stats);
        Marshal::check($status, 'rm_uncertain_weighted_mean_of');
        return new MeanOfValues(new Value($out[0]), CombineResult::fromC($stats[0]));
    }

    /** Fit a line; the result has params, cov and the statistics. */
    public static function fitLineBces(array $x, array $y, array $sx, array $sy, ?array $rho, int $line): FitResult
    {
        $ffi = Library::ffi();
        $n = count($x);
        Marshal::same('rm_uncertain_fit_line', $n, $y, $sx, $sy, $rho);
        $cx = Marshal::doubles($x);
        $cy = Marshal::doubles($y);
        $csx = Marshal::doubles($sx);
        $csy = Marshal::doubles($sy);
        $crho = Marshal::doubles($rho);
        $params = Marshal::zeros(2);
        $cov = Marshal::zeros(4);
        $out = $ffi->new('rm_uncertain_bces_stats[1]');
        $status = $ffi->rm_uncertain_fit_line_bces($cx, $cy, $csx, $csy, $crho, $n, $line, $params, $cov, $out);
        Marshal::check($status, 'rm_uncertain_fit_line_bces');
        return new FitResult(Marshal::read($params, 2), Marshal::read($cov, 4), BcesStats::fromC($out[0]));
    }

    /** Chi squared of a line. */
    public static function lineChi2(array $x, array $y, array $sx, array $sy, ?array $rho, array $params, float $intrinsicSd): float
    {
        $ffi = Library::ffi();
        $cX = Marshal::doubles($x);
        Marshal::same('rm_uncertain_line_chi2', count($x), $y, $sx, $sy, $rho);
        $cY = Marshal::doubles($y);
        $cSx = Marshal::doubles($sx);
        $cSy = Marshal::doubles($sy);
        $cRho = Marshal::doubles($rho);
        $cParams = Marshal::doubles($params);
        $out = $ffi->new('double[1]');
        $status = $ffi->rm_uncertain_line_chi2($cX, $cY, $cSx, $cSy, $cRho, count($x), $cParams, $intrinsicSd, $out);
        Marshal::check($status, 'rm_uncertain_line_chi2');
        return $out[0];
    }

    /** Log likelihood of a line. */
    public static function lineLnLikelihood(array $x, array $y, array $sx, array $sy, ?array $rho, array $params, float $intrinsicSd): float
    {
        $ffi = Library::ffi();
        $cX = Marshal::doubles($x);
        Marshal::same('rm_uncertain_line_ln_likelihood', count($x), $y, $sx, $sy, $rho);
        $cY = Marshal::doubles($y);
        $cSx = Marshal::doubles($sx);
        $cSy = Marshal::doubles($sy);
        $cRho = Marshal::doubles($rho);
        $cParams = Marshal::doubles($params);
        $out = $ffi->new('double[1]');
        $status = $ffi->rm_uncertain_line_ln_likelihood($cX, $cY, $cSx, $cSy, $cRho, count($x), $cParams, $intrinsicSd, $out);
        Marshal::check($status, 'rm_uncertain_line_ln_likelihood');
        return $out[0];
    }

    /** Fit a line; the result has params, cov and the statistics. */
    public static function fitLineScatter(array $x, array $y, array $sx, array $sy, ?array $rho): FitResult
    {
        $ffi = Library::ffi();
        $n = count($x);
        Marshal::same('rm_uncertain_fit_line', $n, $y, $sx, $sy, $rho);
        $cx = Marshal::doubles($x);
        $cy = Marshal::doubles($y);
        $csx = Marshal::doubles($sx);
        $csy = Marshal::doubles($sy);
        $crho = Marshal::doubles($rho);
        $params = Marshal::zeros(2);
        $cov = Marshal::zeros(4);
        $out = $ffi->new('rm_uncertain_line_scatter_fit[1]');
        $status = $ffi->rm_uncertain_fit_line_scatter($cx, $cy, $csx, $csy, $crho, $n, $params, $cov, $out);
        Marshal::check($status, 'rm_uncertain_fit_line_scatter');
        return new FitResult(Marshal::read($params, 2), Marshal::read($cov, 4), LineScatterFit::fromC($out[0]));
    }

    /** Fit a line; the result has params, cov and the statistics. */
    public static function lineScatterAtChi2(array $x, array $y, array $sx, array $sy, ?array $rho, float $targetChi2): FitResult
    {
        $ffi = Library::ffi();
        $n = count($x);
        Marshal::same('rm_uncertain_fit_line', $n, $y, $sx, $sy, $rho);
        $cx = Marshal::doubles($x);
        $cy = Marshal::doubles($y);
        $csx = Marshal::doubles($sx);
        $csy = Marshal::doubles($sy);
        $crho = Marshal::doubles($rho);
        $params = Marshal::zeros(2);
        $cov = Marshal::zeros(4);
        $out = $ffi->new('rm_uncertain_line_scatter_fit[1]');
        $status = $ffi->rm_uncertain_line_scatter_at_chi2($cx, $cy, $csx, $csy, $crho, $n, $targetChi2, $params, $cov, $out);
        Marshal::check($status, 'rm_uncertain_line_scatter_at_chi2');
        return new FitResult(Marshal::read($params, 2), Marshal::read($cov, 4), LineScatterFit::fromC($out[0]));
    }

    /** Fit a line; the result has params, cov and the statistics. */
    public static function fitLineScatterMl(array $x, array $y, array $sx, array $sy, ?array $rho): FitResult
    {
        $ffi = Library::ffi();
        $n = count($x);
        Marshal::same('rm_uncertain_fit_line', $n, $y, $sx, $sy, $rho);
        $cx = Marshal::doubles($x);
        $cy = Marshal::doubles($y);
        $csx = Marshal::doubles($sx);
        $csy = Marshal::doubles($sy);
        $crho = Marshal::doubles($rho);
        $params = Marshal::zeros(2);
        $cov = Marshal::zeros(4);
        $out = $ffi->new('rm_uncertain_line_scatter_ml_fit[1]');
        $status = $ffi->rm_uncertain_fit_line_scatter_ml($cx, $cy, $csx, $csy, $crho, $n, $params, $cov, $out);
        Marshal::check($status, 'rm_uncertain_fit_line_scatter_ml');
        return new FitResult(Marshal::read($params, 2), Marshal::read($cov, 4), LineScatterMlFit::fromC($out[0]));
    }

    /** 4 n + 7 components doubles. */
    public static function lineBayesWorkLen(int $n, int $components): int
    {
        $ffi = Library::ffi();
        $out = $ffi->new('size_t[1]');
        $status = $ffi->rm_uncertain_line_bayes_work_len($n, $components, $out);
        Marshal::check($status, 'rm_uncertain_line_bayes_work_len');
        return (int) $out[0];
    }

    /** Fit a line by a Bayesian sampler. Upper limits are flags, one for each point. */
    public static function fitLineBayes(array $x, array $y, array $sx, array $sy, ?array $rho, ?array $upperLimit, ?LineBayesOptions $options, bool $keepChain): FitResult
    {
        $ffi = Library::ffi();
        $n = count($x);
        Marshal::same('rm_uncertain_fit_line', $n, $y, $sx, $sy, $rho);
        $cx = Marshal::doubles($x);
        $cy = Marshal::doubles($y);
        $csx = Marshal::doubles($sx);
        $csy = Marshal::doubles($sy);
        $crho = Marshal::doubles($rho);
        $params = Marshal::zeros(2);
        $cov = Marshal::zeros(4);
        Marshal::same('rm_uncertain_fit_line_bayes', $n, $upperLimit);
        $o = $options ?? new LineBayesOptions();
        $w = $ffi->new('size_t[1]');
        $workLen = Marshal::workLength($ffi->rm_uncertain_line_bayes_work_len($n, $o->components, $w), 'rm_uncertain_line_bayes_work_len', $w);
        $limits = $upperLimit === null ? null : Marshal::bytes($upperLimit);
        $chainLen = $keepChain ? 3 * $o->samples : 0;
        $chain = $keepChain ? Marshal::zeros($chainLen) : null;
        $out = $ffi->new('rm_uncertain_line_bayes_fit[1]');
        $status = $ffi->rm_uncertain_fit_line_bayes($cx, $cy, $csx, $csy, $crho, $limits, $n, $o->toC(), Marshal::zeros($workLen), $workLen, $chain, $chainLen, $params, $cov, $out);
        Marshal::check($status, 'rm_uncertain_fit_line_bayes');
        return new FitResult(Marshal::read($params, 2), Marshal::read($cov, 4), LineBayesFit::fromC($out[0]), $chain === null ? null : Marshal::read($chain, $chainLen));
    }

    /** Give the version text of the C library. */
    public static function version(): string
    {
        return (string) Library::ffi()->rm_uncertain_version();
    }

    /** Call rm_uncertain_ratio_interval. */
    public static function ratioInterval(float $a, float $uA, float $b, float $uB, float $correlation, float $k): RatioResult
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_uncertain_ratio_result[1]');
        $status = $ffi->rm_uncertain_ratio_interval($a, $uA, $b, $uB, $correlation, $k, $out);
        Marshal::check($status, 'rm_uncertain_ratio_interval');
        return new RatioResult(RatioKind::from($out[0]->kind), $out[0]->low, $out[0]->high);
    }

    /** Correlation from shared inputs. */
    public static function ratioIntervalOf(Value $a, Value $b, float $k): RatioResult
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_uncertain_ratio_result[1]');
        $status = $ffi->rm_uncertain_ratio_interval_of($a->ptr, $b->ptr, $k, $out);
        Marshal::check($status, 'rm_uncertain_ratio_interval_of');
        return new RatioResult(RatioKind::from($out[0]->kind), $out[0]->low, $out[0]->high);
    }
}
