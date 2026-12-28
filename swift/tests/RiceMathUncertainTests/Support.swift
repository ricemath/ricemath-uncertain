import Foundation
import XCTest

/// The root of the repository, found from the place of this file.
func repositoryRoot(_ file: String = #filePath) -> URL {
    var url = URL(fileURLWithPath: file)
    for _ in 0..<4 { url.deleteLastPathComponent() }
    return url
}

func readText(_ relative: String) throws -> String {
    try String(contentsOf: repositoryRoot().appendingPathComponent(relative), encoding: .utf8)
}

/// JSON that keeps each number as the nearest double (JSONSerialization can round it wrongly).
enum JSONValue: Decodable {
    case number(Double), text(String), list([JSONValue]), object([String: JSONValue]), flag(Bool), null

    init(from decoder: Decoder) throws {
        let c = try decoder.singleValueContainer()
        if c.decodeNil() { self = .null }
        else if let v = try? c.decode(Bool.self) { self = .flag(v) }
        else if let v = try? c.decode(Double.self) { self = .number(v) }
        else if let v = try? c.decode(String.self) { self = .text(v) }
        else if let v = try? c.decode([JSONValue].self) { self = .list(v) }
        else { self = .object(try c.decode([String: JSONValue].self)) }
    }

    var any: Any {
        switch self {
        case .number(let v): return v
        case .text(let v): return v
        case .list(let v): return v.map(\.any)
        case .object(let v): return v.mapValues(\.any)
        case .flag(let v): return v
        case .null: return NSNull()
        }
    }
}

func parseJSON(_ data: Data) throws -> Any {
    try JSONDecoder().decode(JSONValue.self, from: data).any
}

/// Reads a number from JSON: a number, or a string such as "1.5", "nan" or "-inf".
func number(_ any: Any?) throws -> Double {
    if let text = any as? String {
        switch text.lowercased() {
        case "nan": return .nan
        case "inf", "infinity": return .infinity
        case "-inf", "-infinity": return -.infinity
        default:
            guard let value = Double(text) else { throw NSError(domain: "number \(text)", code: 1) }
            return value
        }
    }
    if let value = any as? Double { return value }
    guard let value = (any as? NSNumber)?.doubleValue else {
        throw NSError(domain: "no number in \(String(describing: any))", code: 1)
    }
    return value
}

func numbers(_ any: Any?) throws -> [Double] {
    try (any as? [Any] ?? []).map { try number($0) }
}

/// A box that threads can write to.
final class Box: @unchecked Sendable {
    private let lock = NSLock()
    private var items: [Double] = []
    private var failureCount = 0

    func add(_ value: Double) {
        lock.lock()
        items.append(value)
        lock.unlock()
    }

    func fail() {
        lock.lock()
        failureCount += 1
        lock.unlock()
    }

    var values: [Double] { lock.lock(); defer { lock.unlock() }; return items }
    var failures: Int { lock.lock(); defer { lock.unlock() }; return failureCount }
}
