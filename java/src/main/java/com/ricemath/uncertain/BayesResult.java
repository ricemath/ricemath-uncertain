package com.ricemath.uncertain;

/**
 * The result of the Bayesian line fit with upper limits.
 *
 * @param params the posterior means of {@code [a, b]}
 * @param cov the 2 by 2 posterior covariance, row by row
 * @param scatterMean the posterior mean of the intrinsic scatter
 * @param scatterSd the posterior standard deviation of the intrinsic scatter
 * @param samples the number of kept sweeps
 * @param chain the kept draws, three numbers per sweep, or null when not asked for
 */
public record BayesResult(double[] params, double[] cov, double scatterMean, double scatterSd, long samples, double[] chain) {}
