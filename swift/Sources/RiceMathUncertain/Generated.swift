// DO NOT EDIT: written by tools/gen_swift.py from the C header.
// Run `python3 tools/gen_swift.py` to write it again.

import CRiceMathUncertain

extension Uncertain {
    public static func newInput(_ nominal: Double, _ stdDev: Double) throws -> Uncertain {
        var out: OpaquePointer?
        try check(rm_uncertain_new(nominal, stdDev, &out), "rm_uncertain_new")
        return Uncertain(owning: out)
    }

    public static func newInput(_ nominal: Float, _ stdDev: Float) throws -> Uncertain {
        var out: OpaquePointer?
        try check(rm_uncertain_new(Double(nominal), Double(stdDev), &out), "rm_uncertain_new")
        return Uncertain(owning: out)
    }

    public static func exact(_ value: Double) throws -> Uncertain {
        var out: OpaquePointer?
        try check(rm_uncertain_exact(value, &out), "rm_uncertain_exact")
        return Uncertain(owning: out)
    }

    public static func exact(_ value: Float) throws -> Uncertain {
        var out: OpaquePointer?
        try check(rm_uncertain_exact(Double(value), &out), "rm_uncertain_exact")
        return Uncertain(owning: out)
    }

    public static func exactI64(_ value: Int64) throws -> Uncertain {
        var out: OpaquePointer?
        try check(rm_uncertain_exact_i64(value, &out), "rm_uncertain_exact_i64")
        return Uncertain(owning: out)
    }

    public static func exact(_ value: Int64) throws -> Uncertain {
        var out: OpaquePointer?
        try check(rm_uncertain_exact_i64(value, &out), "rm_uncertain_exact_i64")
        return Uncertain(owning: out)
    }

    public func copy() throws -> Uncertain {
        var out: OpaquePointer?
        try check(rm_uncertain_clone(handle, &out), "rm_uncertain_clone")
        return Uncertain(owning: out)
    }

    public func neg() throws -> Uncertain {
        var out: OpaquePointer?
        try check(rm_uncertain_neg(handle, &out), "rm_uncertain_neg")
        return Uncertain(owning: out)
    }

    public func add(_ other: Uncertain) throws -> Uncertain {
        var out: OpaquePointer?
        try check(rm_uncertain_add(handle, other.handle, &out), "rm_uncertain_add")
        return Uncertain(owning: out)
    }

    public func sub(_ other: Uncertain) throws -> Uncertain {
        var out: OpaquePointer?
        try check(rm_uncertain_sub(handle, other.handle, &out), "rm_uncertain_sub")
        return Uncertain(owning: out)
    }

    public func mul(_ other: Uncertain) throws -> Uncertain {
        var out: OpaquePointer?
        try check(rm_uncertain_mul(handle, other.handle, &out), "rm_uncertain_mul")
        return Uncertain(owning: out)
    }

    public func div(_ other: Uncertain) throws -> Uncertain {
        var out: OpaquePointer?
        try check(rm_uncertain_div(handle, other.handle, &out), "rm_uncertain_div")
        return Uncertain(owning: out)
    }

    public func nominal() throws -> Double {
        var out = 0.0
        try check(rm_uncertain_nominal(handle, &out), "rm_uncertain_nominal")
        return out
    }

    public func stdDev() throws -> Double {
        var out = 0.0
        try check(rm_uncertain_std_dev(handle, &out), "rm_uncertain_std_dev")
        return out
    }

    public func variance() throws -> Double {
        var out = 0.0
        try check(rm_uncertain_variance(handle, &out), "rm_uncertain_variance")
        return out
    }

    public func derivative(_ other: Uncertain) throws -> Double {
        var out = 0.0
        try check(rm_uncertain_derivative(handle, other.handle, &out), "rm_uncertain_derivative")
        return out
    }

    public func covariance(_ other: Uncertain) throws -> Double {
        var out = 0.0
        try check(rm_uncertain_covariance(handle, other.handle, &out), "rm_uncertain_covariance")
        return out
    }

    public func correlation(_ other: Uncertain) throws -> Double {
        var out = 0.0
        try check(rm_uncertain_correlation(handle, other.handle, &out), "rm_uncertain_correlation")
        return out
    }

    public func exp() throws -> Uncertain {
        var out: OpaquePointer?
        try check(rm_uncertain_exp(handle, &out), "rm_uncertain_exp")
        return Uncertain(owning: out)
    }

    public func exp2() throws -> Uncertain {
        var out: OpaquePointer?
        try check(rm_uncertain_exp2(handle, &out), "rm_uncertain_exp2")
        return Uncertain(owning: out)
    }

    public func expM1() throws -> Uncertain {
        var out: OpaquePointer?
        try check(rm_uncertain_exp_m1(handle, &out), "rm_uncertain_exp_m1")
        return Uncertain(owning: out)
    }

    public func ln() throws -> Uncertain {
        var out: OpaquePointer?
        try check(rm_uncertain_ln(handle, &out), "rm_uncertain_ln")
        return Uncertain(owning: out)
    }

    public func ln1p() throws -> Uncertain {
        var out: OpaquePointer?
        try check(rm_uncertain_ln_1p(handle, &out), "rm_uncertain_ln_1p")
        return Uncertain(owning: out)
    }

    public func log10() throws -> Uncertain {
        var out: OpaquePointer?
        try check(rm_uncertain_log10(handle, &out), "rm_uncertain_log10")
        return Uncertain(owning: out)
    }

    public func log2() throws -> Uncertain {
        var out: OpaquePointer?
        try check(rm_uncertain_log2(handle, &out), "rm_uncertain_log2")
        return Uncertain(owning: out)
    }

    public func sqrt() throws -> Uncertain {
        var out: OpaquePointer?
        try check(rm_uncertain_sqrt(handle, &out), "rm_uncertain_sqrt")
        return Uncertain(owning: out)
    }

    public func cbrt() throws -> Uncertain {
        var out: OpaquePointer?
        try check(rm_uncertain_cbrt(handle, &out), "rm_uncertain_cbrt")
        return Uncertain(owning: out)
    }

    public func sin() throws -> Uncertain {
        var out: OpaquePointer?
        try check(rm_uncertain_sin(handle, &out), "rm_uncertain_sin")
        return Uncertain(owning: out)
    }

    public func cos() throws -> Uncertain {
        var out: OpaquePointer?
        try check(rm_uncertain_cos(handle, &out), "rm_uncertain_cos")
        return Uncertain(owning: out)
    }

    public func tan() throws -> Uncertain {
        var out: OpaquePointer?
        try check(rm_uncertain_tan(handle, &out), "rm_uncertain_tan")
        return Uncertain(owning: out)
    }

    public func asin() throws -> Uncertain {
        var out: OpaquePointer?
        try check(rm_uncertain_asin(handle, &out), "rm_uncertain_asin")
        return Uncertain(owning: out)
    }

    public func acos() throws -> Uncertain {
        var out: OpaquePointer?
        try check(rm_uncertain_acos(handle, &out), "rm_uncertain_acos")
        return Uncertain(owning: out)
    }

    public func atan() throws -> Uncertain {
        var out: OpaquePointer?
        try check(rm_uncertain_atan(handle, &out), "rm_uncertain_atan")
        return Uncertain(owning: out)
    }

    public func sinh() throws -> Uncertain {
        var out: OpaquePointer?
        try check(rm_uncertain_sinh(handle, &out), "rm_uncertain_sinh")
        return Uncertain(owning: out)
    }

    public func cosh() throws -> Uncertain {
        var out: OpaquePointer?
        try check(rm_uncertain_cosh(handle, &out), "rm_uncertain_cosh")
        return Uncertain(owning: out)
    }

    public func tanh() throws -> Uncertain {
        var out: OpaquePointer?
        try check(rm_uncertain_tanh(handle, &out), "rm_uncertain_tanh")
        return Uncertain(owning: out)
    }

    public func asinh() throws -> Uncertain {
        var out: OpaquePointer?
        try check(rm_uncertain_asinh(handle, &out), "rm_uncertain_asinh")
        return Uncertain(owning: out)
    }

    public func acosh() throws -> Uncertain {
        var out: OpaquePointer?
        try check(rm_uncertain_acosh(handle, &out), "rm_uncertain_acosh")
        return Uncertain(owning: out)
    }

    public func atanh() throws -> Uncertain {
        var out: OpaquePointer?
        try check(rm_uncertain_atanh(handle, &out), "rm_uncertain_atanh")
        return Uncertain(owning: out)
    }

    public func abs() throws -> Uncertain {
        var out: OpaquePointer?
        try check(rm_uncertain_abs(handle, &out), "rm_uncertain_abs")
        return Uncertain(owning: out)
    }

    public func erf() throws -> Uncertain {
        var out: OpaquePointer?
        try check(rm_uncertain_erf(handle, &out), "rm_uncertain_erf")
        return Uncertain(owning: out)
    }

    public func erfc() throws -> Uncertain {
        var out: OpaquePointer?
        try check(rm_uncertain_erfc(handle, &out), "rm_uncertain_erfc")
        return Uncertain(owning: out)
    }

    public func gamma() throws -> Uncertain {
        var out: OpaquePointer?
        try check(rm_uncertain_gamma(handle, &out), "rm_uncertain_gamma")
        return Uncertain(owning: out)
    }

    public func log(_ value: Double) throws -> Uncertain {
        var out: OpaquePointer?
        try check(rm_uncertain_log(handle, value, &out), "rm_uncertain_log")
        return Uncertain(owning: out)
    }

    public func log(_ value: Float) throws -> Uncertain {
        var out: OpaquePointer?
        try check(rm_uncertain_log(handle, Double(value), &out), "rm_uncertain_log")
        return Uncertain(owning: out)
    }

    public func powf(_ value: Double) throws -> Uncertain {
        var out: OpaquePointer?
        try check(rm_uncertain_powf(handle, value, &out), "rm_uncertain_powf")
        return Uncertain(owning: out)
    }

    public func powf(_ value: Float) throws -> Uncertain {
        var out: OpaquePointer?
        try check(rm_uncertain_powf(handle, Double(value), &out), "rm_uncertain_powf")
        return Uncertain(owning: out)
    }

    public func powi(_ exponent: Int32) throws -> Uncertain {
        var out: OpaquePointer?
        try check(rm_uncertain_powi(handle, exponent, &out), "rm_uncertain_powi")
        return Uncertain(owning: out)
    }

    public func pow(_ other: Uncertain) throws -> Uncertain {
        var out: OpaquePointer?
        try check(rm_uncertain_pow(handle, other.handle, &out), "rm_uncertain_pow")
        return Uncertain(owning: out)
    }

    public func atan2(_ other: Uncertain) throws -> Uncertain {
        var out: OpaquePointer?
        try check(rm_uncertain_atan2(handle, other.handle, &out), "rm_uncertain_atan2")
        return Uncertain(owning: out)
    }

    public func hypot(_ other: Uncertain) throws -> Uncertain {
        var out: OpaquePointer?
        try check(rm_uncertain_hypot(handle, other.handle, &out), "rm_uncertain_hypot")
        return Uncertain(owning: out)
    }
}
