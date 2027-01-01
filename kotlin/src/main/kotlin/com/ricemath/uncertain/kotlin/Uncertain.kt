// DO NOT EDIT: written by tools/gen_kotlin.py from the Java package.
package com.ricemath.uncertain.kotlin

import com.ricemath.uncertain.CombineResult as JCombineResult
import com.ricemath.uncertain.McFunction as JMcFunction
import com.ricemath.uncertain.Uncertain as JUncertain

/**
 * A measured value: a best guess and an uncertainty, with its correlations.
 *
 * Close it when you are done. Use it in a `use` block.
 */
class Uncertain internal constructor(internal val java: JUncertain) : AutoCloseable {
    /** Frees the memory of the C library for this value. You can call it twice. */
    override fun close() = java.close()

    /** Writes the value with the default options, for example `1.234+/-0.056`. */
    override fun toString(): String = java.toString()

    /** Writes the value with the options [options]. */
    fun toString(options: TextOptions): String = java.toString(options.toJava())

    /**
     * Returns the nominal value.
     *
     * @return the best guess
     */
    fun nominal(): Double =
        java.nominal()

    /**
     * Returns the standard deviation.
     *
     * @return the uncertainty, in the unit of the value
     */
    fun stdDev(): Double =
        java.stdDev()

    /**
     * Returns the variance.
     *
     * @return the square of the uncertainty
     */
    fun variance(): Double =
        java.variance()

    /**
     * Returns the derivative of this value with respect to one input.
     *
     * @param input a value made by {@link #newInput(double, double)}
     * @return the derivative
     * @throws UncertainException with kind [ErrorKind.NOT_AN_INPUT] when `input` is
     *     not exactly one independent input
     */
    fun derivative(input: Uncertain): Double =
        java.derivative(input.java)

    /**
     * Raises this value to a real power.
     *
     * @param exponent the exponent
     * @return a new value
     */
    fun powf(exponent: Double): Uncertain =
        Uncertain(java.powf(exponent))

    /**
     * Raises this value to an integer power.
     *
     * @param exponent the exponent
     * @return a new value
     */
    fun powi(exponent: Int): Uncertain =
        Uncertain(java.powi(exponent))

    /**
     * Computes the logarithm in a base.
     *
     * @param base the base
     * @return a new value
     */
    fun log(base: Double): Uncertain =
        Uncertain(java.log(base))

    /**
     * Negates the value.
     *
     * @return a new value
     */
    fun neg(): Uncertain =
        Uncertain(java.neg())

    /**
     * Natural exponential.
     *
     * @return a new value
     */
    fun exp(): Uncertain =
        Uncertain(java.exp())

    /**
     * Base-two exponential.
     *
     * @return a new value
     */
    fun exp2(): Uncertain =
        Uncertain(java.exp2())

    /**
     * exp(x) minus one.
     *
     * @return a new value
     */
    fun expM1(): Uncertain =
        Uncertain(java.expM1())

    /**
     * Natural logarithm.
     *
     * @return a new value
     */
    fun ln(): Uncertain =
        Uncertain(java.ln())

    /**
     * Natural logarithm of one plus x.
     *
     * @return a new value
     */
    fun ln1p(): Uncertain =
        Uncertain(java.ln1p())

    /**
     * Base-ten logarithm.
     *
     * @return a new value
     */
    fun log10(): Uncertain =
        Uncertain(java.log10())

    /**
     * Base-two logarithm.
     *
     * @return a new value
     */
    fun log2(): Uncertain =
        Uncertain(java.log2())

    /**
     * Square root.
     *
     * @return a new value
     */
    fun sqrt(): Uncertain =
        Uncertain(java.sqrt())

    /**
     * Cube root.
     *
     * @return a new value
     */
    fun cbrt(): Uncertain =
        Uncertain(java.cbrt())

    /**
     * Sine.
     *
     * @return a new value
     */
    fun sin(): Uncertain =
        Uncertain(java.sin())

    /**
     * Cosine.
     *
     * @return a new value
     */
    fun cos(): Uncertain =
        Uncertain(java.cos())

    /**
     * Tangent.
     *
     * @return a new value
     */
    fun tan(): Uncertain =
        Uncertain(java.tan())

    /**
     * Inverse sine.
     *
     * @return a new value
     */
    fun asin(): Uncertain =
        Uncertain(java.asin())

    /**
     * Inverse cosine.
     *
     * @return a new value
     */
    fun acos(): Uncertain =
        Uncertain(java.acos())

    /**
     * Inverse tangent.
     *
     * @return a new value
     */
    fun atan(): Uncertain =
        Uncertain(java.atan())

    /**
     * Hyperbolic sine.
     *
     * @return a new value
     */
    fun sinh(): Uncertain =
        Uncertain(java.sinh())

    /**
     * Hyperbolic cosine.
     *
     * @return a new value
     */
    fun cosh(): Uncertain =
        Uncertain(java.cosh())

    /**
     * Hyperbolic tangent.
     *
     * @return a new value
     */
    fun tanh(): Uncertain =
        Uncertain(java.tanh())

    /**
     * Inverse hyperbolic sine.
     *
     * @return a new value
     */
    fun asinh(): Uncertain =
        Uncertain(java.asinh())

    /**
     * Inverse hyperbolic cosine.
     *
     * @return a new value
     */
    fun acosh(): Uncertain =
        Uncertain(java.acosh())

    /**
     * Inverse hyperbolic tangent.
     *
     * @return a new value
     */
    fun atanh(): Uncertain =
        Uncertain(java.atanh())

    /**
     * Absolute value.
     *
     * @return a new value
     */
    fun abs(): Uncertain =
        Uncertain(java.abs())

    /**
     * Error function.
     *
     * @return a new value
     */
    fun erf(): Uncertain =
        Uncertain(java.erf())

    /**
     * Complementary error function.
     *
     * @return a new value
     */
    fun erfc(): Uncertain =
        Uncertain(java.erfc())

    /**
     * Gamma function.
     *
     * @return a new value
     */
    fun gamma(): Uncertain =
        Uncertain(java.gamma())

    /**
     * Copies the value and keeps its correlations.
     *
     * @return a new value
     */
    fun copy(): Uncertain =
        Uncertain(java.copy())

    /**
     * Adds two values.
     *
     * @param b the other value
     * @return a new value
     */
    fun add(b: Uncertain): Uncertain =
        Uncertain(java.add(b.java))

    /**
     * Subtracts b from this value.
     *
     * @param b the other value
     * @return a new value
     */
    fun sub(b: Uncertain): Uncertain =
        Uncertain(java.sub(b.java))

    /**
     * Multiplies two values.
     *
     * @param b the other value
     * @return a new value
     */
    fun mul(b: Uncertain): Uncertain =
        Uncertain(java.mul(b.java))

    /**
     * Divides this value by b.
     *
     * @param b the other value
     * @return a new value
     */
    fun div(b: Uncertain): Uncertain =
        Uncertain(java.div(b.java))

    /**
     * Raises this value to an uncertain power.
     *
     * @param b the other value
     * @return a new value
     */
    fun pow(b: Uncertain): Uncertain =
        Uncertain(java.pow(b.java))

    /**
     * Computes atan2(this, b).
     *
     * @param b the other value
     * @return a new value
     */
    fun atan2(b: Uncertain): Uncertain =
        Uncertain(java.atan2(b.java))

    /**
     * Computes the hypotenuse of this value and b.
     *
     * @param b the other value
     * @return a new value
     */
    fun hypot(b: Uncertain): Uncertain =
        Uncertain(java.hypot(b.java))

    /**
     * Computes the covariance with b.
     *
     * @param b the other value
     * @return the number
     */
    fun covariance(b: Uncertain): Double =
        java.covariance(b.java)

    /**
     * Computes the correlation with b; NaN when a deviation is zero.
     *
     * @param b the other value
     * @return the number
     */
    fun correlation(b: Uncertain): Double =
        java.correlation(b.java)

    companion object {
        /** The version text of the C library. */
        fun version(): String =
            JUncertain.version()

        /**
         * Makes an independent input.
         *
         * @param nominal the best guess, in any unit
         * @param stdDev the uncertainty, in the unit of `nominal`; zero or more
         * @return a new value
         * @throws UncertainException with kind [ErrorKind.INVALID_STD_DEV] when `stdDev`
         *     is negative or NaN
         */
        fun newInput(nominal: Double, stdDev: Double): Uncertain =
            Uncertain(JUncertain.newInput(nominal, stdDev))

        /**
         * Makes a value with uncertainty zero.
         *
         * @param value the number
         * @return a new value
         */
        fun exact(value: Double): Uncertain =
            Uncertain(JUncertain.exact(value))

        /**
         * Makes an exact whole number, refusing values that a double cannot hold exactly.
         * Long.MIN_VALUE is exact; Long.MAX_VALUE and 2^53 + 1 are refused.
         * @param value the whole number
         * @return a value with zero uncertainty
         * @throws UncertainException with INEXACT_INTEGER when rounding would be needed
         */
        fun exactI64(value: Long): Uncertain =
            Uncertain(JUncertain.exactI64(value))

        /**
         * Makes an exact whole number with no caller conversion.
         * @param value the whole number
         * @return a value with zero uncertainty
         * @throws UncertainException when the whole number is not exact in a double
         */
        fun exact(value: Long): Uncertain =
            Uncertain(JUncertain.exact(value))

        /**
         * Writes a value and its uncertainty as text, for example `1.234+/-0.056`.
         *
         * @param value the value
         * @param uncertainty the standard deviation; zero or above
         * @param options the options; null for the default
         * @return the text
         * @throws UncertainException when the uncertainty is negative
         */
        fun format(value: Double, uncertainty: Double, options: TextOptions = TextOptions()): String =
            JUncertain.format(value, uncertainty, options.toJava())

        /**
         * Writes a float value and its uncertainty as text.
         *
         * @param value the value
         * @param uncertainty the standard deviation; zero or above
         * @param options the options; null for the default
         * @return the text
         * @throws UncertainException when the uncertainty is negative
         */
        fun formatF32(value: Float, uncertainty: Float, options: TextOptions = TextOptions()): String =
            JUncertain.formatF32(value, uncertainty, options.toJava())

        /**
         * Reads text such as `1.234(56)` or `1.234 +/- 0.056`.
         *
         * @param text the text
         * @param impliedLastDigit true to give a plain number the uncertainty 1 at its last digit
         * @return the value and the uncertainty, in this order
         * @throws UncertainException when the text is not valid; [UncertainException.position] is the byte position
         */
        fun parse(text: String, impliedLastDigit: Boolean = false): DoubleArray =
            JUncertain.parse(text, impliedLastDigit)

        /**
         * Combines measurements by inverse-variance weights; the quoted uncertainty is `uInternal` times the Birge ratio.
         *
         * @param values the measured values
         * @param u the standard deviations; each above zero
         * @return the mean and its statistics
         * @throws UncertainException when an input is invalid
         */
        fun weightedMean(values: DoubleArray, u: DoubleArray): CombineResult =
            JUncertain.weightedMean(values, u).toKotlin()

        /**
         * As [weightedMean], but the quoted uncertainty is `uInternal` times the larger of 1 and the Birge ratio.
         *
         * @param values the measured values
         * @param u the standard deviations; each above zero
         * @return the mean and its statistics
         * @throws UncertainException when an input is invalid
         */
        fun weightedMeanScaled(values: DoubleArray, u: DoubleArray): CombineResult =
            JUncertain.weightedMeanScaled(values, u).toKotlin()

        /**
         * Gives the work length, in doubles, of the correlated weighted mean.
         *
         * @param n the number of values
         * @return `n*n + 2*n`
         */
        fun combineWorkLen(n: Int): Long =
            JUncertain.combineWorkLen(n)

        /**
         * Combines measurements that have a covariance table.
         *
         * @param values the measured values
         * @param cov the row-major covariance table, n by n
         * @return the mean and its statistics
         * @throws UncertainException when an input is invalid or the table is not positive definite
         */
        fun weightedMeanCorrelated(values: DoubleArray, cov: DoubleArray): CombineResult =
            JUncertain.weightedMeanCorrelated(values, cov).toKotlin()

        /**
         * Gives the weights of the inverse-variance mean; they sum to 1.
         *
         * @param u the standard deviations; each above zero
         * @return one weight for each input
         * @throws UncertainException when an input is invalid
         */
        fun weightsOfMean(u: DoubleArray): DoubleArray =
            JUncertain.weightsOfMean(u)

        /**
         * Tests whether two values agree within k standard deviations of their difference.
         *
         * @param a the first value
         * @param uA its standard deviation
         * @param b the second value
         * @param uB its standard deviation
         * @param correlation their correlation, from -1 to 1
         * @param k the number of standard deviations
         * @return true when the difference is within `k` standard deviations
         * @throws UncertainException when an input is invalid
         */
        fun agreesWithin(a: Double, uA: Double, b: Double, uB: Double, correlation: Double, k: Double): Boolean =
            JUncertain.agreesWithin(a, uA, b, uB, correlation, k)

        /**
         * Gives the ratio interval of a / b at the factor k. Divide two exact numbers for an exact fraction.
         *
         * @param a the numerator
         * @param uA its standard deviation
         * @param b the denominator
         * @param uB its standard deviation
         * @param correlation their correlation, from -1 to 1
         * @param k the factor
         * @return the kind and the limits; a limit that does not exist is empty
         * @throws UncertainException when an input is invalid
         */
        fun ratioInterval(a: Double, uA: Double, b: Double, uB: Double, correlation: Double, k: Double): RatioInterval =
            JUncertain.ratioInterval(a, uA, b, uB, correlation, k).toKotlin()

        /**
         * Gives the ratio interval of a / b for two values of this library; shared inputs set the correlation.
         *
         * @param a the numerator
         * @param b the denominator
         * @param k the factor
         * @return the kind and the limits; a limit that does not exist is empty
         * @throws UncertainException when an input is invalid
         */
        fun ratioIntervalOf(a: Uncertain, b: Uncertain, k: Double): RatioInterval =
            JUncertain.ratioIntervalOf(a.java, b.java, k).toKotlin()

        /**
         * Combines values of this library by inverse-variance weights, as a new value.
         *
         * @param values the values to combine
         * @return the mean as a value that goes on in a propagation, and the statistics
         * @throws UncertainException when an input is invalid
         */
        fun weightedMeanOf(vararg values: Uncertain): Pair<Uncertain, CombineResult> =
            JUncertain.weightedMeanOf(*values.map { it.java }.toTypedArray()).let { Pair(Uncertain(it[0] as JUncertain), (it[1] as JCombineResult).toKotlin()) }

        /**
         * Makes correlated values from nominals and a covariance matrix.
         *
         * @param nominals the best guesses
         * @param covariance a square matrix with one row for each nominal
         * @return one value for each nominal
         * @throws UncertainException when the matrix has the wrong shape or is not a covariance matrix
         */
        fun correlatedValues(nominals: DoubleArray, covariance: Array<DoubleArray>): Array<Uncertain> =
            JUncertain.correlatedValues(nominals, covariance).map { Uncertain(it) }.toTypedArray()

        /**
         * Gives the work length, in doubles, that the polynomial and linear-model fits need.
         *
         * @param p the number of parameters
         * @return `p * p`
         */
        fun fitWorkLenNormal(p: Int): Long =
            JUncertain.fitWorkLenNormal(p)

        /**
         * Gives the work length, in doubles, that the generalised least squares fit needs.
         *
         * @param n the number of data points
         * @param p the number of parameters
         * @return `n*n + n*p + n + p*p`
         */
        fun fitWorkLenGls(n: Int, p: Int): Long =
            JUncertain.fitWorkLenGls(n, p)

        /**
         * Fits the line `y = a + b x` to points that have an uncertainty in y only.
         *
         * @param x the x values
         * @param y the y values
         * @param sy the standard deviations of y; each above zero
         * @param scale true to multiply the covariance by chi2 / dof; false for the plain call
         * @return the parameters `[a, b]`, their covariance, and the statistics
         * @throws UncertainException when an input is invalid, for example a zero deviation
         */
        fun fitLineWeighted(x: DoubleArray, y: DoubleArray, sy: DoubleArray, scale: Boolean = false): FitResult =
            JUncertain.fitLineWeighted(x, y, sy, scale).toKotlin()

        /**
         * Fits the line `y = a + b x` to points that have uncertainty in both coordinates.
         *
         * @param x the x values
         * @param y the y values
         * @param sx the standard deviations of x; zero or above
         * @param sy the standard deviations of y; above zero
         * @param rho the correlation of the errors of each point, or null for none
         * @param scale true to multiply the covariance by chi2 / dof; false for the plain call
         * @return the parameters `[a, b]`, their covariance, and the statistics
         * @throws UncertainException when an input is invalid or the iteration does not converge
         */
        fun fitLineYork(x: DoubleArray, y: DoubleArray, sx: DoubleArray, sy: DoubleArray, rho: DoubleArray? = null, scale: Boolean = false): FitResult =
            JUncertain.fitLineYork(x, y, sx, sy, rho, scale).toKotlin()

        /**
         * Fits a line by the BCES method (Akritas and Bershady 1996) with errors in both variables.
         *
         * @param x the x values
         * @param y the y values
         * @param sx the standard deviations of x; zero or above
         * @param sy the standard deviations of y; zero or above
         * @param rho the correlation of the errors of each point, or null for none
         * @param line which line: 0 y on x, 1 x on y, 2 bisector, 3 orthogonal
         * @return the parameters, their covariance, the means and the intrinsic variance
         * @throws UncertainException when an input is invalid
         */
        fun fitLineBces(x: DoubleArray, y: DoubleArray, sx: DoubleArray, sy: DoubleArray, rho: DoubleArray? = null, line: Int = 0): BcesResult =
            JUncertain.fitLineBces(x, y, sx, sy, rho, line).toKotlin()

        /**
         * Gives chi squared of the line `y = a + b x` with an intrinsic scatter added to the errors of y.
         *
         * @param x the x values
         * @param y the y values
         * @param sx the standard deviations of x
         * @param sy the standard deviations of y
         * @param rho the correlation of the errors of each point, or null for none
         * @param params the parameters `[a, b]`
         * @param intrinsicSd the intrinsic scatter in y; zero or above
         * @return chi squared
         * @throws UncertainException when an input is invalid
         */
        fun lineChi2(x: DoubleArray, y: DoubleArray, sx: DoubleArray, sy: DoubleArray, rho: DoubleArray? = null, params: DoubleArray, intrinsicSd: Double): Double =
            JUncertain.lineChi2(x, y, sx, sy, rho, params, intrinsicSd)

        /**
         * Gives the log likelihood of the line `y = a + b x` with an intrinsic scatter.
         *
         * @param x the x values
         * @param y the y values
         * @param sx the standard deviations of x
         * @param sy the standard deviations of y
         * @param rho the correlation of the errors of each point, or null for none
         * @param params the parameters `[a, b]`
         * @param intrinsicSd the intrinsic scatter in y; zero or above
         * @return the log likelihood
         * @throws UncertainException when an input is invalid
         */
        fun lineLnLikelihood(x: DoubleArray, y: DoubleArray, sx: DoubleArray, sy: DoubleArray, rho: DoubleArray? = null, params: DoubleArray, intrinsicSd: Double): Double =
            JUncertain.lineLnLikelihood(x, y, sx, sy, rho, params, intrinsicSd)

        /**
         * Fits a line and finds the intrinsic scatter that makes chi squared per degree of freedom 1.
         *
         * @param x the x values
         * @param y the y values
         * @param sx the standard deviations of x
         * @param sy the standard deviations of y
         * @param rho the correlation of the errors of each point, or null for none
         * @return the parameters, their covariance, the scatter, chi squared and the degrees of freedom
         * @throws UncertainException when an input is invalid
         */
        fun fitLineScatter(x: DoubleArray, y: DoubleArray, sx: DoubleArray, sy: DoubleArray, rho: DoubleArray? = null): ScatterResult =
            JUncertain.fitLineScatter(x, y, sx, sy, rho).toKotlin()

        /**
         * Fits a line and finds the intrinsic scatter that gives a chosen chi squared.
         *
         * @param x the x values
         * @param y the y values
         * @param sx the standard deviations of x
         * @param sy the standard deviations of y
         * @param rho the correlation of the errors of each point, or null for none
         * @param targetChi2 the chi squared to reach
         * @return the parameters, their covariance, the scatter, chi squared and the degrees of freedom
         * @throws UncertainException when an input is invalid
         */
        fun lineScatterAtChi2(x: DoubleArray, y: DoubleArray, sx: DoubleArray, sy: DoubleArray, rho: DoubleArray? = null, targetChi2: Double): ScatterResult =
            JUncertain.lineScatterAtChi2(x, y, sx, sy, rho, targetChi2).toKotlin()

        /**
         * Fits a line with an intrinsic scatter by maximum likelihood.
         *
         * @param x the x values
         * @param y the y values
         * @param sx the standard deviations of x
         * @param sy the standard deviations of y
         * @param rho the correlation of the errors of each point, or null for none
         * @return the parameters, their covariance, the scatter and the log likelihood
         * @throws UncertainException when an input is invalid
         */
        fun fitLineScatterMl(x: DoubleArray, y: DoubleArray, sx: DoubleArray, sy: DoubleArray, rho: DoubleArray? = null): ScatterMlResult =
            JUncertain.fitLineScatterMl(x, y, sx, sy, rho).toKotlin()

        /**
         * Gives the work length, in doubles, that the Bayesian line fit needs.
         *
         * @param n the number of points
         * @param components the number of mixture components
         * @return `4 n + 7 components`
         * @throws UncertainException when the C library reports an error
         */
        fun lineBayesWorkLen(n: Long, components: Long): Long =
            JUncertain.lineBayesWorkLen(n, components)

        /**
         * Fits a line by a Bayesian sampler (Kelly 2007) with errors in both variables and upper limits in y.
         *
         * @param x the x values
         * @param y the y values
         * @param sx the standard deviations of x
         * @param sy the standard deviations of y; above zero for an upper limit
         * @param rho the correlation of the errors of each point, or null for none
         * @param upperLimit true for a point whose y is an upper limit, or null for none
         * @param options the options; null for the defaults
         * @param keepChain true to return the kept draws
         * @return the posterior means and covariance of `[a, b]` and the scatter
         * @throws UncertainException when an input is invalid
         */
        fun fitLineBayes(x: DoubleArray, y: DoubleArray, sx: DoubleArray, sy: DoubleArray, rho: DoubleArray? = null, upperLimit: BooleanArray? = null, options: BayesOptions? = null, keepChain: Boolean = false): BayesResult =
            JUncertain.fitLineBayes(x, y, sx, sy, rho, upperLimit, options?.toJava(), keepChain).toKotlin()

        /**
         * Fits a polynomial to points that have an uncertainty in y.
         *
         * @param x the x values
         * @param y the y values
         * @param sy the standard deviations of y; each above zero
         * @param degree the degree; the result has `degree + 1` parameters, lowest power first
         * @param scale true to multiply the covariance by chi2 / dof; false for the plain call
         * @return the parameters, their covariance, and the statistics
         * @throws UncertainException when an input is invalid
         */
        fun fitPolynomial(x: DoubleArray, y: DoubleArray, sy: DoubleArray, degree: Int, scale: Boolean = false): FitResult =
            JUncertain.fitPolynomial(x, y, sy, degree, scale).toKotlin()

        /**
         * Fits a model that is linear in its parameters.
         *
         * @param design the design matrix, row by row, `n` by `p`
         * @param p the number of parameters
         * @param y the y values
         * @param sy the standard deviations of y; each above zero
         * @param scale true to multiply the covariance by chi2 / dof; false for the plain call
         * @return the parameters, their covariance, and the statistics
         * @throws UncertainException when an input is invalid
         */
        fun fitLinearModel(design: DoubleArray, p: Int, y: DoubleArray, sy: DoubleArray, scale: Boolean = false): FitResult =
            JUncertain.fitLinearModel(design, p, y, sy, scale).toKotlin()

        /**
         * Fits a linear model when the errors of the data points are correlated.
         *
         * @param design the design matrix, row by row, `n` by `p`
         * @param p the number of parameters
         * @param y the y values
         * @param covY the covariance matrix of y, row by row, `n` by `n`
         * @param scale true to multiply the covariance by chi2 / dof; false for the plain call
         * @return the parameters, their covariance, and the statistics
         * @throws UncertainException when an input is invalid or `covY` is not positive definite
         */
        fun fitGls(design: DoubleArray, p: Int, y: DoubleArray, covY: DoubleArray, scale: Boolean = false): FitResult =
            JUncertain.fitGls(design, p, y, covY, scale).toKotlin()

        /**
         * Predicts the value of a fitted line and its standard deviation at a new x.
         *
         * @param params the parameters `[a, b]` of a line fit
         * @param cov the 2 by 2 covariance of the parameters, row by row
         * @param x the new x
         * @return `[value, standard deviation]`
         * @throws UncertainException when an array has the wrong length
         */
        fun linePredict(params: DoubleArray, cov: DoubleArray, x: Double): DoubleArray =
            JUncertain.linePredict(params, cov, x)

        /**
         * Turns fitted parameters and their covariance into correlated values.
         *
         * @param params the fitted parameters
         * @param cov the covariance matrix, row by row, `p` by `p`
         * @return one value for each parameter; later arithmetic keeps the correlation
         * @throws UncertainException when the matrix has the wrong shape or is not a covariance matrix
         */
        fun fitParameters(params: DoubleArray, cov: DoubleArray): Array<Uncertain> =
            JUncertain.fitParameters(params, cov).map { Uncertain(it) }.toTypedArray()

        /**
         * Returns the covariance matrix of some values.
         *
         * @param values the values
         * @return a square matrix with one row for each value
         */
        fun covarianceMatrix(vararg values: Uncertain): Array<DoubleArray> =
            JUncertain.covarianceMatrix(*values.map { it.java }.toTypedArray())

        /**
         * Runs the Monte Carlo method on a function of some inputs.
         *
         * The library calls `f` on the calling thread, one sample after the other. When
         * `f` throws, no further call to `f` is made, and the exception is thrown again
         * after the library call returns.
         *
         * @param inputs the independent inputs or correlated values
         * @param f the function of one sample
         * @param samples the number of samples
         * @param seed the seed of the random numbers
         * @return the mean, the deviation and the range of the results
         */
        fun monteCarlo(inputs: Array<Uncertain>, f: (DoubleArray) -> Double, samples: Long, seed: Long = 0): McResult =
            JUncertain.monteCarlo(inputs.map { it.java }.toTypedArray(), JMcFunction { f(it) }, samples, seed).toKotlin()
    }
}
