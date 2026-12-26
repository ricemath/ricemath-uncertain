// The ratio interval of a quotient, over the C library.
using System.Runtime.InteropServices;

namespace RiceMath.Uncertain;

/// <summary>The kind of a ratio interval.</summary>
public enum RatioKind
{
    /// <summary>Every ratio r with Low &lt;= r &lt;= High.</summary>
    Bounded = 0,

    /// <summary>Every ratio r &lt;= Low or r &gt;= High. This is not a range.</summary>
    Outside = 1,

    /// <summary>Every ratio r &lt;= High; Low is null.</summary>
    AtMost = 2,

    /// <summary>Every ratio r &gt;= Low; High is null.</summary>
    AtLeast = 3,

    /// <summary>Every ratio; Low and High are null.</summary>
    Unlimited = 4,
}

/// <summary>The ratio interval: a kind and two limits. A limit that does not exist is null.</summary>
/// <param name="Kind">The kind.</param>
/// <param name="Low">The low limit, or null.</param>
/// <param name="High">The high limit, or null.</param>
public readonly record struct RatioResult(RatioKind Kind, double? Low, double? High);

[StructLayout(LayoutKind.Sequential)]
internal struct RatioNative
{
    public int Kind;
    public double Low;
    public double High;
}

public sealed partial class Uncertain
{
    private static RatioResult ReadRatio(in RatioNative r) =>
        new((RatioKind)r.Kind, double.IsNaN(r.Low) ? null : r.Low, double.IsNaN(r.High) ? null : r.High);

    /// <summary>Gives the ratio interval of a / b at the factor k. Divide two exact numbers for an exact fraction.</summary>
    /// <param name="a">The numerator.</param>
    /// <param name="uA">Its standard deviation.</param>
    /// <param name="b">The denominator.</param>
    /// <param name="uB">Its standard deviation.</param>
    /// <param name="correlation">Their correlation, from -1 to 1.</param>
    /// <param name="k">The factor.</param>
    /// <returns>The kind and the limits; a limit that does not exist is null.</returns>
    public static RatioResult RatioInterval(double a, double uA, double b, double uB, double correlation, double k)
    {
        Check(Native.rm_uncertain_ratio_interval(a, uA, b, uB, correlation, k, out RatioNative r), "rm_uncertain_ratio_interval");
        return ReadRatio(r);
    }

    /// <summary>Gives the ratio interval of a / b for two values of this library; shared inputs set the correlation.</summary>
    /// <param name="a">The numerator.</param>
    /// <param name="b">The denominator.</param>
    /// <param name="k">The factor.</param>
    /// <returns>The kind and the limits; a limit that does not exist is null.</returns>
    public static RatioResult RatioIntervalOf(Uncertain a, Uncertain b, double k)
    {
        nint ha = Of(a);
        nint hb = Of(b);
        Check(Native.rm_uncertain_ratio_interval_of(ha, hb, k, out RatioNative r), "rm_uncertain_ratio_interval_of");
        GC.KeepAlive(a);
        GC.KeepAlive(b);
        return ReadRatio(r);
    }
}
