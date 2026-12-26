import type { RatioInterval, Uncertain } from "../../wasm/js/uncertain.js";
import { call, engine } from "./engine.ts";

// A limit that does not exist is empty text in its cell: it is not a number and a sum or a chart skips it.
function row(r: RatioInterval): (string | number)[][] {
  const cell = (x: number | null): string | number => x ?? "";
  return [[r.kind, cell(r.lower), cell(r.upper), cell(r.atMost), cell(r.atLeast)]];
}

/**
 * Returns the interval of every ratio a / b that agrees with the data, also when b may be near 0.
 * @customfunction RATIO_INTERVAL
 * @param a Numerator, a finite number.
 * @param uA Standard uncertainty of a, 0 or more.
 * @param b Denominator, a finite number. It must not be 0 when uB is 0.
 * @param uB Standard uncertainty of b, 0 or more.
 * @param correlation Correlation of the errors of a and b, from -1 to 1.
 * @param k Number of standard deviations, above 0. Use 1.96 for about 95 percent.
 * @returns One row: kind (Bounded, Outside, AtMost, AtLeast or Unlimited), lower, upper, at most, at least. A limit that does not exist for the kind is empty text.
 */
export function ratioInterval(
  a: number,
  uA: number,
  b: number,
  uB: number,
  correlation: number,
  k: number,
): (string | number)[][] {
  return call(() => row(engine().f64.ratioInterval(a, uA, b, uB, correlation, k)));
}

/**
 * Returns the ratio interval of two uncertain values; their shared inputs set the correlation.
 * @customfunction RATIO_INTERVAL_OF
 * @param a Numerator as an uncertain value.
 * @param b Denominator as an uncertain value in any unit.
 * @param k Number of standard deviations, above 0. Use 1.96 for about 95 percent.
 * @returns Same row as RATIO_INTERVAL.
 */
export function ratioIntervalOf(a: Uncertain, b: Uncertain, k: number): (string | number)[][] {
  return call(() => row(engine().f64.ratioIntervalOf(a, b, k)));
}
