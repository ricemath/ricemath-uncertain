import CRiceMathUncertain

/// A value and its uncertainty, read from text.
public struct ParsedValue: Sendable, Equatable {
    public let value: Double
    public let uncertainty: Double
}

extension Uncertain {
    private static func options(
        _ digits: Int32, _ style: Int32, _ exponent: Int32, _ alwaysSign: Bool
    ) -> rm_uncertain_format_options {
        rm_uncertain_format_options(
            digits: digits, style: style, exponent: exponent, always_sign: alwaysSign ? 1 : 0)
    }

    private static func text(_ buffer: [UInt8], _ length: Int) -> String {
        String(decoding: buffer[0..<length], as: UTF8.self)
    }

    /// Writes a value with its uncertainty as text. Style 0 is "+/-", 1 "±", 2 parenthesis.
    public static func format(
        _ value: Double, _ uncertainty: Double, digits: Int32 = 2, style: Int32 = 0,
        exponent: Int32 = 0, alwaysSign: Bool = false
    ) throws -> String {
        var opts = options(digits, style, exponent, alwaysSign)
        var needed = 0
        try check(rm_uncertain_format(value, uncertainty, &opts, nil, 0, &needed), "rm_uncertain_format")
        var buffer = [UInt8](repeating: 0, count: needed + 1)
        try check(
            rm_uncertain_format(value, uncertainty, &opts, &buffer, buffer.count, &needed),
            "rm_uncertain_format")
        return text(buffer, needed)
    }

    /// The same for `Float`.
    public static func format(
        _ value: Float, _ uncertainty: Float, digits: Int32 = 2, style: Int32 = 0,
        exponent: Int32 = 0, alwaysSign: Bool = false
    ) throws -> String {
        var opts = options(digits, style, exponent, alwaysSign)
        var needed = 0
        try check(
            rm_uncertain_format_f32(value, uncertainty, &opts, nil, 0, &needed),
            "rm_uncertain_format_f32")
        var buffer = [UInt8](repeating: 0, count: needed + 1)
        try check(
            rm_uncertain_format_f32(value, uncertainty, &opts, &buffer, buffer.count, &needed),
            "rm_uncertain_format_f32")
        return text(buffer, needed)
    }

    /// Reads text such as `1.23(4)` or `1.23 +/- 0.04`.
    public static func parse(_ text: String, impliedLastDigit: Int32 = 0) throws -> ParsedValue {
        let bytes = Array(text.utf8)
        var value = 0.0
        var uncertainty = 0.0
        try check(
            rm_uncertain_parse(bytes, bytes.count, impliedLastDigit, &value, &uncertainty, nil, nil),
            "rm_uncertain_parse")
        return ParsedValue(value: value, uncertainty: uncertainty)
    }
}
