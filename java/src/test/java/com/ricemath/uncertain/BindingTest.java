package com.ricemath.uncertain;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.HashSet;
import java.util.List;
import java.util.Map;
import java.util.Set;
import java.util.concurrent.atomic.AtomicInteger;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/** Tests of the Java binding: coverage of the header, errors, threads, callbacks, loader, page. */
public final class BindingTest {
    private BindingTest() {}

    private static final Path ROOT = Path.of(System.getProperty("ricemath.repo", "."));
    /** Header names that have a Java method with a name that the plain rule does not give. */
    private static final Map<String, String> RENAMED = Map.of(
            "new", "newInput", "free", "close", "clone", "copy", "exp_m1", "expM1", "ln_1p", "ln1p");

    private static void require(boolean ok, String message) {
        if (!ok) {
            throw new AssertionError(message);
        }
    }

    private static String camel(String snake) {
        StringBuilder out = new StringBuilder();
        boolean up = false;
        for (char c : snake.toCharArray()) {
            if (c == '_') {
                up = true;
            } else {
                out.append(up ? Character.toUpperCase(c) : c);
                up = false;
            }
        }
        return out.toString();
    }

    private static void coverage() throws IOException {
        String header = Files.readString(ROOT.resolve("capi/include/ricemath_uncertain.h"));
        String page = Files.readString(ROOT.resolve("java/README.md"));
        Set<String> methods = new HashSet<>();
        for (java.lang.reflect.Method m : Uncertain.class.getMethods()) {
            methods.add(m.getName());
        }
        Matcher m = Pattern.compile("(?m)^[^/\\n]*\\brm_uncertain_(\\w+)\\(").matcher(header);
        int seen = 0;
        List<String> missing = new ArrayList<>();
        while (m.find()) {
            String name = m.group(1);
            seen++;
            String java = RENAMED.getOrDefault(name, camel(name));
            if (methods.contains(java)) {
                continue;
            }
            boolean reason = page.lines().anyMatch(l -> l.startsWith("Not called from Java:") && l.contains("rm_uncertain_" + name));
            if (!reason) {
                missing.add(name);
            }
        }
        require(seen >= 50, "the header scan found only " + seen + " functions");
        require(missing.isEmpty(), "no Java method and no reason in java/README.md for " + missing);
    }

    private static void errors() {
        // Given whole numbers, exact values survive and inexact ones return status 33.
        for (long value : new long[] {0, -1, 1L << 53, -(1L << 53), Long.MIN_VALUE}) {
            try (Uncertain x = Uncertain.exact(value)) {
                require(x.nominal() == (double) value && x.stdDev() == 0, "exact whole number");
            }
        }
        for (long value : new long[] {(1L << 53) + 1, -((1L << 53) + 1), Long.MAX_VALUE}) {
            UncertainException bad = expect(() -> Uncertain.exact(value));
            require(bad.kind() == ErrorKind.INEXACT_INTEGER && bad.statusName().equals("inexact_integer"), "inexact whole number");
        }

        UncertainException e = expect(() -> Uncertain.newInput(1.0, -1.0));
        require(e.kind() == ErrorKind.INVALID_STD_DEV, "kind " + e.kind());
        require(e.function().equals("rm_uncertain_new"), "function " + e.function());
        require(e.statusName().equals("invalid_std_dev"), "status name " + e.statusName());
        e = expect(() -> Uncertain.correlatedValues(new double[] {1, 2}, new double[][] {{1, 0.5}, {0.4, 1}}));
        require(e.kind() == ErrorKind.NOT_SYMMETRIC, "kind " + e.kind());
        e = expect(() -> Uncertain.correlatedValues(new double[] {1, 2}, new double[][] {{1}}));
        require(e.kind() == ErrorKind.DIMENSION_MISMATCH, "kind " + e.kind());
        e = expect(() -> Uncertain.correlatedValues(new double[] {1, 2}, new double[][] {{1, 2}, {2, 1}}));
        require(e.kind() == ErrorKind.NOT_POSITIVE_SEMIDEFINITE, "kind " + e.kind());
        try (Uncertain a = Uncertain.newInput(1, 0.1); Uncertain d0 = Uncertain.newInput(2, 0.1); Uncertain b = a.add(d0)) {
            UncertainException d = expect(() -> a.derivative(b));
            require(d.kind() == ErrorKind.NOT_AN_INPUT, "kind " + d.kind());
        }
        Uncertain closed = Uncertain.exact(1);
        closed.close();
        closed.close();
        try {
            closed.nominal();
            throw new AssertionError("a closed value must not be used");
        } catch (IllegalStateException expected) {
            // the expected outcome
        }
    }

    private static UncertainException expect(Runnable call) {
        try {
            call.run();
        } catch (UncertainException e) {
            return e;
        }
        throw new AssertionError("no exception");
    }

    private static void arithmetic() {
        try (Uncertain length = Uncertain.newInput(4.00, 0.02);
                Uncertain width = Uncertain.newInput(3.00, 0.01);
                Uncertain area = length.mul(width)) {
            require(Math.abs(area.nominal() - 12.0) < 1e-12, "area");
            require(Math.abs(area.stdDev() - Math.sqrt(0.0036 + 0.0016)) < 1e-12, "area deviation");
            require(Math.abs(area.derivative(length) - 3.0) < 1e-12, "derivative");
            require(Math.abs(area.variance() - 0.0052) < 1e-12, "variance");
            require(Math.abs(area.sub(area).stdDev()) < 1e-12, "correlation kept: a - a has no deviation");
            require(Math.abs(area.correlation(length) - area.covariance(length) / (area.stdDev() * length.stdDev())) < 1e-12, "correlation");
            double[][] cov = Uncertain.covarianceMatrix(length, width);
            require(Math.abs(cov[0][0] - 0.0004) < 1e-15 && cov[0][1] == 0.0, "covariance matrix");
        }
        require(!Uncertain.version().isEmpty(), "version");
    }

    private static void threads() throws InterruptedException {
        AtomicInteger bad = new AtomicInteger();
        Uncertain shared = Uncertain.newInput(2.0, 0.5);
        Thread[] pool = new Thread[4];
        for (int t = 0; t < pool.length; t++) {
            final int id = t;
            pool[t] = new Thread(() -> {
                try {
                    for (int i = 0; i < 2000; i++) {
                        try (Uncertain x = Uncertain.newInput(id + 1.0, 0.1);
                                Uncertain y = x.mul(shared).add(x)) {
                            if (Math.abs(y.nominal() - (id + 1.0) * 3.0) > 1e-12 || shared.nominal() != 2.0) {
                                bad.incrementAndGet();
                            }
                        }
                    }
                } catch (RuntimeException e) {
                    e.printStackTrace();
                    bad.incrementAndGet();
                }
            });
            pool[t].start();
        }
        for (Thread t : pool) {
            t.join();
        }
        require(bad.get() == 0, "thread faults: " + bad.get());
    }

    private static void callbacks() {
        try (Uncertain a = Uncertain.newInput(10.0, 0.0); Uncertain b = Uncertain.newInput(1.0, 0.5)) {
            McResult r = Uncertain.monteCarlo(new Uncertain[] {a, b}, x -> x[0] + 2 * x[1], 1000, 7L);
            require(r.samples() == 1000, "samples " + r.samples());
            require(Math.abs(r.mean() - 12.0) < 0.2 && r.low() <= r.mean() && r.mean() <= r.high(), "mean " + r.mean());
            require(Math.abs(r.stdDev() - 1.0) < 0.2, "std dev " + r.stdDev());
            AtomicInteger calls = new AtomicInteger();
            try {
                Uncertain.monteCarlo(new Uncertain[] {a, b}, x -> {
                    calls.incrementAndGet();
                    throw new IllegalArgumentException("from the callback");
                }, 1000, 7L);
                throw new AssertionError("the exception was lost");
            } catch (IllegalArgumentException expected) {
                require("from the callback".equals(expected.getMessage()), "message");
            }
            require(calls.get() == 1, "the callback ran after its exception: " + calls.get());
        }
    }

    private static void loader() throws IOException, InterruptedException {
        String java = Path.of(System.getProperty("java.home"), "bin", "java").toString();
        Process p = new ProcessBuilder(java, "--enable-native-access=ALL-UNNAMED", "-Dricemath.uncertain.lib=/no/such/dir/missing.so",
                "-cp", System.getProperty("java.class.path"), BindingTest.class.getName(), "probe").redirectErrorStream(true).start();
        String output = new String(p.getInputStream().readAllBytes());
        require(p.waitFor() == 0, "probe failed: " + output);
        require(output.contains("ricemath.uncertain.lib") && output.contains(System.mapLibraryName("ricemath_uncertain_capi"))
                && output.contains("LIBRARY_NOT_LOADED"), "loader message: " + output);
    }

    private static void page() throws IOException {
        String page = Files.readString(ROOT.resolve("java/README.md"));
        require(page.contains("System.out.printf(\"%.2f +/- %.3f%n\", area.nominal(), area.stdDev());"), "page example code");
        require(page.contains("12.00 +/- 0.072"), "page example output");
        try (Uncertain l = Uncertain.newInput(4.00, 0.02); Uncertain w = Uncertain.newInput(3.00, 0.01); Uncertain area = l.mul(w)) {
            require(String.format(java.util.Locale.ROOT, "%.2f +/- %.3f", area.nominal(), area.stdDev()).equals("12.00 +/- 0.072"), "example output");
        }
        require(page.contains("INVALID_STD_DEV"), "page error example");
    }

    /**
     * Runs the tests.
     *
     * @param args "probe" runs the loader probe only
     * @throws Exception when a test cannot run
     */
    public static void main(String[] args) throws Exception {
        if (args.length > 0 && args[0].equals("probe")) {
            try {
                Native.platform();
                System.setProperty("os.arch", "unsupported-test-cpu");
                Uncertain.version();
            } catch (UncertainException e) {
                System.out.println(e.kind() + ": " + e.getMessage());
            }
            return;
        }
        coverage();
        errors();
        arithmetic();
        threads();
        callbacks();
        loader();
        page();
        System.out.println("BindingTest ok");
    }
}
