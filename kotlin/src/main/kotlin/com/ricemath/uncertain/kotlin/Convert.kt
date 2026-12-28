// DO NOT EDIT: written by tools/gen_kotlin.py from the Java package.
package com.ricemath.uncertain.kotlin

import com.ricemath.uncertain.BayesResult as JBayesResult
import com.ricemath.uncertain.BcesResult as JBcesResult
import com.ricemath.uncertain.CombineResult as JCombineResult
import com.ricemath.uncertain.FitResult as JFitResult
import com.ricemath.uncertain.McResult as JMcResult
import com.ricemath.uncertain.RatioInterval as JRatioInterval
import com.ricemath.uncertain.ScatterMlResult as JScatterMlResult
import com.ricemath.uncertain.ScatterResult as JScatterResult

internal fun JBayesResult.toKotlin(): BayesResult =
    BayesResult(params(), cov(), scatterMean(), scatterSd(), samples(), chain())

internal fun JBcesResult.toKotlin(): BcesResult =
    BcesResult(params(), cov(), meanX(), meanY(), intrinsicVariance())

internal fun JCombineResult.toKotlin(): CombineResult =
    CombineResult(mean(), uInternal(), chi2(), dof(), birgeRatio(), uExternal())

internal fun JFitResult.toKotlin(): FitResult =
    FitResult(params(), cov(), chi2(), dof(), scale())

internal fun JMcResult.toKotlin(): McResult =
    McResult(mean(), stdDev(), low(), high(), samples())

internal fun JRatioInterval.toKotlin(): RatioInterval =
    RatioInterval(kind(), if (low().isPresent) low().asDouble else null, if (high().isPresent) high().asDouble else null)

internal fun JScatterMlResult.toKotlin(): ScatterMlResult =
    ScatterMlResult(params(), cov(), intrinsicSd(), intrinsicVariance(), intrinsicVarianceSd(), lnLikelihood())

internal fun JScatterResult.toKotlin(): ScatterResult =
    ScatterResult(params(), cov(), intrinsicSd(), chi2(), dof())
