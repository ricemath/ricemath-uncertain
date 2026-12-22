package com.ricemath.uncertain;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.List;
import java.util.Map;

/** Replays the oracle cases of the repository through the Java binding. */
public final class ReplayTest {
    private ReplayTest() {}

    private static final Path ROOT = Path.of(System.getProperty("ricemath.repo", "."));

    private static double number(Object o) {
        if (o instanceof Double d) {
            return d;
        }
        String s = String.valueOf(o).toLowerCase(java.util.Locale.ROOT);
        return switch (s) {
            case "nan" -> Double.NaN;
            case "inf", "infinity" -> Double.POSITIVE_INFINITY;
            case "-inf", "-infinity" -> Double.NEGATIVE_INFINITY;
            default -> Double.parseDouble(s);
        };
    }

    private static double[] doubles(Object list) {
        return ((List<?>) list).stream().mapToDouble(ReplayTest::number).toArray();
    }

    private static Uncertain evaluate(Map<?, ?> node, Uncertain[] inputs) {
        if (node.get("input") != null) {
            return inputs[(int) number(node.get("input"))].copy();
        }
        if (node.get("constant") != null) {
            return Uncertain.exact(number(node.get("constant")));
        }
        List<?> args = (List<?>) node.get("args");
        String op = (String) node.get("op");
        Uncertain a = evaluate((Map<?, ?>) args.get(0), inputs);
        if (args.size() == 1) {
            return switch (op) {
                case "neg" -> a.neg();
                case "exp" -> a.exp();
                case "exp2" -> a.exp2();
                case "exp_m1" -> a.expM1();
                case "ln" -> a.ln();
                case "ln_1p" -> a.ln1p();
                case "log10" -> a.log10();
                case "log2" -> a.log2();
                case "sqrt" -> a.sqrt();
                case "cbrt" -> a.cbrt();
                case "sin" -> a.sin();
                case "cos" -> a.cos();
                case "tan" -> a.tan();
                case "asin" -> a.asin();
                case "acos" -> a.acos();
                case "atan" -> a.atan();
                case "sinh" -> a.sinh();
                case "cosh" -> a.cosh();
                case "tanh" -> a.tanh();
                case "asinh" -> a.asinh();
                case "acosh" -> a.acosh();
                case "atanh" -> a.atanh();
                case "abs" -> a.abs();
                case "erf" -> a.erf();
                case "erfc" -> a.erfc();
                case "gamma" -> a.gamma();
                default -> throw new IllegalStateException("unknown operation " + op);
            };
        }
        Map<?, ?> second = (Map<?, ?>) args.get(1);
        Uncertain b = evaluate(second, inputs);
        return switch (op) {
            case "add" -> a.add(b);
            case "sub" -> a.sub(b);
            case "mul" -> a.mul(b);
            case "div" -> a.div(b);
            case "pow" -> a.pow(b);
            case "atan2" -> a.atan2(b);
            case "hypot" -> a.hypot(b);
            case "log" -> a.log(b.nominal());
            case "powf" -> a.powf(b.nominal());
            case "powi" -> a.powi((int) number(second.get("constant")));
            default -> throw new IllegalStateException("unknown operation " + op);
        };
    }

    private static void check(double actual, Object raw, double tolerance, String label) {
        double expected = number(raw);
        if (Double.isNaN(expected) || Double.isInfinite(expected)) {
            if (!(Double.isNaN(expected) && Double.isNaN(actual)) && actual != expected) {
                throw new AssertionError(label + ": " + actual + " != " + expected);
            }
            return;
        }
        double scale = expected == 0.0 ? 1.0 : Math.abs(expected);
        double delta = Math.abs(actual - expected) / scale;
        if (Double.isNaN(delta) || delta > tolerance) {
            throw new AssertionError(label + ": " + actual + " != " + expected + ", error " + delta);
        }
    }

    private static int replay(String cases, String results) throws IOException {
        Map<?, ?> document = (Map<?, ?>) Json.parse(Files.readString(ROOT.resolve("tools/oracle/" + cases)));
        List<?> list = (List<?>) document.get("cases");
        List<String> lines = Files.readAllLines(ROOT.resolve("tests/fixtures/" + results));
        Map<?, ?> header = (Map<?, ?>) Json.parse(lines.get(0));
        double tolerance = number(header.get("tolerance_rel"));
        Map<?, ?> byFunction = header.get("tolerance_rel_by_function") instanceof Map<?, ?> m ? m : Map.of();
        if (lines.size() - 1 != list.size()) {
            throw new AssertionError("case counts differ in " + cases);
        }
        int compared = 0;
        for (int i = 0; i < list.size(); i++) {
            Map<?, ?> c = (Map<?, ?>) list.get(i);
            Map<?, ?> row = (Map<?, ?>) Json.parse(lines.get(i + 1));
            if (number(row.get("id")) != number(c.get("id"))) {
                throw new AssertionError("row id differs at " + i);
            }
            Object outcome = row.get("o_outcome");
            if (outcome != null && !"values".equals(outcome)) {
                continue;
            }
            double tol = c.get("function") != null && byFunction.containsKey(c.get("function")) ? number(byFunction.get(c.get("function"))) : tolerance;
            String label = cases + " case " + c.get("id");
            double[] nominals = doubles(c.get("nominals"));
            double[][] cov = ((List<?>) c.get("covariance")).stream().map(ReplayTest::doubles).toArray(double[][]::new);
            Map<?, ?> expression = (Map<?, ?>) c.get("expression");
            Uncertain[] inputs = Uncertain.correlatedValues(nominals, cov);
            try (Uncertain value = evaluate(expression, inputs)) {
                check(value.nominal(), row.get("nominal"), tol, label + " nominal");
                check(value.stdDev(), row.get("std_dev"), tol, label + " std_dev");
            }
            Uncertain[] independent = new Uncertain[nominals.length];
            for (int j = 0; j < nominals.length; j++) {
                independent[j] = Uncertain.newInput(nominals[j], 1.0);
            }
            try (Uncertain value = evaluate(expression, independent)) {
                double[] expected = doubles(row.get("derivatives"));
                for (int j = 0; j < independent.length; j++) {
                    double actual;
                    try {
                        actual = value.derivative(independent[j]);
                    } catch (UncertainException e) {
                        actual = 0.0;
                    }
                    check(actual, expected[j], tol, label + " derivative " + j);
                }
            }
            compared++;
        }
        return compared;
    }

    /**
     * Runs the replay.
     *
     * @param args not used
     * @throws IOException when a case file cannot be read
     */
    public static void main(String[] args) throws IOException {
        int arith = replay("cases_arith.json", "arith_o.jsonl");
        int math = replay("cases_math.json", "math_o.jsonl");
        if (arith != 2048 || math < 2400) {
            throw new AssertionError("too few cases replayed: " + arith + " " + math);
        }
        System.out.println("ReplayTest ok: " + arith + " arithmetic cases, " + math + " function cases");
    }
}
