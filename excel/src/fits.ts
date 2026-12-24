import type { Uncertain } from "../../wasm/js/uncertain.js";
import { call, engine } from "./engine.ts";

function flat(range: readonly (readonly number[])[]): number[] {
  return range.flatMap((row) => [...row]);
}

function table(result: {
  params: number[];
  cov: number[][];
  chi2: number;
  dof: number;
  scale: number;
}): number[][] {
  const width = Math.max(3, result.params.length);
  const pad = (row: readonly number[]): number[] => {
    const out = [...row];
    while (out.length < width) out.push(Number.NaN);
    return out;
  };
  return [pad(result.params), ...result.cov.map(pad), pad([result.chi2, result.dof, result.scale])];
}

/**
 * Fits a straight line through points with y uncertainties.
 * @customfunction FIT_LINE_WEIGHTED
 * @param x X values of the points, finite numbers in any unit.
 * @param y Y values, finite numbers, same count as x.
 * @param sy Standard uncertainty of each y, above 0, in the unit of y.
 * @param scaleByReducedChi2 Optional. False (default) keeps the covariance; true multiplies it by chi squared over the degrees of freedom.
 * @returns Table: row 1 is intercept and slope, then the covariance rows, last row is chi squared, degrees of freedom and scale. Unused cells are NaN.
 */
export function fitLineWeighted(
  x: readonly (readonly number[])[],
  y: readonly (readonly number[])[],
  sy: readonly (readonly number[])[],
  scaleByReducedChi2?: boolean,
): number[][] {
  return call(() =>
    table(
      engine().f64.fitLineWeighted(flat(x), flat(y), flat(sy), {
        scaleByReducedChi2: scaleByReducedChi2 ?? false,
      }),
    ),
  );
}

/**
 * Fits a straight line when both x and y have uncertainties.
 * @customfunction FIT_LINE_YORK
 * @param x X values of the points, finite numbers.
 * @param y Y values, finite numbers, same count as x.
 * @param sx Standard uncertainty of each x, zero or more, in the unit of x.
 * @param sy Standard uncertainty of each y, above 0, in the unit of y.
 * @param rho Correlation of the x and y errors of each point, between -1 and 1 (not including them).
 * @param scaleByReducedChi2 Optional. False (default) keeps the covariance; true multiplies it by chi squared over the degrees of freedom.
 * @returns Same table as FIT_LINE_WEIGHTED.
 */
export function fitLineYork(
  x: readonly (readonly number[])[],
  y: readonly (readonly number[])[],
  sx: readonly (readonly number[])[],
  sy: readonly (readonly number[])[],
  rho: readonly (readonly number[])[],
  scaleByReducedChi2?: boolean,
): number[][] {
  const correlation = flat(rho);
  return call(() =>
    table(
      engine().f64.fitLineYork(flat(x), flat(y), flat(sx), flat(sy), {
        ...(correlation.length > 0 ? { rho: correlation } : {}),
        scaleByReducedChi2: scaleByReducedChi2 ?? false,
      }),
    ),
  );
}

/**
 * Fits a polynomial of the given degree through points with y uncertainties.
 * @customfunction FIT_POLYNOMIAL
 * @param x X values of the points, finite numbers.
 * @param y Y values, finite numbers, same count as x.
 * @param sy Standard uncertainty of each y, above 0, in the unit of y.
 * @param degree Highest power of x, a whole number of 0 or more. Needs more points than the degree.
 * @param scaleByReducedChi2 Optional. False (default) keeps the covariance; true multiplies it by chi squared over the degrees of freedom.
 * @returns Table: row 1 holds the coefficients from the lowest power, then the covariance rows, last row is chi squared, degrees of freedom and scale.
 */
export function fitPolynomial(
  x: readonly (readonly number[])[],
  y: readonly (readonly number[])[],
  sy: readonly (readonly number[])[],
  degree: number,
  scaleByReducedChi2?: boolean,
): number[][] {
  return call(() =>
    table(
      engine().f64.fitPolynomial(flat(x), flat(y), flat(sy), degree, {
        scaleByReducedChi2: scaleByReducedChi2 ?? false,
      }),
    ),
  );
}

/**
 * Fits a sum of parameters times known basis functions, with y uncertainties.
 * @customfunction FIT_LINEAR_MODEL
 * @param design Table of basis functions at each point: one row per point, one column per parameter.
 * @param y Y values, one per row of the design.
 * @param sy Standard uncertainty of each y, above 0, in the unit of y.
 * @param scaleByReducedChi2 Optional. False (default) keeps the covariance; true multiplies it by chi squared over the degrees of freedom.
 * @returns Table: row 1 holds the parameters, then the covariance rows, last row is chi squared, degrees of freedom and scale.
 */
export function fitLinearModel(
  design: readonly (readonly number[])[],
  y: readonly (readonly number[])[],
  sy: readonly (readonly number[])[],
  scaleByReducedChi2?: boolean,
): number[][] {
  return call(() =>
    table(
      engine().f64.fitLinearModel(
        design.map((row) => [...row]),
        flat(y),
        flat(sy),
        { scaleByReducedChi2: scaleByReducedChi2 ?? false },
      ),
    ),
  );
}

/**
 * Fits a linear model when the errors of y are linked, by generalised least squares.
 * @customfunction FIT_GLS
 * @param design Table of basis functions at each point: one row per point, one column per parameter.
 * @param y Y values, one per row of the design.
 * @param covY Covariance table of y, n by n, symmetric and positive definite, in the unit of y squared.
 * @param scaleByReducedChi2 Optional. False (default) keeps the covariance; true multiplies it by chi squared over the degrees of freedom.
 * @returns Table: row 1 holds the parameters, then the covariance rows, last row is chi squared, degrees of freedom and scale.
 */
export function fitGls(
  design: readonly (readonly number[])[],
  y: readonly (readonly number[])[],
  covY: readonly (readonly number[])[],
  scaleByReducedChi2?: boolean,
): number[][] {
  return call(() =>
    table(
      engine().f64.fitGls(
        design.map((row) => [...row]),
        flat(y),
        covY.map((row) => [...row]),
        { scaleByReducedChi2: scaleByReducedChi2 ?? false },
      ),
    ),
  );
}

/**
 * Predicts y on a fitted straight line, with its first-order uncertainty.
 * @customfunction LINE_PREDICT
 * @param params The two line parameters, intercept then slope.
 * @param cov The 2 by 2 covariance table of the line parameters.
 * @param x The x value, in the unit of x.
 * @returns One row: the predicted y and its standard deviation, both in the unit of y.
 */
export function linePredict(
  params: readonly (readonly number[])[],
  cov: readonly (readonly number[])[],
  x: number,
): number[][] {
  return call(() => {
    const out = engine().f64.linePredict(
      flat(params),
      cov.map((row) => [...row]),
      x,
    );
    return [[out.value, out.stdDev]];
  });
}

/**
 * Turns fit parameters and their covariance table into correlated uncertain values.
 * @customfunction FIT_PARAMETERS
 * @param params Best-fit values, in their own units.
 * @param cov Square covariance table of the parameters, symmetric and positive semidefinite.
 * @returns One uncertain value per parameter, linked by the covariance table.
 */
export function fitParameters(
  params: readonly (readonly number[])[],
  cov: readonly (readonly number[])[],
): Uncertain[] {
  return call(() =>
    engine().f64.fitParameters(
      flat(params),
      cov.map((row) => [...row]),
    ),
  );
}
