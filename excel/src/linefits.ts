import { call, engine } from "./engine.ts";

type Range = readonly (readonly number[])[];
type LineName = "y_on_x" | "x_on_y" | "bisector" | "orthogonal";

function flat(range: Range): number[] {
  return range.flatMap((row) => [...row]);
}

/** Row 1 holds the line parameters, then the covariance rows, and the last row holds `tail`. */
function lineTable(params: number[], cov: number[][], tail: number[]): number[][] {
  const width = Math.max(3, tail.length);
  const pad = (row: readonly number[]): number[] => {
    const out = [...row];
    while (out.length < width) out.push(Number.NaN);
    return out;
  };
  return [pad(params), ...cov.map(pad), pad(tail)];
}

function rhoOption(rho: Range): { rho?: number[] } {
  const correlation = flat(rho);
  return correlation.length > 0 ? { rho: correlation } : {};
}

function lineOf(name: string | undefined): LineName {
  const known: readonly string[] = ["y_on_x", "x_on_y", "bisector", "orthogonal"];
  const text = name === undefined || name === "" ? "y_on_x" : name;
  // An unknown name goes to the module, which answers with a status for the cell.
  return (known.includes(text) ? text : "unknown") as LineName;
}

/**
 * Fits a straight line with errors in x and y by a BCES estimator, when the points scatter more than the errors allow.
 * @customfunction FIT_LINE_BCES
 * @param x X values of the points, finite numbers, at least 3.
 * @param y Y values, finite numbers, same count as x.
 * @param sx Standard uncertainty of each x, zero or more, in the unit of x.
 * @param sy Standard uncertainty of each y, zero or more, in the unit of y.
 * @param rho Correlation of the x and y errors of each point, between -1 and 1 (not including them). Pass an empty range for none.
 * @param line Optional. The estimator: y_on_x (default), x_on_y, bisector or orthogonal.
 * @returns Table: row 1 is intercept and slope, then the covariance rows, last row is the mean of x, the mean of y and the estimate of the scatter variance in y squared. Unused cells are NaN.
 */
export function fitLineBces(
  x: Range,
  y: Range,
  sx: Range,
  sy: Range,
  rho: Range,
  line?: string,
): number[][] {
  return call(() => {
    const r = engine().f64.fitLineBces(flat(x), flat(y), flat(sx), flat(sy), {
      ...rhoOption(rho),
      line: lineOf(line),
    });
    return lineTable(r.params, r.cov, [r.meanX, r.meanY, r.intrinsicVariance]);
  });
}

/**
 * Gives the chi squared of a straight line when the points scatter around it by an intrinsic standard deviation.
 * @customfunction LINE_CHI2
 * @param x X values of the points, finite numbers, at least 2.
 * @param y Y values, finite numbers, same count as x.
 * @param sx Standard uncertainty of each x, zero or more, in the unit of x.
 * @param sy Standard uncertainty of each y, above 0, in the unit of y.
 * @param rho Correlation of the x and y errors of each point, between -1 and 1 (not including them). Pass an empty range for none.
 * @param params The two line parameters, intercept then slope.
 * @param eps The intrinsic scatter in y, zero or more, in the unit of y.
 * @returns Chi squared, a number without a unit.
 */
export function lineChi2(
  x: Range,
  y: Range,
  sx: Range,
  sy: Range,
  rho: Range,
  params: Range,
  eps: number,
): number {
  return call(() =>
    engine().f64.lineChi2(flat(x), flat(y), flat(sx), flat(sy), flat(params), eps, rhoOption(rho)),
  );
}

/**
 * Gives the natural logarithm of the likelihood of a straight line when the points scatter around it by an intrinsic standard deviation.
 * @customfunction LINE_LN_LIKELIHOOD
 * @param x X values of the points, finite numbers, at least 2.
 * @param y Y values, finite numbers, same count as x.
 * @param sx Standard uncertainty of each x, zero or more, in the unit of x.
 * @param sy Standard uncertainty of each y, above 0, in the unit of y.
 * @param rho Correlation of the x and y errors of each point, between -1 and 1 (not including them). Pass an empty range for none.
 * @param params The two line parameters, intercept then slope.
 * @param eps The intrinsic scatter in y, zero or more, in the unit of y.
 * @returns The natural logarithm of the likelihood, a number without a unit.
 */
export function lineLnLikelihood(
  x: Range,
  y: Range,
  sx: Range,
  sy: Range,
  rho: Range,
  params: Range,
  eps: number,
): number {
  return call(() =>
    engine().f64.lineLnLikelihood(
      flat(x),
      flat(y),
      flat(sx),
      flat(sy),
      flat(params),
      eps,
      rhoOption(rho),
    ),
  );
}

/**
 * Fits a straight line and finds the intrinsic scatter in y for which chi squared per degree of freedom is 1.
 * @customfunction FIT_LINE_SCATTER
 * @param x X values of the points, finite numbers, at least 3.
 * @param y Y values, finite numbers, same count as x.
 * @param sx Standard uncertainty of each x, zero or more, in the unit of x.
 * @param sy Standard uncertainty of each y, above 0, in the unit of y.
 * @param rho Correlation of the x and y errors of each point, between -1 and 1 (not including them). Pass an empty range for none.
 * @param targetChi2 Optional. The chi squared to reach, above 0. The default is the number of points minus 2.
 * @returns Table: row 1 is intercept and slope, then the covariance rows, last row is the scatter in the unit of y, chi squared and the degrees of freedom. Unused cells are NaN.
 */
export function fitLineScatter(
  x: Range,
  y: Range,
  sx: Range,
  sy: Range,
  rho: Range,
  targetChi2?: number,
): number[][] {
  return call(() => {
    const r = engine().f64.fitLineScatter(flat(x), flat(y), flat(sx), flat(sy), {
      ...rhoOption(rho),
      ...(targetChi2 === undefined ? {} : { targetChi2 }),
    });
    return lineTable(r.params, r.cov, [r.intrinsicSd, r.chi2, r.dof]);
  });
}

/**
 * Fits a straight line and the intrinsic scatter in y together by maximum likelihood.
 * @customfunction FIT_LINE_SCATTER_ML
 * @param x X values of the points, finite numbers, at least 4.
 * @param y Y values, finite numbers, same count as x.
 * @param sx Standard uncertainty of each x, zero or more, in the unit of x.
 * @param sy Standard uncertainty of each y, above 0, in the unit of y.
 * @param rho Correlation of the x and y errors of each point, between -1 and 1 (not including them). Pass an empty range for none.
 * @returns Table: row 1 is intercept and slope, then the covariance rows, last row is the scatter, the scatter variance, the standard deviation of that variance (NaN when the scatter is 0) and the log-likelihood.
 */
export function fitLineScatterMl(x: Range, y: Range, sx: Range, sy: Range, rho: Range): number[][] {
  return call(() => {
    const r = engine().f64.fitLineScatterMl(flat(x), flat(y), flat(sx), flat(sy), rhoOption(rho));
    return lineTable(r.params, r.cov, [
      r.intrinsicSd,
      r.intrinsicVariance,
      r.intrinsicVarianceSd ?? Number.NaN,
      r.lnLikelihood,
    ]);
  });
}

/**
 * Fits a straight line by sampling the posterior, with errors in x and y, intrinsic scatter and upper limits in y.
 * @customfunction FIT_LINE_BAYES
 * @param x X values of the points, finite numbers, at least 5 of them without an upper limit.
 * @param y Y values, finite numbers, same count as x. For an upper limit this is the limit.
 * @param sx Standard uncertainty of each x, zero or more, in the unit of x.
 * @param sy Standard uncertainty of each y, zero or more, in the unit of y. Above 0 for an upper limit.
 * @param rho Correlation of the x and y errors of each point, between -1 and 1 (not including them). Pass an empty range for none.
 * @param upperLimit One value per point: 1 or TRUE marks y as an upper limit. Pass an empty range for none.
 * @param samples Optional. The number of samples to keep, 2 or more. The default is 20000.
 * @param seed Optional. A whole number that starts the generator. The default is 0.
 * @returns Table: row 1 is the mean intercept and slope, then the covariance rows, last row is the mean and the standard deviation of the scatter and the number of samples. Unused cells are NaN.
 */
export function fitLineBayes(
  x: Range,
  y: Range,
  sx: Range,
  sy: Range,
  rho: Range,
  upperLimit: Range,
  samples?: number,
  seed?: number,
): number[][] {
  return call(() => {
    const flags = flat(upperLimit).map((value) => !["0", "false"].includes(String(value)));
    const r = engine().f64.fitLineBayes(flat(x), flat(y), flat(sx), flat(sy), {
      ...rhoOption(rho),
      ...(flags.length > 0 ? { upperLimit: flags } : {}),
      ...(samples === undefined ? {} : { samples }),
      ...(seed === undefined ? {} : { seed }),
    });
    return lineTable(r.params, r.cov, [r.scatterMean, r.scatterSd, r.samples]);
  });
}
