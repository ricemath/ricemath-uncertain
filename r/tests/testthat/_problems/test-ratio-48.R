# Extracted from test-ratio.R:48

# setup ------------------------------------------------------------------------
library(testthat)
test_env <- simulate_test_env(package = "ricemathuncertain", path = "..")
attach(test_env, warn.conflicts = FALSE)

# prequel ----------------------------------------------------------------------
ratio_rows <- function() {
  root <- repo_root()
  if (is.null(root)) {
    skip("repository oracle files not found")
  }
  read_json_file(file.path(root, "tests", "fixtures", "ratio.json"))
}
ratio_want <- function(case) {
  num <- function(key) as.double(case[[key]])
  switch(case[["kind"]],
    Bounded = c(num("lower"), num("upper")),
    Outside = c(num("at_most"), num("at_least")),
    AtMost = c(NA_real_, num("x")),
    AtLeast = c(num("x"), NA_real_),
    c(NA_real_, NA_real_)
  )
}

# test -------------------------------------------------------------------------
unlimited <- ratio_interval(1, 2, 0.1, 5, 0, 3)
expect_identical(unlimited$kind, "Unlimited")
expect_true(is.na(unlimited$low) && is.na(unlimited$high))
outside <- ratio_interval(1, 0.1, 0.5, 0.4, 0, 1)
expect_identical(outside$kind, "Outside")
