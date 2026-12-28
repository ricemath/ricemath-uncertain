// DO NOT EDIT: written by tools/gen_kotlin.py from the Java package.
package com.ricemath.uncertain.kotlin

import com.ricemath.uncertain.BayesOptions as JBayesOptions
import com.ricemath.uncertain.TextOptions as JTextOptions
import com.ricemath.uncertain.BayesResult as JBayesResult
import com.ricemath.uncertain.BcesResult as JBcesResult
import com.ricemath.uncertain.CombineResult as JCombineResult
import com.ricemath.uncertain.FitResult as JFitResult
import com.ricemath.uncertain.McResult as JMcResult
import com.ricemath.uncertain.RatioInterval as JRatioInterval
import com.ricemath.uncertain.ScatterMlResult as JScatterMlResult
import com.ricemath.uncertain.ScatterResult as JScatterResult

/** The error type of the Java package; read `kind()` to know the cause. */
typealias UncertainException = com.ricemath.uncertain.UncertainException

/** The kinds of error of the library. */
typealias ErrorKind = com.ricemath.uncertain.ErrorKind

/** The kind of a ratio interval. */
typealias RatioKind = com.ricemath.uncertain.RatioKind

/**
 * The options of the Bayesian line fit; [defaults] gives the Rust defaults.
 *
 * @property components the number of mixture components
 * @property burnIn the sweeps to drop
 * @property samples the sweeps to keep
 * @property thin keep each thin-th sweep
 * @property seed the seed of the generator
 */
data class BayesOptions(
    val components: Long = 3,
    val burnIn: Long = 5000,
    val samples: Long = 20000,
    val thin: Long = 1,
    val seed: Long = 0,
) {
    internal fun toJava() = JBayesOptions(components, burnIn, samples, thin, seed)
}

/**
 * The options of the text form of a value with uncertainty.
 *
 * @property digits the significant digits of the uncertainty: 1, 2 or 3
 * @property style 0 plus-minus, 1 plus-minus sign, 2 parenthesis, 3 LaTeX, 4 percent
 * @property exponent 0 auto, 1 never, 2 always, 3 engineering
 * @property alwaysSign true to write a plus sign for values of 0 or more
 */
data class TextOptions(
    val digits: Int = 2,
    val style: Int = 0,
    val exponent: Int = 0,
    val alwaysSign: Boolean = false,
) {
    internal fun toJava() = JTextOptions(digits, style, exponent, alwaysSign)
}

/**
 * The result of the Bayesian line fit with upper limits.
 *
 * @property params the posterior means of `[a, b]`
 * @property cov the 2 by 2 posterior covariance, row by row
 * @property scatterMean the posterior mean of the intrinsic scatter
 * @property scatterSd the posterior standard deviation of the intrinsic scatter
 * @property samples the number of kept sweeps
 * @property chain the kept draws, three numbers per sweep, or null when not asked for
 */
data class BayesResult(
    val params: DoubleArray,
    val cov: DoubleArray,
    val scatterMean: Double,
    val scatterSd: Double,
    val samples: Long,
    val chain: DoubleArray,
)

/**
 * The result of a line fit by the BCES method.
 *
 * @property params the parameters `[a, b]` of `y = a + b x`
 * @property cov the 2 by 2 covariance of the parameters, row by row
 * @property meanX the mean of x
 * @property meanY the mean of y
 * @property intrinsicVariance the intrinsic variance in y squared; it can be negative
 */
data class BcesResult(
    val params: DoubleArray,
    val cov: DoubleArray,
    val meanX: Double,
    val meanY: Double,
    val intrinsicVariance: Double,
)

/**
 * The result of a weighted mean.
 *
 * @property mean the combined value
 * @property uInternal the uncertainty from the input uncertainties alone
 * @property chi2 chi squared of the inputs about the mean
 * @property dof the number of inputs minus one
 * @property birgeRatio the Birge ratio
 * @property uExternal the uncertainty to quote
 */
data class CombineResult(
    val mean: Double,
    val uInternal: Double,
    val chi2: Double,
    val dof: Long,
    val birgeRatio: Double,
    val uExternal: Double,
)

/**
 * The result of a fit of data with uncertainties.
 *
 * @property params the fitted parameters, lowest power first for a polynomial
 * @property cov the covariance matrix of the parameters, row by row
 * @property chi2 the weighted sum of squared residuals
 * @property dof the number of data points minus the number of parameters
 * @property scale the factor applied to the covariance; 1 unless scaling was asked for
 */
data class FitResult(
    val params: DoubleArray,
    val cov: DoubleArray,
    val chi2: Double,
    val dof: Long,
    val scale: Double,
)

/**
 * The result of a Monte Carlo run.
 *
 * @property mean the mean of the results
 * @property stdDev the standard deviation of the results
 * @property low the lowest result
 * @property high the highest result
 * @property samples the number of samples
 */
data class McResult(
    val mean: Double,
    val stdDev: Double,
    val low: Double,
    val high: Double,
    val samples: Long,
)

/**
 * The ratio interval of a quotient. A limit that does not exist is an empty [OptionalDouble].
 *
 * @property kind the kind; for [RatioKind.OUTSIDE] the interval is not a range
 * @property low the low limit, empty when it does not exist
 * @property high the high limit, empty when it does not exist
 */
data class RatioInterval(
    val kind: RatioKind,
    val low: Double?,
    val high: Double?,
)

/**
 * The result of a maximum likelihood line fit with an intrinsic scatter.
 *
 * @property params the parameters `[a, b]`
 * @property cov the 2 by 2 covariance of the parameters, row by row
 * @property intrinsicSd the intrinsic scatter in y
 * @property intrinsicVariance the intrinsic variance
 * @property intrinsicVarianceSd the standard deviation of the variance; NaN when there is none
 * @property lnLikelihood the log likelihood at the maximum
 */
data class ScatterMlResult(
    val params: DoubleArray,
    val cov: DoubleArray,
    val intrinsicSd: Double,
    val intrinsicVariance: Double,
    val intrinsicVarianceSd: Double,
    val lnLikelihood: Double,
)

/**
 * The result of a line fit with an intrinsic scatter found from chi squared.
 *
 * @property params the parameters `[a, b]`
 * @property cov the 2 by 2 covariance of the parameters, row by row
 * @property intrinsicSd the intrinsic scatter in y
 * @property chi2 chi squared at that scatter
 * @property dof the number of data points minus 2
 */
data class ScatterResult(
    val params: DoubleArray,
    val cov: DoubleArray,
    val intrinsicSd: Double,
    val chi2: Double,
    val dof: Long,
)
