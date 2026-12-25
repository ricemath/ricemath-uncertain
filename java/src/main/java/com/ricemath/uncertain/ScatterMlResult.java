package com.ricemath.uncertain;

/**
 * The result of a maximum likelihood line fit with an intrinsic scatter.
 *
 * @param params the parameters {@code [a, b]}
 * @param cov the 2 by 2 covariance of the parameters, row by row
 * @param intrinsicSd the intrinsic scatter in y
 * @param intrinsicVariance the intrinsic variance
 * @param intrinsicVarianceSd the standard deviation of the variance; NaN when there is none
 * @param lnLikelihood the log likelihood at the maximum
 */
public record ScatterMlResult(double[] params, double[] cov, double intrinsicSd, double intrinsicVariance, double intrinsicVarianceSd, double lnLikelihood) {}
