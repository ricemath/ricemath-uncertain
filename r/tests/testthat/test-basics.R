# Given each function of the header, when called from R, then it agrees with the C library.

test_that("a new value reads back", {
  x <- uncertain_new(2, 0.5)
  expect_true(is_uncertain(x))
  expect_equal(nominal(x), 2)
  expect_equal(std_dev(x), 0.5)
  expect_equal(variance(x), 0.25)
  expect_equal(std_dev(uncertain_exact(3)), 0)
  expect_true(nzchar(library_version()))
})

test_that("the floor area example gives the documented answer", {
  area <- uncertain_new(4, 0.02) * uncertain_new(3, 0.01)
  expect_equal(nominal(area), 12)
  expect_equal(std_dev(area), sqrt((3 * 0.02)^2 + (4 * 0.01)^2), tolerance = 1e-12)
})

test_that("shared inputs keep their correlation", {
  x <- uncertain_new(3, 0.4)
  expect_equal(std_dev(x - x), 0)
  expect_equal(correlation(x, -x), -1)
  expect_equal(covariance(x, x), 0.16)
  expect_true(is.nan(correlation(x, uncertain_exact(1))))
  expect_equal(derivative(x * x, x), 6)
})

test_that("operators and math functions follow the C library", {
  x <- uncertain_new(4, 0.2)
  expect_equal(std_dev(sqrt(x)), 0.2 / (2 * 2), tolerance = 1e-12)
  expect_equal(nominal(2 * x + 1), 9)
  expect_equal(nominal(x^2), 16)
  expect_equal(nominal(x^0.5), 2)
  expect_equal(nominal(2^x), 16)
  expect_equal(nominal(log(x, 2)), 2)
  expect_equal(nominal(log(x)), log(4))
  expect_equal(nominal(exp(log(x))), 4, tolerance = 1e-12)
  expect_equal(nominal(cbrt(uncertain_exact(27))), 3)
  expect_equal(nominal(exp2(uncertain_exact(3))), 8)
  expect_equal(nominal(erf(uncertain_exact(0))), 0)
  expect_equal(nominal(erfc(uncertain_exact(0))), 1)
  expect_equal(nominal(gamma(uncertain_exact(5))), 24, tolerance = 1e-12)
  expect_equal(nominal(hypot_uncertain(uncertain_exact(3), uncertain_exact(4))), 5)
  expect_equal(nominal(atan2_uncertain(uncertain_exact(1), uncertain_exact(1))), pi / 4)
  expect_equal(nominal(uncertain_pow(uncertain_exact(2), uncertain_exact(10))), 1024)
  expect_match(format(x), "^4 \\+/- 0\\.2$")
})

test_that("correlated values and the covariance matrix round trip", {
  cov <- matrix(c(4, 2, 2, 1), 2)
  v <- correlated_values(c(1, 2), cov)
  expect_length(v, 2L)
  expect_equal(covariance(v[[1L]], v[[2L]]), 2)
  expect_equal(covariance_matrix(v), cov)
  expect_equal(length(correlated_values(numeric(0), matrix(0, 0, 0))), 0L)
})

test_that("the Monte Carlo check is repeatable and close to the quick method", {
  x <- uncertain_new(10, 1)
  f <- function(v) 2 * v[[1L]]
  a <- monte_carlo(list(x), f, 4000, 7)
  b <- monte_carlo(list(x), f, 4000, 7)
  expect_identical(a, b)
  expect_equal(a$mean, 20, tolerance = 0.02)
  expect_equal(a$std_dev, 2, tolerance = 0.1)
  expect_true(a$low < a$mean && a$mean < a$high)
})

# Given input the C library rejects, when a function is called, then the caller gets an error
# and the process does not stop.

expect_status <- function(expr, name) {
  err <- tryCatch(expr, uncertain_error = function(e) e)
  expect_s3_class(err, "uncertain_error")
  expect_identical(err$status_name, name)
  invisible(err)
}

test_that("input the C library rejects gives an R error and the session goes on", {
  expect_status(uncertain_new(1, -1), "invalid_std_dev")
  expect_status(uncertain_new(1, NaN), "invalid_std_dev")
  expect_status(correlated_values(c(0, 0), matrix(c(1, 0.5, 0, 1), 2)), "not_symmetric")
  expect_status(correlated_values(c(0, 0), matrix(c(1, 2, 2, 1), 2)), "not_positive_semidefinite")
  expect_status(correlated_values(c(0, 0), c(1, 0, 1)), "dimension_mismatch")
  x <- uncertain_new(1, 1)
  y <- uncertain_new(2, 1)
  expect_status(derivative(x + y, x + y), "not_an_input")
  expect_equal(nominal(x), 1)
})

test_that("input that R itself rejects gives an R error", {
  expect_error(nominal("a"), "uncertain number")
  expect_error(uncertain_new(c(1, 2), 1), "length one")
  expect_error(uncertain_new("a", 1), "must be a number")
  expect_error(uncertain_powi(uncertain_exact(2), 1.5), "whole number")
  expect_error(x <- uncertain_exact(1) < uncertain_exact(2), "not defined")
  expect_error(monte_carlo(list(1), function(v) 1, 10, 1), "list of uncertain")
  expect_error(monte_carlo(list(uncertain_new(1, 1)), function(v) stop("no"), 10, 1), "failed")
  expect_error(monte_carlo(list(uncertain_new(1, 1)), function(v) 1, 10, -1), "seed")
  expect_error(covariance_matrix(list(1)), "list of uncertain")
  expect_equal(nominal(uncertain_exact(5)), 5)
})

# Given core R numeric types, 2^53 survives exactly but 2^53 + 1 cannot reach an API.
test_that("whole numbers respect the core R numeric limits", {
  x <- uncertain_exact(2^53)
  expect_identical(nominal(x), 2^53)
  expect_identical(std_dev(x), 0)
  expect_identical(2^53 + 1, 2^53)
  expect_identical(.Machine$integer.max, 2147483647L)
})
