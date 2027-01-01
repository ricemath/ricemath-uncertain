// Public types of the binding: error kinds, the exception, the Monte Carlo result and callback.
using System.Runtime.InteropServices;

namespace RiceMath.Uncertain;

/// <summary>The kind of an error.</summary>
public enum ErrorKind
{
    /// <summary>The uncertainty is negative or NaN.</summary>
    InvalidStdDev,

    /// <summary>The sizes do not agree.</summary>
    DimensionMismatch,

    /// <summary>The covariance has a number that is not finite.</summary>
    NonFiniteCovariance,

    /// <summary>The covariance table is not symmetric.</summary>
    NotSymmetric,

    /// <summary>The C library got a null pointer.</summary>
    NullPointer,

    /// <summary>The C library stopped a panic.</summary>
    Panic,

    /// <summary>An error of an unknown kind.</summary>
    UnknownError,

    /// <summary>The covariance table is not positive semidefinite.</summary>
    NotPositiveSemidefinite,

    /// <summary>All input identities are used.</summary>
    VarIdExhausted,

    /// <summary>The value is not exactly one independent input.</summary>
    NotAnInput,

    /// <summary>The C library file was not found.</summary>
    LibraryNotLoaded,

    /// <summary>A fit has fewer points than parameters.</summary>
    FitTooFewPoints,

    /// <summary>A fit input is NaN or infinite.</summary>
    FitNonFinite,

    /// <summary>A fit uncertainty is not above zero, or a correlation is outside (-1, 1).</summary>
    FitInvalidUncertainty,

    /// <summary>The fit has no unique solution, for example when all x are equal.</summary>
    FitSingular,

    /// <summary>The covariance table of the data is not positive definite.</summary>
    FitNotPositiveDefinite,

    /// <summary>The work buffer of a fit is too short.</summary>
    FitWorkTooSmall,

    /// <summary>Scaling by the reduced chi squared needs one degree of freedom.</summary>
    FitNoDegreesOfFreedom,

    /// <summary>The iteration of the York fit did not converge.</summary>
    FitNoConvergence,

    /// <summary>The uncertainty to write as text is negative.</summary>
    FormatNegativeUncertainty,

    /// <summary>The text of a number could not be written.</summary>
    FormatFailed,

    /// <summary>The text is not a value with an uncertainty; see the position of the exception.</summary>
    ParseError,

    /// <summary>A weighted mean has no input.</summary>
    CombineEmpty,

    /// <summary>A value of a weighted mean is NaN or infinite.</summary>
    CombineNonFinite,

    /// <summary>A standard deviation, correlation or factor is not valid.</summary>
    CombineInvalidUncertainty,

    /// <summary>The covariance table of a weighted mean is not positive definite.</summary>
    CombineNotPositiveDefinite,

    /// <summary>The work buffer of a weighted mean is too short.</summary>
    CombineWorkTooSmall,

    /// <summary>An option code is out of range.</summary>
    InvalidOption,

    /// <summary>The whole number cannot be held exactly in a double.</summary>
    InexactInteger,

}

/// <summary>The result of a fit of data with uncertainties.</summary>
/// <param name="Parameters">The fitted parameters, lowest power first for a polynomial.</param>
/// <param name="Covariance">The row-major covariance table of the parameters.</param>
/// <param name="Chi2">The weighted sum of squared residuals.</param>
/// <param name="Dof">The number of data points minus the number of parameters.</param>
/// <param name="Scale">The factor applied to the covariance; 1 unless scaling was asked for.</param>
public sealed record FitResult(double[] Parameters, double[] Covariance, double Chi2, long Dof, double Scale);

[StructLayout(LayoutKind.Sequential)]
internal struct FitNative
{
    public double Chi2;
    public nuint Dof;
    public double Scale;
}

/// <summary>The line of the BCES method.</summary>
public enum BcesLine
{
    /// <summary>The line of y on x.</summary>
    YOnX = 0,
    /// <summary>The line of x on y.</summary>
    XOnY = 1,
    /// <summary>The bisector of the two lines.</summary>
    Bisector = 2,
    /// <summary>The orthogonal line.</summary>
    Orthogonal = 3,
}

/// <summary>The result of a line fit by the BCES method.</summary>
/// <param name="Parameters">The parameters [a, b] of y = a + b x.</param>
/// <param name="Covariance">The row-major 2 by 2 covariance of the parameters.</param>
/// <param name="MeanX">The mean of x.</param>
/// <param name="MeanY">The mean of y.</param>
/// <param name="IntrinsicVariance">The intrinsic variance in y squared; it can be negative.</param>
public sealed record BcesResult(double[] Parameters, double[] Covariance, double MeanX, double MeanY, double IntrinsicVariance);

/// <summary>The result of a line fit with an intrinsic scatter found from chi squared.</summary>
/// <param name="Parameters">The parameters [a, b].</param>
/// <param name="Covariance">The row-major 2 by 2 covariance of the parameters.</param>
/// <param name="IntrinsicSd">The intrinsic scatter in y.</param>
/// <param name="Chi2">The chi squared at that scatter.</param>
/// <param name="Dof">The number of data points minus 2.</param>
public sealed record ScatterResult(double[] Parameters, double[] Covariance, double IntrinsicSd, double Chi2, long Dof);

/// <summary>The result of a maximum likelihood line fit with intrinsic scatter.</summary>
/// <param name="Parameters">The parameters [a, b].</param>
/// <param name="Covariance">The row-major 2 by 2 covariance of the parameters.</param>
/// <param name="IntrinsicSd">The intrinsic scatter in y.</param>
/// <param name="IntrinsicVariance">The intrinsic variance.</param>
/// <param name="IntrinsicVarianceSd">The standard deviation of the variance; NaN when there is none.</param>
/// <param name="LnLikelihood">The log likelihood at the maximum.</param>
public sealed record ScatterMlResult(double[] Parameters, double[] Covariance, double IntrinsicSd, double IntrinsicVariance, double IntrinsicVarianceSd, double LnLikelihood);

/// <summary>The options of the Bayesian line fit.</summary>
/// <param name="Components">The number of mixture components; 3 by default.</param>
/// <param name="BurnIn">The sweeps to drop; 5000 by default.</param>
/// <param name="Samples">The sweeps to keep; 20000 by default.</param>
/// <param name="Thin">Keep each Thin-th sweep; 1 by default.</param>
/// <param name="Seed">The seed of the generator; 0 by default.</param>
public sealed record BayesOptions(long Components = 3, long BurnIn = 5000, long Samples = 20000, long Thin = 1, ulong Seed = 0);

/// <summary>The result of the Bayesian line fit with upper limits.</summary>
/// <param name="Parameters">The posterior means of [a, b].</param>
/// <param name="Covariance">The row-major 2 by 2 posterior covariance.</param>
/// <param name="ScatterMean">The posterior mean of the intrinsic scatter.</param>
/// <param name="ScatterSd">The posterior standard deviation of the intrinsic scatter.</param>
/// <param name="Samples">The number of kept sweeps.</param>
/// <param name="Chain">The kept draws, three numbers per sweep; null when not asked for.</param>
public sealed record BayesResult(double[] Parameters, double[] Covariance, double ScatterMean, double ScatterSd, long Samples, double[]? Chain);

[StructLayout(LayoutKind.Sequential)]
internal struct BcesNative
{
    public double MeanX;
    public double MeanY;
    public double IntrinsicVariance;
}

[StructLayout(LayoutKind.Sequential)]
internal struct ScatterNative
{
    public double IntrinsicSd;
    public double Chi2;
    public nuint Dof;
}

[StructLayout(LayoutKind.Sequential)]
internal struct ScatterMlNative
{
    public double IntrinsicSd;
    public double IntrinsicVariance;
    public double IntrinsicVarianceSd;
    public double LnLikelihood;
}

[StructLayout(LayoutKind.Sequential)]
internal struct BayesOptionsNative
{
    public nuint Components;
    public nuint BurnIn;
    public nuint Samples;
    public nuint Thin;
    public ulong Seed;
}

[StructLayout(LayoutKind.Sequential)]
internal struct BayesNative
{
    public double ScatterMean;
    public double ScatterSd;
    public nuint Samples;
}

/// <summary>The error of a call of the C library.</summary>
public sealed class UncertainException : Exception
{
    /// <summary>Makes the exception.</summary>
    /// <param name="kind">The kind of error.</param>
    /// <param name="function">The name of the C function.</param>
    /// <param name="statusName">The status text of the C library.</param>
    public UncertainException(ErrorKind kind, string function, string statusName)
        : base($"{function} failed: {statusName}")
    {
        Kind = kind;
        Function = function;
        StatusName = statusName;
    }

    /// <summary>Makes the exception with a message.</summary>
    /// <param name="kind">The kind of error.</param>
    /// <param name="message">The message.</param>
    public UncertainException(ErrorKind kind, string message)
        : base(message)
    {
        Kind = kind;
        Function = string.Empty;
        StatusName = string.Empty;
    }

    /// <summary>Gets the byte position of a parse error; -1 for other errors.</summary>
    public int Position { get; init; } = -1;

    /// <summary>Gets the kind of error.</summary>
    public ErrorKind Kind { get; }

    /// <summary>Gets the name of the C function that failed.</summary>
    public string Function { get; }

    /// <summary>Gets the status text of the C library.</summary>
    public string StatusName { get; }
}

/// <summary>The result of a Monte Carlo run.</summary>
/// <param name="Mean">The mean.</param>
/// <param name="StdDev">The standard deviation.</param>
/// <param name="Low">The low end of the range.</param>
/// <param name="High">The high end of the range.</param>
/// <param name="Samples">The number of samples.</param>
public readonly record struct McResult(double Mean, double StdDev, double Low, double High, long Samples);

/// <summary>Your formula for Monte Carlo.</summary>
/// <param name="x">One number for each input; valid during the call.</param>
/// <returns>The result of the formula.</returns>
public delegate double McFunction(ReadOnlySpan<double> x);

[StructLayout(LayoutKind.Sequential)]
internal struct McNative
{
    public double Mean;
    public double StdDev;
    public double Low;
    public double High;
    public nuint Samples;
}
