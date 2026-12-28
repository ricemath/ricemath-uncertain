import CRiceMathUncertain

extension Uncertain {
    /// Makes `n` correlated values from `n` nominals and a covariance matrix (row by row).
    public static func correlatedValues(_ nominals: [Double], _ cov: [[Double]]) throws -> [Uncertain] {
        try checkSquare(cov, nominals.count, "rm_uncertain_correlated_values")
        var out = [OpaquePointer?](repeating: nil, count: nominals.count)
        try check(
            rm_uncertain_correlated_values(nominals, Array(cov.joined()), nominals.count, &out),
            "rm_uncertain_correlated_values")
        return out.map { Uncertain(owning: $0) }
    }

    /// The covariance matrix of the values, row by row.
    public static func covarianceMatrix(_ values: [Uncertain]) throws -> [[Double]] {
        let n = values.count
        let handles: [OpaquePointer?] = values.map { $0.handle }
        var flat = [Double](repeating: 0, count: n * n)
        try withExtendedLifetime(values) {
            try check(rm_uncertain_covariance_matrix(handles, n, &flat), "rm_uncertain_covariance_matrix")
        }
        return (0..<n).map { Array(flat[($0 * n)..<(($0 + 1) * n)]) }
    }
}

/// Stops a call whose matrix is not n by n before the C library reads it.
func checkSquare(_ matrix: [[Double]], _ n: Int, _ function: String) throws {
    if matrix.count != n || matrix.contains(where: { $0.count != n }) {
        throw UncertainError(kind: .dimensionMismatch, function: function, status: 2)
    }
}

/// Stops a call whose arrays have different lengths before the C library reads them.
func checkSameLength(_ a: [Double], _ b: [Double], _ function: String) throws {
    if a.count != b.count {
        throw UncertainError(kind: .dimensionMismatch, function: function, status: 2)
    }
}
