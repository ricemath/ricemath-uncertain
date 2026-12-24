package com.ricemath.uncertain;

/**
 * The result of a fit of data with uncertainties.
 *
 * @param params the fitted parameters, lowest power first for a polynomial
 * @param cov the covariance matrix of the parameters, row by row
 * @param chi2 the weighted sum of squared residuals
 * @param dof the number of data points minus the number of parameters
 * @param scale the factor applied to the covariance; 1 unless scaling was asked for
 */
public record FitResult(double[] params, double[] cov, double chi2, long dof, double scale) {}
