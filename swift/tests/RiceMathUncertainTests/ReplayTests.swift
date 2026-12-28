import Foundation
import RiceMathUncertain
import XCTest

/// Replays the oracle cases that the Java replay test uses, with the same tolerances.
final class ReplayTests: XCTestCase {
    private struct Failure: Error { let text: String }

    private func json(_ text: Substring) throws -> [String: Any] {
        let object = try JSONSerialization.jsonObject(with: Data(text.utf8))
        guard let dictionary = object as? [String: Any] else { throw Failure(text: "not an object") }
        return dictionary
    }

    private func evaluate(_ node: [String: Any], _ inputs: [Uncertain], _ ops: inout Set<String>) throws
        -> Uncertain
    {
        if let index = node["input"] { return try inputs[Int(number(index))].copy() }
        if let constant = node["constant"] { return try Uncertain.exact(number(constant)) }
        guard let args = node["args"] as? [[String: Any]], let op = node["op"] as? String
        else { throw Failure(text: "bad node") }
        ops.insert(op)
        let a = try evaluate(args[0], inputs, &ops)
        if args.count == 1 {
            let unary: [String: (Uncertain) -> () throws -> Uncertain] = [
                "neg": Uncertain.neg, "exp": Uncertain.exp, "exp2": Uncertain.exp2, "exp_m1": Uncertain.expM1,
                "ln": Uncertain.ln, "ln_1p": Uncertain.ln1p, "log10": Uncertain.log10,
                "log2": Uncertain.log2, "sqrt": Uncertain.sqrt, "cbrt": Uncertain.cbrt,
                "sin": Uncertain.sin, "cos": Uncertain.cos, "tan": Uncertain.tan,
                "asin": Uncertain.asin, "acos": Uncertain.acos, "atan": Uncertain.atan,
                "sinh": Uncertain.sinh, "cosh": Uncertain.cosh, "tanh": Uncertain.tanh,
                "asinh": Uncertain.asinh, "acosh": Uncertain.acosh, "atanh": Uncertain.atanh,
                "abs": Uncertain.abs, "erf": Uncertain.erf, "erfc": Uncertain.erfc,
                "gamma": Uncertain.gamma,
            ]
            guard let f = unary[op] else { throw Failure(text: "unknown operation \(op)") }
            return try f(a)()
        }
        let b = try evaluate(args[1], inputs, &ops)
        switch op {
        case "add": return try a.add(b)
        case "sub": return try a.sub(b)
        case "mul": return try a.mul(b)
        case "div": return try a.div(b)
        case "pow": return try a.pow(b)
        case "atan2": return try a.atan2(b)
        case "hypot": return try a.hypot(b)
        case "log": return try a.log(b.nominal())
        case "powf": return try a.powf(b.nominal())
        case "powi": return try a.powi(Int32(number(args[1]["constant"])))
        default: throw Failure(text: "unknown operation \(op)")
        }
    }

    private func close(_ actual: Double, _ raw: Any?, _ tolerance: Double, _ label: String) throws {
        let expected = try number(raw)
        if expected.isNaN || expected.isInfinite {
            if !(expected.isNaN && actual.isNaN) && actual != expected {
                throw Failure(text: "\(label): \(actual) != \(expected)")
            }
            return
        }
        let scale = expected == 0 ? 1.0 : abs(expected)
        let delta = abs(actual - expected) / scale
        if delta.isNaN || delta > tolerance {
            throw Failure(text: "\(label): \(actual) != \(expected), error \(delta)")
        }
    }

    private func replay(_ cases: String, _ results: String, _ ops: inout Set<String>) throws -> Int {
        let document = try JSONSerialization.jsonObject(
            with: Data(readText("tools/oracle/\(cases)").utf8)) as? [String: Any]
        guard let list = document?["cases"] as? [[String: Any]] else { throw Failure(text: "no cases") }
        let lines = try readText("tests/fixtures/\(results)").split(separator: "\n")
        let header = try json(lines[0])
        let tolerance = try number(header["tolerance_rel"])
        let byFunction = header["tolerance_rel_by_function"] as? [String: Any] ?? [:]
        XCTAssertEqual(lines.count - 1, list.count, "case counts differ in \(cases)")
        var compared = 0
        for (i, c) in list.enumerated() {
            let row = try json(lines[i + 1])
            XCTAssertEqual(try number(row["id"]), try number(c["id"]))
            if let outcome = row["o_outcome"] as? String, outcome != "values" { continue }
            var tol = tolerance
            if let name = c["function"] as? String, let t = byFunction[name] { tol = try number(t) }
            let label = "\(cases) case \(c["id"] ?? "?")"
            let nominals = try numbers(c["nominals"])
            let cov = try (c["covariance"] as? [Any] ?? []).map { try numbers($0) }
            guard let expression = c["expression"] as? [String: Any] else { throw Failure(text: "no expression") }
            let correlated = try Uncertain.correlatedValues(nominals, cov)
            let value = try evaluate(expression, correlated, &ops)
            try close(value.nominal(), row["nominal"], tol, "\(label) nominal")
            try close(value.stdDev(), row["std_dev"], tol, "\(label) std_dev")
            let independent = try nominals.map { try Uncertain.newInput($0, 1.0) }
            let v2 = try evaluate(expression, independent, &ops)
            let expected = try numbers(row["derivatives"])
            for (j, input) in independent.enumerated() {
                let actual = (try? v2.derivative(input)) ?? 0.0
                try close(actual, expected[j], tol, "\(label) derivative \(j)")
            }
            compared += 1
        }
        return compared
    }

    func testReplayOfTheOracleCases() throws {
        var ops: Set<String> = []
        let arith = try replay("cases_arith.json", "arith_o.jsonl", &ops)
        let math = try replay("cases_math.json", "math_o.jsonl", &ops)
        XCTAssertEqual(arith, 2048)
        XCTAssertGreaterThanOrEqual(math, 2400)
        print("replay: \(arith) arithmetic cases, \(math) function cases, all in double")
        print("replay: the oracle data has no float cases, so no float replay ran")
        let named = ops.union(["new", "exact", "clone", "derivative", "nominal", "std_dev",
                               "correlated_values", "free"])
        let header = try readText("capi/include/ricemath_uncertain.h")
        for line in header.split(separator: "\n") {
            guard let r = line.range(of: "rm_uncertain_"), line.contains("("),
                  line.hasPrefix("int32_t") || line.hasPrefix("void") || line.hasPrefix("const char")
            else { continue }
            let name = String(line[r.upperBound...].prefix { $0.isLetter || $0.isNumber || $0 == "_" })
            if !named.contains(name) {
                print("replay: no replay data for \(name): the oracle case files hold arithmetic and math only")
            }
        }
    }
}
