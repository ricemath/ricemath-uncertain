package com.ricemath.uncertain;

/** A function that the Monte Carlo method calls once for each sample. */
@FunctionalInterface
public interface McFunction {
    /**
     * Computes one result from one sample of the inputs.
     *
     * @param x one value for each input; the array is a copy that you may keep
     * @return the result for this sample
     */
    double apply(double[] x);
}
