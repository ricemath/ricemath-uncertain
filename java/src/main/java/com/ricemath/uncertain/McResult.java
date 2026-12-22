package com.ricemath.uncertain;

/**
 * The result of a Monte Carlo run.
 *
 * @param mean the mean of the results
 * @param stdDev the standard deviation of the results
 * @param low the lowest result
 * @param high the highest result
 * @param samples the number of samples
 */
public record McResult(double mean, double stdDev, double low, double high, long samples) {}
