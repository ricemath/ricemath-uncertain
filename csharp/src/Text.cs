// Text forms of a value with uncertainty, and the weighted mean.
using System.Runtime.InteropServices;
using System.Text;

namespace RiceMath.Uncertain;

/// <summary>How the value and the uncertainty are joined.</summary>
public enum TextStyle
{
    /// <summary>The form 1.234+/-0.056.</summary>
    PlusMinus = 0,

    /// <summary>The form 1.234 ± 0.056.</summary>
    PlusMinusSign = 1,

    /// <summary>The form 1.234(56).</summary>
    Parenthesis = 2,

    /// <summary>The form 1.234 \pm 0.056.</summary>
    Latex = 3,

    /// <summary>The form 1.234 ± 4.5 %.</summary>
    Percent = 4,
}

/// <summary>When the text has an exponent.</summary>
public enum TextExponent
{
    /// <summary>Only for very small and very large numbers.</summary>
    Auto = 0,

    /// <summary>Never.</summary>
    Never = 1,

    /// <summary>Always.</summary>
    Always = 2,

    /// <summary>Always, as a multiple of 3.</summary>
    Engineering = 3,
}

/// <summary>The options of the text form of a value with uncertainty.</summary>
/// <param name="Digits">The significant digits of the uncertainty: 1, 2 or 3; 0 means 2.</param>
/// <param name="Style">The joining style.</param>
/// <param name="Exponent">The exponent rule.</param>
/// <param name="AlwaysSign">True to write a plus sign for values of 0 or more.</param>
public readonly record struct TextOptions(int Digits = 2, TextStyle Style = TextStyle.PlusMinus, TextExponent Exponent = TextExponent.Auto, bool AlwaysSign = false);

/// <summary>The result of a weighted mean.</summary>
/// <param name="Mean">The combined value.</param>
/// <param name="UInternal">The uncertainty from the input uncertainties alone.</param>
/// <param name="Chi2">Chi squared of the inputs about the mean.</param>
/// <param name="Dof">The number of inputs minus one.</param>
/// <param name="BirgeRatio">The Birge ratio.</param>
/// <param name="UExternal">The uncertainty to quote.</param>
public readonly record struct CombineResult(double Mean, double UInternal, double Chi2, long Dof, double BirgeRatio, double UExternal);

[StructLayout(LayoutKind.Sequential)]
internal struct FormatNative
{
    public int Digits;
    public int Style;
    public int Exponent;
    public int AlwaysSign;
}

[StructLayout(LayoutKind.Sequential)]
internal struct CombineNative
{
    public double Mean;
    public double UInternal;
    public double Chi2;
    public nuint Dof;
    public double BirgeRatio;
    public double UExternal;
}

public sealed unsafe partial class Uncertain
{
    private static FormatNative ToNative(TextOptions o) =>
        new() { Digits = o.Digits == 0 ? 2 : o.Digits, Style = (int)o.Style, Exponent = (int)o.Exponent, AlwaysSign = o.AlwaysSign ? 1 : 0 };

    private delegate int FormatFn(in FormatNative o, byte* buf, nuint cap, out nuint needed);

    private static string Text(FormatFn fn, TextOptions options, string name)
    {
        NativeLoader.Install();
        FormatNative o = ToNative(options);
        Check(fn(in o, null, 0, out nuint needed), name);
        byte[] buf = new byte[(int)needed + 1];
        fixed (byte* p = buf)
        {
            Check(fn(in o, p, (nuint)buf.Length, out needed), name);
        }

        return Encoding.UTF8.GetString(buf, 0, (int)needed);
    }

    /// <summary>Writes a value and its uncertainty as text, for example 1.234+/-0.056.</summary>
    /// <param name="value">The value.</param>
    /// <param name="uncertainty">The standard deviation; zero or above.</param>
    /// <param name="options">The options; null for two digits and the plus-minus form.</param>
    /// <returns>The text in UTF-8, as a string.</returns>
    public static string Format(double value, double uncertainty, TextOptions? options = null) =>
        Text((in FormatNative o, byte* b, nuint c, out nuint n) => Native.rm_uncertain_format(value, uncertainty, in o, b, c, out n), options ?? default, "rm_uncertain_format");

    /// <summary>Writes a float value and its uncertainty as text.</summary>
    /// <param name="value">The value.</param>
    /// <param name="uncertainty">The standard deviation; zero or above.</param>
    /// <param name="options">The options; null for the default.</param>
    /// <returns>The text.</returns>
    public static string FormatF32(float value, float uncertainty, TextOptions? options = null) =>
        Text((in FormatNative o, byte* b, nuint c, out nuint n) => Native.rm_uncertain_format_f32(value, uncertainty, in o, b, c, out n), options ?? default, "rm_uncertain_format_f32");

    /// <summary>Reads text such as 1.234(56) or 1.234 +/- 0.056.</summary>
    /// <param name="text">The text.</param>
    /// <param name="impliedLastDigit">True to give a plain number the uncertainty 1 at its last digit.</param>
    /// <returns>The value and the uncertainty.</returns>
    /// <exception cref="UncertainException">The text is not valid; <c>Position</c> is the byte position.</exception>
    public static (double Value, double Uncertainty) Parse(string text, bool impliedLastDigit = false)
    {
        NativeLoader.Install();
        byte[] bytes = Encoding.UTF8.GetBytes(text);
        fixed (byte* p = bytes)
        {
            int status = Native.rm_uncertain_parse(p, (nuint)bytes.Length, impliedLastDigit ? 1 : 0, out double v, out double u, out int kind, out nuint pos);
            if (status == 21)
            {
                throw new UncertainException(ErrorKind.ParseError, $"rm_uncertain_parse failed: parse_error {kind} at byte {pos}") { Position = (int)pos };
            }

            Check(status, "rm_uncertain_parse");
            return (v, u);
        }
    }

    /// <summary>Writes this value and its standard deviation as text, with the default options.</summary>
    /// <returns>The text, for example 1.234+/-0.056.</returns>
    public override string ToString() => Format(Nominal(), StdDev());

    /// <summary>Writes this value as text with a format text: an optional digit 1 to 3, then a style letter
    /// (p plus-minus, s sign, b parenthesis, l LaTeX, c percent), then an exponent letter (n never, a always,
    /// e engineering), then + for a plus sign. An empty text gives the default.</summary>
    /// <param name="format">The format text.</param>
    /// <returns>The text.</returns>
    public string ToString(string? format)
    {
        var o = new TextOptions();
        foreach (char c in format ?? string.Empty)
        {
            o = c switch
            {
                >= '1' and <= '3' => o with { Digits = c - '0' },
                'p' => o with { Style = TextStyle.PlusMinus },
                's' => o with { Style = TextStyle.PlusMinusSign },
                'b' => o with { Style = TextStyle.Parenthesis },
                'l' => o with { Style = TextStyle.Latex },
                'c' => o with { Style = TextStyle.Percent },
                'n' => o with { Exponent = TextExponent.Never },
                'a' => o with { Exponent = TextExponent.Always },
                'e' => o with { Exponent = TextExponent.Engineering },
                '+' => o with { AlwaysSign = true },
                _ => throw new FormatException($"unknown format letter '{c}'"),
            };
        }

        return Format(Nominal(), StdDev(), o);
    }

    private static CombineResult MakeCombine(CombineNative s) =>
        new(s.Mean, s.UInternal, s.Chi2, (long)s.Dof, s.BirgeRatio, s.UExternal);

    /// <summary>Combines measurements by inverse-variance weights; the quoted uncertainty is UInternal times the Birge ratio.</summary>
    /// <param name="values">The measured values.</param>
    /// <param name="u">The standard deviations; each above zero.</param>
    /// <returns>The mean and its statistics.</returns>
    public static CombineResult WeightedMean(ReadOnlySpan<double> values, ReadOnlySpan<double> u)
    {
        SameLength("rm_uncertain_weighted_mean", values.Length, u.Length);
        CombineNative s;
        fixed (double* pv = values)
        fixed (double* pu = u)
        {
            Check(Native.rm_uncertain_weighted_mean(pv, pu, (nuint)values.Length, out s), "rm_uncertain_weighted_mean");
        }

        return MakeCombine(s);
    }

    /// <summary>As <c>WeightedMean</c>, but the quoted uncertainty is UInternal times the larger of 1 and the Birge ratio.</summary>
    /// <param name="values">The measured values.</param>
    /// <param name="u">The standard deviations; each above zero.</param>
    /// <returns>The mean and its statistics.</returns>
    public static CombineResult WeightedMeanScaled(ReadOnlySpan<double> values, ReadOnlySpan<double> u)
    {
        SameLength("rm_uncertain_weighted_mean_scaled", values.Length, u.Length);
        CombineNative s;
        fixed (double* pv = values)
        fixed (double* pu = u)
        {
            Check(Native.rm_uncertain_weighted_mean_scaled(pv, pu, (nuint)values.Length, out s), "rm_uncertain_weighted_mean_scaled");
        }

        return MakeCombine(s);
    }

    /// <summary>Gives the work length, in numbers, of the correlated weighted mean.</summary>
    /// <param name="n">The number of values.</param>
    /// <returns>n*n + 2*n.</returns>
    public static long CombineWorkLen(int n)
    {
        Check(Native.rm_uncertain_combine_work_len((nuint)n, out nuint o), "rm_uncertain_combine_work_len");
        return (long)o;
    }

    /// <summary>Combines measurements that have a covariance table.</summary>
    /// <param name="values">The measured values.</param>
    /// <param name="cov">The row-major covariance table, n by n.</param>
    /// <returns>The mean and its statistics.</returns>
    public static CombineResult WeightedMeanCorrelated(ReadOnlySpan<double> values, ReadOnlySpan<double> cov)
    {
        int n = values.Length;
        if ((long)n * n != cov.Length)
        {
            throw new UncertainException(ErrorKind.DimensionMismatch, "rm_uncertain_weighted_mean_correlated", "dimension_mismatch");
        }

        double[] work = new double[CombineWorkLen(n)];
        CombineNative s;
        fixed (double* pv = values)
        fixed (double* pc = cov)
        fixed (double* pw = work)
        {
            Check(Native.rm_uncertain_weighted_mean_correlated(pv, pc, (nuint)n, pw, (nuint)work.Length, out s), "rm_uncertain_weighted_mean_correlated");
        }

        return MakeCombine(s);
    }

    /// <summary>Gives the weights of the inverse-variance mean; they sum to 1.</summary>
    /// <param name="u">The standard deviations; each above zero.</param>
    /// <returns>One weight for each input.</returns>
    public static double[] WeightsOfMean(ReadOnlySpan<double> u)
    {
        double[] w = new double[u.Length];
        fixed (double* pu = u)
        fixed (double* pw = w)
        {
            Check(Native.rm_uncertain_weights_of_mean(pu, (nuint)u.Length, pw), "rm_uncertain_weights_of_mean");
        }

        return w;
    }

    /// <summary>Tests whether two values agree within k standard deviations of their difference.</summary>
    /// <param name="a">The first value.</param>
    /// <param name="uA">Its standard deviation.</param>
    /// <param name="b">The second value.</param>
    /// <param name="uB">Its standard deviation.</param>
    /// <param name="correlation">Their correlation, from -1 to 1.</param>
    /// <param name="k">The factor, zero or above.</param>
    /// <returns>True when the values agree.</returns>
    public static bool AgreesWithin(double a, double uA, double b, double uB, double correlation, double k)
    {
        Check(Native.rm_uncertain_agrees_within(a, uA, b, uB, correlation, k, out int yes), "rm_uncertain_agrees_within");
        return yes != 0;
    }

    /// <summary>Combines values of this library; the result keeps the correlation to the inputs.</summary>
    /// <param name="values">The values.</param>
    /// <returns>The combined value and the statistics.</returns>
    public static (Uncertain Mean, CombineResult Stats) WeightedMeanOf(IReadOnlyList<Uncertain> values)
    {
        nint[] raw = new nint[values.Count];
        for (int i = 0; i < raw.Length; i++)
        {
            raw[i] = values[i].Handle;
        }

        fixed (nint* p = raw)
        {
            Check(Native.rm_uncertain_weighted_mean_of(p, (nuint)raw.Length, out nint o, out CombineNative s), "rm_uncertain_weighted_mean_of");
            GC.KeepAlive(values);
            return (new Uncertain(o), MakeCombine(s));
        }
    }
}
