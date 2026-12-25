package com.ricemath.uncertain;

/**
 * The result of a weighted mean.
 *
 * @param mean the combined value
 * @param uInternal the uncertainty from the input uncertainties alone
 * @param chi2 chi squared of the inputs about the mean
 * @param dof the number of inputs minus one
 * @param birgeRatio the Birge ratio
 * @param uExternal the uncertainty to quote
 */
public record CombineResult(double mean, double uInternal, double chi2, long dof, double birgeRatio, double uExternal) {}
