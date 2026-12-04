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
