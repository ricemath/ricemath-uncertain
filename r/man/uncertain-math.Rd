\name{uncertain-math}
\alias{uncertain-math}
\alias{Ops.uncertain}
\alias{Math.uncertain}
\alias{uncertain_pow}
\alias{uncertain_powi}
\alias{uncertain_powf}
\alias{uncertain_log}
\alias{atan2_uncertain}
\alias{hypot_uncertain}
\alias{cbrt}
\alias{exp2}
\alias{erf}
\alias{erfc}
\title{Arithmetic and math functions of uncertain numbers}
\description{
The operators \code{+ - * / ^} and the functions \code{abs}, \code{sqrt}, \code{exp},
\code{expm1}, \code{log}, \code{log1p}, \code{log10}, \code{log2}, \code{sin}, \code{cos},
\code{tan}, \code{asin}, \code{acos}, \code{atan}, \code{sinh}, \code{cosh}, \code{tanh},
\code{asinh}, \code{acosh}, \code{atanh} and \code{gamma} work on uncertain numbers. A plain
number in a formula counts as a value without uncertainty.
}
\usage{
uncertain_pow(a, b)
uncertain_powi(x, exponent)
uncertain_powf(x, exponent)
uncertain_log(x, base)
atan2_uncertain(a, b)
hypot_uncertain(a, b)
cbrt(x)
exp2(x)
erf(x)
erfc(x)
}
\arguments{
  \item{a, b, x}{Uncertain numbers, or single numbers.}
  \item{exponent}{One plain number. For \code{uncertain_powi} it must be a whole number.}
  \item{base}{One plain number, the base of the logarithm.}
}
\value{
An uncertain number. A call that the C library rejects stops with an error of class
\code{uncertain_error}.
}
\examples{
x <- uncertain_new(2, 0.1)
nominal(sqrt(x * x + 1))
nominal(x^2)
}
