# Given each case of the repository oracle files, when the package evaluates it, then nominal,
# standard deviation and every derivative agree with both oracle routes within the file tolerance.

test_that("arithmetic cases replay against both oracle routes", {
  result <- replay_kind("arith")
  expect_gt(result$count, 1000L)
  expect_equal(unname(result$rows), rep(result$count, 2L))
  expect_identical(head(result$failures, 20L), character())
})

test_that("math function cases replay against both oracle routes", {
  result <- replay_kind("math")
  expect_gt(result$count, 1000L)
  expect_equal(unname(result$rows), rep(result$count, 2L))
  expect_identical(head(result$failures, 20L), character())
})
