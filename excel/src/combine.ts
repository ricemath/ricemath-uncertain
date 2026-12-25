import type { Uncertain } from "../../wasm/js/uncertain.js";
import { call, engine } from "./engine.ts";

function flat(range: readonly (readonly number[])[]): number[] {
  return range.flatMap((row) => [...row]);
}

function row(r: {
  mean: number;
  uInternal: number;
  chi2: number;
  dof: number;
  birgeRatio: number;
  uExternal: number;
}): number[][] {
  return [[r.mean, r.uInternal, r.chi2, r.dof, r.birgeRatio, r.uExternal]];
}

/**
 * Returns the inverse-variance weighted mean of measurements.
 * @customfunction WEIGHTED_MEAN
 * @param values Measured values, finite numbers in one unit.
 * @param u Standard uncertainty of each value, above 0, in the unit of the values. Same count as values.
 * @returns One row: mean, internal uncertainty, chi squared, degrees of freedom, Birge ratio, external uncertainty.
 */
export function weightedMean(
  values: readonly (readonly number[])[],
  u: readonly (readonly number[])[],
): number[][] {
  return call(() => row(engine().f64.weightedMean(flat(values), flat(u))));
}

/**
 * Returns the weighted mean with the external uncertainty scaled up only when the Birge ratio is above 1.
 * @customfunction WEIGHTED_MEAN_SCALED
 * @param values Measured values, finite numbers in one unit.
 * @param u Standard uncertainty of each value, above 0, in the unit of the values. Same count as values.
 * @returns Same row as WEIGHTED_MEAN.
 */
export function weightedMeanScaled(
  values: readonly (readonly number[])[],
  u: readonly (readonly number[])[],
): number[][] {
  return call(() => row(engine().f64.weightedMeanScaled(flat(values), flat(u))));
}

/**
 * Returns the weighted mean of measurements that have correlated errors.
 * @customfunction WEIGHTED_MEAN_CORRELATED
 * @param values Measured values, finite numbers in one unit.
 * @param covariance Square covariance matrix of the values, symmetric, in the square of the unit of the values.
 * @returns Same row as WEIGHTED_MEAN.
 */
export function weightedMeanCorrelated(
  values: readonly (readonly number[])[],
  covariance: readonly (readonly number[])[],
): number[][] {
  return call(() =>
    row(
      engine().f64.weightedMeanCorrelated(
        flat(values),
        covariance.map((r) => [...r]),
      ),
    ),
  );
}

/**
 * Returns the weight of each value in the plain weighted mean.
 * @customfunction WEIGHTS_OF_MEAN
 * @param u Standard uncertainty of each value, above 0.
 * @returns One row with one weight for each value. The weights add up to 1.
 */
export function weightsOfMean(u: readonly (readonly number[])[]): number[][] {
  return call(() => [engine().f64.weightsOfMean(flat(u))]);
}

/**
 * Tests whether two measurements agree within k standard deviations of their difference.
 * @customfunction AGREES_WITHIN
 * @param a First value, a finite number.
 * @param uA Standard uncertainty of a, 0 or more.
 * @param b Second value, a finite number in the unit of a.
 * @param uB Standard uncertainty of b, 0 or more.
 * @param correlation Correlation of the errors of a and b, from -1 to 1.
 * @param k Number of standard deviations, 0 or more.
 * @returns True when the difference is at most k standard deviations.
 */
export function agreesWithin(
  a: number,
  uA: number,
  b: number,
  uB: number,
  correlation: number,
  k: number,
): boolean {
  return call(() => engine().f64.agreesWithin(a, uA, b, uB, correlation, k));
}

/**
 * Returns the weighted mean of uncertain values and keeps their shared sources.
 * @customfunction WEIGHTED_MEAN_OF
 * @param values Uncertain values in one unit. The list must not be empty.
 * @returns The mean as an uncertain value.
 */
export function weightedMeanOf(values: readonly Uncertain[]): Uncertain {
  return call(() => engine().f64.weightedMeanOf([...values]).mean);
}
