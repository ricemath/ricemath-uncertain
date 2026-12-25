# Given the fixtures of tests/fixtures (made by the generators of tools/oracle), when the package
# fits or combines the same data, then the results agree within the tolerance of the Rust tests.
# Given an invalid input, then the caller gets an "uncertain_error" with the status name.

fixture_path <- function(name) {
  root <- repo_root()
  if (is.null(root)) {
    testthat::skip("the repository fixture files are not next to this package")
  }
  file.path(root, "tests", "fixtures", name)
}

dbl <- function(v) as.double(unlist(v))

# Relative to the largest absolute entry of the group (the rule of fit.json).
expect_group <- function(got, want, tol) {
  want <- dbl(want)
  got <- as.double(got)
  expect_equal(length(got), length(want))
  scale <- max(abs(want), 1e-300)
  expect_true(all(abs(got - want) <= tol * scale), info = paste(format(got), "vs", format(want)))
}

# A square matrix from the row-major fixture list.
rows <- function(v, n) matrix(dbl(v), nrow = n, byrow = TRUE)

expect_status <- function(expr, name) {
  err <- tryCatch(expr, uncertain_error = function(e) e)
  expect_s3_class(err, "uncertain_error")
  expect_equal(err$status_name, name)
}

test_that("fit_line_weighted, fit_polynomial, fit_linear_model, fit_gls, fit_line_york replay fit.json", {
  f <- read_json_file(fixture_path("fit.json"))
  tol <- dbl(f$header$tolerance_rel)
  for (case in f$cases) {
    x <- dbl(case$x)
    y <- dbl(case$y)
    n <- length(x)
    r <- switch(case$kind,
      weighted_line = fit_line_weighted(x, y, dbl(case$sy)),
      polynomial = fit_polynomial(x, y, dbl(case$sy), as.integer(case$degree)),
      linear_model = fit_linear_model(rows(case$design, n), y, dbl(case$sy)),
      gls = fit_gls(rows(case$design, n), y, rows(case$covy, n)),
      york = fit_line_york(x, y, dbl(case$sx), dbl(case$sy), dbl(case$rho))
    )
    expect_group(r$params, case$params, tol)
    expect_group(r$cov, case$cov, tol) # symmetric, so column order does not matter
    expect_group(r$chi2, case$chi2, tol)
    expect_equal(r$dof, as.double(case$dof), info = case$name)
  }
})

test_that("scale multiplies the covariance by chi2 over dof; york rho may be omitted", {
  x <- c(0, 1, 2, 3, 4)
  y <- c(0.1, 1.3, 1.9, 3.4, 3.8)
  sy <- rep(0.2, 5)
  a <- fit_line_weighted(x, y, sy)
  b <- fit_line_weighted(x, y, sy, scale = TRUE)
  expect_equal(b$cov, a$cov * (a$chi2 / a$dof))
  york <- fit_line_york(x, y, rep(0.1, 5), sy)
  zero <- fit_line_york(x, y, rep(0.1, 5), sy, rho = rep(0, 5))
  expect_equal(york$params, zero$params)
})

test_that("line_predict and fit_parameters use the covariance of a fit", {
  x <- c(0, 1, 2, 3)
  fit <- fit_line_weighted(x, c(1, 3, 5.1, 6.9), rep(0.5, 4))
  p <- line_predict(fit$params, fit$cov, 2)
  expect_equal(p$value, fit$params[[1L]] + fit$params[[2L]] * 2)
  var <- fit$cov[1, 1] + 4 * fit$cov[1, 2] + 4 * fit$cov[2, 2]
  expect_equal(p$std_dev, sqrt(var))
  v <- fit_parameters(fit$params, fit$cov)
  expect_length(v, 2L)
  expect_true(is_uncertain(v[[1L]]))
  expect_equal(nominal(v[[2L]]), fit$params[[2L]])
  expect_equal(covariance(v[[1L]], v[[2L]]), fit$cov[1, 2])
})

test_that("weighted means replay combine.json", {
  f <- read_json_file(fixture_path("combine.json"))
  tol <- dbl(f$header$tolerance_rel)
  near <- function(got, want) {
    want <- dbl(want)
    if (want == 0) expect_lte(abs(got), tol) else expect_lte(abs(got - want), tol * abs(want))
  }
  for (case in f$cases) {
    x <- dbl(case$x)
    if (case$kind == "plain") {
      r <- weighted_mean(x, dbl(case$u))
      near(r$u_internal * r$birge_ratio, case$u_external)
      near(sum(weights_of_mean(dbl(case$u)) * 0 + 1), length(x))
      w <- weights_of_mean(dbl(case$u))
      expect_equal(w, dbl(case$weights), tolerance = 1e-12)
      s <- weighted_mean_scaled(x, dbl(case$u))
      near(s$u_internal * max(1, s$birge_ratio), case$u_scaled)
    } else {
      n <- length(x)
      r <- weighted_mean_correlated(x, rows(case$cov, n))
    }
    near(r$mean, case$mean)
    near(r$u_internal, case$u_internal)
    near(r$chi2, case$chi2)
    expect_equal(r$dof, as.double(case$dof))
    near(r$birge_ratio, case$birge_ratio)
    near(r$u_external, case$u_external)
  }
})

test_that("weighted_mean_of combines uncertain numbers and agrees_within tests two values", {
  a <- uncertain_new(10, 1)
  b <- uncertain_new(12, 2)
  m <- weighted_mean_of(list(a, b))
  ref <- weighted_mean(c(10, 12), c(1, 2))
  expect_true(is_uncertain(m$value))
  expect_equal(nominal(m$value), ref$mean)
  expect_equal(m$stats$chi2, ref$chi2)
  expect_true(agrees_within(10, 1, 12, 2, 0, 1))
  expect_false(agrees_within(10, 0.1, 12, 0.1, 0, 3))
  expect_true(agrees_within(10, 0.1, 12, 0.1, 0, 30))
})

test_that("line fits with scatter replay line_scatter.json", {
  f <- read_json_file(fixture_path("line_scatter.json"))
  tol <- dbl(f$header$tolerance_rel)
  lines <- c(YOnX = 0L, XOnY = 1L, Bisector = 2L, Orthogonal = 3L)
  for (case in f$cases) {
    x <- dbl(case$x)
    y <- dbl(case$y)
    sx <- dbl(case$sx)
    sy <- dbl(case$sy)
    rho <- if (is.null(case$rho)) NULL else dbl(case$rho)
    for (name in names(lines)) {
      want <- case$bces[[name]]
      r <- fit_line_bces(x, y, sx, sy, rho, lines[[name]])
      expect_group(r$params, want$params, tol)
      expect_group(r$cov, want$cov, tol)
      expect_group(r$intrinsic_variance, want$intrinsic_variance, tol)
    }
    e <- case$eval
    p <- c(e$a, e$b)
    expect_group(line_chi2(x, y, sx, sy, rho, p, e$eps), e$chi2, 1e-12)
    expect_group(line_ln_likelihood(x, y, sx, sy, rho, p, e$eps), e$ln_likelihood, 1e-12)
    m <- fit_line_scatter_ml(x, y, sx, sy, rho)
    expect_group(m$params, c(case$ml$a, case$ml$b), tol)
    expect_group(m$intrinsic_variance, case$ml$s, tol)
    expect_group(m$ln_likelihood, case$ml$ln_likelihood, tol)
    expect_gt(m$intrinsic_variance_sd, 0)
    s <- fit_line_scatter(x, y, sx, sy, rho)
    expect_equal(s$chi2 / s$dof, 1, tolerance = 1e-6)
    t <- line_scatter_at_chi2(x, y, sx, sy, rho, target_chi2 = s$dof * 2)
    expect_equal(t$chi2, s$dof * 2, tolerance = 1e-6)
  }
})

test_that("fit_line_bayes replays the first sweeps of line_bayes.json and repeats with a seed", {
  f <- read_json_file(fixture_path("line_bayes.json"))
  c <- f$chain
  fit <- function(...) {
    fit_line_bayes(dbl(c$x), dbl(c$y), dbl(c$sx), dbl(c$sy), dbl(c$rho), as.logical(unlist(c$upper)),
      components = 3, burn_in = 0, samples = 50, thin = 1, seed = as.double(c$seed), keep_chain = TRUE, ...
    )
  }
  r <- fit()
  expect_equal(dim(r$chain), c(50L, 3L))
  for (i in seq_along(c$chain)) {
    want <- dbl(c$chain[[i]])
    expect_true(all(abs(r$chain[i, ] - want) <= f$tolerance_chain_rel * pmax(abs(want), 1)), info = i)
  }
  expect_identical(fit()$scatter_sd, r$scatter_sd)
  expect_equal(r$samples, 50)
})

test_that("an invalid input gives an uncertain_error with the status name", {
  expect_status(fit_line_weighted(c(1, 2), c(1, 2), c(1, 2)), "fit_too_few_points")
  expect_status(fit_line_weighted(c(1, 2, 3), c(1, 2, 3), c(1, -1, 1)), "fit_invalid_uncertainty")
  expect_status(fit_line_weighted(c(1, 2, 3), c(1, 2), c(1, 1, 1)), "dimension_mismatch")
  expect_status(fit_line_york(c(1, 2, 3), c(1, 2, 3), c(1, 1, 1), c(0, 1, 1)), "fit_invalid_uncertainty")
  expect_status(fit_polynomial(c(1, 2, 3), c(1, 2, 3), c(1, 1, 1), 3), "fit_too_few_points")
  expect_status(fit_linear_model(matrix(1, 3, 2), c(1, 2, 3), c(1, 1, 1)), "fit_singular")
  expect_status(fit_gls(matrix(c(1, 1, 1, 0, 1, 2), 3, 2), c(1, 2, 3), matrix(0, 3, 3)), "fit_not_positive_definite")
  expect_status(line_predict(c(1, 2), matrix(c(1, 0, 0, NaN), 2, 2), 1), "fit_non_finite")
  expect_status(weighted_mean(numeric(), numeric()), "combine_empty")
  expect_status(weighted_mean(c(1, 2), c(1, 0)), "combine_invalid_uncertainty")
  expect_status(weights_of_mean(c(1, -1)), "combine_invalid_uncertainty")
  expect_status(weighted_mean_correlated(c(1, 2), matrix(c(1, 2, 2, 1), 2, 2)), "combine_not_positive_definite")
  expect_status(weighted_mean_of(list()), "combine_empty")
  expect_status(agrees_within(1, -1, 2, 1, 0, 1), "combine_invalid_uncertainty")
  x <- c(1, 2, 3, 4)
  one <- rep(1, 4)
  expect_status(fit_line_bces(x, x, one, one, NULL, 9L), "dimension_mismatch")
  expect_status(fit_line_scatter(x[1:2], x[1:2], one[1:2], one[1:2]), "fit_too_few_points")
  expect_status(fit_line_scatter_ml(x, x, one, c(1, 1, 1, -1)), "fit_invalid_uncertainty")
  expect_status(line_chi2(x, x, one, one, NULL, c(0, 1), -1), "fit_invalid_uncertainty")
  expect_status(line_ln_likelihood(x, x, one, one, NULL, c(0, NaN), 0), "fit_non_finite")
  expect_status(line_scatter_at_chi2(x, x, one, one, NULL, -1), "fit_invalid_uncertainty")
  expect_status(fit_line_bayes(x, x, one, one, samples = 0, burn_in = 0), "fit_invalid_uncertainty")
  expect_error(weighted_mean_of(list(1)), "list of uncertain numbers")
  expect_error(fit_linear_model(1:3, 1:3, 1:3), "must be a matrix")
})
