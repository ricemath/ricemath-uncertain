package com.ricemath.uncertain;

/**
 * The result of a line fit with an intrinsic scatter found from chi squared.
 *
 * @param params the parameters {@code [a, b]}
 * @param cov the 2 by 2 covariance of the parameters, row by row
 * @param intrinsicSd the intrinsic scatter in y
 * @param chi2 chi squared at that scatter
 * @param dof the number of data points minus 2
 */
public record ScatterResult(double[] params, double[] cov, double intrinsicSd, double chi2, long dof) {}
