// The value type of the binding: one handle of the C library, with a method for each C function.
using System.Runtime.InteropServices;

namespace RiceMath.Uncertain;

/// <summary>A measured value with its uncertainty. It owns one handle of the C library.</summary>
public sealed unsafe partial class Uncertain : IDisposable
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

    internal static ErrorKind KindOf(int status) => ErrorKindOf(status);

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
        19 => ErrorKind.FormatNegativeUncertainty,
        20 => ErrorKind.FormatFailed,
        21 => ErrorKind.ParseError,
        22 => ErrorKind.CombineEmpty,
        23 => ErrorKind.CombineNonFinite,
        24 => ErrorKind.CombineInvalidUncertainty,
        25 => ErrorKind.CombineNotPositiveDefinite,
        26 => ErrorKind.CombineWorkTooSmall,
        27 => ErrorKind.InvalidOption,
        11 => ErrorKind.FitTooFewPoints,
        12 => ErrorKind.FitNonFinite,
        13 => ErrorKind.FitInvalidUncertainty,
        14 => ErrorKind.FitSingular,
        15 => ErrorKind.FitNotPositiveDefinite,
        16 => ErrorKind.FitWorkTooSmall,
        17 => ErrorKind.FitNoDegreesOfFreedom,
        18 => ErrorKind.FitNoConvergence,
        33 => ErrorKind.InexactInteger,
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

    /// <summary>Makes an exact whole number or refuses it. Int64.MinValue is exact; Int64.MaxValue is refused.</summary>
    /// <param name="value">The whole number.</param>
    /// <returns>A value with zero uncertainty.</returns>
    /// <exception cref="UncertainException">The whole number is not exact in a double.</exception>
    public static Uncertain ExactI64(long value)
    {
        Check(Native.rm_uncertain_exact_i64(value, out nint o), "rm_uncertain_exact_i64");
        return new Uncertain(o);
    }

    /// <summary>Makes an exact whole number with no caller conversion.</summary>
    /// <param name="value">The whole number.</param>
    /// <returns>A value with zero uncertainty.</returns>
    /// <exception cref="UncertainException">The whole number is not exact in a double.</exception>
    public static Uncertain Exact(long value) => ExactI64(value);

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

    private static void SameLength(string function, int n, params int[] lengths)
    {
        foreach (int length in lengths)
        {
            if (length != n)
            {
                throw new UncertainException(ErrorKind.DimensionMismatch, function, "dimension_mismatch");
            }
        }
    }

    private static FitResult MakeFit(double[] parameters, double[] cov, FitNative s) =>
        new(parameters, cov, s.Chi2, (long)s.Dof, s.Scale);

    /// <summary>Gives the work length, in numbers, of the polynomial and linear-model fits.</summary>
    /// <param name="p">The number of parameters.</param>
    /// <returns>p times p.</returns>
    public static long FitWorkLenNormal(int p)
    {
        Check(Native.rm_uncertain_fit_work_len_normal((nuint)p, out nuint o), "rm_uncertain_fit_work_len_normal");
        return (long)o;
    }

    /// <summary>Gives the work length, in numbers, of the generalised least squares fit.</summary>
    /// <param name="n">The number of data points.</param>
    /// <param name="p">The number of parameters.</param>
    /// <returns>n*n + n*p + n + p*p.</returns>
    public static long FitWorkLenGls(int n, int p)
    {
        Check(Native.rm_uncertain_fit_work_len_gls((nuint)n, (nuint)p, out nuint o), "rm_uncertain_fit_work_len_gls");
        return (long)o;
    }

    /// <summary>Fits the line y = a + b x to points that have an uncertainty in y only.</summary>
    /// <param name="x">The x values.</param>
    /// <param name="y">The y values.</param>
    /// <param name="sy">The standard deviations of y; each above zero.</param>
    /// <param name="scale">True to multiply the covariance by chi2 / dof; false for the plain call.</param>
    /// <returns>The parameters [a, b], their covariance and the statistics.</returns>
    public static FitResult FitLineWeighted(ReadOnlySpan<double> x, ReadOnlySpan<double> y, ReadOnlySpan<double> sy, bool scale = false)
    {
        SameLength("rm_uncertain_fit_line_weighted", x.Length, y.Length, sy.Length);
        double[] p = new double[2];
        double[] c = new double[4];
        FitNative s;
        fixed (double* px = x)
        fixed (double* py = y)
        fixed (double* ps = sy)
        fixed (double* pp = p)
        fixed (double* pc = c)
        {
            Check(Native.rm_uncertain_fit_line_weighted(px, py, ps, (nuint)x.Length, scale ? 1 : 0, pp, pc, out s), "rm_uncertain_fit_line_weighted");
        }

        return MakeFit(p, c, s);
    }

    /// <summary>Fits the line y = a + b x to points that have uncertainty in both coordinates.</summary>
    /// <param name="x">The x values.</param>
    /// <param name="y">The y values.</param>
    /// <param name="sx">The standard deviations of x; zero or above.</param>
    /// <param name="sy">The standard deviations of y; above zero.</param>
    /// <param name="rho">The correlation of the errors of each point; empty for none.</param>
    /// <param name="scale">True to multiply the covariance by chi2 / dof; false for the plain call.</param>
    /// <returns>The parameters [a, b], their covariance and the statistics.</returns>
    public static FitResult FitLineYork(ReadOnlySpan<double> x, ReadOnlySpan<double> y, ReadOnlySpan<double> sx, ReadOnlySpan<double> sy, ReadOnlySpan<double> rho = default, bool scale = false)
    {
        SameLength("rm_uncertain_fit_line_york", x.Length, y.Length, sx.Length, sy.Length);
        if (rho.Length != 0)
        {
            SameLength("rm_uncertain_fit_line_york", x.Length, rho.Length);
        }

        double[] p = new double[2];
        double[] c = new double[4];
        FitNative s;
        fixed (double* px = x)
        fixed (double* py = y)
        fixed (double* psx = sx)
        fixed (double* psy = sy)
        fixed (double* pr = rho)
        fixed (double* pp = p)
        fixed (double* pc = c)
        {
            Check(Native.rm_uncertain_fit_line_york(px, py, psx, psy, rho.Length == 0 ? null : pr, (nuint)x.Length, scale ? 1 : 0, pp, pc, out s), "rm_uncertain_fit_line_york");
        }

        return MakeFit(p, c, s);
    }

    /// <summary>Fits a polynomial to points that have an uncertainty in y.</summary>
    /// <param name="x">The x values.</param>
    /// <param name="y">The y values.</param>
    /// <param name="sy">The standard deviations of y; each above zero.</param>
    /// <param name="degree">The degree; the result has degree + 1 parameters, lowest power first.</param>
    /// <param name="scale">True to multiply the covariance by chi2 / dof; false for the plain call.</param>
    /// <returns>The parameters, their covariance and the statistics.</returns>
    public static FitResult FitPolynomial(ReadOnlySpan<double> x, ReadOnlySpan<double> y, ReadOnlySpan<double> sy, int degree, bool scale = false)
    {
        SameLength("rm_uncertain_fit_polynomial", x.Length, y.Length, sy.Length);
        if (degree < 0)
        {
            throw new UncertainException(ErrorKind.DimensionMismatch, "rm_uncertain_fit_polynomial", "dimension_mismatch");
        }

        int k = degree + 1;
        double[] p = new double[k];
        double[] c = new double[k * k];
        double[] w = new double[k * k];
        FitNative s;
        fixed (double* px = x)
        fixed (double* py = y)
        fixed (double* ps = sy)
        fixed (double* pp = p)
        fixed (double* pc = c)
        fixed (double* pw = w)
        {
            Check(Native.rm_uncertain_fit_polynomial(px, py, ps, (nuint)x.Length, (nuint)degree, scale ? 1 : 0, pp, pc, pw, (nuint)w.Length, out s), "rm_uncertain_fit_polynomial");
        }

        return MakeFit(p, c, s);
    }

    /// <summary>Fits a model that is linear in its parameters.</summary>
    /// <param name="design">The row-major design table, n by p.</param>
    /// <param name="p">The number of parameters.</param>
    /// <param name="y">The y values.</param>
    /// <param name="sy">The standard deviations of y; each above zero.</param>
    /// <param name="scale">True to multiply the covariance by chi2 / dof; false for the plain call.</param>
    /// <returns>The parameters, their covariance and the statistics.</returns>
    public static FitResult FitLinearModel(ReadOnlySpan<double> design, int p, ReadOnlySpan<double> y, ReadOnlySpan<double> sy, bool scale = false)
    {
        SameLength("rm_uncertain_fit_linear_model", y.Length, sy.Length);
        if (p < 1 || design.Length != y.Length * p)
        {
            throw new UncertainException(ErrorKind.DimensionMismatch, "rm_uncertain_fit_linear_model", "dimension_mismatch");
        }

        double[] r = new double[p];
        double[] c = new double[p * p];
        double[] w = new double[p * p];
        FitNative s;
        fixed (double* pd = design)
        fixed (double* py = y)
        fixed (double* ps = sy)
        fixed (double* pr = r)
        fixed (double* pc = c)
        fixed (double* pw = w)
        {
            Check(Native.rm_uncertain_fit_linear_model(pd, (nuint)p, py, ps, (nuint)y.Length, scale ? 1 : 0, pr, pc, pw, (nuint)w.Length, out s), "rm_uncertain_fit_linear_model");
        }

        return MakeFit(r, c, s);
    }

    /// <summary>Fits a linear model when the errors of the data points are correlated.</summary>
    /// <param name="design">The row-major design table, n by p.</param>
    /// <param name="p">The number of parameters.</param>
    /// <param name="y">The y values.</param>
    /// <param name="covY">The row-major covariance table of y, n by n.</param>
    /// <param name="scale">True to multiply the covariance by chi2 / dof; false for the plain call.</param>
    /// <returns>The parameters, their covariance and the statistics.</returns>
    public static FitResult FitGls(ReadOnlySpan<double> design, int p, ReadOnlySpan<double> y, ReadOnlySpan<double> covY, bool scale = false)
    {
        int n = y.Length;
        if (p < 1 || design.Length != n * p || covY.Length != n * n)
        {
            throw new UncertainException(ErrorKind.DimensionMismatch, "rm_uncertain_fit_gls", "dimension_mismatch");
        }

        double[] r = new double[p];
        double[] c = new double[p * p];
        double[] w = new double[FitWorkLenGls(n, p)];
        FitNative s;
        fixed (double* pd = design)
        fixed (double* py = y)
        fixed (double* pv = covY)
        fixed (double* pr = r)
        fixed (double* pc = c)
        fixed (double* pw = w)
        {
            Check(Native.rm_uncertain_fit_gls(pd, (nuint)p, py, pv, (nuint)n, scale ? 1 : 0, pr, pc, pw, (nuint)w.Length, out s), "rm_uncertain_fit_gls");
        }

        return MakeFit(r, c, s);
    }

    private static void FiveLengths(string function, int n, int sx, int sy, int rho, int yn)
    {
        SameLength(function, n, yn, sx, sy);
        if (rho != 0)
        {
            SameLength(function, n, rho);
        }
    }

    /// <summary>Fits a line by the BCES method (Akritas and Bershady 1996) with errors in both variables.</summary>
    /// <param name="x">The x values.</param>
    /// <param name="y">The y values.</param>
    /// <param name="sx">The standard deviations of x; zero or above.</param>
    /// <param name="sy">The standard deviations of y; zero or above.</param>
    /// <param name="rho">The correlation of the errors of each point; empty for none.</param>
    /// <param name="line">Which line to fit; Y on x by default.</param>
    /// <returns>The parameters [a, b], their covariance, the means and the intrinsic variance.</returns>
    public static BcesResult FitLineBces(ReadOnlySpan<double> x, ReadOnlySpan<double> y, ReadOnlySpan<double> sx, ReadOnlySpan<double> sy, ReadOnlySpan<double> rho = default, BcesLine line = BcesLine.YOnX)
    {
        FiveLengths("rm_uncertain_fit_line_bces", x.Length, sx.Length, sy.Length, rho.Length, y.Length);
        double[] p = new double[2];
        double[] c = new double[4];
        BcesNative s;
        fixed (double* px = x)
        fixed (double* py = y)
        fixed (double* psx = sx)
        fixed (double* psy = sy)
        fixed (double* pr = rho)
        fixed (double* pp = p)
        fixed (double* pc = c)
        {
            Check(Native.rm_uncertain_fit_line_bces(px, py, psx, psy, rho.Length == 0 ? null : pr, (nuint)x.Length, (int)line, pp, pc, out s), "rm_uncertain_fit_line_bces");
        }

        return new BcesResult(p, c, s.MeanX, s.MeanY, s.IntrinsicVariance);
    }

    private static double LineValue(bool likelihood, ReadOnlySpan<double> x, ReadOnlySpan<double> y, ReadOnlySpan<double> sx, ReadOnlySpan<double> sy, ReadOnlySpan<double> rho, ReadOnlySpan<double> parameters, double intrinsicSd)
    {
        string name = likelihood ? "rm_uncertain_line_ln_likelihood" : "rm_uncertain_line_chi2";
        FiveLengths(name, x.Length, sx.Length, sy.Length, rho.Length, y.Length);
        if (parameters.Length != 2)
        {
            throw new UncertainException(ErrorKind.DimensionMismatch, name, "dimension_mismatch");
        }

        double o;
        fixed (double* px = x)
        fixed (double* py = y)
        fixed (double* psx = sx)
        fixed (double* psy = sy)
        fixed (double* pr = rho)
        fixed (double* pp = parameters)
        {
            double* r = rho.Length == 0 ? null : pr;
            int st = likelihood
                ? Native.rm_uncertain_line_ln_likelihood(px, py, psx, psy, r, (nuint)x.Length, pp, intrinsicSd, out o)
                : Native.rm_uncertain_line_chi2(px, py, psx, psy, r, (nuint)x.Length, pp, intrinsicSd, out o);
            Check(st, name);
        }

        return o;
    }

    /// <summary>Gives chi squared of the line y = a + b x with an intrinsic scatter added to the errors of y.</summary>
    /// <param name="x">The x values.</param>
    /// <param name="y">The y values.</param>
    /// <param name="sx">The standard deviations of x.</param>
    /// <param name="sy">The standard deviations of y.</param>
    /// <param name="parameters">The parameters [a, b].</param>
    /// <param name="intrinsicSd">The intrinsic scatter in y; zero or above.</param>
    /// <param name="rho">The correlation of the errors of each point; empty for none.</param>
    /// <returns>Chi squared.</returns>
    public static double LineChi2(ReadOnlySpan<double> x, ReadOnlySpan<double> y, ReadOnlySpan<double> sx, ReadOnlySpan<double> sy, ReadOnlySpan<double> parameters, double intrinsicSd, ReadOnlySpan<double> rho = default) =>
        LineValue(false, x, y, sx, sy, rho, parameters, intrinsicSd);

    /// <summary>Gives the log likelihood of the line y = a + b x with an intrinsic scatter.</summary>
    /// <param name="x">The x values.</param>
    /// <param name="y">The y values.</param>
    /// <param name="sx">The standard deviations of x.</param>
    /// <param name="sy">The standard deviations of y.</param>
    /// <param name="parameters">The parameters [a, b].</param>
    /// <param name="intrinsicSd">The intrinsic scatter in y; zero or above.</param>
    /// <param name="rho">The correlation of the errors of each point; empty for none.</param>
    /// <returns>The log likelihood.</returns>
    public static double LineLnLikelihood(ReadOnlySpan<double> x, ReadOnlySpan<double> y, ReadOnlySpan<double> sx, ReadOnlySpan<double> sy, ReadOnlySpan<double> parameters, double intrinsicSd, ReadOnlySpan<double> rho = default) =>
        LineValue(true, x, y, sx, sy, rho, parameters, intrinsicSd);

    /// <summary>Fits a line and finds the intrinsic scatter that makes chi squared per degree of freedom 1.</summary>
    /// <param name="x">The x values.</param>
    /// <param name="y">The y values.</param>
    /// <param name="sx">The standard deviations of x.</param>
    /// <param name="sy">The standard deviations of y.</param>
    /// <param name="rho">The correlation of the errors of each point; empty for none.</param>
    /// <returns>The parameters, their covariance, the scatter, chi squared and the degrees of freedom.</returns>
    public static ScatterResult FitLineScatter(ReadOnlySpan<double> x, ReadOnlySpan<double> y, ReadOnlySpan<double> sx, ReadOnlySpan<double> sy, ReadOnlySpan<double> rho = default) =>
        ScatterCore(x, y, sx, sy, rho, null);

    /// <summary>Fits a line and finds the intrinsic scatter that gives a chosen chi squared.</summary>
    /// <param name="x">The x values.</param>
    /// <param name="y">The y values.</param>
    /// <param name="sx">The standard deviations of x.</param>
    /// <param name="sy">The standard deviations of y.</param>
    /// <param name="targetChi2">The chi squared to reach.</param>
    /// <param name="rho">The correlation of the errors of each point; empty for none.</param>
    /// <returns>The parameters, their covariance, the scatter, chi squared and the degrees of freedom.</returns>
    public static ScatterResult LineScatterAtChi2(ReadOnlySpan<double> x, ReadOnlySpan<double> y, ReadOnlySpan<double> sx, ReadOnlySpan<double> sy, double targetChi2, ReadOnlySpan<double> rho = default) =>
        ScatterCore(x, y, sx, sy, rho, targetChi2);

    private static ScatterResult ScatterCore(ReadOnlySpan<double> x, ReadOnlySpan<double> y, ReadOnlySpan<double> sx, ReadOnlySpan<double> sy, ReadOnlySpan<double> rho, double? targetChi2)
    {
        const string name = "rm_uncertain_fit_line_scatter";
        FiveLengths(name, x.Length, sx.Length, sy.Length, rho.Length, y.Length);
        double[] p = new double[2];
        double[] c = new double[4];
        ScatterNative s;
        fixed (double* px = x)
        fixed (double* py = y)
        fixed (double* psx = sx)
        fixed (double* psy = sy)
        fixed (double* pr = rho)
        fixed (double* pp = p)
        fixed (double* pc = c)
        {
            double* r = rho.Length == 0 ? null : pr;
            int st = targetChi2 is double t
                ? Native.rm_uncertain_line_scatter_at_chi2(px, py, psx, psy, r, (nuint)x.Length, t, pp, pc, out s)
                : Native.rm_uncertain_fit_line_scatter(px, py, psx, psy, r, (nuint)x.Length, pp, pc, out s);
            Check(st, name);
        }

        return new ScatterResult(p, c, s.IntrinsicSd, s.Chi2, (long)s.Dof);
    }

    /// <summary>Fits a line with an intrinsic scatter by maximum likelihood.</summary>
    /// <param name="x">The x values.</param>
    /// <param name="y">The y values.</param>
    /// <param name="sx">The standard deviations of x.</param>
    /// <param name="sy">The standard deviations of y.</param>
    /// <param name="rho">The correlation of the errors of each point; empty for none.</param>
    /// <returns>The parameters, their covariance, the scatter and the log likelihood.</returns>
    public static ScatterMlResult FitLineScatterMl(ReadOnlySpan<double> x, ReadOnlySpan<double> y, ReadOnlySpan<double> sx, ReadOnlySpan<double> sy, ReadOnlySpan<double> rho = default)
    {
        const string name = "rm_uncertain_fit_line_scatter_ml";
        FiveLengths(name, x.Length, sx.Length, sy.Length, rho.Length, y.Length);
        double[] p = new double[2];
        double[] c = new double[4];
        ScatterMlNative s;
        fixed (double* px = x)
        fixed (double* py = y)
        fixed (double* psx = sx)
        fixed (double* psy = sy)
        fixed (double* pr = rho)
        fixed (double* pp = p)
        fixed (double* pc = c)
        {
            Check(Native.rm_uncertain_fit_line_scatter_ml(px, py, psx, psy, rho.Length == 0 ? null : pr, (nuint)x.Length, pp, pc, out s), name);
        }

        return new ScatterMlResult(p, c, s.IntrinsicSd, s.IntrinsicVariance, s.IntrinsicVarianceSd, s.LnLikelihood);
    }

    /// <summary>Gives the work length, in numbers, of the Bayesian line fit.</summary>
    /// <param name="n">The number of points.</param>
    /// <param name="components">The number of mixture components.</param>
    /// <returns>4 n + 7 components.</returns>
    public static long LineBayesWorkLen(int n, int components)
    {
        Check(Native.rm_uncertain_line_bayes_work_len((nuint)n, (nuint)components, out nuint o), "rm_uncertain_line_bayes_work_len");
        return (long)o;
    }

    /// <summary>Fits a line by a Bayesian sampler (Kelly 2007) with errors in both variables and upper limits in y.</summary>
    /// <param name="x">The x values.</param>
    /// <param name="y">The y values.</param>
    /// <param name="sx">The standard deviations of x.</param>
    /// <param name="sy">The standard deviations of y; above zero for an upper limit.</param>
    /// <param name="rho">The correlation of the errors of each point; empty for none.</param>
    /// <param name="upperLimit">True for a point whose y is an upper limit; empty for none.</param>
    /// <param name="options">The options; null for the defaults.</param>
    /// <param name="keepChain">True to return the kept draws.</param>
    /// <returns>The posterior means and covariance of [a, b] and the scatter.</returns>
    public static BayesResult FitLineBayes(ReadOnlySpan<double> x, ReadOnlySpan<double> y, ReadOnlySpan<double> sx, ReadOnlySpan<double> sy, ReadOnlySpan<double> rho = default, ReadOnlySpan<bool> upperLimit = default, BayesOptions? options = null, bool keepChain = false)
    {
        const string name = "rm_uncertain_fit_line_bayes";
        FiveLengths(name, x.Length, sx.Length, sy.Length, rho.Length, y.Length);
        if (upperLimit.Length != 0)
        {
            SameLength(name, x.Length, upperLimit.Length);
        }

        BayesOptions o = options ?? new BayesOptions();
        if (o.Components < 0 || o.BurnIn < 0 || o.Samples < 0 || o.Thin < 0)
        {
            throw new UncertainException(ErrorKind.DimensionMismatch, name, "dimension_mismatch");
        }

        var native = new BayesOptionsNative { Components = (nuint)o.Components, BurnIn = (nuint)o.BurnIn, Samples = (nuint)o.Samples, Thin = (nuint)o.Thin, Seed = o.Seed };
        double[] work = new double[4 * x.Length + 7 * o.Components];
        double[]? chain = keepChain ? new double[3 * o.Samples] : null;
        byte[] flags = new byte[upperLimit.Length];
        for (int i = 0; i < flags.Length; i++)
        {
            flags[i] = upperLimit[i] ? (byte)1 : (byte)0;
        }

        double[] p = new double[2];
        double[] c = new double[4];
        BayesNative s;
        fixed (double* px = x)
        fixed (double* py = y)
        fixed (double* psx = sx)
        fixed (double* psy = sy)
        fixed (double* pr = rho)
        fixed (byte* pu = flags)
        fixed (double* pw = work)
        fixed (double* pch = chain)
        fixed (double* pp = p)
        fixed (double* pc = c)
        {
            Check(Native.rm_uncertain_fit_line_bayes(px, py, psx, psy, rho.Length == 0 ? null : pr, flags.Length == 0 ? null : pu, (nuint)x.Length, &native, pw, (nuint)work.Length, chain is null ? null : pch, (nuint)(chain?.Length ?? 0), pp, pc, out s), name);
        }

        if (chain is not null && (long)s.Samples < o.Samples)
        {
            Array.Resize(ref chain, 3 * (int)s.Samples);
        }

        return new BayesResult(p, c, s.ScatterMean, s.ScatterSd, (long)s.Samples, chain);
    }

    /// <summary>Predicts the value of a fitted line and its standard deviation at a new x.</summary>
    /// <param name="parameters">The parameters [a, b] of a line fit.</param>
    /// <param name="cov">The row-major 2 by 2 covariance of the parameters.</param>
    /// <param name="x">The new x.</param>
    /// <returns>The value and its standard deviation.</returns>
    public static (double Value, double StdDev) LinePredict(ReadOnlySpan<double> parameters, ReadOnlySpan<double> cov, double x)
    {
        if (parameters.Length != 2 || cov.Length != 4)
        {
            throw new UncertainException(ErrorKind.DimensionMismatch, "rm_uncertain_line_predict", "dimension_mismatch");
        }

        fixed (double* pp = parameters)
        fixed (double* pc = cov)
        {
            Check(Native.rm_uncertain_line_predict(pp, pc, x, out double v, out double sd), "rm_uncertain_line_predict");
            return (v, sd);
        }
    }

    /// <summary>Turns fitted parameters and their covariance into correlated values.</summary>
    /// <param name="parameters">The fitted parameters.</param>
    /// <param name="cov">The row-major covariance table, p by p.</param>
    /// <returns>One value for each parameter; later arithmetic keeps the correlation.</returns>
    public static Uncertain[] FitParameters(ReadOnlySpan<double> parameters, ReadOnlySpan<double> cov)
    {
        int n = parameters.Length;
        if ((long)n * n != cov.Length)
        {
            throw new UncertainException(ErrorKind.DimensionMismatch, "rm_uncertain_fit_parameters", "dimension_mismatch");
        }

        nint[] raw = new nint[n];
        fixed (double* pp = parameters)
        fixed (double* pc = cov)
        fixed (nint* o = raw)
        {
            Check(Native.rm_uncertain_fit_parameters(pp, pc, (nuint)n, o), "rm_uncertain_fit_parameters");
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
