package com.ricemath.uncertain;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.List;
import java.util.Map;

/** Replays tests/fixtures/fit.json through the fit methods, and tests invalid input. */
public final class FitTest {
    private FitTest() {}

    private static final Path ROOT = Path.of(System.getProperty("ricemath.repo", "."));

    private static double[] doubles(Map<?, ?> c, String key) {
        return ((List<?>) c.get(key)).stream().mapToDouble(o -> Double.parseDouble(String.valueOf(o))).toArray();
    }

    /** Largest difference, relative to the largest absolute entry of the group. */
    private static double rel(double[] got, double[] want) {
        double scale = 0;
        for (double w : want) {
            scale = Math.max(scale, Math.abs(w));
        }
        double worst = 0;
        for (int i = 0; i < want.length; i++) {
            worst = Math.max(worst, Math.abs(got[i] - want[i]) / scale);
        }
        return worst;
    }

    private static void require(boolean ok, String message) {
        if (!ok) {
            throw new AssertionError(message);
        }
    }

    private static void replay() throws IOException {
        Map<?, ?> doc = (Map<?, ?>) Json.parse(Files.readString(ROOT.resolve("tests/fixtures/fit.json")));
        double tol = (Double) ((Map<?, ?>) doc.get("header")).get("tolerance_rel");
        for (Object o : (List<?>) doc.get("cases")) {
            Map<?, ?> c = (Map<?, ?>) o;
            String name = (String) c.get("name");
            double[] x = doubles(c, "x");
            double[] y = doubles(c, "y");
            double[] wantP = doubles(c, "params");
            int p = wantP.length;
            FitResult r = switch ((String) c.get("kind")) {
                case "weighted_line" -> Uncertain.fitLineWeighted(x, y, doubles(c, "sy"), false);
                case "york" -> Uncertain.fitLineYork(x, y, doubles(c, "sx"), doubles(c, "sy"), doubles(c, "rho"), false);
                case "polynomial" -> Uncertain.fitPolynomial(x, y, doubles(c, "sy"), p - 1, false);
                case "linear_model" -> Uncertain.fitLinearModel(doubles(c, "design"), p, y, doubles(c, "sy"), false);
                case "gls" -> Uncertain.fitGls(doubles(c, "design"), p, y, doubles(c, "covy"), false);
                default -> throw new AssertionError("kind");
            };
            require(r.dof() == ((Double) c.get("dof")).longValue(), name + " dof");
            require(rel(r.params(), wantP) <= tol, name + " params");
            require(rel(r.cov(), doubles(c, "cov")) <= tol, name + " cov");
            require(rel(new double[] {r.chi2()}, new double[] {Double.parseDouble((String) c.get("chi2"))}) <= tol, name + " chi2");
        }
    }

    private static double[] nums(Map<?, ?> c, String key) {
        return doubles(c, key);
    }

    private static double num(Map<?, ?> c, String key) {
        return Double.parseDouble(String.valueOf(c.get(key)));
    }

    private static void scatterReplay() throws IOException {
        Map<?, ?> doc = (Map<?, ?>) Json.parse(Files.readString(ROOT.resolve("tests/fixtures/line_scatter.json")));
        double tol = (Double) ((Map<?, ?>) doc.get("header")).get("tolerance_rel");
        String[] keys = {"YOnX", "XOnY", "Bisector", "Orthogonal"};
        for (Object o : (List<?>) doc.get("cases")) {
            Map<?, ?> c = (Map<?, ?>) o;
            double[] x = nums(c, "x");
            double[] y = nums(c, "y");
            double[] sx = nums(c, "sx");
            double[] sy = nums(c, "sy");
            double[] rho = c.get("rho") == null ? null : nums(c, "rho");
            for (int line = 0; line < 4; line++) {
                BcesResult r = Uncertain.fitLineBces(x, y, sx, sy, rho, line);
                Map<?, ?> b = (Map<?, ?>) ((Map<?, ?>) c.get("bces")).get(keys[line]);
                require(rel(r.params(), nums(b, "params")) <= tol, "bces params " + keys[line]);
                require(rel(r.cov(), nums(b, "cov")) <= tol, "bces cov " + keys[line]);
            }
            Map<?, ?> e = (Map<?, ?>) c.get("eval");
            double[] ab = {num(e, "a"), num(e, "b")};
            double chi = Uncertain.lineChi2(x, y, sx, sy, rho, ab, num(e, "eps"));
            require(Math.abs(chi - num(e, "chi2")) <= 1e-12 * Math.abs(num(e, "chi2")), "chi2");
            double ll = Uncertain.lineLnLikelihood(x, y, sx, sy, rho, ab, num(e, "eps"));
            require(Math.abs(ll - num(e, "ln_likelihood")) <= 1e-12 * Math.abs(num(e, "ln_likelihood")), "ln likelihood");
            Map<?, ?> m = (Map<?, ?>) c.get("ml");
            ScatterMlResult ml = Uncertain.fitLineScatterMl(x, y, sx, sy, rho);
            require(rel(ml.params(), new double[] {num(m, "a"), num(m, "b")}) <= tol, "ml params");
            ScatterResult fit = Uncertain.fitLineScatter(x, y, sx, sy, rho);
            ScatterResult at = Uncertain.lineScatterAtChi2(x, y, sx, sy, rho, x.length - 2);
            require(java.util.Arrays.equals(fit.params(), at.params()) && fit.dof() == x.length - 2, "scatter at target");
        }
        Map<?, ?> by = (Map<?, ?>) Json.parse(Files.readString(ROOT.resolve("tests/fixtures/line_bayes.json")));
        Map<?, ?> ch = (Map<?, ?>) by.get("chain");
        double ctol = (Double) by.get("tolerance_chain_rel");
        double[] cx = nums(ch, "x");
        List<?> upList = (List<?>) ch.get("upper");
        boolean[] up = new boolean[upList.size()];
        for (int i = 0; i < up.length; i++) {
            up[i] = (Boolean) upList.get(i);
        }
        BayesOptions opts = new BayesOptions(3, 0, 50, 1, ((Double) ch.get("seed")).longValue());
        BayesResult br = Uncertain.fitLineBayes(cx, nums(ch, "y"), nums(ch, "sx"), nums(ch, "sy"), nums(ch, "rho"), up, opts, true);
        require(br.samples() == 50 && br.chain() != null && br.chain().length == 150, "bayes samples");
        List<?> rows = (List<?>) ch.get("chain");
        for (int i = 0; i < rows.size(); i++) {
            List<?> row = (List<?>) rows.get(i);
            for (int j = 0; j < row.size(); j++) {
                double want = Double.parseDouble(String.valueOf(row.get(j)));
                require(Math.abs(br.chain()[3 * i + j] - want) <= ctol * Math.max(Math.abs(want), 1.0), "bayes chain");
            }
        }
        require(Uncertain.lineBayesWorkLen(cx.length, 3) == 4L * cx.length + 21, "bayes work length");
        double[] t = {0, 1, 2, 3};
        double[] small = {0.1, 0.1, 0.1, 0.1};
        double[] neg = {-1, -1, -1, -1};
        for (Runnable bad : new Runnable[] {() -> Uncertain.fitLineBces(t, t, small, neg, null, 0),
                () -> Uncertain.fitLineScatter(t, t, small, neg, null),
                () -> Uncertain.fitLineBayes(t, t, small, small, null, null, null, false)}) {
            try {
                bad.run();
                require(false, "invalid input must throw");
            } catch (UncertainException expected) {
                require(expected.kind() != null, "kind");
            }
        }
    }

    private static void invalid() {
        double[] x = {0, 1, 2};
        double[] y = {1, 2, 3};
        UncertainException e = null;
        try {
            Uncertain.fitLineWeighted(x, y, new double[] {0, 1, 1}, false);
        } catch (UncertainException caught) {
            e = caught;
        }
        require(e != null && e.kind() == ErrorKind.FIT_INVALID_UNCERTAINTY, "zero deviation: " + e);
        try {
            Uncertain.fitLineWeighted(x, new double[] {1}, y, false);
            require(false, "length mismatch must throw");
        } catch (UncertainException caught) {
            require(caught.kind() == ErrorKind.DIMENSION_MISMATCH, "kind " + caught.kind());
        }
        double[] line = Uncertain.linePredict(new double[] {1, 2}, new double[] {0.01, 0, 0, 0.04}, 3);
        require(line[0] == 7 && Math.abs(line[1] - Math.sqrt(0.37)) < 1e-15, "predict");
        require(Uncertain.fitWorkLenNormal(3) == 9 && Uncertain.fitWorkLenGls(3, 2) == 22, "work lengths");
        Uncertain[] v = Uncertain.fitParameters(new double[] {1, 2}, new double[] {0.01, 0, 0, 0.04});
        require(Math.abs(v[1].stdDev() - 0.2) < 1e-15, "fitParameters");
        v[0].close();
        v[1].close();
    }

    /**
     * Runs the tests.
     *
     * @param args not used
     * @throws IOException when the fixture cannot be read
     */
    public static void main(String[] args) throws IOException {
        replay();
        scatterReplay();
        invalid();
        System.out.println("FitTest ok");
    }
}
