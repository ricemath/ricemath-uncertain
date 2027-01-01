' Console tests of Visual Basic calls over the C# assembly. The exit code is not zero when a test fails.
Imports System.Globalization
Imports System.IO
Imports System.Reflection
Imports System.Text.Json
Imports System.Text.RegularExpressions
Imports RiceMath.Uncertain

Module Tests
    Private ReadOnly Inv As CultureInfo = CultureInfo.InvariantCulture

    Function Main() As Integer
        Dim root As String = Environment.GetEnvironmentVariable("RICEMATH_REPO")
        If String.IsNullOrEmpty(root) Then root = Directory.GetCurrentDirectory()
        Dim names As String() = {"numbers and measured values (replay)", "ratio record", "array fit", "single precision text", "rejected input", "page names"}
        Dim runs As Action(Of String)() = {AddressOf Replay, AddressOf Ratio, AddressOf Fit, AddressOf SingleText, AddressOf Rejected, AddressOf PageNames}
        Dim failed As Integer = 0
        For i As Integer = 0 To names.Length - 1
            Try
                runs(i)(root)
                Console.WriteLine("ok   " & names(i))
            Catch e As Exception
                failed += 1
                Console.WriteLine("FAIL " & names(i) & ": " & e.Message)
            End Try
        Next
        Return If(failed = 0, 0, 1)
    End Function

    Private Sub Require(ok As Boolean, message As String)
        If Not ok Then Throw New InvalidOperationException(message)
    End Sub

    Private Function Num(e As JsonElement) As Double
        If e.ValueKind = JsonValueKind.Number Then Return e.GetDouble()
        Return Double.Parse(e.GetString(), Inv)
    End Function

    Private Function Evaluate(node As JsonElement, inputs As Uncertain()) As Uncertain
        Dim inp As JsonElement
        If node.TryGetProperty("input", inp) AndAlso inp.ValueKind <> JsonValueKind.Null Then
            Return inputs(CInt(Num(inp))).Copy()
        End If
        If node.TryGetProperty("constant", inp) AndAlso inp.ValueKind <> JsonValueKind.Null Then
            Return Uncertain.Exact(Num(inp))
        End If
        Dim op As String = node.GetProperty("op").GetString()
        Dim args As JsonElement = node.GetProperty("args")
        Using a As Uncertain = Evaluate(args(0), inputs)
            If op = "neg" Then Return a.Neg()
            Using b As Uncertain = Evaluate(args(1), inputs)
                Select Case op
                    Case "add" : Return a.Add(b)
                    Case "sub" : Return a.Sub(b)
                    Case "mul" : Return a.Mul(b)
                    Case "div" : Return a.Div(b)
                    Case Else : Throw New InvalidOperationException("unknown operation " & op)
                End Select
            End Using
        End Using
    End Function

    Private Sub Check(actual As Double, expected As Double, tolerance As Double, label As String)
        Dim scale As Double = If(expected = 0.0, 1.0, Math.Abs(expected))
        Dim delta As Double = Math.Abs(actual - expected) / scale
        Require(Not Double.IsNaN(delta) AndAlso delta <= tolerance, label & ": " & actual.ToString(Inv) & " <> " & expected.ToString(Inv))
    End Sub

    ' Numbers only, array of inputs and measured values with a standard deviation: the oracle cases of the C# tests.
    Private Sub Replay(root As String)
        Dim count As Integer = 0
        Using doc = JsonDocument.Parse(File.ReadAllText(Path.Combine(root, "tools/oracle/cases_arith.json")))
            Dim lines As String() = File.ReadAllLines(Path.Combine(root, "tests/fixtures/arith_o.jsonl"))
            Dim cases = doc.RootElement.GetProperty("cases")
            Using hd = JsonDocument.Parse(lines(0))
                Dim tol As Double = Num(hd.RootElement.GetProperty("tolerance_rel"))
                Require(lines.Length - 1 = cases.GetArrayLength(), "case counts differ")
                Dim i As Integer = 0
                For Each c As JsonElement In cases.EnumerateArray()
                    Using rd = JsonDocument.Parse(lines(i + 1))
                        Dim row As JsonElement = rd.RootElement
                        Dim nominals As New List(Of Double)
                        For Each v As JsonElement In c.GetProperty("nominals").EnumerateArray()
                            nominals.Add(Num(v))
                        Next
                        Dim cov As New List(Of Double)
                        For Each r As JsonElement In c.GetProperty("covariance").EnumerateArray()
                            For Each v As JsonElement In r.EnumerateArray()
                                cov.Add(Num(v))
                            Next
                        Next
                        Dim inputs As Uncertain() = Uncertain.CorrelatedValues(nominals.ToArray(), cov.ToArray())
                        Using value As Uncertain = Evaluate(c.GetProperty("expression"), inputs)
                            Dim label As String = "case " & i.ToString(Inv)
                            Check(value.Nominal(), Num(row.GetProperty("nominal")), tol, label & " nominal")
                            Check(value.StdDev(), Num(row.GetProperty("std_dev")), tol, label & " std_dev")
                        End Using
                        For Each x As Uncertain In inputs
                            x.Dispose()
                        Next
                        count += 1
                    End Using
                    i += 1
                Next
            End Using
        End Using
        Require(count = 2048, "too few cases replayed: " & count.ToString(Inv))
    End Sub

    Private Function Limit(c As JsonElement, key As String) As Double?
        Dim e As JsonElement
        If c.TryGetProperty(key, e) Then Return Double.Parse(e.GetString(), Inv)
        Return Nothing
    End Function

    Private Function Scalar(c As JsonElement, key As String) As Double
        Return Double.Parse(c.GetProperty(key).GetString(), Inv)
    End Function

    ' A record result (kind and two limits).
    Private Sub Ratio(root As String)
        Using doc = JsonDocument.Parse(File.ReadAllText(Path.Combine(root, "tests/fixtures/ratio.json")))
            Dim tol As Double = doc.RootElement.GetProperty("header").GetProperty("tolerance_rel_f64").GetDouble()
            Dim rows As Integer = 0
            For Each c As JsonElement In doc.RootElement.GetProperty("cases").EnumerateArray()
                Dim name As String = c.GetProperty("name").GetString()
                Dim kind As String = c.GetProperty("kind").GetString()
                Dim got As RatioResult = Uncertain.RatioInterval(Scalar(c, "a"), Scalar(c, "u_a"), Scalar(c, "b"), Scalar(c, "u_b"), Scalar(c, "correlation"), Scalar(c, "k"))
                Require(got.Kind.ToString() = kind, name & " kind")
                Dim low As Double? = Nothing
                Dim high As Double? = Nothing
                Select Case kind
                    Case "Bounded" : low = Limit(c, "lower") : high = Limit(c, "upper")
                    Case "Outside" : low = Limit(c, "at_most") : high = Limit(c, "at_least")
                    Case "AtMost" : high = Limit(c, "x")
                    Case "AtLeast" : low = Limit(c, "x")
                End Select
                Dim scale As Double = Math.Max(Math.Abs(If(low, 0.0)), Math.Abs(If(high, 0.0)))
                Require(got.Low.HasValue = low.HasValue AndAlso got.High.HasValue = high.HasValue, name & " absent limit")
                If low.HasValue Then Require(Math.Abs(got.Low.Value - low.Value) <= tol * scale, name & " low limit")
                If high.HasValue Then Require(Math.Abs(got.High.Value - high.Value) <= tol * scale, name & " high limit")
                rows += 1
            Next
            Require(rows > 100, "too few ratio rows")
        End Using
    End Sub

    Private Function Doubles(c As JsonElement, key As String) As Double()
        Dim list As New List(Of Double)
        For Each v As JsonElement In c.GetProperty(key).EnumerateArray()
            list.Add(Double.Parse(v.GetString(), Inv))
        Next
        Return list.ToArray()
    End Function

    Private Function Relative(got As Double(), want As Double()) As Double
        Dim scale As Double = want.Max(Function(w) Math.Abs(w))
        Dim worst As Double = 0.0
        For i As Integer = 0 To want.Length - 1
            worst = Math.Max(worst, Math.Abs(got(i) - want(i)) / scale)
        Next
        Return worst
    End Function

    ' Array arguments and an array result: the weighted line fit cases.
    Private Sub Fit(root As String)
        Using doc = JsonDocument.Parse(File.ReadAllText(Path.Combine(root, "tests/fixtures/fit.json")))
            Dim tol As Double = doc.RootElement.GetProperty("header").GetProperty("tolerance_rel").GetDouble()
            Dim count As Integer = 0
            For Each c As JsonElement In doc.RootElement.GetProperty("cases").EnumerateArray()
                If c.GetProperty("kind").GetString() <> "weighted_line" Then Continue For
                Dim r As FitResult = Uncertain.FitLineWeighted(Doubles(c, "x"), Doubles(c, "y"), Doubles(c, "sy"))
                Require(r.Dof = c.GetProperty("dof").GetInt64(), "dof")
                Require(Relative(r.Parameters, Doubles(c, "params")) <= tol, "parameters")
                Require(Relative(r.Covariance, Doubles(c, "cov")) <= tol, "covariance")
                count += 1
            Next
            Require(count >= 1, "no weighted line case")
        End Using
    End Sub

    ' Single precision: the text of a Single value equals the text of the same Double value.
    Private Sub SingleText(root As String)
        Dim v As Single = 1.5F
        Dim u As Single = 0.25F
        Require(Uncertain.FormatF32(v, u) = Uncertain.Format(CDbl(v), CDbl(u)), "FormatF32")
    End Sub

    ' A rejected input throws an exception with the kind and the field.
    Private Sub Rejected(root As String)
        Dim caught As UncertainException = Nothing
        Try
            Uncertain.NewInput(1.0, -0.5)
        Catch e As UncertainException
            caught = e
        End Try
        Require(caught IsNot Nothing, "no exception")
        Require(caught.Kind = ErrorKind.InvalidStdDev AndAlso caught.Function = "rm_uncertain_new" AndAlso caught.StatusName = "invalid_std_dev", "kind and field")
        Using p53 As Uncertain = Uncertain.Exact(1L << 53)
            Require(p53.Nominal() = CDbl(1L << 53) AndAlso p53.StdDev() = 0.0, "2^53 exact")
        End Using
        Dim badInt As UncertainException = Nothing
        Try
            Uncertain.Exact((1L << 53) + 1L)
        Catch e As UncertainException
            badInt = e
        End Try
        Require(badInt IsNot Nothing AndAlso badInt.Kind = ErrorKind.InexactInteger AndAlso badInt.StatusName = "inexact_integer", "2^53 + 1 refused")
    End Sub

    ' Each function name of the page exists in the assembly.
    Private Sub PageNames(root As String)
        Dim page As String = File.ReadAllText(Path.Combine(root, "vb/README.md"))
        Dim methods As New HashSet(Of String)
        For Each m As MethodInfo In GetType(Uncertain).GetMethods(BindingFlags.Public Or BindingFlags.Static Or BindingFlags.Instance Or BindingFlags.DeclaredOnly)
            methods.Add(m.Name)
        Next
        Dim count As Integer = 0
        For Each m As Match In Regex.Matches(page, "^### `([A-Za-z0-9]+)`", RegexOptions.Multiline)
            Require(methods.Contains(m.Groups(1).Value), "no method " & m.Groups(1).Value)
            count += 1
        Next
        Require(count > 0, "page names no function")
    End Sub
End Module
