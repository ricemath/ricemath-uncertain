# Extracted from test-basics.R:87

# setup ------------------------------------------------------------------------
library(testthat)
test_env <- simulate_test_env(package = "ricemathuncertain", path = "..")
attach(test_env, warn.conflicts = FALSE)

# prequel ----------------------------------------------------------------------
expect_status <- function(expr, name) {
  err <- tryCatch(expr, uncertain_error = function(e) e)
  expect_s3_class(err, "uncertain_error")
  expect_identical(err$status_name, name)
  invisible(err)
}

# test -------------------------------------------------------------------------
expect_status(uncertain_new(1, -1), "invalid_std_dev")
expect_status(uncertain_new(1, NaN), "invalid_std_dev")
expect_status(correlated_values(c(0, 0), matrix(c(1, 0.5, 0, 1), 2)), "not_symmetric")
expect_status(correlated_values(c(0, 0), matrix(c(1, 2, 2, 1), 2)), "not_positive_semidefinite")
expect_status(correlated_values(c(0, 0), c(1, 0, 1)), "dimension_mismatch")
x <- uncertain_new(1, 1)
y <- uncertain_new(2, 1)
expect_status(derivative(x + y, x + y), "not_an_input")
