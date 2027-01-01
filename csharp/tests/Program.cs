// Console tests of the C# binding. The exit code is not zero when a test fails.
using System.Reflection;
using System.Text.RegularExpressions;
using RiceMath.Uncertain;

string root = Environment.GetEnvironmentVariable("RICEMATH_REPO") ?? Directory.GetCurrentDirectory();
var tests = new (string Name, Action Run)[]
{
    ("header coverage", () => Tests.HeaderCoverage(root)),
    ("replay of the oracle cases", () => Tests.Replay(root)),
    ("ratio interval", () => Tests.Ratio(root)),
    ("fits of data with uncertainties", () => Tests.Fits(root)),
    ("text forms and weighted mean", () => Tests.TextAndMean(root)),
    ("line fits with scatter and upper limits", () => Tests.ScatterFits(root)),
    ("errors", Tests.Errors),
    ("callback", Tests.Callback),
    ("threads", Tests.Threads),
    ("loader message", Tests.LoaderMessage),
};
int failed = 0;
foreach (var (name, run) in tests)
{
    try
    {
        run();
        Console.WriteLine($"ok   {name}");
    }
    catch (Exception e)
    {
        failed++;
        Console.WriteLine($"FAIL {name}: {e.Message}");
    }
}

return failed == 0 ? 0 : 1;

internal static class Tests
{
    private static readonly Dictionary<string, string> Renamed = new()
    {
        ["new"] = "NewInput",
        ["free"] = "Dispose",
        ["clone"] = "Copy",
    };

    /// <summary>The C functions that have no method, each with its reason in csharp/README.md.</summary>
    private static readonly string[] Excepted = ["status_name"];

    private static void Require(bool ok, string message)
    {
        if (!ok)
        {
            throw new InvalidOperationException(message);
        }
    }

    private static string Pascal(string snake) =>
        string.Concat(snake.Split('_').Select(p => char.ToUpperInvariant(p[0]) + p[1..]));

    internal static void HeaderCoverage(string root)
    {
        string header = File.ReadAllText(Path.Combine(root, "capi/include/ricemath_uncertain.h"));
        string readme = File.ReadAllText(Path.Combine(root, "csharp/README.md"));
        var names = Regex.Matches(header, @"\brm_uncertain_([a-z0-9_]+)\(")
            .Select(m => m.Groups[1].Value).Where(n => n != "mc_fn").Distinct().ToList();
        Require(names.Count >= 50, $"too few functions in the header: {names.Count}");
        var methods = typeof(Uncertain).GetMethods(BindingFlags.Public | BindingFlags.Static | BindingFlags.Instance | BindingFlags.DeclaredOnly)
            .Select(m => m.Name).ToHashSet();
        foreach (string n in names)
        {
            string method = Renamed.GetValueOrDefault(n) ?? Pascal(n);
            if (methods.Contains(method))
            {
                continue;
            }

            Require(Excepted.Contains(n), $"rm_uncertain_{n} has no method {method} and is not in the exception list");
            Require(readme.Contains($"rm_uncertain_{n}", StringComparison.Ordinal), $"rm_uncertain_{n} has no reason in csharp/README.md");
        }

        foreach (string e in Excepted)
        {
            Require(names.Contains(e), $"exception list names {e}, which is not in the header");
        }
    }

    private static double Number(System.Text.Json.JsonElement e) => e.ValueKind switch
    {
        System.Text.Json.JsonValueKind.Number => e.GetDouble(),
        System.Text.Json.JsonValueKind.Null => double.NaN,
        _ => e.GetString()!.ToLowerInvariant() switch
        {
            "nan" => double.NaN,
            "inf" or "infinity" => double.PositiveInfinity,
            "-inf" or "-infinity" => double.NegativeInfinity,
            var s => double.Parse(s, System.Globalization.CultureInfo.InvariantCulture),
        },
    };

    private static Uncertain Evaluate(System.Text.Json.JsonElement node, Uncertain[] inputs)
    {
        if (node.TryGetProperty("input", out var inp) && inp.ValueKind != System.Text.Json.JsonValueKind.Null)
        {
            return inputs[(int)Number(inp)].Copy();
        }

        if (node.TryGetProperty("constant", out var c) && c.ValueKind != System.Text.Json.JsonValueKind.Null)
        {
            return Uncertain.Exact(Number(c));
        }

        string op = node.GetProperty("op").GetString()!;
        var args = node.GetProperty("args");
        using Uncertain a = Evaluate(args[0], inputs);
        if (args.GetArrayLength() == 1)
        {
            return op switch
            {
                "neg" => a.Neg(),
                "exp" => a.Exp(),
                "exp2" => a.Exp2(),
                "exp_m1" => a.ExpM1(),
                "ln" => a.Ln(),
                "ln_1p" => a.Ln1p(),
                "log10" => a.Log10(),
                "log2" => a.Log2(),
                "sqrt" => a.Sqrt(),
                "cbrt" => a.Cbrt(),
                "sin" => a.Sin(),
                "cos" => a.Cos(),
                "tan" => a.Tan(),
                "asin" => a.Asin(),
                "acos" => a.Acos(),
                "atan" => a.Atan(),
                "sinh" => a.Sinh(),
                "cosh" => a.Cosh(),
                "tanh" => a.Tanh(),
                "asinh" => a.Asinh(),
                "acosh" => a.Acosh(),
                "atanh" => a.Atanh(),
                "abs" => a.Abs(),
                "erf" => a.Erf(),
                "erfc" => a.Erfc(),
                "gamma" => a.Gamma(),
                _ => throw new InvalidOperationException("unknown operation " + op),
            };
        }

        using Uncertain b = Evaluate(args[1], inputs);
        return op switch
        {
            "add" => a.Add(b),
            "sub" => a.Sub(b),
            "mul" => a.Mul(b),
            "div" => a.Div(b),
            "pow" => a.Pow(b),
            "atan2" => a.Atan2(b),
            "hypot" => a.Hypot(b),
            "log" => a.Log(b.Nominal()),
            "powf" => a.Powf(b.Nominal()),
            "powi" => a.Powi((int)Number(args[1].GetProperty("constant"))),
            _ => throw new InvalidOperationException("unknown operation " + op),
        };
    }

    private static void Check(double actual, double expected, double tolerance, string label)
    {
        if (double.IsNaN(expected) || double.IsInfinity(expected))
        {
            Require((double.IsNaN(expected) && double.IsNaN(actual)) || actual == expected, $"{label}: {actual} != {expected}");
            return;
        }

        double delta = Math.Abs(actual - expected) / (expected == 0.0 ? 1.0 : Math.Abs(expected));
        Require(!double.IsNaN(delta) && delta <= tolerance, $"{label}: {actual} != {expected}, error {delta}");
    }

    private static int ReplayFile(string root, string cases, string results)
    {
        using var doc = System.Text.Json.JsonDocument.Parse(File.ReadAllText(Path.Combine(root, "tools/oracle", cases)));
        var list = doc.RootElement.GetProperty("cases").EnumerateArray().ToList();
        string[] lines = File.ReadAllLines(Path.Combine(root, "tests/fixtures", results));
        using var headerDoc = System.Text.Json.JsonDocument.Parse(lines[0]);
        var header = headerDoc.RootElement;
        double tolerance = Number(header.GetProperty("tolerance_rel"));
        Require(lines.Length - 1 == list.Count, $"case counts differ in {cases}");
        int compared = 0;
        for (int i = 0; i < list.Count; i++)
        {
            var c = list[i];
            using var rowDoc = System.Text.Json.JsonDocument.Parse(lines[i + 1]);
            var row = rowDoc.RootElement;
            if (row.TryGetProperty("o_outcome", out var outcome) && outcome.GetString() != "values")
            {
                continue;
            }

            double tol = tolerance;
            if (header.TryGetProperty("tolerance_rel_by_function", out var by) && by.ValueKind == System.Text.Json.JsonValueKind.Object
                && c.TryGetProperty("function", out var fn) && fn.ValueKind == System.Text.Json.JsonValueKind.String
                && by.TryGetProperty(fn.GetString()!, out var t))
            {
                tol = Number(t);
            }

            string label = $"{cases} case {c.GetProperty("id")}";
            double[] nominals = c.GetProperty("nominals").EnumerateArray().Select(Number).ToArray();
            int n = nominals.Length;
            double[] cov = c.GetProperty("covariance").EnumerateArray().SelectMany(r => r.EnumerateArray().Select(Number)).ToArray();
            var expression = c.GetProperty("expression");
            var inputs = Uncertain.CorrelatedValues(nominals, cov);
            using (var value = Evaluate(expression, inputs))
            {
                Check(value.Nominal(), Number(row.GetProperty("nominal")), tol, label + " nominal");
                Check(value.StdDev(), Number(row.GetProperty("std_dev")), tol, label + " std_dev");
            }

            foreach (var input in inputs)
            {
                input.Dispose();
            }

            var independent = nominals.Select(x => Uncertain.NewInput(x, 1.0)).ToArray();
            using (var value = Evaluate(expression, independent))
            {
                double[] expected = row.GetProperty("derivatives").EnumerateArray().Select(Number).ToArray();
                for (int j = 0; j < n; j++)
                {
                    double actual;
                    try
                    {
                        actual = value.Derivative(independent[j]);
                    }
                    catch (UncertainException)
                    {
                        actual = 0.0;
                    }

                    Check(actual, expected[j], tol, label + " derivative " + j);
                }
            }

            foreach (var input in independent)
            {
                input.Dispose();
            }

            compared++;
        }

        return compared;
    }

    internal static void Replay(string root)
    {
        int arith = ReplayFile(root, "cases_arith.json", "arith_o.jsonl");
        int math = ReplayFile(root, "cases_math.json", "math_o.jsonl");
        Require(arith == 2048 && math >= 2400, $"too few cases replayed: {arith} {math}");
    }

    private static double? Limit(System.Text.Json.JsonElement c, string key) =>
        c.TryGetProperty(key, out var e) ? Scalar(c, key) : null;

    internal static void Ratio(string root)
    {
        using var doc = System.Text.Json.JsonDocument.Parse(File.ReadAllText(Path.Combine(root, "tests", "fixtures", "ratio.json")));
        double tol = doc.RootElement.GetProperty("header").GetProperty("tolerance_rel_f64").GetDouble();
        int rows = 0;
        foreach (var c in doc.RootElement.GetProperty("cases").EnumerateArray())
        {
            string name = c.GetProperty("name").GetString()!;
            string kind = c.GetProperty("kind").GetString()!;
            var got = Uncertain.RatioInterval(Scalar(c, "a"), Scalar(c, "u_a"), Scalar(c, "b"), Scalar(c, "u_b"), Scalar(c, "correlation"), Scalar(c, "k"));
            Require(got.Kind.ToString() == kind, $"{name} kind");
            (double? low, double? high) = kind switch
            {
                "Bounded" => (Limit(c, "lower"), Limit(c, "upper")),
                "Outside" => (Limit(c, "at_most"), Limit(c, "at_least")),
                "AtMost" => ((double?)null, Limit(c, "x")),
                "AtLeast" => (Limit(c, "x"), (double?)null),
                _ => ((double?)null, (double?)null),
            };
            double scale = Math.Max(Math.Abs(low ?? 0.0), Math.Abs(high ?? 0.0));
            foreach ((double? g, double? w) in new[] { (got.Low, low), (got.High, high) })
            {
                Require(g.HasValue == w.HasValue, $"{name} absent limit");
                Require(!w.HasValue || Math.Abs(g!.Value - w.Value) <= tol * scale, $"{name} limit");
            }

            rows++;
        }

        Require(rows > 100, "too few ratio rows");
        var unlimited = Uncertain.RatioInterval(1.0, 1.0, 1.0, 1.0, 0.0, 2.0);
        Require(unlimited.Kind == RatioKind.Unlimited && unlimited.Low is null && unlimited.High is null, "unlimited");
        var outside = Uncertain.RatioInterval(10.0, 0.5, 4.0, 2.5, -1.0, 2.0);
        Require(outside.Kind == RatioKind.Outside && outside.Low.HasValue && outside.High.HasValue, "outside");
        Require(Assert<UncertainException>(() => Uncertain.RatioInterval(1.0, -1.0, 2.0, 1.0, 0.0, 1.0)) is not null, "negative sd");
        using var x = Uncertain.NewInput(10.0, 0.5);
        using var y = Uncertain.NewInput(4.0, 0.8);
        using var sum = x.Add(y);
        var of = Uncertain.RatioIntervalOf(x, sum, 2.0);
        var by = Uncertain.RatioInterval(x.Nominal(), x.StdDev(), sum.Nominal(), sum.StdDev(), x.Correlation(sum), 2.0);
        Require(of.Kind == by.Kind && Close(of.Low!.Value, by.Low!.Value, 1e-12) && Close(of.High!.Value, by.High!.Value, 1e-12), "shared input");
    }

    private static double[] Doubles(System.Text.Json.JsonElement c, string key) =>
        c.GetProperty(key).EnumerateArray()
            .Select(v => double.Parse(v.GetString()!, System.Globalization.CultureInfo.InvariantCulture)).ToArray();

    private static double Relative(double[] got, double[] want)
    {
        double scale = want.Max(Math.Abs);
        return got.Zip(want, (g, w) => Math.Abs(g - w) / scale).Max();
    }

    private static bool Close(double got, double want, double tol) =>
        want == 0.0 ? Math.Abs(got) <= tol : Math.Abs(got - want) <= tol * Math.Abs(want);

    private static double Scalar(System.Text.Json.JsonElement c, string key) =>
        double.Parse(c.GetProperty(key).GetString()!, System.Globalization.CultureInfo.InvariantCulture);

    internal static void TextAndMean(string root)
    {
        string[] styles = ["PlusMinus", "PlusMinusSign", "Parenthesis", "Latex", "Percent"];
        string[] exps = ["Auto", "Never", "Always", "Engineering"];
        string[] lines = File.ReadAllLines(Path.Combine(root, "tests/fixtures/format.json"));
        int count = 0, parsed = 0;
        foreach (string line in lines.Skip(1))
        {
            using var doc = System.Text.Json.JsonDocument.Parse(line);
            var c = doc.RootElement;
            var o = new TextOptions(c.GetProperty("digits").GetInt32(), (TextStyle)Array.IndexOf(styles, c.GetProperty("style").GetString()),
                (TextExponent)Array.IndexOf(exps, c.GetProperty("exponent").GetString()), c.GetProperty("always_sign").GetBoolean());
            string want = c.GetProperty("text").GetString()!;
            Require(Uncertain.Format(c.GetProperty("v").GetDouble(), c.GetProperty("u").GetDouble(), o) == want, $"format {line}");
            count++;
            if (o.Style != TextStyle.Percent)
            {
                var (v, u) = Uncertain.Parse(want);
                var inv = System.Globalization.CultureInfo.InvariantCulture;
                Require(v == double.Parse(c.GetProperty("rv").GetString()!, inv) && u == double.Parse(c.GetProperty("ru").GetString()!, inv), $"parse {want}");
                parsed++;
            }
        }

        Require(count >= 700 && parsed > 500, "too few text cases");
        using (var x = Uncertain.NewInput(0.2, 0.01))
        {
            Require(x.ToString() == "0.200+/-0.010" && x.ToString("1b") == "0.20(1)", "ToString");
        }

        var bad = Assert<UncertainException>(() => Uncertain.Parse("1.2(3"));
        Require(bad.Kind == ErrorKind.ParseError && bad.Position == 5, "parse error position");
        Require(Assert<UncertainException>(() => Uncertain.Format(1.0, -1.0)).Kind == ErrorKind.FormatNegativeUncertainty, "negative");

        using var cdoc = System.Text.Json.JsonDocument.Parse(File.ReadAllText(Path.Combine(root, "tests/fixtures/combine.json")));
        double tol = cdoc.RootElement.GetProperty("header").GetProperty("tolerance_rel").GetDouble();
        foreach (var c in cdoc.RootElement.GetProperty("cases").EnumerateArray())
        {
            double[] x = Doubles(c, "x");
            CombineResult r;
            if (c.GetProperty("kind").GetString() == "plain")
            {
                double[] u = Doubles(c, "u");
                r = Uncertain.WeightedMean(x, u);
                Require(Close(Uncertain.WeightedMeanScaled(x, u).UExternal, Scalar(c, "u_scaled"), tol), "scaled");
                Require(Uncertain.WeightsOfMean(u).Zip(Doubles(c, "weights"), (g, h) => Close(g, h, tol)).All(b => b), "weights");
            }
            else
            {
                r = Uncertain.WeightedMeanCorrelated(x, Doubles(c, "cov"));
            }

            string name = c.GetProperty("name").GetString()!;
            Require(Close(r.Mean, Scalar(c, "mean"), tol) && Close(r.UInternal, Scalar(c, "u_internal"), tol), $"{name} mean");
            Require(Close(r.Chi2, Scalar(c, "chi2"), tol) && Close(r.UExternal, Scalar(c, "u_external"), tol), $"{name} chi2");
            Require(r.Dof == c.GetProperty("dof").GetInt64(), $"{name} dof");
        }

        Require(Assert<UncertainException>(() => Uncertain.WeightedMean([1.0, 2.0], [1.0, 0.0])).Kind == ErrorKind.CombineInvalidUncertainty, "zero deviation");
        Require(Assert<UncertainException>(() => Uncertain.WeightedMean([1.0, 2.0], [1.0])).Kind == ErrorKind.DimensionMismatch, "lengths");
        Require(Uncertain.AgreesWithin(1.0, 1.0, 2.0, 1.0, 0.0, 1.0) && Uncertain.CombineWorkLen(3) == 15, "agrees");
        using var a = Uncertain.NewInput(10.0, 1.0);
        using var b = Uncertain.NewInput(12.0, 2.0);
        var (mean, _) = Uncertain.WeightedMeanOf([a, b]);
        Require(Math.Abs(mean.Nominal() - 10.4) < 1e-13, "mean of handles");
        mean.Dispose();
    }

    private static double[] Nums(System.Text.Json.JsonElement c, string key) =>
        c.GetProperty(key).EnumerateArray().Select(v => v.ValueKind == System.Text.Json.JsonValueKind.String
            ? double.Parse(v.GetString()!, System.Globalization.CultureInfo.InvariantCulture) : v.GetDouble()).ToArray();

    private static double Num(System.Text.Json.JsonElement c, string key) =>
        c.GetProperty(key).ValueKind == System.Text.Json.JsonValueKind.String
            ? double.Parse(c.GetProperty(key).GetString()!, System.Globalization.CultureInfo.InvariantCulture) : c.GetProperty(key).GetDouble();

    internal static void ScatterFits(string root)
    {
        using var doc = System.Text.Json.JsonDocument.Parse(File.ReadAllText(Path.Combine(root, "tests/fixtures/line_scatter.json")));
        double tol = doc.RootElement.GetProperty("header").GetProperty("tolerance_rel").GetDouble();
        var lines = new (string Key, BcesLine Line)[] { ("YOnX", BcesLine.YOnX), ("XOnY", BcesLine.XOnY), ("Bisector", BcesLine.Bisector), ("Orthogonal", BcesLine.Orthogonal) };
        int count = 0;
        foreach (var c in doc.RootElement.GetProperty("cases").EnumerateArray())
        {
            double[] x = Nums(c, "x"), y = Nums(c, "y"), sx = Nums(c, "sx"), sy = Nums(c, "sy");
            double[] rho = c.GetProperty("rho").ValueKind == System.Text.Json.JsonValueKind.Null ? [] : Nums(c, "rho");
            foreach (var (key, line) in lines)
            {
                var r = Uncertain.FitLineBces(x, y, sx, sy, rho, line);
                var b = c.GetProperty("bces").GetProperty(key);
                Require(Relative(r.Parameters, Nums(b, "params")) <= tol, $"bces {key} parameters");
                Require(Relative(r.Covariance, Nums(b, "cov")) <= tol, $"bces {key} covariance");
            }

            var e = c.GetProperty("eval");
            double[] ab = [Num(e, "a"), Num(e, "b")];
            double eps = Num(e, "eps");
            double chi = Uncertain.LineChi2(x, y, sx, sy, ab, eps, rho);
            Require(Math.Abs(chi - Num(e, "chi2")) <= 1e-12 * Math.Abs(Num(e, "chi2")), "chi2");
            double ll = Uncertain.LineLnLikelihood(x, y, sx, sy, ab, eps, rho);
            Require(Math.Abs(ll - Num(e, "ln_likelihood")) <= 1e-12 * Math.Abs(Num(e, "ln_likelihood")), "ln likelihood");
            var ml = Uncertain.FitLineScatterMl(x, y, sx, sy, rho);
            var m = c.GetProperty("ml");
            Require(Relative(ml.Parameters, [Num(m, "a"), Num(m, "b")]) <= tol, "ml parameters");
            var fit = Uncertain.FitLineScatter(x, y, sx, sy, rho);
            var at = Uncertain.LineScatterAtChi2(x, y, sx, sy, x.Length - 2, rho);
            Require(fit.Parameters.SequenceEqual(at.Parameters) && fit.Dof == x.Length - 2, "scatter at target");
            count++;
        }

        Require(count >= 1, "no scatter cases");
        using var by = System.Text.Json.JsonDocument.Parse(File.ReadAllText(Path.Combine(root, "tests/fixtures/line_bayes.json")));
        var ch = by.RootElement.GetProperty("chain");
        double ctol = by.RootElement.GetProperty("tolerance_chain_rel").GetDouble();
        double[] cx = Nums(ch, "x");
        bool[] up = ch.GetProperty("upper").EnumerateArray().Select(v => v.GetBoolean()).ToArray();
        var opts = new BayesOptions(Components: ch.GetProperty("components").GetInt64(), BurnIn: 0, Samples: 50, Thin: 1, Seed: ch.GetProperty("seed").GetUInt64());
        var br = Uncertain.FitLineBayes(cx, Nums(ch, "y"), Nums(ch, "sx"), Nums(ch, "sy"), Nums(ch, "rho"), up, opts, keepChain: true);
        Require(br.Samples == 50 && br.Chain is not null, "bayes samples");
        int row = 0;
        foreach (var r in ch.GetProperty("chain").EnumerateArray())
        {
            int col = 0;
            foreach (var w in r.EnumerateArray())
            {
                double want = w.GetDouble();
                Require(Math.Abs(br.Chain![3 * row + col] - want) <= ctol * Math.Max(Math.Abs(want), 1.0), "bayes chain");
                col++;
            }

            row++;
        }

        Require(Uncertain.LineBayesWorkLen(cx.Length, 3) == 4 * cx.Length + 21, "bayes work length");
        double[] t = [0.0, 1.0, 2.0, 3.0];
        Require(Assert<UncertainException>(() => Uncertain.FitLineBces(t, t, [0.1, 0.1, 0.1, 0.1], [-1.0, -1.0, -1.0, -1.0])).Kind == ErrorKind.FitInvalidUncertainty, "bces negative sy");
        Assert<UncertainException>(() => Uncertain.FitLineScatter(t, t, [0.1, 0.1, 0.1, 0.1], [-1.0, -1.0, -1.0, -1.0]));
        Assert<UncertainException>(() => Uncertain.FitLineBayes(t, t, [0.1, 0.1, 0.1, 0.1], [0.1, 0.1, 0.1, 0.1]));
    }

    internal static void Fits(string root)
    {
        using var doc = System.Text.Json.JsonDocument.Parse(File.ReadAllText(Path.Combine(root, "tests/fixtures/fit.json")));
        double tol = doc.RootElement.GetProperty("header").GetProperty("tolerance_rel").GetDouble();
        int count = 0;
        foreach (var c in doc.RootElement.GetProperty("cases").EnumerateArray())
        {
            string name = c.GetProperty("name").GetString()!;
            double[] x = Doubles(c, "x"), y = Doubles(c, "y"), want = Doubles(c, "params");
            int p = want.Length;
            FitResult r = c.GetProperty("kind").GetString() switch
            {
                "weighted_line" => Uncertain.FitLineWeighted(x, y, Doubles(c, "sy")),
                "york" => Uncertain.FitLineYork(x, y, Doubles(c, "sx"), Doubles(c, "sy"), Doubles(c, "rho")),
                "polynomial" => Uncertain.FitPolynomial(x, y, Doubles(c, "sy"), p - 1),
                "linear_model" => Uncertain.FitLinearModel(Doubles(c, "design"), p, y, Doubles(c, "sy")),
                "gls" => Uncertain.FitGls(Doubles(c, "design"), p, y, Doubles(c, "covy")),
                _ => throw new InvalidOperationException("kind"),
            };
            double chi2 = double.Parse(c.GetProperty("chi2").GetString()!, System.Globalization.CultureInfo.InvariantCulture);
            Require(r.Dof == c.GetProperty("dof").GetInt64(), $"{name} dof");
            Require(Relative(r.Parameters, want) <= tol, $"{name} parameters");
            Require(Relative(r.Covariance, Doubles(c, "cov")) <= tol, $"{name} covariance");
            Require(Relative([r.Chi2], [chi2]) <= tol, $"{name} chi2");
            count++;
        }

        Require(count >= 7, $"too few fit cases: {count}");
        double[] line = [0.0, 1.0, 2.0];
        var e = Assert<UncertainException>(() => Uncertain.FitLineWeighted(line, [1.0, 2.0, 3.0], [0.0, 1.0, 1.0]));
        Require(e.Kind == ErrorKind.FitInvalidUncertainty, "zero deviation");
        var m = Assert<UncertainException>(() => Uncertain.FitLineWeighted(line, [1.0], [1.0, 1.0, 1.0]));
        Require(m.Kind == ErrorKind.DimensionMismatch, "length mismatch");
        var (v, sd) = Uncertain.LinePredict([1.0, 2.0], [0.01, 0.0, 0.0, 0.04], 3.0);
        Require(v == 7.0 && Math.Abs(sd - Math.Sqrt(0.37)) < 1e-15, "predict");
        Require(Uncertain.FitWorkLenNormal(3) == 9 && Uncertain.FitWorkLenGls(3, 2) == 22, "work lengths");
        var vals = Uncertain.FitParameters([1.0, 2.0], [0.01, 0.0, 0.0, 0.04]);
        Require(Math.Abs(vals[1].StdDev() - 0.2) < 1e-15, "fit parameters");
        foreach (var u in vals)
        {
            u.Dispose();
        }
    }

    internal static void Errors()
    {
        // Given whole numbers, exact values survive and inexact ones return status 33.
        foreach (long value in new long[] { 0, -1, 1L << 53, -(1L << 53), long.MinValue })
        {
            using var exact = Uncertain.Exact(value);
            Require(exact.Nominal() == (double)value && exact.StdDev() == 0, "exact whole number");
        }
        foreach (long value in new long[] { (1L << 53) + 1, -((1L << 53) + 1), long.MaxValue })
        {
            var bad = Assert<UncertainException>(() => Uncertain.Exact(value));
            Require(bad.Kind == ErrorKind.InexactInteger && bad.StatusName == "inexact_integer", "inexact whole number");
        }

        var e = Assert<UncertainException>(() => Uncertain.NewInput(1.0, -0.5));
        Require(e.Kind == ErrorKind.InvalidStdDev && e.Function == "rm_uncertain_new" && e.StatusName == "invalid_std_dev", "kind and fields of new");
        using var x = Uncertain.NewInput(1.0, 0.1);
        using var w = Uncertain.NewInput(2.0, 0.1);
        using var y = x.Add(w);
        var d = Assert<UncertainException>(() => x.Derivative(y));
        Require(d.Kind == ErrorKind.NotAnInput, "derivative of a non-input");
        var m = Assert<UncertainException>(() => Uncertain.CorrelatedValues([1.0, 2.0], [1.0, 0.5, 0.0, 1.0]));
        Require(m.Kind == ErrorKind.NotSymmetric, "not symmetric");
        var s = Assert<UncertainException>(() => Uncertain.CorrelatedValues([1.0, 2.0], [1.0]));
        Require(s.Kind == ErrorKind.DimensionMismatch, "dimension mismatch");
        Assert<ObjectDisposedException>(() =>
        {
            var z = Uncertain.Exact(1.0);
            z.Dispose();
            z.Dispose();
            z.Nominal();
        });
        using var ln = Uncertain.Exact(-1.0).Ln();
        Require(double.IsNaN(ln.Nominal()), "ln of a negative number is NaN");
        Require(Uncertain.Version().Length > 0, "version");
    }

    private static T Assert<T>(Action act)
        where T : Exception
    {
        try
        {
            act();
        }
        catch (T e)
        {
            return e;
        }

        throw new InvalidOperationException($"no {typeof(T).Name} thrown");
    }

    internal static void Callback()
    {
        using var a = Uncertain.NewInput(2.0, 0.1);
        using var b = Uncertain.NewInput(3.0, 0.2);
        int calls = 0;
        var r = Uncertain.MonteCarlo([a, b], x => { calls++; return x[0] * x[1]; }, 500, 7);
        Require(calls == 500 && r.Samples == 500 && Math.Abs(r.Mean - 6.0) < 0.3, $"monte carlo mean {r.Mean} calls {calls}");
        int seen = 0;
        var thrown = Assert<FormatException>(() => Uncertain.MonteCarlo([a], x =>
        {
            seen++;
            throw new FormatException("from callback");
        }, 50, 1));
        Require(thrown.Message == "from callback" && seen == 1, $"callback stops after the exception, calls {seen}");
    }

    internal static void Threads()
    {
        double[] results = new double[4];
        var threads = Enumerable.Range(0, 4).Select(t => new Thread(() =>
        {
            for (int i = 0; i < 2000; i++)
            {
                using var l = Uncertain.NewInput(4.0, 0.02);
                using var w = Uncertain.NewInput(3.0, 0.01);
                using var area = l.Mul(w);
                results[t] = area.StdDev();
            }
        })).ToList();
        threads.ForEach(t => t.Start());
        threads.ForEach(t => t.Join());
        foreach (double r in results)
        {
            Require(Math.Abs(r - 0.072111) < 1e-5, $"thread result {r}");
        }
    }

    internal static void LoaderMessage()
    {
        string m = NativeLoader.FailureMessage();
        Require(m.Contains("RICEMATH_UNCERTAIN_LIB", StringComparison.Ordinal) && m.Contains(NativeLoader.ExpectedFileName, StringComparison.Ordinal), "message names variable and file");
    }
}
