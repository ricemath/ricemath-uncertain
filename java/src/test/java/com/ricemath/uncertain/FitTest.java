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
        invalid();
        System.out.println("FitTest ok");
    }
}
