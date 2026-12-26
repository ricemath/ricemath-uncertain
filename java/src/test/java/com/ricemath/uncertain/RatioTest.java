package com.ricemath.uncertain;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.List;
import java.util.Map;
import java.util.OptionalDouble;

/** Replays the oracle rows of the ratio interval and checks the absent limit and the shared input. */
public final class RatioTest {
    private RatioTest() {}

    private static final Path ROOT = Path.of(System.getProperty("ricemath.repo", "."));

    private static final String[] NAMES = {"Bounded", "Outside", "AtMost", "AtLeast", "Unlimited"};

    private static void check(boolean ok, String what) {
        if (!ok) {
            throw new AssertionError(what);
        }
    }

    private static double num(Map<?, ?> row, String key) {
        return Double.parseDouble((String) row.get(key));
    }

    private static double[] want(Map<?, ?> row) {
        double nan = Double.NaN;
        return switch ((String) row.get("kind")) {
            case "Bounded" -> new double[] {num(row, "lower"), num(row, "upper")};
            case "Outside" -> new double[] {num(row, "at_most"), num(row, "at_least")};
            case "AtMost" -> new double[] {nan, num(row, "x")};
            case "AtLeast" -> new double[] {num(row, "x"), nan};
            default -> new double[] {nan, nan};
        };
    }

    private static double or(OptionalDouble x) {
        return x.isPresent() ? x.getAsDouble() : Double.NaN;
    }

    private static void replay() throws IOException {
        Map<?, ?> fixture = (Map<?, ?>) Json.parse(Files.readString(ROOT.resolve("tests/fixtures/ratio.json")));
        double tol = ((Number) ((Map<?, ?>) fixture.get("header")).get("tolerance_rel_f64")).doubleValue();
        List<?> cases = (List<?>) fixture.get("cases");
        check(cases.size() > 100, "rows");
        for (Object o : cases) {
            Map<?, ?> row = (Map<?, ?>) o;
            String name = (String) row.get("name");
            RatioInterval got = Uncertain.ratioInterval(num(row, "a"), num(row, "u_a"), num(row, "b"),
                    num(row, "u_b"), num(row, "correlation"), num(row, "k"));
            check(NAMES[got.kind().ordinal()].equals(row.get("kind")), name + " kind");
            double[] w = want(row);
            double[] g = {or(got.low()), or(got.high())};
            double scale = 0;
            for (double v : w) {
                scale = Double.isNaN(v) ? scale : Math.max(scale, Math.abs(v));
            }
            for (int i = 0; i < 2; i++) {
                check(Double.isNaN(w[i]) == Double.isNaN(g[i]), name + " absent limit " + i);
                check(Double.isNaN(w[i]) || Math.abs(g[i] - w[i]) <= tol * scale, name + " limit " + i);
            }
        }
    }

    private static void absent() {
        RatioInterval unlimited = Uncertain.ratioInterval(1, 1, 1, 1, 0, 2);
        check(unlimited.kind() == RatioKind.UNLIMITED, "unlimited kind");
        check(unlimited.low().isEmpty() && unlimited.high().isEmpty(), "unlimited limits");
        RatioInterval outside = Uncertain.ratioInterval(10, 0.5, 4, 2.5, -1, 2);
        check(outside.kind() == RatioKind.OUTSIDE, "outside kind");
        check(outside.low().isPresent() && outside.high().isPresent(), "outside limits exist");
        RatioInterval atMost = Uncertain.ratioInterval(6, 0.25, -1, 0.5, -1, 2);
        check(atMost.kind() == RatioKind.AT_MOST && atMost.low().isEmpty() && atMost.high().isPresent(), "at most");
        try {
            Uncertain.ratioInterval(1, -1, 2, 1, 0, 1);
            check(false, "negative sd must throw");
        } catch (UncertainException expected) {
            check(true, "thrown");
        }
    }

    private static void shared() {
        try (Uncertain x = Uncertain.newInput(10, 0.5); Uncertain y = Uncertain.newInput(4, 0.8);
                Uncertain b = x.add(y)) {
            RatioInterval of = Uncertain.ratioIntervalOf(x, b, 2);
            RatioInterval by = Uncertain.ratioInterval(x.nominal(), x.stdDev(), b.nominal(), b.stdDev(),
                    x.correlation(b), 2);
            check(of.kind() == by.kind(), "shared kind");
            check(Math.abs(or(of.low()) - or(by.low())) <= 1e-12 * Math.abs(or(by.low())), "shared low");
            check(Math.abs(or(of.high()) - or(by.high())) <= 1e-12 * Math.abs(or(by.high())), "shared high");
        }
    }

    /**
     * Runs the checks.
     *
     * @param args not used
     * @throws IOException when the oracle file cannot be read
     */
    public static void main(String[] args) throws IOException {
        replay();
        absent();
        shared();
        System.out.println("RatioTest ok");
    }
}
