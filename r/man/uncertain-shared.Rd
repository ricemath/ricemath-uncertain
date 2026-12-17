\name{uncertain-shared}
\alias{uncertain-shared}
\alias{covariance}
\alias{correlation}
\alias{covariance_matrix}
\alias{correlated_values}
\alias{monte_carlo}
\title{Shared inputs, covariance and the Monte Carlo check}
\description{
Read how two uncertain numbers move together, make inputs that are correlated, and check a
formula by trying many random inputs.
}
\usage{
covariance(a, b)
correlation(a, b)
covariance_matrix(values)
correlated_values(nominals, covariance)
monte_carlo(inputs, f, samples, seed)
}
\arguments{
  \item{a, b}{Uncertain numbers.}
  \item{values, inputs}{A list of uncertain numbers.}
  \item{nominals}{A numeric vector of best guesses.}
  \item{covariance}{A square symmetric matrix, with one row for each best guess. The diagonal
    holds the variances.}
  \item{f}{A function. It takes a numeric vector of the input values and gives one number.}
  \item{samples}{How many tries. A whole number.}
  \item{seed}{A whole number of zero or more, at most 2^53. The same seed gives the same result.}
}
\value{
\code{covariance} and \code{correlation} give one number. \code{covariance_matrix} gives a
matrix. \code{correlated_values} gives a list of uncertain numbers. \code{monte_carlo} gives a
list with \code{mean}, \code{std_dev}, \code{low}, \code{high} and \code{samples}.
}
\examples{
v <- correlated_values(c(1, 2), matrix(c(4, 2, 2, 1), 2))
covariance(v[[1]], v[[2]])
}
