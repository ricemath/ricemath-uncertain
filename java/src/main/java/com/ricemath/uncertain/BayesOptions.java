package com.ricemath.uncertain;

/**
 * The options of the Bayesian line fit; {@link #defaults()} gives the Rust defaults.
 *
 * @param components the number of mixture components
 * @param burnIn the sweeps to drop
 * @param samples the sweeps to keep
 * @param thin keep each thin-th sweep
 * @param seed the seed of the generator
 */
public record BayesOptions(long components, long burnIn, long samples, long thin, long seed) {
    /**
     * Gives the defaults: 3 components, 5000 burn-in sweeps, 20000 samples, thin 1, seed 0.
     *
     * @return the default options
     */
    public static BayesOptions defaults() {
        return new BayesOptions(3, 5000, 20000, 1, 0);
    }
}
