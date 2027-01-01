\name{parse_uncertain}
\alias{parse_uncertain}
\title{Read a value and its uncertainty from text}
\description{Calls the C parser without creating an uncertain input handle.}
\usage{parse_uncertain(text, implied_last_digit = FALSE)}
\arguments{
  \item{text}{One non-missing string, such as \code{"1.234(56)"}.}
  \item{implied_last_digit}{Logical flag: a plain number has one unit of uncertainty at its last written digit.}
}
\value{A named numeric vector with \code{value} and \code{uncertainty}. Malformed text raises an \code{uncertain_error}.}
\examples{parse_uncertain("1.234(56)")}
