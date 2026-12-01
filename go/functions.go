package uncertain

// binary combines two values with the partials of d.
func (u Uncertain) binary(b Uncertain, d func(float64, float64) (float64, float64, float64)) Uncertain {
	nominal, left, right := d(u.nominal, b.nominal)
	return u.combine(b, nominal, left, right)
}

// Exp returns e^u. Rust: Uncertain::exp.
func (u Uncertain) Exp() Uncertain { return u.unary(dExp(u.nominal)) }

// Exp2 returns 2^u. Rust: Uncertain::exp2.
func (u Uncertain) Exp2() Uncertain { return u.unary(dExp2(u.nominal)) }

// ExpM1 returns e^u - 1. Rust: Uncertain::exp_m1.
func (u Uncertain) ExpM1() Uncertain { return u.unary(dExpM1(u.nominal)) }

// Ln returns the natural logarithm. Rust: Uncertain::ln.
func (u Uncertain) Ln() Uncertain { return u.unary(dLn(u.nominal)) }

// Ln1p returns ln(1 + u). Rust: Uncertain::ln_1p.
func (u Uncertain) Ln1p() Uncertain { return u.unary(dLn1p(u.nominal)) }

// Log10 returns the base 10 logarithm. Rust: Uncertain::log10.
func (u Uncertain) Log10() Uncertain { return u.unary(dLog10(u.nominal)) }

// Log2 returns the base 2 logarithm. Rust: Uncertain::log2.
func (u Uncertain) Log2() Uncertain { return u.unary(dLog2(u.nominal)) }

// Sqrt returns the square root. Rust: Uncertain::sqrt.
func (u Uncertain) Sqrt() Uncertain { return u.unary(dSqrt(u.nominal)) }

// Cbrt returns the cube root. Rust: Uncertain::cbrt.
func (u Uncertain) Cbrt() Uncertain { return u.unary(dCbrt(u.nominal)) }

// Sin returns the sine. Rust: Uncertain::sin.
func (u Uncertain) Sin() Uncertain { return u.unary(dSin(u.nominal)) }

// Cos returns the cosine. Rust: Uncertain::cos.
func (u Uncertain) Cos() Uncertain { return u.unary(dCos(u.nominal)) }

// Tan returns the tangent. Rust: Uncertain::tan.
func (u Uncertain) Tan() Uncertain { return u.unary(dTan(u.nominal)) }

// Asin returns the arcsine. Rust: Uncertain::asin.
func (u Uncertain) Asin() Uncertain { return u.unary(dAsin(u.nominal)) }

// Acos returns the arccosine. Rust: Uncertain::acos.
func (u Uncertain) Acos() Uncertain { return u.unary(dAcos(u.nominal)) }

// Atan returns the arctangent. Rust: Uncertain::atan.
func (u Uncertain) Atan() Uncertain { return u.unary(dAtan(u.nominal)) }

// Sinh returns the hyperbolic sine. Rust: Uncertain::sinh.
func (u Uncertain) Sinh() Uncertain { return u.unary(dSinh(u.nominal)) }

// Cosh returns the hyperbolic cosine. Rust: Uncertain::cosh.
func (u Uncertain) Cosh() Uncertain { return u.unary(dCosh(u.nominal)) }

// Tanh returns the hyperbolic tangent. Rust: Uncertain::tanh.
func (u Uncertain) Tanh() Uncertain { return u.unary(dTanh(u.nominal)) }

// Asinh returns the inverse hyperbolic sine. Rust: Uncertain::asinh.
func (u Uncertain) Asinh() Uncertain { return u.unary(dAsinh(u.nominal)) }

// Acosh returns the inverse hyperbolic cosine. Rust: Uncertain::acosh.
func (u Uncertain) Acosh() Uncertain { return u.unary(dAcosh(u.nominal)) }

// Atanh returns the inverse hyperbolic tangent. Rust: Uncertain::atanh.
func (u Uncertain) Atanh() Uncertain { return u.unary(dAtanh(u.nominal)) }

// Abs returns the absolute value. Rust: Uncertain::abs.
func (u Uncertain) Abs() Uncertain { return u.unary(dAbs(u.nominal)) }

// Log returns the logarithm to an exact base. Rust: Uncertain::log.
func (u Uncertain) Log(base float64) Uncertain { return u.unary(dLog(u.nominal, base)) }

// Powi returns u to an exact integer power. Rust: Uncertain::powi.
func (u Uncertain) Powi(n int32) Uncertain { return u.unary(dPowi(u.nominal, n)) }

// Powf returns u to an exact power. Rust: Uncertain::powf.
func (u Uncertain) Powf(p float64) Uncertain { return u.unary(dPowf(u.nominal, p)) }

// Pow returns u to an uncertain power. Rust: Uncertain::pow.
func (u Uncertain) Pow(b Uncertain) Uncertain { return u.binary(b, dPow[float64]) }

// Atan2 returns the angle of the point (b, u), where u is y. Rust: Uncertain::atan2.
func (u Uncertain) Atan2(b Uncertain) Uncertain { return u.binary(b, dAtan2[float64]) }

// Hypot returns the length of the vector (u, b). Rust: Uncertain::hypot.
func (u Uncertain) Hypot(b Uncertain) Uncertain { return u.binary(b, dHypot[float64]) }

// Erf returns the error function. Rust: erf.
func Erf(u Uncertain) Uncertain { return u.unary(dErf(u.nominal)) }

// Erfc returns the complementary error function. Rust: erfc.
func Erfc(u Uncertain) Uncertain { return u.unary(dErfc(u.nominal)) }

// Gamma returns the gamma function. Rust: gamma.
func Gamma(u Uncertain) Uncertain { return u.unary(dGamma(u.nominal)) }
