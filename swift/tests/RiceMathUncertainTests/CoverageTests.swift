import Foundation
import XCTest

final class CoverageTests: XCTestCase {
    /// The names of the functions that the C headers declare.
    private func headerNames() throws -> [String] {
        let text = try readText("capi/include/ricemath_uncertain.h")
        let pattern = try NSRegularExpression(pattern: #"^(?:int32_t|void|const char \*)\s*(rm_uncertain_\w+)\("#)
        var names: [String] = []
        for line in text.split(separator: "\n") {
            let s = String(line)
            let range = NSRange(s.startIndex..., in: s)
            if let m = pattern.firstMatch(in: s, range: range), let r = Range(m.range(at: 1), in: s) {
                names.append(String(s[r]))
            }
        }
        return names
    }

    private func wrapperText() throws -> String {
        let dir = repositoryRoot().appendingPathComponent("swift/Sources/RiceMathUncertain")
        let files = try FileManager.default.contentsOfDirectory(atPath: dir.path)
            .filter { $0.hasSuffix(".swift") }
        XCTAssertFalse(files.isEmpty, "no wrapper source file found")
        return try files.map { try String(contentsOf: dir.appendingPathComponent($0), encoding: .utf8) }
            .joined(separator: "\n")
    }

    private func reasons() throws -> [String: String] {
        var result: [String: String] = [:]
        for line in try readText("swift/not-in-this-package.tsv").split(separator: "\n") {
            if line.hasPrefix("#") || line.isEmpty { continue }
            let parts = line.split(separator: "\t", maxSplits: 1).map(String.init)
            XCTAssertEqual(parts.count, 2, "a line of not-in-this-package.tsv has no reason: \(line)")
            if parts.count == 2 { result[parts[0]] = parts[1] }
        }
        return result
    }

    func testEveryHeaderFunctionHasACallOrAReason() throws {
        let names = try headerNames()
        XCTAssertFalse(names.isEmpty, "the test found no function name in the C headers")
        let wrapper = try wrapperText()
        let reasons = try reasons()
        var missing: [String] = []
        for name in names where !wrapper.contains("\(name)(") && reasons["\(name.dropFirst(13))"] == nil {
            missing.append(name)
        }
        XCTAssertTrue(missing.isEmpty, "no Swift call and no reason for: \(missing.joined(separator: ", "))")
    }

    func testReasonsNameRealFunctionsWithoutACall() throws {
        let names = Set(try headerNames().map { String($0.dropFirst(13)) })
        let wrapper = try wrapperText()
        for (name, reason) in try reasons() {
            XCTAssertTrue(names.contains(name), "not-in-this-package.tsv names an unknown function: \(name)")
            XCTAssertFalse(wrapper.contains("rm_uncertain_\(name)("), "\(name) has a call and a reason")
            XCTAssertFalse(reason.isEmpty)
        }
    }
}
