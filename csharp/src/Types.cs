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
