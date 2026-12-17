\name{uncertain}
\alias{uncertain}
\alias{uncertain_new}
\alias{uncertain_exact}
\alias{nominal}
\alias{std_dev}
\alias{variance}
\alias{derivative}
\alias{is_uncertain}
\alias{library_version}
\alias{format.uncertain}
\alias{print.uncertain}
\title{Uncertain numbers: make and read}
\description{
Make a measured value with an uncertainty, and read its best guess, its standard deviation
and its variance. An uncertain number is a handle of the C library. The package frees it when
R collects it.
}
\usage{
uncertain_new(nominal, std_dev)
uncertain_exact(value)
nominal(x)
std_dev(x)
variance(x)
derivative(value, input)
is_uncertain(x)
library_version()
}
\arguments{
  \item{nominal}{The best guess, one number, in any unit.}
  \item{std_dev}{The uncertainty, one number of zero or more, in the unit of the best guess.}
  \item{value}{A number without uncertainty, or the uncertain number to differentiate.}
  \item{input}{An uncertain number made by \code{uncertain_new}.}
  \item{x}{An uncertain number, or one number.}
}
\value{
\code{uncertain_new} and \code{uncertain_exact} give an uncertain number. \code{nominal},
\code{std_dev}, \code{variance} and \code{derivative} give one number. A call that the C
library rejects stops with an error of class \code{uncertain_error}. The error has the fields
\code{status} and \code{status_name}.
}
\examples{
x <- uncertain_new(2, 0.5)
nominal(x)
std_dev(x)
r <- try(uncertain_new(1, -1), silent = TRUE)
inherits(attr(r, "condition"), "uncertain_error")
}
