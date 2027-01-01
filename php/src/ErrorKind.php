<?php

// DO NOT EDIT. Made by tools/gen_php.py from capi/include/ricemath_uncertain.h.

declare(strict_types=1);

namespace RiceMath\Uncertain;

/** The kind of an error of the C library. */
enum ErrorKind: int
{
    case InvalidStdDev = 1;
    case DimensionMismatch = 2;
    case NonFiniteCovariance = 3;
    case NotSymmetric = 4;
    case NullPointer = 5;
    case Panic = 6;
    case UnknownError = 7;
    case NotPositiveSemidefinite = 8;
    case VarIdExhausted = 9;
    case NotAnInput = 10;
    case FitTooFewPoints = 11;
    case FitNonFinite = 12;
    case FitInvalidUncertainty = 13;
    case FitSingular = 14;
    case FitNotPositiveDefinite = 15;
    case FitWorkTooSmall = 16;
    case FitNoDegreesOfFreedom = 17;
    case FitNoConvergence = 18;
    case FormatNegativeUncertainty = 19;
    case FormatFailed = 20;
    case ParseError = 21;
    case CombineEmpty = 22;
    case CombineNonFinite = 23;
    case CombineInvalidUncertainty = 24;
    case CombineNotPositiveDefinite = 25;
    case CombineWorkTooSmall = 26;
    case InvalidOption = 27;
    case RatioNonFinite = 28;
    case RatioNegativeStdDev = 29;
    case RatioInvalidCorrelation = 30;
    case RatioInvalidFactor = 31;
    case RatioZeroDenominator = 32;
    case InexactInteger = 33;
    case LibraryNotLoaded = -1;
    case Unknown = 0;

    /** Find the kind of a status of the C library. */
    public static function fromStatus(int $status): self
    {
        return self::tryFrom($status) ?? self::Unknown;
    }
}
