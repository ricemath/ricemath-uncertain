// The value type of the binding: one handle of the C library, with a method for each C function.
using System.Runtime.InteropServices;

namespace RiceMath.Uncertain;

/// <summary>A measured value with its uncertainty. It owns one handle of the C library.</summary>
public sealed unsafe class Uncertain : IDisposable
{
    private nint handle;

    static Uncertain() => NativeLoader.Install();

    private Uncertain(nint handle) => this.handle = handle;

    /// <summary>Frees the handle if you did not.</summary>
    ~Uncertain() => Free();

    private nint Handle => handle != 0 ? handle : throw new ObjectDisposedException(nameof(Uncertain));

    private static nint Of(Uncertain value)
    {
        ArgumentNullException.ThrowIfNull(value);
        return value.Handle;
    }

    private void Free()
    {
        nint h = Interlocked.Exchange(ref handle, 0);
        if (h != 0)
        {
            Native.rm_uncertain_free(h);
        }
    }

    /// <summary>Frees the handle of the C library. Calling it again does nothing.</summary>
    public void Dispose()
    {
        Free();
        GC.SuppressFinalize(this);
    }

    internal static void Check(int status, string function)
    {
        if (status != 0)
        {
            string name = Marshal.PtrToStringUTF8(Native.rm_uncertain_status_name(status)) ?? "unknown";
            throw new UncertainException(ErrorKindOf(status), function, name);
        }
    }

    private static ErrorKind ErrorKindOf(int status) => status switch
    {
        1 => ErrorKind.InvalidStdDev,
        2 => ErrorKind.DimensionMismatch,
        3 => ErrorKind.NonFiniteCovariance,
        4 => ErrorKind.NotSymmetric,
        5 => ErrorKind.NullPointer,
        6 => ErrorKind.Panic,
        8 => ErrorKind.NotPositiveSemidefinite,
        9 => ErrorKind.VarIdExhausted,
        10 => ErrorKind.NotAnInput,
        _ => ErrorKind.UnknownError,
    };

    private delegate int UnaryFn(nint x, out nint o);

    private delegate int BinaryFn(nint a, nint b, out nint o);

    private Uncertain Unary(UnaryFn fn, string name)
    {
        Check(fn(Handle, out nint o), name);
        return new Uncertain(o);
    }

    private Uncertain Binary(BinaryFn fn, string name, Uncertain other)
    {
        Check(fn(Handle, Of(other), out nint o), name);
        return new Uncertain(o);
    }

    /// <summary>Makes an independent measured value.</summary>
    /// <param name="nominal">The best guess.</param>
    /// <param name="stdDev">The uncertainty, zero or more.</param>
    /// <returns>A new independent value.</returns>
    public static Uncertain NewInput(double nominal, double stdDev)
    {
        Check(Native.rm_uncertain_new(nominal, stdDev, out nint o), "rm_uncertain_new");
        return new Uncertain(o);
    }

    /// <summary>Makes a value with zero uncertainty.</summary>
    /// <param name="value">The number.</param>
    /// <returns>A new exact value.</returns>
    public static Uncertain Exact(double value)
    {
        Check(Native.rm_uncertain_exact(value, out nint o), "rm_uncertain_exact");
        return new Uncertain(o);
    }

    /// <summary>Makes a copy that keeps the correlations.</summary>
    /// <returns>A new value.</returns>
    public Uncertain Copy()
    {
        Check(Native.rm_uncertain_clone(Handle, out nint o), "rm_uncertain_clone");
        return new Uncertain(o);
    }

    /// <summary>Makes correlated values from nominals and a covariance table.</summary>
    /// <param name="nominals">The best guesses.</param>
    /// <param name="covariance">The row-major table, with nominals.Length squared numbers.</param>
    /// <returns>One value for each nominal.</returns>
    public static Uncertain[] CorrelatedValues(ReadOnlySpan<double> nominals, ReadOnlySpan<double> covariance)
    {
        int n = nominals.Length;
        if ((long)n * n != covariance.Length)
        {
            throw new UncertainException(ErrorKind.DimensionMismatch, "rm_uncertain_correlated_values", "dimension_mismatch");
        }

        nint[] raw = new nint[n];
        fixed (double* nom = nominals)
        fixed (double* cov = covariance)
        fixed (nint* o = raw)
        {
            Check(Native.rm_uncertain_correlated_values(nom, cov, (nuint)n, o), "rm_uncertain_correlated_values");
        }

        var result = new Uncertain[n];
        for (int i = 0; i < n; i++)
        {
            result[i] = new Uncertain(raw[i]);
        }

        return result;
    }

    /// <summary>Gives the covariance table of some values.</summary>
    /// <param name="values">The values.</param>
    /// <returns>The row-major table, with values.Length squared numbers.</returns>
    public static double[] CovarianceMatrix(ReadOnlySpan<Uncertain> values)
    {
        int n = values.Length;
        nint[] raw = new nint[n];
        for (int i = 0; i < n; i++)
        {
            raw[i] = Of(values[i]);
        }

        double[] result = new double[checked(n * n)];
        fixed (nint* v = raw)
        fixed (double* o = result)
        {
            Check(Native.rm_uncertain_covariance_matrix(v, (nuint)n, o), "rm_uncertain_covariance_matrix");
        }

        GC.KeepAlive(values.ToArray());
        return result;
    }

    private sealed class McState(McFunction function)
    {
        internal McFunction Function { get; } = function;

        internal Exception? Error { get; set; }
    }

    [System.Runtime.InteropServices.UnmanagedCallersOnly(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    private static double McTrampoline(double* x, nuint n, nint userData)
    {
        var state = (McState)GCHandle.FromIntPtr(userData).Target!;
        if (state.Error is not null)
        {
            return double.NaN;
        }

        try
        {
            return state.Function(new ReadOnlySpan<double>(x, checked((int)n)));
        }
#pragma warning disable CA1031 // The exception must not cross the C call; it is thrown again after the call.
        catch (Exception e)
#pragma warning restore CA1031
        {
            state.Error = e;
            return double.NaN;
        }
    }

    /// <summary>Tries many random inputs through your formula.</summary>
    /// <param name="inputs">The inputs of the formula.</param>
    /// <param name="f">Your formula. It gets one number for each input.</param>
    /// <param name="samples">How many samples to try.</param>
    /// <param name="seed">The start of the random numbers.</param>
    /// <returns>The result of the trials.</returns>
    public static McResult MonteCarlo(ReadOnlySpan<Uncertain> inputs, McFunction f, long samples, ulong seed)
    {
        ArgumentNullException.ThrowIfNull(f);
        ArgumentOutOfRangeException.ThrowIfNegative(samples);
        int n = inputs.Length;
        nint[] raw = new nint[n];
        for (int i = 0; i < n; i++)
        {
            raw[i] = Of(inputs[i]);
        }

        var state = new McState(f);
        GCHandle gc = GCHandle.Alloc(state);
        try
        {
            McNative native;
            int status;
            fixed (nint* p = raw)
            {
                nint fn = (nint)(delegate* unmanaged[Cdecl]<double*, nuint, nint, double>)&McTrampoline;
                status = Native.rm_uncertain_monte_carlo(p, (nuint)n, fn, GCHandle.ToIntPtr(gc), (nuint)samples, seed, out native);
            }

            if (state.Error is not null)
            {
                System.Runtime.ExceptionServices.ExceptionDispatchInfo.Capture(state.Error).Throw();
            }

            Check(status, "rm_uncertain_monte_carlo");
            return new McResult(native.Mean, native.StdDev, native.Low, native.High, (long)native.Samples);
        }
        finally
        {
            gc.Free();
            GC.KeepAlive(inputs.ToArray());
        }
    }

    /// <summary>Gives the version of the C library.</summary>
    /// <returns>The version text.</returns>
    public static string Version()
    {
        NativeLoader.Install();
        return Marshal.PtrToStringUTF8(Native.rm_uncertain_version()) ?? "unknown";
    }

    /// <summary>Applies the C function <c>rm_uncertain_neg</c> to this value.</summary>
    /// <returns>A new value.</returns>
    public Uncertain Neg() => Unary(Native.rm_uncertain_neg, "rm_uncertain_neg");

    /// <summary>Applies the C function <c>rm_uncertain_exp</c> to this value.</summary>
    /// <returns>A new value.</returns>
    public Uncertain Exp() => Unary(Native.rm_uncertain_exp, "rm_uncertain_exp");

    /// <summary>Applies the C function <c>rm_uncertain_exp2</c> to this value.</summary>
    /// <returns>A new value.</returns>
    public Uncertain Exp2() => Unary(Native.rm_uncertain_exp2, "rm_uncertain_exp2");

    /// <summary>Applies the C function <c>rm_uncertain_exp_m1</c> to this value.</summary>
    /// <returns>A new value.</returns>
    public Uncertain ExpM1() => Unary(Native.rm_uncertain_exp_m1, "rm_uncertain_exp_m1");

    /// <summary>Applies the C function <c>rm_uncertain_ln</c> to this value.</summary>
    /// <returns>A new value.</returns>
    public Uncertain Ln() => Unary(Native.rm_uncertain_ln, "rm_uncertain_ln");

    /// <summary>Applies the C function <c>rm_uncertain_ln_1p</c> to this value.</summary>
    /// <returns>A new value.</returns>
    public Uncertain Ln1p() => Unary(Native.rm_uncertain_ln_1p, "rm_uncertain_ln_1p");

    /// <summary>Applies the C function <c>rm_uncertain_log10</c> to this value.</summary>
    /// <returns>A new value.</returns>
    public Uncertain Log10() => Unary(Native.rm_uncertain_log10, "rm_uncertain_log10");

    /// <summary>Applies the C function <c>rm_uncertain_log2</c> to this value.</summary>
    /// <returns>A new value.</returns>
    public Uncertain Log2() => Unary(Native.rm_uncertain_log2, "rm_uncertain_log2");

    /// <summary>Applies the C function <c>rm_uncertain_sqrt</c> to this value.</summary>
    /// <returns>A new value.</returns>
    public Uncertain Sqrt() => Unary(Native.rm_uncertain_sqrt, "rm_uncertain_sqrt");

    /// <summary>Applies the C function <c>rm_uncertain_cbrt</c> to this value.</summary>
    /// <returns>A new value.</returns>
    public Uncertain Cbrt() => Unary(Native.rm_uncertain_cbrt, "rm_uncertain_cbrt");

    /// <summary>Applies the C function <c>rm_uncertain_sin</c> to this value.</summary>
    /// <returns>A new value.</returns>
    public Uncertain Sin() => Unary(Native.rm_uncertain_sin, "rm_uncertain_sin");

    /// <summary>Applies the C function <c>rm_uncertain_cos</c> to this value.</summary>
    /// <returns>A new value.</returns>
    public Uncertain Cos() => Unary(Native.rm_uncertain_cos, "rm_uncertain_cos");

    /// <summary>Applies the C function <c>rm_uncertain_tan</c> to this value.</summary>
    /// <returns>A new value.</returns>
    public Uncertain Tan() => Unary(Native.rm_uncertain_tan, "rm_uncertain_tan");

    /// <summary>Applies the C function <c>rm_uncertain_asin</c> to this value.</summary>
    /// <returns>A new value.</returns>
    public Uncertain Asin() => Unary(Native.rm_uncertain_asin, "rm_uncertain_asin");

    /// <summary>Applies the C function <c>rm_uncertain_acos</c> to this value.</summary>
    /// <returns>A new value.</returns>
    public Uncertain Acos() => Unary(Native.rm_uncertain_acos, "rm_uncertain_acos");

    /// <summary>Applies the C function <c>rm_uncertain_atan</c> to this value.</summary>
    /// <returns>A new value.</returns>
    public Uncertain Atan() => Unary(Native.rm_uncertain_atan, "rm_uncertain_atan");

    /// <summary>Applies the C function <c>rm_uncertain_sinh</c> to this value.</summary>
    /// <returns>A new value.</returns>
    public Uncertain Sinh() => Unary(Native.rm_uncertain_sinh, "rm_uncertain_sinh");

    /// <summary>Applies the C function <c>rm_uncertain_cosh</c> to this value.</summary>
    /// <returns>A new value.</returns>
    public Uncertain Cosh() => Unary(Native.rm_uncertain_cosh, "rm_uncertain_cosh");

    /// <summary>Applies the C function <c>rm_uncertain_tanh</c> to this value.</summary>
    /// <returns>A new value.</returns>
    public Uncertain Tanh() => Unary(Native.rm_uncertain_tanh, "rm_uncertain_tanh");

    /// <summary>Applies the C function <c>rm_uncertain_asinh</c> to this value.</summary>
    /// <returns>A new value.</returns>
    public Uncertain Asinh() => Unary(Native.rm_uncertain_asinh, "rm_uncertain_asinh");

    /// <summary>Applies the C function <c>rm_uncertain_acosh</c> to this value.</summary>
    /// <returns>A new value.</returns>
    public Uncertain Acosh() => Unary(Native.rm_uncertain_acosh, "rm_uncertain_acosh");

    /// <summary>Applies the C function <c>rm_uncertain_atanh</c> to this value.</summary>
    /// <returns>A new value.</returns>
    public Uncertain Atanh() => Unary(Native.rm_uncertain_atanh, "rm_uncertain_atanh");

    /// <summary>Applies the C function <c>rm_uncertain_abs</c> to this value.</summary>
    /// <returns>A new value.</returns>
    public Uncertain Abs() => Unary(Native.rm_uncertain_abs, "rm_uncertain_abs");

    /// <summary>Applies the C function <c>rm_uncertain_erf</c> to this value.</summary>
    /// <returns>A new value.</returns>
    public Uncertain Erf() => Unary(Native.rm_uncertain_erf, "rm_uncertain_erf");

    /// <summary>Applies the C function <c>rm_uncertain_erfc</c> to this value.</summary>
    /// <returns>A new value.</returns>
    public Uncertain Erfc() => Unary(Native.rm_uncertain_erfc, "rm_uncertain_erfc");

    /// <summary>Applies the C function <c>rm_uncertain_gamma</c> to this value.</summary>
    /// <returns>A new value.</returns>
    public Uncertain Gamma() => Unary(Native.rm_uncertain_gamma, "rm_uncertain_gamma");

    /// <summary>Applies the C function <c>rm_uncertain_add</c> to this value and <paramref name="other"/>.</summary>
    /// <param name="other">The second value.</param>
    /// <returns>A new value.</returns>
    public Uncertain Add(Uncertain other) => Binary(Native.rm_uncertain_add, "rm_uncertain_add", other);

    /// <summary>Applies the C function <c>rm_uncertain_sub</c> to this value and <paramref name="other"/>.</summary>
    /// <param name="other">The second value.</param>
    /// <returns>A new value.</returns>
    public Uncertain Sub(Uncertain other) => Binary(Native.rm_uncertain_sub, "rm_uncertain_sub", other);

    /// <summary>Applies the C function <c>rm_uncertain_mul</c> to this value and <paramref name="other"/>.</summary>
    /// <param name="other">The second value.</param>
    /// <returns>A new value.</returns>
    public Uncertain Mul(Uncertain other) => Binary(Native.rm_uncertain_mul, "rm_uncertain_mul", other);

    /// <summary>Applies the C function <c>rm_uncertain_div</c> to this value and <paramref name="other"/>.</summary>
    /// <param name="other">The second value.</param>
    /// <returns>A new value.</returns>
    public Uncertain Div(Uncertain other) => Binary(Native.rm_uncertain_div, "rm_uncertain_div", other);

    /// <summary>Applies the C function <c>rm_uncertain_pow</c> to this value and <paramref name="other"/>.</summary>
    /// <param name="other">The second value.</param>
    /// <returns>A new value.</returns>
    public Uncertain Pow(Uncertain other) => Binary(Native.rm_uncertain_pow, "rm_uncertain_pow", other);

    /// <summary>Applies the C function <c>rm_uncertain_atan2</c> to this value and <paramref name="other"/>.</summary>
    /// <param name="other">The second value.</param>
    /// <returns>A new value.</returns>
    public Uncertain Atan2(Uncertain other) => Binary(Native.rm_uncertain_atan2, "rm_uncertain_atan2", other);

    /// <summary>Applies the C function <c>rm_uncertain_hypot</c> to this value and <paramref name="other"/>.</summary>
    /// <param name="other">The second value.</param>
    /// <returns>A new value.</returns>
    public Uncertain Hypot(Uncertain other) => Binary(Native.rm_uncertain_hypot, "rm_uncertain_hypot", other);

    /// <summary>Calls the C function <c>rm_uncertain_nominal</c>.</summary>
    /// <returns>The number.</returns>
    public double Nominal()
    {
        Check(Native.rm_uncertain_nominal(Handle, out double o), "rm_uncertain_nominal");
        return o;
    }

    /// <summary>Calls the C function <c>rm_uncertain_std_dev</c>.</summary>
    /// <returns>The number.</returns>
    public double StdDev()
    {
        Check(Native.rm_uncertain_std_dev(Handle, out double o), "rm_uncertain_std_dev");
        return o;
    }

    /// <summary>Calls the C function <c>rm_uncertain_variance</c>.</summary>
    /// <returns>The number.</returns>
    public double Variance()
    {
        Check(Native.rm_uncertain_variance(Handle, out double o), "rm_uncertain_variance");
        return o;
    }

    /// <summary>Calls the C function <c>rm_uncertain_derivative</c>.</summary>
    /// <param name="other">The second value.</param>
    /// <returns>The number.</returns>
    public double Derivative(Uncertain other)
    {
        Check(Native.rm_uncertain_derivative(Handle, Of(other), out double o), "rm_uncertain_derivative");
        return o;
    }

    /// <summary>Calls the C function <c>rm_uncertain_covariance</c>.</summary>
    /// <param name="other">The second value.</param>
    /// <returns>The number.</returns>
    public double Covariance(Uncertain other)
    {
        Check(Native.rm_uncertain_covariance(Handle, Of(other), out double o), "rm_uncertain_covariance");
        return o;
    }

    /// <summary>Calls the C function <c>rm_uncertain_correlation</c>.</summary>
    /// <param name="other">The second value.</param>
    /// <returns>The number.</returns>
    public double Correlation(Uncertain other)
    {
        Check(Native.rm_uncertain_correlation(Handle, Of(other), out double o), "rm_uncertain_correlation");
        return o;
    }

    /// <summary>Calls the C function <c>rm_uncertain_log</c>.</summary>
    /// <param name="baseValue">The number.</param>
    /// <returns>A new value.</returns>
    public Uncertain Log(double baseValue)
    {
        Check(Native.rm_uncertain_log(Handle, baseValue, out nint o), "rm_uncertain_log");
        return new Uncertain(o);
    }

    /// <summary>Calls the C function <c>rm_uncertain_powf</c>.</summary>
    /// <param name="exponent">The number.</param>
    /// <returns>A new value.</returns>
    public Uncertain Powf(double exponent)
    {
        Check(Native.rm_uncertain_powf(Handle, exponent, out nint o), "rm_uncertain_powf");
        return new Uncertain(o);
    }

    /// <summary>Calls the C function <c>rm_uncertain_powi</c>.</summary>
    /// <param name="exponent">The number.</param>
    /// <returns>A new value.</returns>
    public Uncertain Powi(int exponent)
    {
        Check(Native.rm_uncertain_powi(Handle, exponent, out nint o), "rm_uncertain_powi");
        return new Uncertain(o);
    }
}
