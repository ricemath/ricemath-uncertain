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
