package com.ricemath.uncertain;

/**
 * The result of a line fit by the BCES method.
 *
 * @param params the parameters {@code [a, b]} of {@code y = a + b x}
 * @param cov the 2 by 2 covariance of the parameters, row by row
 * @param meanX the mean of x
 * @param meanY the mean of y
 * @param intrinsicVariance the intrinsic variance in y squared; it can be negative
 */
public record BcesResult(double[] params, double[] cov, double meanX, double meanY, double intrinsicVariance) {}
