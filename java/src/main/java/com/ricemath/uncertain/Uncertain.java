package com.ricemath.uncertain;

import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;
import java.lang.invoke.MethodHandle;
import java.lang.invoke.MethodHandles;
import java.lang.invoke.MethodType;
import java.lang.ref.Cleaner;
import java.lang.ref.Reference;
import java.util.OptionalDouble;
import java.util.concurrent.atomic.AtomicReference;

/**
 * A measured value: a best guess and an uncertainty, with its correlations.
 *
 * <p>An object owns one handle of the C library. Call {@link #close()} when you are done, or let
 * the garbage collector free it. A value never changes, so you may share it between threads. Do
 * not close a value while another thread uses it.
 */
@SuppressWarnings("restricted") // upcall stub; the run enables native access
public final class Uncertain implements AutoCloseable {
    private static final Cleaner CLEANER = Cleaner.create();

    private final AtomicReference<MemorySegment> handle;

    private Uncertain(MemorySegment address) {
        AtomicReference<MemorySegment> ref = new AtomicReference<>(address);
        this.handle = ref;
        CLEANER.register(this, () -> release(ref));
    }

    private static void release(AtomicReference<MemorySegment> ref) {
        MemorySegment address = ref.getAndSet(null);
        if (address != null) {
            Native.callVoid("free", address);
        }
    }

    private MemorySegment segment() {
        MemorySegment address = handle.get();
        if (address == null) {
            throw new IllegalStateException("The value is closed.");
        }
        return address;
    }

    private static Object argument(Object arg) {
        return arg instanceof Uncertain u ? u.segment() : arg;
    }

    private static Uncertain make(String function, Object... args) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(ValueLayout.ADDRESS);
            Object[] all = new Object[args.length + 1];
            for (int i = 0; i < args.length; i++) {
                all[i] = argument(args[i]);
            }
            all[args.length] = out;
            Native.call(function, all);
            return new Uncertain(out.get(ValueLayout.ADDRESS, 0));
        } finally {
            Reference.reachabilityFence(args);
        }
    }

    private static double scalar(String function, Object... args) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(ValueLayout.JAVA_DOUBLE);
            Object[] all = new Object[args.length + 1];
            for (int i = 0; i < args.length; i++) {
                all[i] = argument(args[i]);
            }
            all[args.length] = out;
            Native.call(function, all);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        } finally {
            Reference.reachabilityFence(args);
        }
    }

    /**
     * Makes an independent input.
     *
     * @param nominal the best guess, in any unit
     * @param stdDev the uncertainty, in the unit of {@code nominal}; zero or more
     * @return a new value
     * @throws UncertainException with kind {@link ErrorKind#INVALID_STD_DEV} when {@code stdDev}
     *     is negative or NaN
     */
    public static Uncertain newInput(double nominal, double stdDev) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(ValueLayout.ADDRESS);
            Native.call("new", nominal, stdDev, out);
            return new Uncertain(out.get(ValueLayout.ADDRESS, 0));
        }
    }

    /**
     * Makes a value with uncertainty zero.
     *
     * @param value the number
     * @return a new value
     */
    public static Uncertain exact(double value) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(ValueLayout.ADDRESS);
            Native.call("exact", value, out);
            return new Uncertain(out.get(ValueLayout.ADDRESS, 0));
        }
    }

    /**
     * Makes an exact whole number, refusing values that a double cannot hold exactly.
     * Long.MIN_VALUE is exact; Long.MAX_VALUE and 2^53 + 1 are refused.
     * @param value the whole number
     * @return a value with zero uncertainty
     * @throws UncertainException with INEXACT_INTEGER when rounding would be needed
     */
    public static Uncertain exactI64(long value) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(ValueLayout.ADDRESS);
            Native.call("exact_i64", value, out);
            return new Uncertain(out.get(ValueLayout.ADDRESS, 0));
        }
    }

    /**
     * Makes an exact whole number with no caller conversion.
     * @param value the whole number
     * @return a value with zero uncertainty
     * @throws UncertainException when the whole number is not exact in a double
     */
    public static Uncertain exact(long value) {
        return exactI64(value);
    }

    private static MemorySegment optionStruct(Arena arena, TextOptions o) {
        MemorySegment s = arena.allocate(16, 4);
        s.set(ValueLayout.JAVA_INT, 0, o.digits());
        s.set(ValueLayout.JAVA_INT, 4, o.style());
        s.set(ValueLayout.JAVA_INT, 8, o.exponent());
        s.set(ValueLayout.JAVA_INT, 12, o.alwaysSign() ? 1 : 0);
        return s;
    }

    private static String text(String function, TextOptions options, Object value, Object uncertainty) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment o = optionStruct(arena, options == null ? TextOptions.DEFAULT : options);
            MemorySegment needed = arena.allocate(ValueLayout.JAVA_LONG);
            Native.call(function, value, uncertainty, o, MemorySegment.NULL, 0L, needed);
            long length = needed.get(ValueLayout.JAVA_LONG, 0);
            MemorySegment buf = arena.allocate(length + 1);
            Native.call(function, value, uncertainty, o, buf, length + 1, needed);
            return new String(buf.asSlice(0, needed.get(ValueLayout.JAVA_LONG, 0)).toArray(ValueLayout.JAVA_BYTE),
                    java.nio.charset.StandardCharsets.UTF_8);
        }
    }

    /**
     * Writes a value and its uncertainty as text, for example {@code 1.234+/-0.056}.
     *
     * @param value the value
     * @param uncertainty the standard deviation; zero or above
     * @param options the options; null for the default
     * @return the text
     * @throws UncertainException when the uncertainty is negative
     */
    public static String format(double value, double uncertainty, TextOptions options) {
        return text("format", options, value, uncertainty);
    }

    /**
     * Writes a float value and its uncertainty as text.
     *
     * @param value the value
     * @param uncertainty the standard deviation; zero or above
     * @param options the options; null for the default
     * @return the text
     * @throws UncertainException when the uncertainty is negative
     */
    public static String formatF32(float value, float uncertainty, TextOptions options) {
        return text("format_f32", options, value, uncertainty);
    }

    /**
     * Reads text such as {@code 1.234(56)} or {@code 1.234 +/- 0.056}.
     *
     * @param text the text
     * @param impliedLastDigit true to give a plain number the uncertainty 1 at its last digit
     * @return the value and the uncertainty, in this order
     * @throws UncertainException when the text is not valid; {@link UncertainException#position()} is the byte position
     */
    public static double[] parse(String text, boolean impliedLastDigit) {
        byte[] bytes = text.getBytes(java.nio.charset.StandardCharsets.UTF_8);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(16, 8);
            MemorySegment kind = arena.allocate(ValueLayout.JAVA_INT);
            MemorySegment position = arena.allocate(ValueLayout.JAVA_LONG);
            int status = Native.callStatus("parse", arena.allocateFrom(ValueLayout.JAVA_BYTE, bytes), (long) bytes.length,
                    impliedLastDigit ? 1 : 0, out, out.asSlice(8), kind, position);
            if (status == 21) {
                throw new UncertainException("rm_uncertain_parse", (int) position.get(ValueLayout.JAVA_LONG, 0));
            }
            if (status != 0) {
                throw new UncertainException(ErrorKind.fromStatus(status), "rm_uncertain_parse", "status " + status);
            }
            return new double[] {out.get(ValueLayout.JAVA_DOUBLE, 0), out.get(ValueLayout.JAVA_DOUBLE, 8)};
        }
    }

    /**
     * Writes this value and its standard deviation as text, with the default options.
     *
     * @return the text, for example {@code 1.234+/-0.056}
     */
    @Override
    public String toString() {
        return format(nominal(), stdDev(), null);
    }

    /**
     * Writes this value as text with the given options.
     *
     * @param options the options; null for the default
     * @return the text
     */
    public String toString(TextOptions options) {
        return format(nominal(), stdDev(), options);
    }

    private static CombineResult readCombine(MemorySegment s) {
        return new CombineResult(s.get(ValueLayout.JAVA_DOUBLE, 0), s.get(ValueLayout.JAVA_DOUBLE, 8),
                s.get(ValueLayout.JAVA_DOUBLE, 16), s.get(ValueLayout.JAVA_LONG, 24), s.get(ValueLayout.JAVA_DOUBLE, 32),
                s.get(ValueLayout.JAVA_DOUBLE, 40));
    }

    private static CombineResult combine(String function, double[] values, double[] u) {
        sameLength(function, values.length, u);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(48, 8);
            Native.call(function, arena.allocateFrom(ValueLayout.JAVA_DOUBLE, values),
                    arena.allocateFrom(ValueLayout.JAVA_DOUBLE, u), (long) values.length, out);
            return readCombine(out);
        }
    }

    /**
     * Combines measurements by inverse-variance weights; the quoted uncertainty is {@code uInternal} times the Birge ratio.
     *
     * @param values the measured values
     * @param u the standard deviations; each above zero
     * @return the mean and its statistics
     * @throws UncertainException when an input is invalid
     */
    public static CombineResult weightedMean(double[] values, double[] u) {
        return combine("weighted_mean", values, u);
    }

    /**
     * As {@link #weightedMean}, but the quoted uncertainty is {@code uInternal} times the larger of 1 and the Birge ratio.
     *
     * @param values the measured values
     * @param u the standard deviations; each above zero
     * @return the mean and its statistics
     * @throws UncertainException when an input is invalid
     */
    public static CombineResult weightedMeanScaled(double[] values, double[] u) {
        return combine("weighted_mean_scaled", values, u);
    }

    /**
     * Gives the work length, in doubles, of the correlated weighted mean.
     *
     * @param n the number of values
     * @return {@code n*n + 2*n}
     */
    public static long combineWorkLen(int n) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(ValueLayout.JAVA_LONG);
            Native.call("combine_work_len", (long) n, out);
            return out.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /**
     * Combines measurements that have a covariance table.
     *
     * @param values the measured values
     * @param cov the row-major covariance table, n by n
     * @return the mean and its statistics
     * @throws UncertainException when an input is invalid or the table is not positive definite
     */
    public static CombineResult weightedMeanCorrelated(double[] values, double[] cov) {
        int n = values.length;
        if ((long) n * n != cov.length) {
            throw new UncertainException(ErrorKind.DIMENSION_MISMATCH, "rm_uncertain_weighted_mean_correlated", "dimension_mismatch");
        }
        long workLen = combineWorkLen(n);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(48, 8);
            Native.call("weighted_mean_correlated", arena.allocateFrom(ValueLayout.JAVA_DOUBLE, values),
                    arena.allocateFrom(ValueLayout.JAVA_DOUBLE, cov), (long) n,
                    arena.allocate(ValueLayout.JAVA_DOUBLE, Math.max(workLen, 1)), workLen, out);
            return readCombine(out);
        }
    }

    /**
     * Gives the weights of the inverse-variance mean; they sum to 1.
     *
     * @param u the standard deviations; each above zero
     * @return one weight for each input
     * @throws UncertainException when an input is invalid
     */
    public static double[] weightsOfMean(double[] u) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment w = arena.allocate(ValueLayout.JAVA_DOUBLE, Math.max(u.length, 1));
            Native.call("weights_of_mean", arena.allocateFrom(ValueLayout.JAVA_DOUBLE, u), (long) u.length, w);
            return w.asSlice(0, 8L * u.length).toArray(ValueLayout.JAVA_DOUBLE);
        }
    }

    /**
     * Tests whether two values agree within k standard deviations of their difference.
     *
     * @param a the first value
     * @param uA its standard deviation
     * @param b the second value
     * @param uB its standard deviation
     * @param correlation their correlation, from -1 to 1
     * @param k the number of standard deviations
     * @return true when the difference is within {@code k} standard deviations
     * @throws UncertainException when an input is invalid
     */
    public static boolean agreesWithin(double a, double uA, double b, double uB, double correlation, double k) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(ValueLayout.JAVA_INT);
            Native.call("agrees_within", a, uA, b, uB, correlation, k, out);
            return out.get(ValueLayout.JAVA_INT, 0) != 0;
        }
    }

    private static RatioInterval readRatio(MemorySegment out) {
        RatioKind kind = RatioKind.values()[out.get(ValueLayout.JAVA_INT, 0)];
        return new RatioInterval(kind, limit(out.get(ValueLayout.JAVA_DOUBLE, 8)), limit(out.get(ValueLayout.JAVA_DOUBLE, 16)));
    }

    private static OptionalDouble limit(double x) {
        return Double.isNaN(x) ? OptionalDouble.empty() : OptionalDouble.of(x);
    }

    /**
     * Gives the ratio interval of a / b at the factor k. Divide two exact numbers for an exact fraction.
     *
     * @param a the numerator
     * @param uA its standard deviation
     * @param b the denominator
     * @param uB its standard deviation
     * @param correlation their correlation, from -1 to 1
     * @param k the factor
     * @return the kind and the limits; a limit that does not exist is empty
     * @throws UncertainException when an input is invalid
     */
    public static RatioInterval ratioInterval(double a, double uA, double b, double uB, double correlation, double k) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(24, 8);
            Native.call("ratio_interval", a, uA, b, uB, correlation, k, out);
            return readRatio(out);
        }
    }

    /**
     * Gives the ratio interval of a / b for two values of this library; shared inputs set the correlation.
     *
     * @param a the numerator
     * @param b the denominator
     * @param k the factor
     * @return the kind and the limits; a limit that does not exist is empty
     * @throws UncertainException when an input is invalid
     */
    public static RatioInterval ratioIntervalOf(Uncertain a, Uncertain b, double k) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(24, 8);
            Native.call("ratio_interval_of", argument(a), argument(b), k, out);
            return readRatio(out);
        } finally {
            Reference.reachabilityFence(a);
            Reference.reachabilityFence(b);
        }
    }

    /**
     * Combines values of this library by inverse-variance weights, as a new value.
     *
     * @param values the values to combine
     * @return the mean as a value that goes on in a propagation, and the statistics
     * @throws UncertainException when an input is invalid
     */
    public static Object[] weightedMeanOf(Uncertain... values) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment in = arena.allocate(ValueLayout.ADDRESS, Math.max(values.length, 1));
            for (int i = 0; i < values.length; i++) {
                in.setAtIndex(ValueLayout.ADDRESS, i, values[i].segment());
            }
            MemorySegment out = arena.allocate(ValueLayout.ADDRESS);
            MemorySegment stats = arena.allocate(48, 8);
            Native.call("weighted_mean_of", in, (long) values.length, out, stats);
            return new Object[] {new Uncertain(out.get(ValueLayout.ADDRESS, 0)), readCombine(stats)};
        } finally {
            Reference.reachabilityFence(values);
        }
    }

    /** Frees the handle. Calling it more than once is safe. */
    @Override
    public void close() {
        release(handle);
    }

    /**
     * Returns the nominal value.
     *
     * @return the best guess
     */
    public double nominal() {
        return scalar("nominal", this);
    }

    /**
     * Returns the standard deviation.
     *
     * @return the uncertainty, in the unit of the value
     */
    public double stdDev() {
        return scalar("std_dev", this);
    }

    /**
     * Returns the variance.
     *
     * @return the square of the uncertainty
     */
    public double variance() {
        return scalar("variance", this);
    }

    /**
     * Returns the derivative of this value with respect to one input.
     *
     * @param input a value made by {@link #newInput(double, double)}
     * @return the derivative
     * @throws UncertainException with kind {@link ErrorKind#NOT_AN_INPUT} when {@code input} is
     *     not exactly one independent input
     */
    public double derivative(Uncertain input) {
        return scalar("derivative", this, input);
    }

    /**
     * Raises this value to a real power.
     *
     * @param exponent the exponent
     * @return a new value
     */
    public Uncertain powf(double exponent) {
        return make("powf", this, exponent);
    }

    /**
     * Raises this value to an integer power.
     *
     * @param exponent the exponent
     * @return a new value
     */
    public Uncertain powi(int exponent) {
        return make("powi", this, exponent);
    }

    /**
     * Computes the logarithm in a base.
     *
     * @param base the base
     * @return a new value
     */
    public Uncertain log(double base) {
        return make("log", this, base);
    }

    /**
     * Makes correlated values from nominals and a covariance matrix.
     *
     * @param nominals the best guesses
     * @param covariance a square matrix with one row for each nominal
     * @return one value for each nominal
     * @throws UncertainException when the matrix has the wrong shape or is not a covariance matrix
     */
    public static Uncertain[] correlatedValues(double[] nominals, double[][] covariance) {
        int n = nominals.length;
        if (covariance.length != n) {
            throw new UncertainException(ErrorKind.DIMENSION_MISMATCH, "rm_uncertain_correlated_values", "dimension_mismatch");
        }
        double[] flat = new double[n * n];
        for (int i = 0; i < n; i++) {
            if (covariance[i].length != n) {
                throw new UncertainException(ErrorKind.DIMENSION_MISMATCH, "rm_uncertain_correlated_values", "dimension_mismatch");
            }
            System.arraycopy(covariance[i], 0, flat, i * n, n);
        }
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment nom = arena.allocateFrom(ValueLayout.JAVA_DOUBLE, nominals);
            MemorySegment cov = arena.allocateFrom(ValueLayout.JAVA_DOUBLE, flat);
            MemorySegment out = arena.allocate(ValueLayout.ADDRESS, n);
            Native.call("correlated_values", nom, cov, (long) n, out);
            Uncertain[] result = new Uncertain[n];
            for (int i = 0; i < n; i++) {
                result[i] = new Uncertain(out.getAtIndex(ValueLayout.ADDRESS, i));
            }
            return result;
        }
    }

    private static void sameLength(String function, int n, double[]... arrays) {
        for (double[] a : arrays) {
            if (a.length != n) {
                throw new UncertainException(ErrorKind.DIMENSION_MISMATCH, "rm_uncertain_" + function, "dimension_mismatch");
            }
        }
    }

    private static FitResult readFit(MemorySegment params, int p, MemorySegment cov, MemorySegment stats) {
        return new FitResult(
                params.toArray(ValueLayout.JAVA_DOUBLE),
                cov.toArray(ValueLayout.JAVA_DOUBLE),
                stats.get(ValueLayout.JAVA_DOUBLE, 0),
                stats.get(ValueLayout.JAVA_LONG, 8),
                stats.get(ValueLayout.JAVA_DOUBLE, 16));
    }

    /**
     * Gives the work length, in doubles, that the polynomial and linear-model fits need.
     *
     * @param p the number of parameters
     * @return {@code p * p}
     */
    public static long fitWorkLenNormal(int p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(ValueLayout.JAVA_LONG);
            Native.call("fit_work_len_normal", (long) p, out);
            return out.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /**
     * Gives the work length, in doubles, that the generalised least squares fit needs.
     *
     * @param n the number of data points
     * @param p the number of parameters
     * @return {@code n*n + n*p + n + p*p}
     */
    public static long fitWorkLenGls(int n, int p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(ValueLayout.JAVA_LONG);
            Native.call("fit_work_len_gls", (long) n, (long) p, out);
            return out.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /**
     * Fits the line {@code y = a + b x} to points that have an uncertainty in y only.
     *
     * @param x the x values
     * @param y the y values
     * @param sy the standard deviations of y; each above zero
     * @param scale true to multiply the covariance by chi2 / dof; false for the plain call
     * @return the parameters {@code [a, b]}, their covariance, and the statistics
     * @throws UncertainException when an input is invalid, for example a zero deviation
     */
    public static FitResult fitLineWeighted(double[] x, double[] y, double[] sy, boolean scale) {
        sameLength("fit_line_weighted", x.length, y, sy);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment params = arena.allocate(ValueLayout.JAVA_DOUBLE, 2);
            MemorySegment cov = arena.allocate(ValueLayout.JAVA_DOUBLE, 4);
            MemorySegment stats = arena.allocate(24, 8);
            Native.call("fit_line_weighted", arena.allocateFrom(ValueLayout.JAVA_DOUBLE, x),
                    arena.allocateFrom(ValueLayout.JAVA_DOUBLE, y), arena.allocateFrom(ValueLayout.JAVA_DOUBLE, sy),
                    (long) x.length, scale ? 1 : 0, params, cov, stats);
            return readFit(params, 2, cov, stats);
        }
    }

    /**
     * Fits the line {@code y = a + b x} to points that have uncertainty in both coordinates.
     *
     * @param x the x values
     * @param y the y values
     * @param sx the standard deviations of x; zero or above
     * @param sy the standard deviations of y; above zero
     * @param rho the correlation of the errors of each point, or null for none
     * @param scale true to multiply the covariance by chi2 / dof; false for the plain call
     * @return the parameters {@code [a, b]}, their covariance, and the statistics
     * @throws UncertainException when an input is invalid or the iteration does not converge
     */
    public static FitResult fitLineYork(double[] x, double[] y, double[] sx, double[] sy, double[] rho, boolean scale) {
        sameLength("fit_line_york", x.length, y, sx, sy);
        if (rho != null) {
            sameLength("fit_line_york", x.length, rho);
        }
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment params = arena.allocate(ValueLayout.JAVA_DOUBLE, 2);
            MemorySegment cov = arena.allocate(ValueLayout.JAVA_DOUBLE, 4);
            MemorySegment stats = arena.allocate(24, 8);
            MemorySegment r = rho == null ? MemorySegment.NULL : arena.allocateFrom(ValueLayout.JAVA_DOUBLE, rho);
            Native.call("fit_line_york", arena.allocateFrom(ValueLayout.JAVA_DOUBLE, x),
                    arena.allocateFrom(ValueLayout.JAVA_DOUBLE, y), arena.allocateFrom(ValueLayout.JAVA_DOUBLE, sx),
                    arena.allocateFrom(ValueLayout.JAVA_DOUBLE, sy), r, (long) x.length, scale ? 1 : 0, params, cov, stats);
            return readFit(params, 2, cov, stats);
        }
    }

    private static MemorySegment doubles(Arena arena, double[] a) {
        return arena.allocateFrom(ValueLayout.JAVA_DOUBLE, a);
    }

    private static MemorySegment optional(Arena arena, double[] a) {
        return a == null ? MemorySegment.NULL : doubles(arena, a);
    }

    private static void sameLengthFive(String function, double[] x, double[] y, double[] sx, double[] sy, double[] rho) {
        sameLength(function, x.length, y, sx, sy);
        if (rho != null) {
            sameLength(function, x.length, rho);
        }
    }

    /**
     * Fits a line by the BCES method (Akritas and Bershady 1996) with errors in both variables.
     *
     * @param x the x values
     * @param y the y values
     * @param sx the standard deviations of x; zero or above
     * @param sy the standard deviations of y; zero or above
     * @param rho the correlation of the errors of each point, or null for none
     * @param line which line: 0 y on x, 1 x on y, 2 bisector, 3 orthogonal
     * @return the parameters, their covariance, the means and the intrinsic variance
     * @throws UncertainException when an input is invalid
     */
    public static BcesResult fitLineBces(double[] x, double[] y, double[] sx, double[] sy, double[] rho, int line) {
        sameLengthFive("fit_line_bces", x, y, sx, sy, rho);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment params = arena.allocate(ValueLayout.JAVA_DOUBLE, 2);
            MemorySegment cov = arena.allocate(ValueLayout.JAVA_DOUBLE, 4);
            MemorySegment st = arena.allocate(24, 8);
            Native.call("fit_line_bces", doubles(arena, x), doubles(arena, y), doubles(arena, sx), doubles(arena, sy),
                    optional(arena, rho), (long) x.length, line, params, cov, st);
            return new BcesResult(params.toArray(ValueLayout.JAVA_DOUBLE), cov.toArray(ValueLayout.JAVA_DOUBLE),
                    st.get(ValueLayout.JAVA_DOUBLE, 0), st.get(ValueLayout.JAVA_DOUBLE, 8), st.get(ValueLayout.JAVA_DOUBLE, 16));
        }
    }

    private static double lineValue(String function, double[] x, double[] y, double[] sx, double[] sy, double[] rho,
            double[] params, double intrinsicSd) {
        sameLengthFive(function, x, y, sx, sy, rho);
        if (params.length != 2) {
            throw new UncertainException(ErrorKind.DIMENSION_MISMATCH, "rm_uncertain_" + function, "dimension_mismatch");
        }
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(ValueLayout.JAVA_DOUBLE);
            Native.call(function, doubles(arena, x), doubles(arena, y), doubles(arena, sx), doubles(arena, sy),
                    optional(arena, rho), (long) x.length, doubles(arena, params), intrinsicSd, out);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Gives chi squared of the line {@code y = a + b x} with an intrinsic scatter added to the errors of y.
     *
     * @param x the x values
     * @param y the y values
     * @param sx the standard deviations of x
     * @param sy the standard deviations of y
     * @param rho the correlation of the errors of each point, or null for none
     * @param params the parameters {@code [a, b]}
     * @param intrinsicSd the intrinsic scatter in y; zero or above
     * @return chi squared
     * @throws UncertainException when an input is invalid
     */
    public static double lineChi2(double[] x, double[] y, double[] sx, double[] sy, double[] rho, double[] params,
            double intrinsicSd) {
        return lineValue("line_chi2", x, y, sx, sy, rho, params, intrinsicSd);
    }

    /**
     * Gives the log likelihood of the line {@code y = a + b x} with an intrinsic scatter.
     *
     * @param x the x values
     * @param y the y values
     * @param sx the standard deviations of x
     * @param sy the standard deviations of y
     * @param rho the correlation of the errors of each point, or null for none
     * @param params the parameters {@code [a, b]}
     * @param intrinsicSd the intrinsic scatter in y; zero or above
     * @return the log likelihood
     * @throws UncertainException when an input is invalid
     */
    public static double lineLnLikelihood(double[] x, double[] y, double[] sx, double[] sy, double[] rho,
            double[] params, double intrinsicSd) {
        return lineValue("line_ln_likelihood", x, y, sx, sy, rho, params, intrinsicSd);
    }

    private static ScatterResult scatter(String function, double[] x, double[] y, double[] sx, double[] sy, double[] rho,
            Double target) {
        sameLengthFive(function, x, y, sx, sy, rho);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment params = arena.allocate(ValueLayout.JAVA_DOUBLE, 2);
            MemorySegment cov = arena.allocate(ValueLayout.JAVA_DOUBLE, 4);
            MemorySegment st = arena.allocate(24, 8);
            if (target == null) {
                Native.call(function, doubles(arena, x), doubles(arena, y), doubles(arena, sx), doubles(arena, sy),
                        optional(arena, rho), (long) x.length, params, cov, st);
            } else {
                Native.call(function, doubles(arena, x), doubles(arena, y), doubles(arena, sx), doubles(arena, sy),
                        optional(arena, rho), (long) x.length, target.doubleValue(), params, cov, st);
            }
            return new ScatterResult(params.toArray(ValueLayout.JAVA_DOUBLE), cov.toArray(ValueLayout.JAVA_DOUBLE),
                    st.get(ValueLayout.JAVA_DOUBLE, 0), st.get(ValueLayout.JAVA_DOUBLE, 8), st.get(ValueLayout.JAVA_LONG, 16));
        }
    }

    /**
     * Fits a line and finds the intrinsic scatter that makes chi squared per degree of freedom 1.
     *
     * @param x the x values
     * @param y the y values
     * @param sx the standard deviations of x
     * @param sy the standard deviations of y
     * @param rho the correlation of the errors of each point, or null for none
     * @return the parameters, their covariance, the scatter, chi squared and the degrees of freedom
     * @throws UncertainException when an input is invalid
     */
    public static ScatterResult fitLineScatter(double[] x, double[] y, double[] sx, double[] sy, double[] rho) {
        return scatter("fit_line_scatter", x, y, sx, sy, rho, null);
    }

    /**
     * Fits a line and finds the intrinsic scatter that gives a chosen chi squared.
     *
     * @param x the x values
     * @param y the y values
     * @param sx the standard deviations of x
     * @param sy the standard deviations of y
     * @param rho the correlation of the errors of each point, or null for none
     * @param targetChi2 the chi squared to reach
     * @return the parameters, their covariance, the scatter, chi squared and the degrees of freedom
     * @throws UncertainException when an input is invalid
     */
    public static ScatterResult lineScatterAtChi2(double[] x, double[] y, double[] sx, double[] sy, double[] rho,
            double targetChi2) {
        return scatter("line_scatter_at_chi2", x, y, sx, sy, rho, targetChi2);
    }

    /**
     * Fits a line with an intrinsic scatter by maximum likelihood.
     *
     * @param x the x values
     * @param y the y values
     * @param sx the standard deviations of x
     * @param sy the standard deviations of y
     * @param rho the correlation of the errors of each point, or null for none
     * @return the parameters, their covariance, the scatter and the log likelihood
     * @throws UncertainException when an input is invalid
     */
    public static ScatterMlResult fitLineScatterMl(double[] x, double[] y, double[] sx, double[] sy, double[] rho) {
        sameLengthFive("fit_line_scatter_ml", x, y, sx, sy, rho);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment params = arena.allocate(ValueLayout.JAVA_DOUBLE, 2);
            MemorySegment cov = arena.allocate(ValueLayout.JAVA_DOUBLE, 4);
            MemorySegment st = arena.allocate(32, 8);
            Native.call("fit_line_scatter_ml", doubles(arena, x), doubles(arena, y), doubles(arena, sx),
                    doubles(arena, sy), optional(arena, rho), (long) x.length, params, cov, st);
            return new ScatterMlResult(params.toArray(ValueLayout.JAVA_DOUBLE), cov.toArray(ValueLayout.JAVA_DOUBLE),
                    st.get(ValueLayout.JAVA_DOUBLE, 0), st.get(ValueLayout.JAVA_DOUBLE, 8),
                    st.get(ValueLayout.JAVA_DOUBLE, 16), st.get(ValueLayout.JAVA_DOUBLE, 24));
        }
    }

    /**
     * Gives the work length, in doubles, that the Bayesian line fit needs.
     *
     * @param n the number of points
     * @param components the number of mixture components
     * @return {@code 4 n + 7 components}
     * @throws UncertainException when the C library reports an error
     */
    public static long lineBayesWorkLen(long n, long components) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(ValueLayout.JAVA_LONG);
            Native.call("line_bayes_work_len", n, components, out);
            return out.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /**
     * Fits a line by a Bayesian sampler (Kelly 2007) with errors in both variables and upper limits in y.
     *
     * @param x the x values
     * @param y the y values
     * @param sx the standard deviations of x
     * @param sy the standard deviations of y; above zero for an upper limit
     * @param rho the correlation of the errors of each point, or null for none
     * @param upperLimit true for a point whose y is an upper limit, or null for none
     * @param options the options; null for the defaults
     * @param keepChain true to return the kept draws
     * @return the posterior means and covariance of {@code [a, b]} and the scatter
     * @throws UncertainException when an input is invalid
     */
    public static BayesResult fitLineBayes(double[] x, double[] y, double[] sx, double[] sy, double[] rho,
            boolean[] upperLimit, BayesOptions options, boolean keepChain) {
        sameLengthFive("fit_line_bayes", x, y, sx, sy, rho);
        if (upperLimit != null && upperLimit.length != x.length) {
            throw new UncertainException(ErrorKind.DIMENSION_MISMATCH, "rm_uncertain_fit_line_bayes", "dimension_mismatch");
        }
        BayesOptions o = options == null ? BayesOptions.defaults() : options;
        if (o.components() < 0 || o.burnIn() < 0 || o.samples() < 0 || o.thin() < 0 || o.components() > 1_000_000
                || o.samples() > 100_000_000) {
            throw new UncertainException(ErrorKind.DIMENSION_MISMATCH, "rm_uncertain_fit_line_bayes", "dimension_mismatch");
        }
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment params = arena.allocate(ValueLayout.JAVA_DOUBLE, 2);
            MemorySegment cov = arena.allocate(ValueLayout.JAVA_DOUBLE, 4);
            MemorySegment st = arena.allocate(24, 8);
            MemorySegment opt = arena.allocate(40, 8);
            opt.set(ValueLayout.JAVA_LONG, 0, o.components());
            opt.set(ValueLayout.JAVA_LONG, 8, o.burnIn());
            opt.set(ValueLayout.JAVA_LONG, 16, o.samples());
            opt.set(ValueLayout.JAVA_LONG, 24, o.thin());
            opt.set(ValueLayout.JAVA_LONG, 32, o.seed());
            long workLen = 4L * x.length + 7L * o.components();
            MemorySegment work = arena.allocate(ValueLayout.JAVA_DOUBLE, Math.max(workLen, 1));
            long chainLen = keepChain ? 3L * o.samples() : 0;
            MemorySegment chain = keepChain ? arena.allocate(ValueLayout.JAVA_DOUBLE, Math.max(chainLen, 1)) : MemorySegment.NULL;
            MemorySegment up = MemorySegment.NULL;
            if (upperLimit != null) {
                byte[] flags = new byte[upperLimit.length];
                for (int i = 0; i < flags.length; i++) {
                    flags[i] = (byte) (upperLimit[i] ? 1 : 0);
                }
                up = arena.allocateFrom(ValueLayout.JAVA_BYTE, flags);
            }
            Native.call("fit_line_bayes", doubles(arena, x), doubles(arena, y), doubles(arena, sx), doubles(arena, sy),
                    optional(arena, rho), up, (long) x.length, opt, work, workLen, chain, chainLen, params, cov, st);
            long kept = st.get(ValueLayout.JAVA_LONG, 16);
            double[] draws = keepChain ? chain.asSlice(0, 24 * kept).toArray(ValueLayout.JAVA_DOUBLE) : null;
            return new BayesResult(params.toArray(ValueLayout.JAVA_DOUBLE), cov.toArray(ValueLayout.JAVA_DOUBLE),
                    st.get(ValueLayout.JAVA_DOUBLE, 0), st.get(ValueLayout.JAVA_DOUBLE, 8), kept, draws);
        }
    }

    /**
     * Fits a polynomial to points that have an uncertainty in y.
     *
     * @param x the x values
     * @param y the y values
     * @param sy the standard deviations of y; each above zero
     * @param degree the degree; the result has {@code degree + 1} parameters, lowest power first
     * @param scale true to multiply the covariance by chi2 / dof; false for the plain call
     * @return the parameters, their covariance, and the statistics
     * @throws UncertainException when an input is invalid
     */
    public static FitResult fitPolynomial(double[] x, double[] y, double[] sy, int degree, boolean scale) {
        sameLength("fit_polynomial", x.length, y, sy);
        if (degree < 0) {
            throw new UncertainException(ErrorKind.DIMENSION_MISMATCH, "rm_uncertain_fit_polynomial", "dimension_mismatch");
        }
        int p = degree + 1;
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment params = arena.allocate(ValueLayout.JAVA_DOUBLE, p);
            MemorySegment cov = arena.allocate(ValueLayout.JAVA_DOUBLE, (long) p * p);
            MemorySegment work = arena.allocate(ValueLayout.JAVA_DOUBLE, (long) p * p);
            MemorySegment stats = arena.allocate(24, 8);
            Native.call("fit_polynomial", arena.allocateFrom(ValueLayout.JAVA_DOUBLE, x),
                    arena.allocateFrom(ValueLayout.JAVA_DOUBLE, y), arena.allocateFrom(ValueLayout.JAVA_DOUBLE, sy),
                    (long) x.length, (long) degree, scale ? 1 : 0, params, cov, work, (long) p * p, stats);
            return readFit(params, p, cov, stats);
        }
    }

    /**
     * Fits a model that is linear in its parameters.
     *
     * @param design the design matrix, row by row, {@code n} by {@code p}
     * @param p the number of parameters
     * @param y the y values
     * @param sy the standard deviations of y; each above zero
     * @param scale true to multiply the covariance by chi2 / dof; false for the plain call
     * @return the parameters, their covariance, and the statistics
     * @throws UncertainException when an input is invalid
     */
    public static FitResult fitLinearModel(double[] design, int p, double[] y, double[] sy, boolean scale) {
        sameLength("fit_linear_model", y.length, sy);
        if (p < 1 || design.length != y.length * p) {
            throw new UncertainException(ErrorKind.DIMENSION_MISMATCH, "rm_uncertain_fit_linear_model", "dimension_mismatch");
        }
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment params = arena.allocate(ValueLayout.JAVA_DOUBLE, p);
            MemorySegment cov = arena.allocate(ValueLayout.JAVA_DOUBLE, (long) p * p);
            MemorySegment work = arena.allocate(ValueLayout.JAVA_DOUBLE, (long) p * p);
            MemorySegment stats = arena.allocate(24, 8);
            Native.call("fit_linear_model", arena.allocateFrom(ValueLayout.JAVA_DOUBLE, design), (long) p,
                    arena.allocateFrom(ValueLayout.JAVA_DOUBLE, y), arena.allocateFrom(ValueLayout.JAVA_DOUBLE, sy),
                    (long) y.length, scale ? 1 : 0, params, cov, work, (long) p * p, stats);
            return readFit(params, p, cov, stats);
        }
    }

    /**
     * Fits a linear model when the errors of the data points are correlated.
     *
     * @param design the design matrix, row by row, {@code n} by {@code p}
     * @param p the number of parameters
     * @param y the y values
     * @param covY the covariance matrix of y, row by row, {@code n} by {@code n}
     * @param scale true to multiply the covariance by chi2 / dof; false for the plain call
     * @return the parameters, their covariance, and the statistics
     * @throws UncertainException when an input is invalid or {@code covY} is not positive definite
     */
    public static FitResult fitGls(double[] design, int p, double[] y, double[] covY, boolean scale) {
        int n = y.length;
        if (p < 1 || design.length != n * p || covY.length != n * n) {
            throw new UncertainException(ErrorKind.DIMENSION_MISMATCH, "rm_uncertain_fit_gls", "dimension_mismatch");
        }
        long need = fitWorkLenGls(n, p);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment params = arena.allocate(ValueLayout.JAVA_DOUBLE, p);
            MemorySegment cov = arena.allocate(ValueLayout.JAVA_DOUBLE, (long) p * p);
            MemorySegment work = arena.allocate(ValueLayout.JAVA_DOUBLE, need);
            MemorySegment stats = arena.allocate(24, 8);
            Native.call("fit_gls", arena.allocateFrom(ValueLayout.JAVA_DOUBLE, design), (long) p,
                    arena.allocateFrom(ValueLayout.JAVA_DOUBLE, y), arena.allocateFrom(ValueLayout.JAVA_DOUBLE, covY),
                    (long) n, scale ? 1 : 0, params, cov, work, need, stats);
            return readFit(params, p, cov, stats);
        }
    }

    /**
     * Predicts the value of a fitted line and its standard deviation at a new x.
     *
     * @param params the parameters {@code [a, b]} of a line fit
     * @param cov the 2 by 2 covariance of the parameters, row by row
     * @param x the new x
     * @return {@code [value, standard deviation]}
     * @throws UncertainException when an array has the wrong length
     */
    public static double[] linePredict(double[] params, double[] cov, double x) {
        if (params.length != 2 || cov.length != 4) {
            throw new UncertainException(ErrorKind.DIMENSION_MISMATCH, "rm_uncertain_line_predict", "dimension_mismatch");
        }
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(ValueLayout.JAVA_DOUBLE, 2);
            Native.call("line_predict", arena.allocateFrom(ValueLayout.JAVA_DOUBLE, params),
                    arena.allocateFrom(ValueLayout.JAVA_DOUBLE, cov), x, out, out.asSlice(8));
            return out.toArray(ValueLayout.JAVA_DOUBLE);
        }
    }

    /**
     * Turns fitted parameters and their covariance into correlated values.
     *
     * @param params the fitted parameters
     * @param cov the covariance matrix, row by row, {@code p} by {@code p}
     * @return one value for each parameter; later arithmetic keeps the correlation
     * @throws UncertainException when the matrix has the wrong shape or is not a covariance matrix
     */
    public static Uncertain[] fitParameters(double[] params, double[] cov) {
        int p = params.length;
        if (cov.length != p * p) {
            throw new UncertainException(ErrorKind.DIMENSION_MISMATCH, "rm_uncertain_fit_parameters", "dimension_mismatch");
        }
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(ValueLayout.ADDRESS, p);
            Native.call("fit_parameters", arena.allocateFrom(ValueLayout.JAVA_DOUBLE, params),
                    arena.allocateFrom(ValueLayout.JAVA_DOUBLE, cov), (long) p, out);
            Uncertain[] result = new Uncertain[p];
            for (int i = 0; i < p; i++) {
                result[i] = new Uncertain(out.getAtIndex(ValueLayout.ADDRESS, i));
            }
            return result;
        }
    }

    /**
     * Returns the covariance matrix of some values.
     *
     * @param values the values
     * @return a square matrix with one row for each value
     */
    public static double[][] covarianceMatrix(Uncertain... values) {
        int n = values.length;
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment in = arena.allocate(ValueLayout.ADDRESS, n);
            for (int i = 0; i < n; i++) {
                in.setAtIndex(ValueLayout.ADDRESS, i, values[i].segment());
            }
            MemorySegment out = arena.allocate(ValueLayout.JAVA_DOUBLE, (long) n * n);
            Native.call("covariance_matrix", in, (long) n, out);
            double[][] matrix = new double[n][n];
            for (int i = 0; i < n; i++) {
                for (int j = 0; j < n; j++) {
                    matrix[i][j] = out.getAtIndex(ValueLayout.JAVA_DOUBLE, (long) i * n + j);
                }
            }
            return matrix;
        } finally {
            Reference.reachabilityFence(values);
        }
    }

    /**
     * Runs the Monte Carlo method on a function of some inputs.
     *
     * <p>The library calls {@code f} on the calling thread, one sample after the other. When
     * {@code f} throws, no further call to {@code f} is made, and the exception is thrown again
     * after the library call returns.
     *
     * @param inputs the independent inputs or correlated values
     * @param f the function of one sample
     * @param samples the number of samples
     * @param seed the seed of the random numbers
     * @return the mean, the deviation and the range of the results
     */
    public static McResult monteCarlo(Uncertain[] inputs, McFunction f, long samples, long seed) {
        int n = inputs.length;
        AtomicReference<Throwable> failure = new AtomicReference<>();
        try (Arena arena = Arena.ofConfined()) {
            MethodHandle target = MethodHandles.lookup().findStatic(Uncertain.class, "upcall",
                    MethodType.methodType(double.class, McFunction.class, AtomicReference.class, MemorySegment.class, long.class, MemorySegment.class))
                    .bindTo(f).bindTo(failure);
            MemorySegment stub = Native.linker().upcallStub(target,
                    FunctionDescriptor.of(ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS),
                    arena);
            MemorySegment in = arena.allocate(ValueLayout.ADDRESS, n);
            for (int i = 0; i < n; i++) {
                in.setAtIndex(ValueLayout.ADDRESS, i, inputs[i].segment());
            }
            MemorySegment out = arena.allocate(40, 8);
            Native.call("monte_carlo", in, (long) n, stub, MemorySegment.NULL, samples, seed, out);
            Throwable thrown = failure.get();
            if (thrown != null) {
                if (thrown instanceof RuntimeException r) {
                    throw r;
                }
                if (thrown instanceof Error e) {
                    throw e;
                }
                throw new UncertainException(ErrorKind.PANIC, "rm_uncertain_monte_carlo", "The callback failed: " + thrown, thrown);
            }
            return new McResult(out.get(ValueLayout.JAVA_DOUBLE, 0), out.get(ValueLayout.JAVA_DOUBLE, 8),
                    out.get(ValueLayout.JAVA_DOUBLE, 16), out.get(ValueLayout.JAVA_DOUBLE, 24),
                    out.get(ValueLayout.JAVA_LONG, 32));
        } catch (ReflectiveOperationException e) {
            throw new IllegalStateException(e);
        } finally {
            Reference.reachabilityFence(inputs);
        }
    }

    @SuppressWarnings("unused") // called by the C library through the upcall stub
    private static double upcall(McFunction f, AtomicReference<Throwable> failure, MemorySegment x, long n, MemorySegment userData) {
        if (failure.get() != null) {
            return Double.NaN;
        }
        try {
            double[] copy = x.reinterpret(n * 8).toArray(ValueLayout.JAVA_DOUBLE);
            return f.apply(copy);
        } catch (Throwable t) {
            failure.set(t);
            return Double.NaN;
        }
    }

    /**
     * Returns the version text of the C library.
     *
     * @return the version
     */
    public static String version() {
        return Native.callString("version");
    }

    /**
     * Negates the value.
     *
     * @return a new value
     */
    public Uncertain neg() {
        return make("neg", this);
    }

    /**
     * Natural exponential.
     *
     * @return a new value
     */
    public Uncertain exp() {
        return make("exp", this);
    }

    /**
     * Base-two exponential.
     *
     * @return a new value
     */
    public Uncertain exp2() {
        return make("exp2", this);
    }

    /**
     * exp(x) minus one.
     *
     * @return a new value
     */
    public Uncertain expM1() {
        return make("exp_m1", this);
    }

    /**
     * Natural logarithm.
     *
     * @return a new value
     */
    public Uncertain ln() {
        return make("ln", this);
    }

    /**
     * Natural logarithm of one plus x.
     *
     * @return a new value
     */
    public Uncertain ln1p() {
        return make("ln_1p", this);
    }

    /**
     * Base-ten logarithm.
     *
     * @return a new value
     */
    public Uncertain log10() {
        return make("log10", this);
    }

    /**
     * Base-two logarithm.
     *
     * @return a new value
     */
    public Uncertain log2() {
        return make("log2", this);
    }

    /**
     * Square root.
     *
     * @return a new value
     */
    public Uncertain sqrt() {
        return make("sqrt", this);
    }

    /**
     * Cube root.
     *
     * @return a new value
     */
    public Uncertain cbrt() {
        return make("cbrt", this);
    }

    /**
     * Sine.
     *
     * @return a new value
     */
    public Uncertain sin() {
        return make("sin", this);
    }

    /**
     * Cosine.
     *
     * @return a new value
     */
    public Uncertain cos() {
        return make("cos", this);
    }

    /**
     * Tangent.
     *
     * @return a new value
     */
    public Uncertain tan() {
        return make("tan", this);
    }

    /**
     * Inverse sine.
     *
     * @return a new value
     */
    public Uncertain asin() {
        return make("asin", this);
    }

    /**
     * Inverse cosine.
     *
     * @return a new value
     */
    public Uncertain acos() {
        return make("acos", this);
    }

    /**
     * Inverse tangent.
     *
     * @return a new value
     */
    public Uncertain atan() {
        return make("atan", this);
    }

    /**
     * Hyperbolic sine.
     *
     * @return a new value
     */
    public Uncertain sinh() {
        return make("sinh", this);
    }

    /**
     * Hyperbolic cosine.
     *
     * @return a new value
     */
    public Uncertain cosh() {
        return make("cosh", this);
    }

    /**
     * Hyperbolic tangent.
     *
     * @return a new value
     */
    public Uncertain tanh() {
        return make("tanh", this);
    }

    /**
     * Inverse hyperbolic sine.
     *
     * @return a new value
     */
    public Uncertain asinh() {
        return make("asinh", this);
    }

    /**
     * Inverse hyperbolic cosine.
     *
     * @return a new value
     */
    public Uncertain acosh() {
        return make("acosh", this);
    }

    /**
     * Inverse hyperbolic tangent.
     *
     * @return a new value
     */
    public Uncertain atanh() {
        return make("atanh", this);
    }

    /**
     * Absolute value.
     *
     * @return a new value
     */
    public Uncertain abs() {
        return make("abs", this);
    }

    /**
     * Error function.
     *
     * @return a new value
     */
    public Uncertain erf() {
        return make("erf", this);
    }

    /**
     * Complementary error function.
     *
     * @return a new value
     */
    public Uncertain erfc() {
        return make("erfc", this);
    }

    /**
     * Gamma function.
     *
     * @return a new value
     */
    public Uncertain gamma() {
        return make("gamma", this);
    }

    /**
     * Copies the value and keeps its correlations.
     *
     * @return a new value
     */
    public Uncertain copy() {
        return make("clone", this);
    }

    /**
     * Adds two values.
     *
     * @param b the other value
     * @return a new value
     */
    public Uncertain add(Uncertain b) {
        return make("add", this, b);
    }

    /**
     * Subtracts b from this value.
     *
     * @param b the other value
     * @return a new value
     */
    public Uncertain sub(Uncertain b) {
        return make("sub", this, b);
    }

    /**
     * Multiplies two values.
     *
     * @param b the other value
     * @return a new value
     */
    public Uncertain mul(Uncertain b) {
        return make("mul", this, b);
    }

    /**
     * Divides this value by b.
     *
     * @param b the other value
     * @return a new value
     */
    public Uncertain div(Uncertain b) {
        return make("div", this, b);
    }

    /**
     * Raises this value to an uncertain power.
     *
     * @param b the other value
     * @return a new value
     */
    public Uncertain pow(Uncertain b) {
        return make("pow", this, b);
    }

    /**
     * Computes atan2(this, b).
     *
     * @param b the other value
     * @return a new value
     */
    public Uncertain atan2(Uncertain b) {
        return make("atan2", this, b);
    }

    /**
     * Computes the hypotenuse of this value and b.
     *
     * @param b the other value
     * @return a new value
     */
    public Uncertain hypot(Uncertain b) {
        return make("hypot", this, b);
    }

    /**
     * Computes the covariance with b.
     *
     * @param b the other value
     * @return the number
     */
    public double covariance(Uncertain b) {
        return scalar("covariance", this, b);
    }

    /**
     * Computes the correlation with b; NaN when a deviation is zero.
     *
     * @param b the other value
     * @return the number
     */
    public double correlation(Uncertain b) {
        return scalar("correlation", this, b);
    }
}
