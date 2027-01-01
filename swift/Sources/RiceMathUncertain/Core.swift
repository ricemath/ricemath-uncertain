import CRiceMathUncertain

/// The kind of an error. Statuses that have no case here are `other`; read `statusName`.
public enum UncertainErrorKind: Int32, Sendable {
    case invalidStdDev = 1
    case dimensionMismatch = 2
    case nonFiniteCovariance = 3
    case notSymmetric = 4
    case nullPointer = 5
    case panic = 6
    case unknownError = 7
    case notPositiveSemidefinite = 8
    case varIdExhausted = 9
    case notAnInput = 10
    case inexactInteger = 33
    case other = -1
}

/// The error that a failed call throws.
public struct UncertainError: Error, Sendable, Equatable {
    /// The kind of error.
    public let kind: UncertainErrorKind
    /// The name of the C function that failed.
    public let function: String
    /// The status number of the C library.
    public let status: Int32

    /// The text of the C library for the status.
    public var statusName: String {
        String(cString: rm_uncertain_status_name(status))
    }
}

func check(_ status: Int32, _ function: String) throws {
    if status != 0 {
        let kind = UncertainErrorKind(rawValue: status) ?? .other
        throw UncertainError(kind: kind, function: function, status: status)
    }
}

/// A value with an uncertainty. It never changes, so threads can share it.
public final class Uncertain: @unchecked Sendable {
    let handle: OpaquePointer

    init(owning pointer: OpaquePointer?) {
        guard let pointer else { preconditionFailure("the C library gave no handle") }
        handle = pointer
    }

    deinit {
        rm_uncertain_free(handle)
    }

    /// The version text of the core library.
    public static var version: String {
        String(cString: rm_uncertain_version())
    }
}
