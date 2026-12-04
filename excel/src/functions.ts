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
