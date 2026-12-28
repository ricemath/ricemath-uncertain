<?php

// DO NOT EDIT. Made by tools/gen_php.py from capi/include/ricemath_uncertain.h.

declare(strict_types=1);

namespace RiceMath\Uncertain;

use FFI\CData;

/** The ratio kinds of a ratio interval. */
enum RatioKind: int
{
    case Bounded = 0;
    case Outside = 1;
    case AtMost = 2;
    case AtLeast = 3;
    case Unlimited = 4;
}

/** The C struct rm_uncertain_mc_result. */
final readonly class McResult
{
    public function __construct(
        public float $mean,
        public float $stdDev,
        public float $low,
        public float $high,
        public int $samples,
    ) {
    }

    /** Read the struct from C memory. */
    public static function fromC(CData $c): self
    {
        return new self($c->mean, $c->std_dev, $c->low, $c->high, (int) $c->samples);
    }
}

/** The C struct rm_uncertain_fit_stats. */
final readonly class FitStats
{
    public function __construct(
        public float $chi2,
        public int $dof,
        public float $scale,
    ) {
    }

    /** Read the struct from C memory. */
    public static function fromC(CData $c): self
    {
        return new self($c->chi2, (int) $c->dof, $c->scale);
    }
}

/** The C struct rm_uncertain_format_options. */
final readonly class FormatOptions
{
    public function __construct(
        public int $digits = 2,
        public int $style = 0,
        public int $exponent = 0,
        public int $alwaysSign = 0,
    ) {
    }

    /** Read the struct from C memory. */
    public static function fromC(CData $c): self
    {
        return new self($c->digits, $c->style, $c->exponent, $c->always_sign);
    }

    /** Give the default options. */
    public static function defaults(): self
    {
        return new self();
    }

    /** Copy the options to C memory. */
    public function toC(): CData
    {
        $c = Library::ffi()->new('rm_uncertain_format_options[1]');
        $c[0]->digits = $this->digits;
        $c[0]->style = $this->style;
        $c[0]->exponent = $this->exponent;
        $c[0]->always_sign = $this->alwaysSign;

        return $c;
    }
}

/** The C struct rm_uncertain_combine_result. */
final readonly class CombineResult
{
    public function __construct(
        public float $mean,
        public float $uInternal,
        public float $chi2,
        public int $dof,
        public float $birgeRatio,
        public float $uExternal,
    ) {
    }

    /** Read the struct from C memory. */
    public static function fromC(CData $c): self
    {
        return new self($c->mean, $c->u_internal, $c->chi2, (int) $c->dof, $c->birge_ratio, $c->u_external);
    }
}

/** The C struct rm_uncertain_bces_stats. */
final readonly class BcesStats
{
    public function __construct(
        public float $meanX,
        public float $meanY,
        public float $intrinsicVariance,
    ) {
    }

    /** Read the struct from C memory. */
    public static function fromC(CData $c): self
    {
        return new self($c->mean_x, $c->mean_y, $c->intrinsic_variance);
    }
}

/** The C struct rm_uncertain_line_scatter_fit. */
final readonly class LineScatterFit
{
    public function __construct(
        public float $intrinsicSd,
        public float $chi2,
        public int $dof,
    ) {
    }

    /** Read the struct from C memory. */
    public static function fromC(CData $c): self
    {
        return new self($c->intrinsic_sd, $c->chi2, (int) $c->dof);
    }
}

/** The C struct rm_uncertain_line_scatter_ml_fit. */
final readonly class LineScatterMlFit
{
    public function __construct(
        public float $intrinsicSd,
        public float $intrinsicVariance,
        public float $intrinsicVarianceSd,
        public float $lnLikelihood,
    ) {
    }

    /** Read the struct from C memory. */
    public static function fromC(CData $c): self
    {
        return new self($c->intrinsic_sd, $c->intrinsic_variance, $c->intrinsic_variance_sd, $c->ln_likelihood);
    }
}

/** The C struct rm_uncertain_line_bayes_options. */
final readonly class LineBayesOptions
{
    public function __construct(
        public int $components = 3,
        public int $burnIn = 5000,
        public int $samples = 20000,
        public int $thin = 1,
        public int $seed = 0,
    ) {
    }

    /** Read the struct from C memory. */
    public static function fromC(CData $c): self
    {
        return new self((int) $c->components, (int) $c->burn_in, (int) $c->samples, (int) $c->thin, $c->seed);
    }

    /** Give the default options. */
    public static function defaults(): self
    {
        return new self();
    }

    /** Copy the options to C memory. */
    public function toC(): CData
    {
        $c = Library::ffi()->new('rm_uncertain_line_bayes_options[1]');
        $c[0]->components = $this->components;
        $c[0]->burn_in = $this->burnIn;
        $c[0]->samples = $this->samples;
        $c[0]->thin = $this->thin;
        $c[0]->seed = $this->seed;

        return $c;
    }
}

/** The C struct rm_uncertain_line_bayes_fit. */
final readonly class LineBayesFit
{
    public function __construct(
        public float $scatterMean,
        public float $scatterSd,
        public int $samples,
    ) {
    }

    /** Read the struct from C memory. */
    public static function fromC(CData $c): self
    {
        return new self($c->scatter_mean, $c->scatter_sd, (int) $c->samples);
    }
}

/** The C struct rm_uncertain_ratio_result. */
final readonly class RatioResult
{
    public function __construct(
        public RatioKind $kind,
        public float $low,
        public float $high,
    ) {
    }

    /** Read the struct from C memory. */
    public static function fromC(CData $c): self
    {
        return new self(RatioKind::from($c->kind), $c->low, $c->high);
    }
}

/** The result of a fit: parameters, covariance (row by row), statistics, maybe a chain. */
final readonly class FitResult
{
    /**
     * @param list<float> $params
     * @param list<float> $cov
     * @param list<float>|null $chain
     */
    public function __construct(
        public array $params,
        public array $cov,
        public object $stats,
        public ?array $chain = null,
    ) {
    }
}

/** The value and the standard deviation of a fitted line at one point. */
final readonly class LinePrediction
{
    public function __construct(public float $value, public float $stdDev)
    {
    }
}

/** A value and its uncertainty, read from text. */
final readonly class ParseResult
{
    public function __construct(public float $value, public float $uncertainty)
    {
    }
}

/** A weighted mean as a Value, with the statistics of the combination. */
final readonly class MeanOfValues
{
    public function __construct(public Value $value, public CombineResult $stats)
    {
    }
}
