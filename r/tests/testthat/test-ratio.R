# Given each oracle row of the ratio interval (tests/fixtures/ratio.json), when it is replayed in
# R, then the kind is equal and the limits agree within the fixture tolerance.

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

test_that("every oracle row of the ratio interval replays", {
  fixture <- ratio_rows()
  tol <- fixture[["header"]][["tolerance_rel_f64"]]
  expect_gt(length(fixture[["cases"]]), 100L)
  for (case in fixture[["cases"]]) {
    args <- lapply(c("a", "u_a", "b", "u_b", "correlation", "k"), function(key) as.double(case[[key]]))
    got <- do.call(ratio_interval, args)
    want <- ratio_want(case)
    expect_identical(got$kind, case[["kind"]], label = case[["name"]])
    expect_identical(is.na(c(got$low, got$high)), is.na(want), label = case[["name"]])
    present <- want[!is.na(want)]
    scale <- if (length(present)) max(abs(present)) else 0
    for (i in which(!is.na(want))) {
      expect_lte(abs(c(got$low, got$high)[i] - want[i]), tol * scale, label = case[["name"]])
    }
  }
})

# Given an interval of the kind Outside or Unlimited, when R reads it, then the kind is a name,
# each missing limit is NA and no limit looks like a bounded range.
test_that("an absent limit is NA and the kind has a name", {
  unlimited <- ratio_interval(1, 2, 0.1, 5, 0, 3)
  expect_identical(unlimited$kind, "Unlimited")
  expect_true(is.na(unlimited$low) && is.na(unlimited$high))
  outside <- ratio_interval(1, 0.1, 0.5, 0.4, 0, 1)
  expect_identical(outside$kind, "Outside")
  expect_false(anyNA(c(outside$low, outside$high)))
  expect_gt(outside$low, 0)
  expect_lt(outside$low, outside$high)
})

# Given two uncertain numbers with a shared input, when the interval is asked for them, then it
# equals the call with numbers and the correlation of the shared input.
test_that("shared inputs set the correlation", {
  x <- uncertain_new(10, 0.5)
  y <- uncertain_new(4, 0.8)
  b <- x + y
  by_values <- ratio_interval_of(x, b, 2)
  by_numbers <- ratio_interval(
    nominal(x), std_dev(x), nominal(b), std_dev(b), correlation(x, b), 2
  )
  expect_identical(by_values$kind, by_numbers$kind)
  expect_equal(c(by_values$low, by_values$high), c(by_numbers$low, by_numbers$high), tolerance = 1e-12)
})

test_that("a bad input is an error", {
  expect_error(ratio_interval(1, -1, 2, 1, 0, 1))
})
