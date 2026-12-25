import type { Uncertain } from "../../wasm/js/uncertain.js";
import { call, engine } from "./engine.ts";

/**
 * Returns covariance contributed by shared independent inputs.
 * @customfunction COVARIANCE
 * @param a First uncertain value, in its original units; no numeric range restriction.
 * @param b Second uncertain value, in its original units; no numeric range restriction.
 * @returns Covariance in the units of a times the units of b.
 */
export function covariance(a: Uncertain, b: Uncertain): number {
  return call(() => engine().f64.covariance(a, b));
}

/**
 * Returns the correlation coefficient, or NaN if either deviation is zero.
 * @customfunction CORRELATION
 * @param a First uncertain value, in its original units; no numeric range restriction.
 * @param b Second uncertain value, possibly in different units; no numeric range restriction.
 * @returns Unitless correlation coefficient.
 */
export function correlation(a: Uncertain, b: Uncertain): number {
  return call(() => engine().f64.correlation(a, b));
}

/**
 * Returns the symmetric covariance matrix of the given values.
 * @customfunction COVARIANCE_MATRIX
 * @param values Uncertain values. Entry (i, j) has the unit of value i times the unit of value j. An empty list is allowed.
 * @returns Covariances in those product units. The diagonal holds variances, not standard deviations.
 */
export function covarianceMatrix(values: readonly Uncertain[]): number[][] {
  return call(() => engine().f64.covarianceMatrix([...values]));
}

/**
 * Creates correlated inputs by a Cholesky factorization, including singular matrices.
 * @customfunction CORRELATED_VALUES
 * @param nominals Nominal of each input, in that input's own unit. Any double is accepted.
 * @param cov Square n-by-n covariances. Entry (i, j) is in the unit of i times the unit of j and must be finite.
 * @returns One correlated input per nominal, in the nominal's unit. Empty slices return an empty list.
 */
export function correlatedValues(
  nominals: readonly number[],
  cov: readonly (readonly number[])[],
): Uncertain[] {
  return call(() =>
    engine().f64.correlatedValues(
      [...nominals],
      cov.map((row) => [...row]),
    ),
  );
}

/**
 * Returns the error function with first-order uncertainty propagation.
 * @customfunction ERF
 * @param value Dimensionless uncertain value. The derivative is defined for every finite argument.
 * @returns Dimensionless error function of the value.
 */
export function erf(value: Uncertain): Uncertain {
  return call(() => value.erf());
}

/**
 * Returns the complementary error function with first-order uncertainty propagation.
 * @customfunction ERFC
 * @param value Dimensionless uncertain value. The derivative is defined for every finite argument.
 * @returns Dimensionless complementary error function of the value.
 */
export function erfc(value: Uncertain): Uncertain {
  return call(() => value.erfc());
}

/**
 * Returns the gamma function with first-order uncertainty propagation.
 * @customfunction GAMMA
 * @param value Dimensionless uncertain value. Nonpositive integers are poles, where the derivative is NaN.
 * @returns Dimensionless gamma of the value. Large arguments overflow as f64 does.
 */
export function gamma(value: Uncertain): Uncertain {
  return call(() => value.gamma());
}

/**
 * Returns the absolute value with first-order uncertainty propagation.
 * @customfunction ABS
 * @param value Any finite value. The derivative at 0 is 0 by the C rule.
 * @returns Absolute value of the value, in its unit.
 */
export function abs(value: Uncertain): Uncertain {
  return call(() => value.abs());
}

/**
 * Returns the negation with first-order uncertainty propagation.
 * @customfunction NEG
 * @param value Any uncertain value, in its unit.
 * @returns Negated value, in the same unit.
 */
export function neg(value: Uncertain): Uncertain {
  return call(() => value.neg());
}

/**
 * Returns the square root with first-order uncertainty propagation.
 * @customfunction SQRT
 * @param value Uncertain value, 0 or more. Below 0 the result is NaN.
 * @returns Square root, in the square root of the unit.
 */
export function sqrt(value: Uncertain): Uncertain {
  return call(() => value.sqrt());
}

/**
 * Returns the cube root with first-order uncertainty propagation.
 * @customfunction CBRT
 * @param value Uncertain value, any sign.
 * @returns Cube root of the value.
 */
export function cbrt(value: Uncertain): Uncertain {
  return call(() => value.cbrt());
}

/**
 * Returns the base-2 exponential with first-order uncertainty propagation.
 * @customfunction EXP2
 * @param value Dimensionless uncertain value.
 * @returns Dimensionless two to the power of the value.
 */
export function exp2(value: Uncertain): Uncertain {
  return call(() => value.exp2());
}

/**
 * Returns the exponential minus 1 with first-order uncertainty propagation.
 * @customfunction EXP_M1
 * @param value Dimensionless uncertain value.
 * @returns Dimensionless exp(value) - 1, exact for small values.
 */
export function expM1(value: Uncertain): Uncertain {
  return call(() => value.expM1());
}

/**
 * Returns the natural logarithm of 1 plus the value with first-order uncertainty propagation.
 * @customfunction LN_1P
 * @param value Dimensionless uncertain value above -1.
 * @returns Dimensionless ln(1 + value), exact for small values.
 */
export function ln1p(value: Uncertain): Uncertain {
  return call(() => value.ln1p());
}

/**
 * Returns the base-10 logarithm with first-order uncertainty propagation.
 * @customfunction LOG10
 * @param value Dimensionless uncertain value above 0.
 * @returns Dimensionless base-10 logarithm.
 */
export function log10(value: Uncertain): Uncertain {
  return call(() => value.log10());
}

/**
 * Returns the base-2 logarithm with first-order uncertainty propagation.
 * @customfunction LOG2
 * @param value Dimensionless uncertain value above 0.
 * @returns Dimensionless base-2 logarithm.
 */
export function log2(value: Uncertain): Uncertain {
  return call(() => value.log2());
}

/**
 * Returns the cosine with first-order uncertainty propagation.
 * @customfunction COS
 * @param value Angle in radians, as an uncertain value.
 * @returns Dimensionless cosine.
 */
export function cos(value: Uncertain): Uncertain {
  return call(() => value.cos());
}

/**
 * Returns the arc cosine with first-order uncertainty propagation.
 * @customfunction ACOS
 * @param value Dimensionless uncertain value from -1 to 1.
 * @returns Angle in radians, 0 to pi.
 */
export function acos(value: Uncertain): Uncertain {
  return call(() => value.acos());
}

/**
 * Returns the arc sine with first-order uncertainty propagation.
 * @customfunction ASIN
 * @param value Dimensionless uncertain value from -1 to 1.
 * @returns Angle in radians, -pi/2 to pi/2.
 */
export function asin(value: Uncertain): Uncertain {
  return call(() => value.asin());
}

/**
 * Returns the arc tangent with first-order uncertainty propagation.
 * @customfunction ATAN
 * @param value Dimensionless uncertain value, any finite number.
 * @returns Angle in radians, -pi/2 to pi/2.
 */
export function atan(value: Uncertain): Uncertain {
  return call(() => value.atan());
}

/**
 * Returns the hyperbolic sine with first-order uncertainty propagation.
 * @customfunction SINH
 * @param value Dimensionless uncertain value.
 * @returns Dimensionless hyperbolic sine.
 */
export function sinh(value: Uncertain): Uncertain {
  return call(() => value.sinh());
}

/**
 * Returns the hyperbolic cosine with first-order uncertainty propagation.
 * @customfunction COSH
 * @param value Dimensionless uncertain value.
 * @returns Dimensionless hyperbolic cosine.
 */
export function cosh(value: Uncertain): Uncertain {
  return call(() => value.cosh());
}

/**
 * Returns the hyperbolic tangent with first-order uncertainty propagation.
 * @customfunction TANH
 * @param value Dimensionless uncertain value.
 * @returns Dimensionless hyperbolic tangent, from -1 to 1.
 */
export function tanh(value: Uncertain): Uncertain {
  return call(() => value.tanh());
}

/**
 * Returns the inverse hyperbolic sine with first-order uncertainty propagation.
 * @customfunction ASINH
 * @param value Dimensionless uncertain value.
 * @returns Dimensionless inverse hyperbolic sine.
 */
export function asinh(value: Uncertain): Uncertain {
  return call(() => value.asinh());
}

/**
 * Returns the inverse hyperbolic cosine with first-order uncertainty propagation.
 * @customfunction ACOSH
 * @param value Dimensionless uncertain value, 1 or more.
 * @returns Dimensionless inverse hyperbolic cosine.
 */
export function acosh(value: Uncertain): Uncertain {
  return call(() => value.acosh());
}

/**
 * Returns the inverse hyperbolic tangent with first-order uncertainty propagation.
 * @customfunction ATANH
 * @param value Dimensionless uncertain value above -1 and below 1.
 * @returns Dimensionless inverse hyperbolic tangent.
 */
export function atanh(value: Uncertain): Uncertain {
  return call(() => value.atanh());
}

/**
 * Returns the difference (a minus b) with first-order uncertainty propagation.
 * @customfunction SUB
 * @param a First uncertain value.
 * @param b Second uncertain value, in the same unit as a.
 * @returns Difference a - b, in the unit of a.
 */
export function subValues(a: Uncertain, b: Uncertain): Uncertain {
  return call(() => a.sub(b));
}

/**
 * Returns the quotient (a divided by b) with first-order uncertainty propagation.
 * @customfunction DIV
 * @param a Numerator, an uncertain value.
 * @param b Denominator, an uncertain value. Zero gives an infinite or NaN result.
 * @returns Quotient a / b, in the unit of a over the unit of b.
 */
export function divValues(a: Uncertain, b: Uncertain): Uncertain {
  return call(() => a.div(b));
}

/**
 * Returns the two-argument arc tangent (atan2(a, b)) with first-order uncertainty propagation.
 * @customfunction ATAN2
 * @param a Y coordinate, an uncertain value.
 * @param b X coordinate, an uncertain value, in the same unit as a.
 * @returns Angle in radians, -pi to pi.
 */
export function atan2Values(a: Uncertain, b: Uncertain): Uncertain {
  return call(() => a.atan2(b));
}

/**
 * Returns the Euclidean norm (sqrt(a^2 + b^2)) with first-order uncertainty propagation.
 * @customfunction HYPOT
 * @param a First uncertain value.
 * @param b Second uncertain value, in the same unit as a.
 * @returns Norm in the unit of a.
 */
export function hypotValues(a: Uncertain, b: Uncertain): Uncertain {
  return call(() => a.hypot(b));
}

/**
 * Raises an uncertain value to a power that is a plain number.
 * @customfunction POWF
 * @param value Uncertain base. A negative base needs an integer exponent, else the result is NaN.
 * @param exponent Exponent, a finite number without uncertainty.
 * @returns The value to the power of the exponent.
 */
export function powf(value: Uncertain, exponent: number): Uncertain {
  return call(() => value.powf(exponent));
}

/**
 * Raises an uncertain value to an integer power.
 * @customfunction POWI
 * @param value Uncertain base, any finite value.
 * @param exponent Whole number from -2147483648 to 2147483647. Other numbers give an error.
 * @returns The value to the power of the exponent.
 */
export function powi(value: Uncertain, exponent: number): Uncertain {
  return call(() => value.powi(exponent));
}

/**
 * Returns the exponential with first-order uncertainty propagation.
 * @customfunction EXP
 * @param value Dimensionless uncertain value.
 * @returns Dimensionless exponential.
 */
export function exp(value: Uncertain): Uncertain {
  return call(() => value.exp());
}

/**
 * Returns the natural logarithm with first-order uncertainty propagation.
 * @customfunction LN
 * @param value Dimensionless uncertain value above 0.
 * @returns Dimensionless natural logarithm.
 */
export function ln(value: Uncertain): Uncertain {
  return call(() => value.ln());
}

/**
 * Returns the sine with first-order uncertainty propagation.
 * @customfunction SIN
 * @param value Angle in radians, as an uncertain value.
 * @returns Dimensionless sine.
 */
export function sin(value: Uncertain): Uncertain {
  return call(() => value.sin());
}

/**
 * Returns the tangent with first-order uncertainty propagation.
 * @customfunction TAN
 * @param value Angle in radians, as an uncertain value.
 * @returns Dimensionless tangent.
 */
export function tan(value: Uncertain): Uncertain {
  return call(() => value.tan());
}

/**
 * Returns the sum (a plus b) with first-order uncertainty propagation.
 * @customfunction ADD
 * @param a First uncertain value.
 * @param b Second uncertain value, in the same unit as a.
 * @returns Sum a + b, in the unit of a.
 */
export function addValues(a: Uncertain, b: Uncertain): Uncertain {
  return call(() => a.add(b));
}

/**
 * Returns the product (a times b) with first-order uncertainty propagation.
 * @customfunction MUL
 * @param a First uncertain value.
 * @param b Second uncertain value.
 * @returns Product a * b, in the unit of a times the unit of b.
 */
export function mulValues(a: Uncertain, b: Uncertain): Uncertain {
  return call(() => a.mul(b));
}

/**
 * Returns the power (a to the power b) with first-order uncertainty propagation.
 * @customfunction POW
 * @param a Uncertain base.
 * @param b Uncertain exponent, dimensionless.
 * @returns The base to the power of the exponent.
 */
export function powValues(a: Uncertain, b: Uncertain): Uncertain {
  return call(() => a.pow(b));
}

/**
 * Returns the logarithm of an uncertain value to a base that is a plain number.
 * @customfunction LOG
 * @param value Uncertain value above 0.
 * @param base Base of the logarithm, a number above 0 and not equal to 1.
 * @returns Dimensionless logarithm.
 */
export function log(value: Uncertain, base: number): Uncertain {
  return call(() => value.log(base));
}

/**
 * Returns the nominal value.
 * @customfunction NOMINAL
 * @param value Uncertain value.
 * @returns Nominal value, in the unit of the value.
 */
export function nominal(value: Uncertain): number {
  return call(() => value.nominal());
}

/**
 * Returns the standard deviation.
 * @customfunction STD_DEV
 * @param value Uncertain value.
 * @returns Standard deviation, in the unit of the value.
 */
export function stdDev(value: Uncertain): number {
  return call(() => value.stdDev());
}

/**
 * Returns the variance.
 * @customfunction VARIANCE
 * @param value Uncertain value.
 * @returns Variance, in the square of the unit of the value.
 */
export function variance(value: Uncertain): number {
  return call(() => value.variance());
}

/**
 * Returns the derivative of a value with respect to one independent input.
 * @customfunction DERIVATIVE
 * @param value Uncertain value.
 * @param input One independent input, made by CORRELATED_VALUES. A value that depends on more inputs gives an error.
 * @returns Derivative, in the unit of the value over the unit of the input.
 */
export function derivative(value: Uncertain, input: Uncertain): number {
  return call(() => engine().f64.derivative(value, input));
}

/**
 * Returns the version of the library.
 * @customfunction VERSION
 * @returns Version text, for example 0.1.2.
 */
export function version(): string {
  return call(() => engine().f64.version());
}
