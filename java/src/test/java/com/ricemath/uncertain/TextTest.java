package com.ricemath.uncertain;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.List;
import java.util.Map;
import java.util.function.Supplier;

/** Replays tests/fixtures/format.json and combine.json through the text and weighted mean methods. */
public final class TextTest {
    private TextTest() {}

    private static final Path ROOT = Path.of(System.getProperty("ricemath.repo", "."));

    private static void require(boolean ok, String message) {
        if (!ok) {
            throw new AssertionError(message);
        }
    }

    private static double number(Map<?, ?> c, String key) {
        return Double.parseDouble(String.valueOf(c.get(key)));
    }

    private static double[] doubles(Map<?, ?> c, String key) {
        return ((List<?>) c.get(key)).stream().mapToDouble(o -> Double.parseDouble(String.valueOf(o))).toArray();
    }

    private static boolean close(double got, double want, double tol) {
        return Math.abs(got - want) <= tol * Math.max(Math.abs(want), 1e-300) || Math.abs(got - want) <= tol && want == 0;
    }

    private static UncertainException thrown(Supplier<Object> call) {
        try {
            call.get();
        } catch (UncertainException e) {
            return e;
        }
        throw new AssertionError("no exception");
    }

    private static void text() throws IOException {
        List<String> styles = List.of("PlusMinus", "PlusMinusSign", "Parenthesis", "Latex", "Percent");
        List<String> exps = List.of("Auto", "Never", "Always", "Engineering");
        List<String> lines = Files.readAllLines(ROOT.resolve("tests/fixtures/format.json"));
        int count = 0;
        int parsed = 0;
        for (String line : lines.subList(1, lines.size())) {
            Map<?, ?> c = (Map<?, ?>) Json.parse(line);
            int style = styles.indexOf((String) c.get("style"));
            TextOptions o = new TextOptions((int) number(c, "digits"), style, exps.indexOf((String) c.get("exponent")),
                    (Boolean) c.get("always_sign"));
            String want = (String) c.get("text");
            require(Uncertain.format(number(c, "v"), number(c, "u"), o).equals(want), "format " + line);
            count++;
            if (style != 4) {
                double[] p = Uncertain.parse(want, false);
                require(p[0] == Double.parseDouble((String) c.get("rv")) && p[1] == Double.parseDouble((String) c.get("ru")),
                        "parse " + want);
                parsed++;
            }
        }
        require(count >= 700 && parsed > 500, "too few text cases");
        try (Uncertain x = Uncertain.newInput(0.2, 0.01)) {
            require(x.toString().equals("0.200+/-0.010"), "toString");
            require(x.toString(new TextOptions(1, 2, 0, false)).equals("0.20(1)"), "toString options");
        }
        require(Uncertain.formatF32(0.2f, 0.01f, null).equals("0.200+/-0.010"), "float");
        UncertainException bad = thrown(() -> Uncertain.parse("1.2(3", false));
        require(bad.kind() == ErrorKind.PARSE_ERROR && bad.position() == 5, "parse error position");
        require(thrown(() -> Uncertain.format(1.0, -1.0, null)).kind() == ErrorKind.FORMAT_NEGATIVE_UNCERTAINTY, "negative");
        require(thrown(() -> Uncertain.format(1.0, 1.0, new TextOptions(2, 9, 0, false))).kind() == ErrorKind.INVALID_OPTION,
                "option code");
    }

    private static void mean() throws IOException {
        Map<?, ?> doc = (Map<?, ?>) Json.parse(Files.readString(ROOT.resolve("tests/fixtures/combine.json")));
        double tol = (Double) ((Map<?, ?>) doc.get("header")).get("tolerance_rel");
        for (Object o : (List<?>) doc.get("cases")) {
            Map<?, ?> c = (Map<?, ?>) o;
            double[] x = doubles(c, "x");
            String name = (String) c.get("name");
            CombineResult r;
            if ("plain".equals(c.get("kind"))) {
                double[] u = doubles(c, "u");
                r = Uncertain.weightedMean(x, u);
                require(close(Uncertain.weightedMeanScaled(x, u).uExternal(), number(c, "u_scaled"), tol), name + " scaled");
                double[] w = Uncertain.weightsOfMean(u);
                double[] want = doubles(c, "weights");
                for (int i = 0; i < w.length; i++) {
                    require(close(w[i], want[i], tol), name + " weight");
                }
            } else {
                r = Uncertain.weightedMeanCorrelated(x, doubles(c, "cov"));
            }
            require(close(r.mean(), number(c, "mean"), tol) && close(r.uInternal(), number(c, "u_internal"), tol), name + " mean");
            require(close(r.chi2(), number(c, "chi2"), tol) && close(r.uExternal(), number(c, "u_external"), tol), name + " chi2");
            require(r.dof() == (long) number(c, "dof"), name + " dof");
        }
        require(thrown(() -> Uncertain.weightedMean(new double[] {1, 2}, new double[] {1, 0})).kind()
                == ErrorKind.COMBINE_INVALID_UNCERTAINTY, "zero deviation");
        require(thrown(() -> Uncertain.weightedMean(new double[] {1, 2}, new double[] {1})).kind()
                == ErrorKind.DIMENSION_MISMATCH, "lengths");
        require(Uncertain.agreesWithin(1, 1, 2, 1, 0, 1) && Uncertain.combineWorkLen(3) == 15, "agrees");
        try (Uncertain a = Uncertain.newInput(10, 1); Uncertain b = Uncertain.newInput(12, 2)) {
            Object[] pair = Uncertain.weightedMeanOf(a, b);
            try (Uncertain m = (Uncertain) pair[0]) {
                require(Math.abs(m.nominal() - 10.4) < 1e-13, "mean of handles");
            }
        }
    }

    /**
     * Runs the tests.
     *
     * @param args not used
     * @throws IOException when a reference file cannot be read
     */
    public static void main(String[] args) throws IOException {
        text();
        mean();
        System.out.println("TextTest ok");
    }
}
