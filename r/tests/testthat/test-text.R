test_that("Given shared parse rows, when replayed, then both numbers agree", {
  root <- repo_root()
  if (is.null(root)) skip("repository checkout required")
  rows <- readLines(file.path(root, "tests", "data", "plain_api.tsv"))
  rows <- rows[startsWith(rows, 'parse_uncertain(')]
  expect_length(rows, 2)
  for (row in rows) {
    text <- sub('^parse_uncertain\\("([^"]+)".*', "\\1", row)
    want <- sub('.*Ok\\(\\(([^)]+)\\)\\).*', "\\1", row)
    expected <- as.double(strsplit(want, ",", fixed = TRUE)[[1]])
    expect_equal(unname(parse_uncertain(text)), expected)
  }
})

test_that("Given malformed text, when parsed, then errors propagate", {
  for (text in c("", "1(2", "1+/- -2", "1junk")) {
    expect_error(parse_uncertain(text), class = "uncertain_error")
  }
  expect_error(parse_uncertain(NA_character_), "non-missing")
  expect_error(parse_uncertain(c("1", "2")), "one non-missing")
  expect_equal(unname(parse_uncertain("1.5e3", TRUE)), c(1500, 100))
})
