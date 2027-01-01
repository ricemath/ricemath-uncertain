// Declarations of the C library functions. Each one is a source-generated P/Invoke.
using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;

namespace RiceMath.Uncertain;

internal static unsafe partial class Native
{
    internal const string Lib = "ricemath_uncertain_capi";

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial nint rm_uncertain_status_name(int status);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial nint rm_uncertain_version();

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_uncertain_new(double nominal, double stdDev, out nint o);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_uncertain_exact(double value, out nint o);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_uncertain_exact_i64(long value, out nint o);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial void rm_uncertain_free(nint x);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_uncertain_clone(nint x, out nint o);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_uncertain_neg(nint x, out nint o);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_uncertain_exp(nint x, out nint o);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_uncertain_exp2(nint x, out nint o);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_uncertain_exp_m1(nint x, out nint o);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_uncertain_ln(nint x, out nint o);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_uncertain_ln_1p(nint x, out nint o);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_uncertain_log10(nint x, out nint o);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_uncertain_log2(nint x, out nint o);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_uncertain_sqrt(nint x, out nint o);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_uncertain_cbrt(nint x, out nint o);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_uncertain_sin(nint x, out nint o);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_uncertain_cos(nint x, out nint o);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_uncertain_tan(nint x, out nint o);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_uncertain_asin(nint x, out nint o);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_uncertain_acos(nint x, out nint o);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_uncertain_atan(nint x, out nint o);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_uncertain_sinh(nint x, out nint o);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_uncertain_cosh(nint x, out nint o);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_uncertain_tanh(nint x, out nint o);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_uncertain_asinh(nint x, out nint o);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_uncertain_acosh(nint x, out nint o);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_uncertain_atanh(nint x, out nint o);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_uncertain_abs(nint x, out nint o);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_uncertain_erf(nint x, out nint o);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_uncertain_erfc(nint x, out nint o);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_uncertain_gamma(nint x, out nint o);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_uncertain_add(nint a, nint b, out nint o);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_uncertain_sub(nint a, nint b, out nint o);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_uncertain_mul(nint a, nint b, out nint o);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_uncertain_div(nint a, nint b, out nint o);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_uncertain_pow(nint a, nint b, out nint o);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_uncertain_atan2(nint a, nint b, out nint o);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_uncertain_hypot(nint a, nint b, out nint o);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_uncertain_nominal(nint x, out double o);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_uncertain_std_dev(nint x, out double o);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_uncertain_variance(nint x, out double o);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_uncertain_derivative(nint a, nint b, out double o);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_uncertain_covariance(nint a, nint b, out double o);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_uncertain_correlation(nint a, nint b, out double o);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_uncertain_log(nint x, double b, out nint o);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_uncertain_powf(nint x, double e, out nint o);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_uncertain_powi(nint x, int e, out nint o);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_uncertain_correlated_values(double* nominals, double* cov, nuint n, nint* o);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_uncertain_covariance_matrix(nint* values, nuint n, double* o);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_uncertain_monte_carlo(nint* inputs, nuint n, nint f, nint userData, nuint samples, ulong seed, out McNative o);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_uncertain_fit_work_len_normal(nuint p, out nuint o);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_uncertain_fit_work_len_gls(nuint n, nuint p, out nuint o);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_uncertain_fit_line_weighted(double* x, double* y, double* sy, nuint n, int scale, double* parameters, double* cov, out FitNative stats);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_uncertain_fit_line_york(double* x, double* y, double* sx, double* sy, double* rho, nuint n, int scale, double* parameters, double* cov, out FitNative stats);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_uncertain_fit_polynomial(double* x, double* y, double* sy, nuint n, nuint degree, int scale, double* parameters, double* cov, double* work, nuint workLen, out FitNative stats);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_uncertain_fit_linear_model(double* design, nuint p, double* y, double* sy, nuint n, int scale, double* parameters, double* cov, double* work, nuint workLen, out FitNative stats);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_uncertain_fit_gls(double* design, nuint p, double* y, double* covY, nuint n, int scale, double* parameters, double* cov, double* work, nuint workLen, out FitNative stats);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_uncertain_line_predict(double* parameters, double* cov, double x, out double value, out double stdDev);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_uncertain_fit_parameters(double* parameters, double* cov, nuint p, nint* o);


    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_uncertain_format(double value, double uncertainty, in FormatNative options, byte* buf, nuint cap, out nuint needed);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_uncertain_format_f32(float value, float uncertainty, in FormatNative options, byte* buf, nuint cap, out nuint needed);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_uncertain_parse(byte* text, nuint len, int impliedLastDigit, out double value, out double uncertainty, out int errKind, out nuint errPos);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_uncertain_weighted_mean(double* values, double* u, nuint n, out CombineNative o);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_uncertain_weighted_mean_scaled(double* values, double* u, nuint n, out CombineNative o);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_uncertain_combine_work_len(nuint n, out nuint o);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_uncertain_weighted_mean_correlated(double* values, double* cov, nuint n, double* work, nuint workLen, out CombineNative o);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_uncertain_weights_of_mean(double* u, nuint n, double* weights);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_uncertain_agrees_within(double a, double uA, double b, double uB, double correlation, double k, out int agrees);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_uncertain_ratio_interval(double a, double uA, double b, double uB, double correlation, double k, out RatioNative o);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_uncertain_ratio_interval_of(nint a, nint b, double k, out RatioNative o);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_uncertain_weighted_mean_of(nint* values, nuint n, out nint o, out CombineNative stats);
    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_uncertain_fit_line_bces(double* x, double* y, double* sx, double* sy, double* rho, nuint n, int line, double* parameters, double* cov, out BcesNative stats);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_uncertain_line_chi2(double* x, double* y, double* sx, double* sy, double* rho, nuint n, double* parameters, double intrinsicSd, out double o);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_uncertain_line_ln_likelihood(double* x, double* y, double* sx, double* sy, double* rho, nuint n, double* parameters, double intrinsicSd, out double o);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_uncertain_fit_line_scatter(double* x, double* y, double* sx, double* sy, double* rho, nuint n, double* parameters, double* cov, out ScatterNative o);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_uncertain_line_scatter_at_chi2(double* x, double* y, double* sx, double* sy, double* rho, nuint n, double targetChi2, double* parameters, double* cov, out ScatterNative o);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_uncertain_fit_line_scatter_ml(double* x, double* y, double* sx, double* sy, double* rho, nuint n, double* parameters, double* cov, out ScatterMlNative o);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_uncertain_line_bayes_work_len(nuint n, nuint components, out nuint o);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_uncertain_fit_line_bayes(double* x, double* y, double* sx, double* sy, double* rho, byte* upperLimit, nuint n, BayesOptionsNative* options, double* work, nuint workLen, double* chain, nuint chainLen, double* parameters, double* cov, out BayesNative o);

}
