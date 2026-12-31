# Methods of src/uncertain.rs

A value of `Uncertain` holds a nominal value `v`, the derivatives `d_i = dv/dz_i` with respect to independent inputs `z_i` (each has an identity `VarId`; the list is sorted by it, and a zero derivative of a two-value operation is dropped), and the standard deviation `s_i` of each input. First-order propagation: the value is `v = f(z_1 .. z_n)`; the first-order Taylor expansion about the nominal inputs is `v + sum d_i dz_i`; with independent `dz_i` of variance `s_i^2` the variance of the value is `sum d_i^2 s_i^2` and the covariance of two values `a`, `b` is `sum da_i db_i s_i^2`. For a function `g(v)` of one value the chain rule gives the new derivatives `d_i(g) = g'(v) d_i(v)`. All unary methods below do this: they get the nominal `g(v)` and the derivative `g'(v)` from `src/math.rs` (`d_<name>`) and `unary` multiplies every derivative by `g'(v)`, keeping the identities and the input deviations, so correlations with the input remain. The nominal `g(v)` is computed by the function of the same name of `libm` through the `Float` trait of the crate, not by code of this repository; this section derives the derivative only. A method of two values uses `combine`: with partial derivatives `gx`, `gy` the new derivative for an input shared by both is `gx da_i + gy db_i`; the two sorted lists are merged by identity, and a result of exactly 0 is not stored. Where the derivative is not defined the code returns NaN as derivative, so `std_dev` of a value that depends on an input is NaN; a value with no input (exact) keeps `std_dev` 0. No method of this module returns an error, except those named in their section. Derivatives have the unit of the output divided by the unit of the input.

## Uncertain::exp

Derivation. Starting equation: `f(x) = e^x`, with `d/dx e^x = e^x` (the exponential is its own derivative). The nominal is `exp(v)` and each derivative of the input value is multiplied by the derivative `f'(v)` (chain rule, first paragraph). Code: `d_exp` returns `(value, f'(v))` with `f'(v)` = `e^x`, computed once and used for the value and the derivative. Defined for every `x`.

## Uncertain::exp2

Derivation. Starting equation: `f(x) = 2^x = e^(x ln 2)`; the chain rule on `e^(x ln 2)` gives `f'(x) = ln 2 * e^(x ln 2)`. The nominal is `exp2(v)` and each derivative of the input value is multiplied by the derivative `f'(v)` (chain rule, first paragraph). Code: `d_exp2` returns `(value, f'(v))` with `f'(v)` = `ln(2) * 2^x` (`y * LN_2` with `y = 2^x`). Defined for every `x`.

## Uncertain::exp_m1

Derivation. Starting equation: `f(x) = e^x - 1`; the constant has derivative 0, so `f'(x) = e^x`. The nominal is `exp_m1(v)` and each derivative of the input value is multiplied by the derivative `f'(v)` (chain rule, first paragraph). Code: `d_exp_m1` returns `(value, f'(v))` with `f'(v)` = `e^x` (the value is `exp_m1(x)`, accurate near 0; the derivative is `exp(x)`). Defined for every `x`.

## Uncertain::ln

Derivation. Starting equation: `f(x) = ln x` is the inverse of `e^y`; the inverse function rule gives `f'(x) = 1/e^y = 1/x`. The nominal is `ln(v)` and each derivative of the input value is multiplied by the derivative `f'(v)` (chain rule, first paragraph). Code: `d_ln` returns `(value, f'(v))` with `f'(v)` = `1/x`. Defined for `x > 0`; otherwise the derivative is NaN.

## Uncertain::ln_1p

Derivation. Starting equation: `f(x) = ln(1 + x)`; the chain rule gives `f'(x) = 1/(1 + x)`. The nominal is `ln_1p(v)` and each derivative of the input value is multiplied by the derivative `f'(v)` (chain rule, first paragraph). Code: `d_ln_1p` returns `(value, f'(v))` with `f'(v)` = `1/(1 + x)` (the value is `ln_1p(x)`, accurate near 0). Defined for `x > -1`; otherwise the derivative is NaN.

## Uncertain::log10

Derivation. Starting equation: `f(x) = ln(x)/ln(10)`; so `f'(x) = 1/(x ln 10)`. The nominal is `log10(v)` and each derivative of the input value is multiplied by the derivative `f'(v)` (chain rule, first paragraph). Code: `d_log10` returns `(value, f'(v))` with `f'(v)` = `(1/x)/LN_10`. Defined for `x > 0`; otherwise the derivative is NaN.

## Uncertain::log2

Derivation. Starting equation: `f(x) = ln(x)/ln(2)`; so `f'(x) = 1/(x ln 2)`. The nominal is `log2(v)` and each derivative of the input value is multiplied by the derivative `f'(v)` (chain rule, first paragraph). Code: `d_log2` returns `(value, f'(v))` with `f'(v)` = `(1/x)/LN_2`. Defined for `x > 0`; otherwise the derivative is NaN.

## Uncertain::sqrt

Derivation. Starting equation: `f(x) = x^(1/2)`; with `y = f(x)` and `y^2 = x`, implicit differentiation gives `2 y y' = 1`, so `f'(x) = 1/(2 y)`. The nominal is `sqrt(v)` and each derivative of the input value is multiplied by the derivative `f'(v)` (chain rule, first paragraph). Code: `d_sqrt` returns `(value, f'(v))` with `f'(v)` = `0.5/y` with `y = sqrt(x)`. Defined for `x > 0`; otherwise the derivative is NaN (at `x = 0` the slope is infinite).

## Uncertain::cbrt

Derivation. Starting equation: `f(x) = x^(1/3)`; with `y = f(x)` and `y^3 = x`, implicit differentiation gives `3 y^2 y' = 1`, so `f'(x) = 1/(3 y^2)`. The nominal is `cbrt(v)` and each derivative of the input value is multiplied by the derivative `f'(v)` (chain rule, first paragraph). Code: `d_cbrt` returns `(value, f'(v))` with `f'(v)` = `((1/y)/y)/3` with `y = cbrt(x)`. Defined for `x != 0`; the derivative is NaN at 0; negative `x` is allowed.

## Uncertain::sin

Derivation. Starting equation: `f(x) = sin x`, with `d/dx sin x = cos x`. The nominal is `sin(v)` and each derivative of the input value is multiplied by the derivative `f'(v)` (chain rule, first paragraph). Code: `d_sin` returns `(value, f'(v))` with `f'(v)` = `cos x`. Defined for every `x`.

## Uncertain::cos

Derivation. Starting equation: `f(x) = cos x`, with `d/dx cos x = -sin x`. The nominal is `cos(v)` and each derivative of the input value is multiplied by the derivative `f'(v)` (chain rule, first paragraph). Code: `d_cos` returns `(value, f'(v))` with `f'(v)` = `-sin x`. Defined for every `x`.

## Uncertain::tan

Derivation. Starting equation: `f(x) = sin x / cos x`; the quotient rule gives `f'(x) = (cos^2 x + sin^2 x)/cos^2 x = 1/cos^2 x`. The nominal is `tan(v)` and each derivative of the input value is multiplied by the derivative `f'(v)` (chain rule, first paragraph). Code: `d_tan` returns `(value, f'(v))` with `f'(v)` = `(1/c)/c` with `c = cos x`. Defined for every `x`; the code makes no domain test, near an odd multiple of pi/2 the derivative is very large (infinite when `cos x` is exactly 0).

## Uncertain::asin

Derivation. Starting equation: `f(x) = asin x` is the inverse of `sin y`; the inverse function rule gives `f'(x) = 1/cos y = 1/sqrt(1 - x^2)`. The nominal is `asin(v)` and each derivative of the input value is multiplied by the derivative `f'(v)` (chain rule, first paragraph). Code: `d_asin` returns `(value, f'(v))` with `f'(v)` = `1/sqrt((1 - x)(1 + x))`. Defined for `|x| < 1`; otherwise the derivative is NaN.

## Uncertain::acos

Derivation. Starting equation: `f(x) = acos x = pi/2 - asin x`, so `f'(x) = -1/sqrt(1 - x^2)`. The nominal is `acos(v)` and each derivative of the input value is multiplied by the derivative `f'(v)` (chain rule, first paragraph). Code: `d_acos` returns `(value, f'(v))` with `f'(v)` = minus the derivative of `asin`. Defined for `|x| < 1`; otherwise the derivative is NaN.

## Uncertain::atan

Derivation. Starting equation: `f(x) = atan x` is the inverse of `tan y`; the inverse function rule gives `f'(x) = cos^2 y = 1/(1 + x^2)`. The nominal is `atan(v)` and each derivative of the input value is multiplied by the derivative `f'(v)` (chain rule, first paragraph). Code: `d_atan` returns `(value, f'(v))` with `f'(v)` = `(1/h)/h` with `h = hypot(1, x)`, so `h^2 = 1 + x^2` without overflow of `x^2`. Defined for every `x`.

## Uncertain::sinh

Derivation. Starting equation: `f(x) = (e^x - e^-x)/2`, so `f'(x) = (e^x + e^-x)/2 = cosh x`. The nominal is `sinh(v)` and each derivative of the input value is multiplied by the derivative `f'(v)` (chain rule, first paragraph). Code: `d_sinh` returns `(value, f'(v))` with `f'(v)` = `cosh x`. Defined for every `x`.

## Uncertain::cosh

Derivation. Starting equation: `f(x) = (e^x + e^-x)/2`, so `f'(x) = (e^x - e^-x)/2 = sinh x`. The nominal is `cosh(v)` and each derivative of the input value is multiplied by the derivative `f'(v)` (chain rule, first paragraph). Code: `d_cosh` returns `(value, f'(v))` with `f'(v)` = `sinh x`. Defined for every `x`.

## Uncertain::tanh

Derivation. Starting equation: `f(x) = sinh x / cosh x`; the quotient rule gives `f'(x) = 1/cosh^2 x`. With `e = e^(-2|x|)`, `cosh^2 x = (1 + e)^2 e^(2|x|)/4`, so `f'(x) = 4 e/(1 + e)^2`. The nominal is `tanh(v)` and each derivative of the input value is multiplied by the derivative `f'(v)` (chain rule, first paragraph). Code: `d_tanh` returns `(value, f'(v))` with `f'(v)` = `4 e/((1 + e)(1 + e))` with `e = exp(-2|x|)`, which stays finite for large `|x|`. Defined for every `x`.

## Uncertain::asinh

Derivation. Starting equation: `f(x) = asinh x` is the inverse of `sinh y`; the inverse function rule gives `f'(x) = 1/cosh y = 1/sqrt(1 + x^2)`. The nominal is `asinh(v)` and each derivative of the input value is multiplied by the derivative `f'(v)` (chain rule, first paragraph). Code: `d_asinh` returns `(value, f'(v))` with `f'(v)` = `1/hypot(x, 1)`. Defined for every `x`.

## Uncertain::acosh

Derivation. Starting equation: `f(x) = acosh x` is the inverse of `cosh y` (`y > 0`); the inverse function rule gives `f'(x) = 1/sinh y = 1/sqrt(x^2 - 1)`. The nominal is `acosh(v)` and each derivative of the input value is multiplied by the derivative `f'(v)` (chain rule, first paragraph). Code: `d_acosh` returns `(value, f'(v))` with `f'(v)` = `(1/sqrt(x - 1))/sqrt(x + 1)`. Defined for `x > 1`; otherwise the derivative is NaN.

## Uncertain::atanh

Derivation. Starting equation: `f(x) = atanh x` is the inverse of `tanh y`; the inverse function rule gives `f'(x) = 1/(1 - tanh^2 y) = 1/(1 - x^2)`. The nominal is `atanh(v)` and each derivative of the input value is multiplied by the derivative `f'(v)` (chain rule, first paragraph). Code: `d_atanh` returns `(value, f'(v))` with `f'(v)` = `(1/(1 - x))/(1 + x)`. Defined for `|x| < 1`; otherwise the derivative is NaN.

## Uncertain::abs

Derivation. Starting equation: `f(x) = |x|`, equal to `x` for `x > 0` and `-x` for `x < 0`, so `f'(x) = +1` or `-1`. The nominal is `abs(v)` and each derivative of the input value is multiplied by the derivative `f'(v)` (chain rule, first paragraph). Code: `d_abs` returns `(value, f'(v))` with `f'(v)` = `+1` for `x > 0`, `-1` for `x < 0`. Defined for `x != 0`; the derivative is NaN at 0 (the function has a corner there).
## Uncertain::new

Definition: makes an independent input with nominal `nominal` and standard deviation `std_dev`: one derivative `(id, 1)` and one deviation `std_dev`. Steps: a `std_dev` that is NaN or below 0 (including minus infinity) gives `InvalidStdDev`; `-0.0` and plus infinity are accepted. Then a fresh identity is taken from a process-wide atomic counter with a compare-and-exchange loop (`checked_add`; an exhausted counter gives `VarIdExhausted`). The nominal is not checked. Unit of `std_dev` = unit of `nominal`.

## Uncertain::exact

Definition: a value with the given nominal, no derivative and no input deviation. Its `std_dev` is 0, also when the nominal is NaN or infinite. No error.

## Uncertain::from_fraction

Definition: a value with no derivative and no input deviation, whose nominal is `Fraction::to_float` of the fraction (one rounding). `None` when `to_float` gives `None`.

## Uncertain::nominal

Definition: returns the stored nominal value, with no check and no unit conversion.

## Uncertain::derivatives

Definition: returns an iterator (with a known length) of the pairs `(VarId, d_i)`, sorted by identity: the derivative of the value with respect to each input it depends on. The unit of `d_i` is the unit of the value divided by the unit of the input. An exact value gives an empty iterator. After `correlated_values` the identities are those of the independent unit inputs of the Cholesky factor, not of the original quantities.

## Uncertain::std_dev

Derivation. The variance is `sum d_i^2 s_i^2` (first paragraph), so the standard deviation is `sqrt(sum (d_i s_i)^2)`. Steps of the code: start with `norm = 0`; for each input form `term = d_i s_i`; if `norm` or `term` is NaN the result is NaN, else `norm = hypot(norm, term)` with the `hypot` of `libm`. Since `hypot(a, b) = sqrt(a^2 + b^2)`, the final `norm` is the standard deviation, and no square overflows or underflows early. A value with no input gives 0. An infinite term gives infinity (unless another term is NaN). The unit is the unit of the value.

## Uncertain::variance

Definition: the covariance of the value with itself, `sum d_i^2 s_i^2` (see `covariance`), in the square of the unit of the value. The code calls `covariance(self, self)`. It is not the square of `std_dev`: the squares can overflow where `std_dev` does not.

## covariance

Derivation. Let `a = a0 + sum da_i dz_i` and `b = b0 + sum db_i dz_i` be the first-order forms of two values over independent inputs `dz_i` with zero mean and variance `s_i^2` (first paragraph of this file). Then `cov(a, b) = E[(a - a0)(b - b0)] = sum da_i db_i s_i^2`, since the cross terms of different independent inputs have zero mean. Steps of the code: both derivative lists are sorted by identity; a merge walks the two lists, skips an identity that is only in one list and, for a shared identity, adds `(da_i s_i)(db_i s_i)`. Values with no shared input give 0. The unit is the product of the units of `a` and `b`. No error; NaN or infinite derivatives give NaN or infinity.

## correlation

Derivation. `r = cov(a, b)/(sa sb)` with `sa`, `sb` the standard deviations (see `covariance`, `Uncertain::std_dev`). Steps of the code: if `sa` or `sb` is 0 the result is NaN (undefined). If `sa` is finite and both values have the same derivatives and the same deviations the result is exactly 1. Otherwise `r = covariance/(sa sb)`; when that is not finite or is 0 (overflow or underflow of the product `sa sb`) the code recomputes the sum with each term divided by `sa` and `sb` first. The result is clamped to `[-1, 1]` to remove rounding. No unit (ratio). NaN input values give NaN.

## covariance_matrix

Definition: the square matrix `C` of `n = values.len()` rows with `C_ij = covariance(values[i], values[j])`. The code computes the entries with `j <= i` and copies each to `(j, i)`, so `C` is exactly symmetric. Unit of `C_ij`: the product of the units of the two values. An empty slice gives an empty matrix. No error.

## correlated_values

Derivation. Given nominals `m` and a symmetric positive semidefinite covariance `C`, take a Cholesky factor `C = L L'` (`L` lower triangular) and make `x_i = m_i + sum_j L_ij z_j` with independent unit inputs `z_j` (`s_j = 1`). Then `cov(x_i, x_k) = sum_j L_ij L_kj = C_ik` (see `covariance`). Output `i` has nominal `m_i` and derivatives `L_ij` for the inputs `z_j`, `j <= i`; entries `L_ij = 0` are not stored.

Steps of the code: `C` must have `n` rows of `n` entries (else `DimensionMismatch`). The factor is made by `cholesky`: any entry of `C` that is not finite gives `NonFiniteCovariance`; with `scale = max |C_ij|` the tolerance is `tol = 1e-12 * scale` (absolute, so it depends on the unit of the entries); a pair with `|C_ij - C_ji| > tol` gives `NotSymmetric`. For each `i`, `j <= i`: `residual = C_ij` (the mean `(C_ij + C_ji)/2` for `i != j`) minus `sum_(k<j) L_ik L_jk`. For `i = j`: a residual below `-tol` gives `NotPositiveSemidefinite`, else `L_ii = sqrt(max(residual, 0))`. For `i > j` with `L_jj = 0`: `|residual| > tol` gives `NotPositiveSemidefinite`, else `L_ij = 0`; otherwise `L_ij = residual / L_jj`, and a result that is not finite gives `NotPositiveSemidefinite`. Then `n` fresh independent unit inputs are made (so `VarIdExhausted` is possible) and the outputs are built as above. Singular matrices (perfectly correlated values) are accepted.

## Uncertain::log

Derivation. `f(x) = ln(x)/ln(b)` for the plain number `b = argument` (the base), so `f'(x) = 1/(x ln b)`. The base has no uncertainty: no derivative with respect to the base is made. The code (`d_log`) returns `(ln(x)/ln(b), (1/x)/ln(b))`. Defined for `x > 0`, `b > 0` and `b != 1`; otherwise the derivative is NaN. The chain rule of the first paragraph gives the new derivatives.

## Uncertain::powi

Derivation. `f(x) = x^p` with an integer `p` (a plain number, no uncertainty); the power rule gives `f'(x) = p x^(p-1)`. The code (`d_powi`) converts `p` to `f64` and uses the rule of `powf`; the nominal is `pow(x, p)` of `libm`.

## Uncertain::powf

Derivation. `f(x) = x^p` with a plain number `p`; the power rule gives `f'(x) = p x^(p-1)`. Code (`d_powf`): `p = 0` gives derivative 0 and `p = 1` gives 1 (also for `x = 0` and NaN `x`); otherwise `p * pow(x, p - 1)` when `x != 0` or `p > 1`, and NaN for `x = 0` with `p <= 1`, where the slope is infinite or the power is not defined. The nominal is `pow(x, p)`.

## Uncertain::pow

Derivation. `f(x, p) = x^p` with both arguments uncertain. The partial derivative with respect to `x` is `p x^(p-1)` (power rule, see `powf`). Since `x^p = e^(p ln x)`, the partial derivative with respect to `p` is `x^p ln x`. Code (`d_pow`): `(y, dx, dp)` with `y = pow(x, p)`, `dx` as `powf`, and `dp = y ln x` for `x > 0` and NaN otherwise. `combine` merges the two derivative lists: `d_i = dx da_i + dp db_i` for an input shared by `self` and `rhs`, so a shared input is handled with its correlation.

## Uncertain::atan2

Derivation. `f(y, x) = atan2(y, x)` has the partial derivatives `df/dy = x/(x^2 + y^2)` and `df/dx = -y/(x^2 + y^2)`, from `d/dy atan(y/x) = (1/x)/(1 + (y/x)^2)` and the same rule for the angle in the other quadrants. Code (`d_atan2`): with `h = hypot(x, y)`, `df/dy = (x/h)/h` and `df/dx = -(y/h)/h`; both are NaN when `h = 0` or when `y = 0` and `x < 0` (the branch cut). `self` is `y` and `rhs` is `x`. The unit of the result is the angle in radians; `combine` merges the lists as in `pow`.

## Uncertain::hypot

Derivation. `f(x, y) = sqrt(x^2 + y^2)`; `df/dx = x/f` and `df/dy = y/f`. Code (`d_hypot`): `h = hypot(x, y)`, derivatives `x/h` and `y/h`, NaN when `h = 0`. `combine` merges the lists as in `pow`.

## erf

Derivation. `erf(x) = (2/sqrt(pi)) * integral from 0 to x of e^(-t^2) dt` (definition of the error function). The fundamental theorem of calculus gives `erf'(x) = (2/sqrt(pi)) e^(-x^2)`. Code (`d_erf`): `2/sqrt(PI) * exp(-x*x)`; the nominal is `erf(x)` of `libm`. Defined for every `x`. The chain rule of the first paragraph gives the new derivatives.

## erfc

Derivation. `erfc(x) = 1 - erf(x)`, so `erfc'(x) = -erf'(x) = -(2/sqrt(pi)) e^(-x^2)` (see `erf`). Code (`d_erfc`): minus the derivative of `erf`; the nominal is `erfc(x)` of `libm`, which keeps accuracy for large `x`.

## gamma

Incomplete. Steps of the code (`d_gamma`): the nominal is `tgamma(x)` of `libm`; the derivative is `Gamma'(x) = Gamma(x) psi(x)` with `psi = Gamma'/Gamma` (the logarithmic derivative, from the definition of `psi`). The code forms `exp(lgamma(x)) * psi(x)` and flips the sign when `Gamma(x)` is negative (`exp(lgamma)` is `|Gamma|`). `psi` (`digamma` in `src/math.rs`) is NaN at `x = 0, -1, -2, ...` and at minus infinity. For `x < -32` the reflection `psi(x) = psi(1 - x) - pi cot(pi x)` is used, with `cot` taken at `x - round(x)`. For `f64` and `|x - x0| < 0.0625`, where `x0 = 1.4616...` is the positive root of `psi`, a Taylor series about `x0` with 16 coefficients is summed (the code says the coefficients come from mpmath at 50 digits). Otherwise the recurrence `psi(x) = psi(x + 1) - 1/x` raises `x` to 16 or more, and the asymptotic series `ln x - 1/(2x) - sum B_(2k)/(2k x^(2k))` through `x^-16` is used. Not written yet: no source that was read gives the series or its coefficients, and no derivation of them is here. The function stays in the gap list.

## Uncertain::exact_i64

Definition: a whole-number constant is accepted only when the destination float
represents it exactly. Its standard deviation and every derivative are zero.
For nonzero magnitude m, let b be its binary bit length and t the count of
trailing zero bits. Removing those zeros leaves b - t significant bits. Accept
exactly when b - t is no greater than the destination significand precision.
Zero is accepted separately. This follows directly by writing m as an odd
integer times 2^t; powers of two need only one significant bit. Thus -2^63
(`i64::MIN`) is accepted; `i64::MAX` is refused. The input is retained in
`InexactInteger(value)` on refusal.

The implementation first checks this integer condition, then assembles an f64
from two unsigned 32-bit words with exact scaling by 2^32 and addition. For
fixed storage the precision follows the destination epsilon (53 bits for f64,
24 for f32); conversion to f32 happens only after its own precision check.
`From<i32>` is infallible for the f64 forms because all 32-bit signed integers
fit its precision. No infallible f32 conversion is provided.

This is an API definition and a binary representation argument, not a formula
attributed to an outside work. Units are unchanged; no input identity is used.
