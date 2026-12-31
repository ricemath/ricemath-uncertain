# Methods of src/fixed.rs

A value of `UncertainN<T, N>` holds a nominal value `v`, the derivatives `d_i = dv/dz_i` with respect to the `N` indexed inputs `z_i`, and the standard deviation `s_i` of each input. Inputs are independent. First-order propagation: the variance of a value is `sum d_i^2 s_i^2`, the covariance of two values `a`, `b` is `sum da_i db_i s_i^2`. This is the linear (first-order Taylor) approximation of the function of the inputs; the derivation for the function of one value `f(v)` is the chain rule `d_i(f) = f'(v) d_i(v)`.

## UncertainN::input

Definition: makes input number `index` with nominal `nominal` and standard deviation `std_dev`: derivative 1 in slot `index`, 0 elsewhere, `s_index = std_dev`. Returns `None` if `index >= N`, or `std_dev` is negative or NaN.

## UncertainN::exact

Definition: a value with nominal `value`, all derivatives 0 and no input slot. Its uncertainty is 0, even when its nominal is NaN.

## UncertainN::correlated

Derivation. Given nominals `m` and a symmetric positive semidefinite covariance `C`, take the Cholesky factor `C = L L'` and make `x_i = m_i + sum_j L_ij z_j` with independent unit inputs `z_j` (`s_j = 1`). Then `cov(x_i, x_k) = sum_j L_ij L_kj = C_ik`. Output `i` has nominal `m_i` and derivative row `L_i`. The code checks that `C` is finite, symmetric and positive semidefinite within the absolute tolerance `max(1e-12, 64 EPSILON) * max|C_ij|`; a failed check, or a non-finite factor, gives `None`.

## UncertainN::from_fraction

Definition: a value with no derivative and no input deviation, whose nominal is `Fraction::to_float` of the fraction (one rounding). `None` when `to_float` gives `None`.

## UncertainN::nominal

Definition: returns the stored nominal value, with no check and no unit conversion.

## UncertainN::derivatives

Definition: returns the array of derivatives `d_0 .. d_(N-1)` of the value with respect to the inputs. Each has the unit of the output divided by the unit of its input. After `correlated`, the indices are the independent unit inputs of the factor, not the original quantities.

## UncertainN::std_dev

Derivation. The standard deviation is `sqrt(sum d_i^2 s_i^2)`. To avoid overflow and underflow of the squares the code skips the terms with `d_i = 0`, forms the terms `d_i s_i / scale` with a scale taken from the terms, and returns `scale * sqrt(sum (d_i s_i / scale)^2)`. Undefined (NaN) active derivatives give NaN. Exact values give 0.

## UncertainN::variance

Derivation. The variance is the covariance of the value with itself, `sum d_i^2 s_i^2`, in squared units. The squares can overflow or underflow where `std_dev` does not.

## UncertainN::covariance

Derivation. For linear forms `a = sum da_i z_i` and `b = sum db_i z_i` of independent inputs, `cov(a, b) = sum da_i db_i s_i^2`. Terms where either derivative is 0 are skipped. The unit is the product of the units of `a` and `b`; equal indices are the same input.

## UncertainN::correlation

Derivation. `cov(a, b) / (sd_a sd_b)`, dimensionless; NaN if either standard deviation is 0. The result is not clamped to [-1, 1].

## UncertainN::log

Derivation. `f = ln(x) / ln(base)`, so `f'(x) = 1 / (x ln(base))`. The derivative is defined for `x > 0`, `base > 0` and `base != 1`, else NaN. The result goes through the chain rule of the first paragraph (`d_log` in `src/math.rs`).

## UncertainN::powi

Derivation. `f = x^n` for integer `n`, `f' = n x^(n-1)`. The code calls the `powf` rule with `n` converted to the float type: `n = 0` gives derivative 0 and `n = 1` gives 1; otherwise `n x^(n-1)`, defined if `x != 0` or `n > 1`, else NaN.

## UncertainN::powf

Derivation. `f = x^p` with `p` exact, `f' = p x^(p-1)`. Special cases of the code: `p = 0` gives derivative 0, `p = 1` gives 1; the general rule is defined if `x != 0` or `p > 1`, else NaN.

## UncertainN::pow

Derivation. `f = x^y` with both arguments uncertain: `df/dx = y x^(y-1)` (as `powf`) and `df/dy = x^y ln(x)`, defined for `x > 0`, else NaN. The two operands are combined with their derivative rows: `d_i(f) = (df/dx) dx_i + (df/dy) dy_i`.

## UncertainN::atan2

Derivation. `f = atan2(y, x)` with `self = y`, `rhs = x`; `h = hypot(x, y)`. `df/dy = x/h^2` and `df/dx = -y/h^2`; the code evaluates `(x/h)/h` and `-(y/h)/h`. Undefined (NaN) when `h = 0` or at the branch cut `y = 0`, `x < 0`. The rows are combined as for `pow`.

## UncertainN::hypot

Derivation. `f = sqrt(x^2 + y^2)`: `df/dx = x/f`, `df/dy = y/f`, undefined (NaN) for `f = 0`. The rows are combined as for `pow`.

## UncertainN::exact_i64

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
