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
