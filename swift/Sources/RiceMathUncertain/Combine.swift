import CRiceMathUncertain

/// The result of a weighted mean.
public struct CombineResult: Sendable, Equatable {
    public let mean: Double
    public let uInternal: Double
    public let chi2: Double
    public let dof: Int
    public let birgeRatio: Double
    public let uExternal: Double

    init(_ c: rm_uncertain_combine_result) {
        mean = c.mean
        uInternal = c.u_internal
        chi2 = c.chi2
        dof = Int(c.dof)
        birgeRatio = c.birge_ratio
        uExternal = c.u_external
    }
}

/// The kind of a ratio interval.
public enum RatioKind: Int32, Sendable {
    case bounded = 0
    case outside = 1
    case atMost = 2
    case atLeast = 3
    case unlimited = 4
}

/// The interval of a ratio. A limit that does not exist is NaN.
public struct RatioInterval: Sendable {
    public let kind: RatioKind
    public let low: Double
    public let high: Double
}

extension Uncertain {
    /// Weighted mean that quotes `uInternal * birgeRatio`.
    public static func weightedMean(_ values: [Double], _ u: [Double]) throws -> CombineResult {
        try checkSameLength(values, u, "rm_uncertain_weighted_mean")
        var out = rm_uncertain_combine_result()
        try check(rm_uncertain_weighted_mean(values, u, values.count, &out), "rm_uncertain_weighted_mean")
        return CombineResult(out)
    }

    /// Weighted mean that quotes `uInternal * max(1, birgeRatio)`.
    public static func weightedMeanScaled(_ values: [Double], _ u: [Double]) throws -> CombineResult {
        try checkSameLength(values, u, "rm_uncertain_weighted_mean_scaled")
        var out = rm_uncertain_combine_result()
        try check(
            rm_uncertain_weighted_mean_scaled(values, u, values.count, &out),
            "rm_uncertain_weighted_mean_scaled")
        return CombineResult(out)
    }

    /// The number of work doubles for `n` values.
    public static func combineWorkLen(_ n: Int) throws -> Int {
        var out = 0
        try check(rm_uncertain_combine_work_len(n, &out), "rm_uncertain_combine_work_len")
        return out
    }

    /// Weighted mean of correlated values; `cov` is row by row.
    public static func weightedMeanCorrelated(_ values: [Double], _ cov: [[Double]]) throws -> CombineResult {
        try checkSquare(cov, values.count, "rm_uncertain_weighted_mean_correlated")
        var work = [Double](repeating: 0, count: try combineWorkLen(values.count))
        var out = rm_uncertain_combine_result()
        try check(
            rm_uncertain_weighted_mean_correlated(
                values, Array(cov.joined()), values.count, &work, work.count, &out),
            "rm_uncertain_weighted_mean_correlated")
        return CombineResult(out)
    }

    /// The weights of the mean; they sum to 1.
    public static func weightsOfMean(_ u: [Double]) throws -> [Double] {
        var weights = [Double](repeating: 0, count: u.count)
        try check(rm_uncertain_weights_of_mean(u, u.count, &weights), "rm_uncertain_weights_of_mean")
        return weights
    }

    /// True when `a` and `b` agree within `k` standard deviations.
    public static func agreesWithin(
        _ a: Double, _ uA: Double, _ b: Double, _ uB: Double, correlation: Double = 0, k: Double = 2
    ) throws -> Bool {
        var agrees: Int32 = 0
        try check(
            rm_uncertain_agrees_within(a, uA, b, uB, correlation, k, &agrees),
            "rm_uncertain_agrees_within")
        return agrees != 0
    }

    /// Weighted mean of uncertain values, with the correlation kept.
    public static func weightedMeanOf(_ values: [Uncertain]) throws -> (Uncertain, CombineResult) {
        let handles: [OpaquePointer?] = values.map { $0.handle }
        var out: OpaquePointer?
        var stats = rm_uncertain_combine_result()
        try withExtendedLifetime(values) {
            try check(
                rm_uncertain_weighted_mean_of(handles, handles.count, &out, &stats),
                "rm_uncertain_weighted_mean_of")
        }
        return (Uncertain(owning: out), CombineResult(stats))
    }

    private static func ratio(_ status: Int32, _ out: rm_uncertain_ratio_result, _ name: String) throws
        -> RatioInterval
    {
        try check(status, name)
        return RatioInterval(kind: RatioKind(rawValue: out.kind) ?? .unlimited, low: out.low, high: out.high)
    }

    /// The interval of `a / b` at the factor `k`, from numbers.
    public static func ratioInterval(
        _ a: Double, _ uA: Double, _ b: Double, _ uB: Double, correlation: Double = 0, k: Double = 2
    ) throws -> RatioInterval {
        var out = rm_uncertain_ratio_result()
        let status = rm_uncertain_ratio_interval(a, uA, b, uB, correlation, k, &out)
        return try ratio(status, out, "rm_uncertain_ratio_interval")
    }

    /// The interval of `a / b` at the factor `k`; the correlation comes from shared inputs.
    public static func ratioInterval(_ a: Uncertain, _ b: Uncertain, k: Double = 2) throws -> RatioInterval {
        var out = rm_uncertain_ratio_result()
        let status = rm_uncertain_ratio_interval_of(a.handle, b.handle, k, &out)
        return try ratio(status, out, "rm_uncertain_ratio_interval_of")
    }
}
