# Uncertain numbers for R. Each value is an external pointer to a handle of the C library.
# A status other than 0 from the C library becomes an R error of class "uncertain_error".

.unc_error <- function(status, what) {
  name <- gsub(" ", "_", .Call(C_status_name, as.integer(status)), fixed = TRUE)
  message <- sprintf("%s failed: %s (status %d)", what, name, as.integer(status))
  stop(structure(
    class = c("uncertain_error", "error", "condition"),
    list(message = message, call = sys.call(-1L), status = as.integer(status), status_name = name)
  ))
}

# A result from C is a handle (external pointer), a list, a number, or a status (integer).
.unc_check <- function(result, what) {
  if (is.integer(result) && length(result) == 1L) {
    .unc_error(result, what)
  }
  result
}

.unc_wrap <- function(result, what) {
  structure(.unc_check(result, what), class = "uncertain")
}

.as_unc <- function(x, what = "value") {
  if (inherits(x, "uncertain")) {
    return(x)
  }
  if (is.numeric(x) && length(x) == 1L) {
    return(uncertain_exact(x))
  }
  stop(sprintf("%s must be an uncertain number or one number", what), call. = FALSE)
}

is_uncertain <- function(x) inherits(x, "uncertain")

library_version <- function() .Call(C_version)

uncertain_new <- function(nominal, std_dev) {
  .unc_wrap(.Call(C_new, nominal, std_dev), "uncertain_new")
}

uncertain_exact <- function(value) {
  .unc_wrap(.Call(C_exact, value), "uncertain_exact")
}

.read1 <- function(x, name) {
  .unc_check(.Call(C_read1, .as_unc(x), name), name)
}

nominal <- function(x) .read1(x, "nominal")
std_dev <- function(x) .read1(x, "std_dev")
variance <- function(x) .read1(x, "variance")

derivative <- function(value, input) {
  .unc_check(.Call(C_read2, .as_unc(value), .as_unc(input), "derivative"), "derivative")
}

covariance <- function(a, b) {
  .unc_check(.Call(C_read2, .as_unc(a), .as_unc(b), "covariance"), "covariance")
}

correlation <- function(a, b) {
  .unc_check(.Call(C_read2, .as_unc(a), .as_unc(b), "correlation"), "correlation")
}

.unary <- function(x, name) {
  .unc_wrap(.Call(C_unary, .as_unc(x), name), name)
}

.binary <- function(a, b, name) {
  .unc_wrap(.Call(C_binary, .as_unc(a), .as_unc(b), name), name)
}

cbrt <- function(x) .unary(x, "cbrt")
exp2 <- function(x) .unary(x, "exp2")
erf <- function(x) .unary(x, "erf")
erfc <- function(x) .unary(x, "erfc")

atan2_uncertain <- function(a, b) .binary(a, b, "atan2")
hypot_uncertain <- function(a, b) .binary(a, b, "hypot")
uncertain_pow <- function(a, b) .binary(a, b, "pow")

uncertain_powi <- function(x, exponent) {
  .unc_wrap(.Call(C_powi, .as_unc(x), exponent), "powi")
}

uncertain_powf <- function(x, exponent) {
  .unc_wrap(.Call(C_powf, .as_unc(x), exponent), "powf")
}

uncertain_log <- function(x, base) {
  .unc_wrap(.Call(C_log, .as_unc(x), base), "log")
}

correlated_values <- function(nominals, covariance) {
  nominals <- as.double(nominals)
  covariance <- as.double(covariance)
  values <- .unc_check(.Call(C_correlated_values, nominals, covariance), "correlated_values")
  lapply(values, function(v) structure(v, class = "uncertain"))
}

covariance_matrix <- function(values) {
  if (!is.list(values) || !all(vapply(values, is_uncertain, logical(1)))) {
    stop("values must be a list of uncertain numbers", call. = FALSE)
  }
  .unc_check(.Call(C_covariance_matrix, values), "covariance_matrix")
}

monte_carlo <- function(inputs, f, samples, seed) {
  if (!is.list(inputs) || !all(vapply(inputs, is_uncertain, logical(1)))) {
    stop("inputs must be a list of uncertain numbers", call. = FALSE)
  }
  f <- match.fun(f)
  result <- .Call(C_monte_carlo, inputs, f, samples, seed, environment())
  if (identical(result, "callback")) {
    stop("the function f failed or did not return one number", call. = FALSE)
  }
  .unc_check(result, "monte_carlo")
}

format.uncertain <- function(x, digits = 6L, ...) {
  sprintf("%s +/- %s", format(nominal(x), digits = digits), format(std_dev(x), digits = digits))
}

print.uncertain <- function(x, ...) {
  cat("<uncertain> ", format(x, ...), "\n", sep = "")
  invisible(x)
}

Ops.uncertain <- function(e1, e2) {
  if (missing(e2)) {
    return(switch(.Generic,
      "-" = .unary(e1, "neg"),
      "+" = e1,
      stop(sprintf("unary operator %s is not defined for uncertain numbers", .Generic), call. = FALSE)
    ))
  }
  switch(.Generic,
    "+" = .binary(e1, e2, "add"),
    "-" = .binary(e1, e2, "sub"),
    "*" = .binary(e1, e2, "mul"),
    "/" = .binary(e1, e2, "div"),
    "^" = {
      if (is_uncertain(e2)) {
        .binary(e1, e2, "pow")
      } else if (is.numeric(e2) && length(e2) == 1L && is.finite(e2) &&
        e2 == round(e2) && abs(e2) <= 2147483647) {
        uncertain_powi(e1, e2)
      } else {
        uncertain_powf(e1, e2)
      }
    },
    stop(sprintf("operator %s is not defined for uncertain numbers", .Generic), call. = FALSE)
  )
}

Math.uncertain <- function(x, ...) {
  name <- switch(.Generic,
    abs = "abs", sqrt = "sqrt", exp = "exp", expm1 = "exp_m1", log1p = "ln_1p",
    log10 = "log10", log2 = "log2", sin = "sin", cos = "cos", tan = "tan",
    asin = "asin", acos = "acos", atan = "atan", sinh = "sinh", cosh = "cosh",
    tanh = "tanh", asinh = "asinh", acosh = "acosh", atanh = "atanh", gamma = "gamma",
    NULL
  )
  if (.Generic == "log") {
    base <- list(...)
    return(if (length(base) == 0L) .unary(x, "ln") else uncertain_log(x, base[[1L]]))
  }
  if (is.null(name)) {
    stop(sprintf("%s is not defined for uncertain numbers", .Generic), call. = FALSE)
  }
  .unary(x, name)
}

# ---- Fits of data with uncertainties, line fits with scatter, weighted means.
# Each function calls the C library. Vectors are numeric; a status other than 0 becomes an
# "uncertain_error". `scale = TRUE` multiplies the covariance by chi2 / dof.

.num <- function(x) as.double(x)
.num_or_null <- function(x) if (is.null(x)) NULL else as.double(x)
.mat <- function(x, what) {
  if (!is.matrix(x)) {
    stop(sprintf("%s must be a matrix", what), call. = FALSE)
  }
  storage.mode(x) <- "double"
  x
}

fit_line_weighted <- function(x, y, sy, scale = FALSE) {
  .unc_check(.Call(C_fit_line_weighted, .num(x), .num(y), .num(sy), scale), "fit_line_weighted")
}

fit_line_york <- function(x, y, sx, sy, rho = NULL, scale = FALSE) {
  .unc_check(
    .Call(C_fit_line_york, .num(x), .num(y), .num(sx), .num(sy), .num_or_null(rho), scale),
    "fit_line_york"
  )
}

fit_polynomial <- function(x, y, sy, degree, scale = FALSE) {
  .unc_check(.Call(C_fit_polynomial, .num(x), .num(y), .num(sy), degree, scale), "fit_polynomial")
}

fit_linear_model <- function(design, y, sy, scale = FALSE) {
  .unc_check(.Call(C_fit_linear_model, .mat(design, "design"), .num(y), .num(sy), scale), "fit_linear_model")
}

fit_gls <- function(design, y, cov_y, scale = FALSE) {
  .unc_check(
    .Call(C_fit_gls, .mat(design, "design"), .num(y), .mat(cov_y, "cov_y"), scale),
    "fit_gls"
  )
}

line_predict <- function(params, cov, x) {
  .unc_check(.Call(C_line_predict, .num(params), .mat(cov, "cov"), x), "line_predict")
}

fit_parameters <- function(params, cov) {
  values <- .unc_check(.Call(C_fit_parameters, .num(params), .mat(cov, "cov")), "fit_parameters")
  lapply(values, function(v) structure(v, class = "uncertain"))
}

weighted_mean <- function(values, u) {
  .unc_check(.Call(C_weighted_mean, .num(values), .num(u), FALSE), "weighted_mean")
}

weighted_mean_scaled <- function(values, u) {
  .unc_check(.Call(C_weighted_mean, .num(values), .num(u), TRUE), "weighted_mean_scaled")
}

weighted_mean_correlated <- function(values, cov) {
  .unc_check(.Call(C_weighted_mean_correlated, .num(values), .mat(cov, "cov")), "weighted_mean_correlated")
}

weights_of_mean <- function(u) {
  .unc_check(.Call(C_weights_of_mean, .num(u)), "weights_of_mean")
}

agrees_within <- function(a, u_a, b, u_b, correlation = 0, k = 1) {
  .unc_check(.Call(C_agrees_within, a, u_a, b, u_b, correlation, k), "agrees_within")
}

# The ratio interval of a / b at the factor k. Returns list(kind, low, high). kind is one of
# "Bounded", "Outside", "AtMost", "AtLeast", "Unlimited". A limit that does not exist is NA.
# "Outside" means every r <= low or r >= high; it is not a range.
.ratio_result <- function(raw) {
  names <- c("Bounded", "Outside", "AtMost", "AtLeast", "Unlimited")
  list(
    kind = names[[raw$kind + 1L]],
    low = if (is.nan(raw$low)) NA_real_ else raw$low,
    high = if (is.nan(raw$high)) NA_real_ else raw$high
  )
}

ratio_interval <- function(a, u_a, b, u_b, correlation = 0, k = 1) {
  .ratio_result(.unc_check(.Call(C_ratio_interval, a, u_a, b, u_b, correlation, k), "ratio_interval"))
}

# The same call for two uncertain numbers; the correlation comes from their shared inputs.
ratio_interval_of <- function(a, b, k = 1) {
  .ratio_result(.unc_check(.Call(C_ratio_interval_of, .as_unc(a), .as_unc(b), k), "ratio_interval_of"))
}

# Returns list(value = <uncertain>, stats = list(mean, u_internal, chi2, dof, birge_ratio, u_external)).
weighted_mean_of <- function(values) {
  if (!is.list(values) || !all(vapply(values, is_uncertain, logical(1)))) {
    stop("values must be a list of uncertain numbers", call. = FALSE)
  }
  res <- .unc_check(.Call(C_weighted_mean_of, values), "weighted_mean_of")
  res$value <- structure(res$value, class = "uncertain")
  res
}

fit_line_bces <- function(x, y, sx, sy, rho = NULL, line = 0L) {
  .unc_check(
    .Call(C_fit_line_bces, .num(x), .num(y), .num(sx), .num(sy), .num_or_null(rho), line),
    "fit_line_bces"
  )
}

line_chi2 <- function(x, y, sx, sy, rho, params, intrinsic_sd = 0) {
  .unc_check(
    .Call(C_line_score, .num(x), .num(y), .num(sx), .num(sy), .num_or_null(rho), .num(params), intrinsic_sd, 0L),
    "line_chi2"
  )
}

line_ln_likelihood <- function(x, y, sx, sy, rho, params, intrinsic_sd = 0) {
  .unc_check(
    .Call(C_line_score, .num(x), .num(y), .num(sx), .num(sy), .num_or_null(rho), .num(params), intrinsic_sd, 1L),
    "line_ln_likelihood"
  )
}

fit_line_scatter <- function(x, y, sx, sy, rho = NULL) {
  .unc_check(
    .Call(C_fit_line_scatter, .num(x), .num(y), .num(sx), .num(sy), .num_or_null(rho), NULL),
    "fit_line_scatter"
  )
}

line_scatter_at_chi2 <- function(x, y, sx, sy, rho = NULL, target_chi2) {
  .unc_check(
    .Call(C_fit_line_scatter, .num(x), .num(y), .num(sx), .num(sy), .num_or_null(rho), target_chi2),
    "line_scatter_at_chi2"
  )
}

fit_line_scatter_ml <- function(x, y, sx, sy, rho = NULL) {
  .unc_check(
    .Call(C_fit_line_scatter_ml, .num(x), .num(y), .num(sx), .num(sy), .num_or_null(rho)),
    "fit_line_scatter_ml"
  )
}

# upper_limit: NULL or a logical vector. Defaults are those of the Rust crate.
fit_line_bayes <- function(x, y, sx, sy, rho = NULL, upper_limit = NULL, components = 3, burn_in = 5000,
                           samples = 20000, thin = 1, seed = 0, keep_chain = FALSE) {
  .unc_check(
    .Call(
      C_fit_line_bayes, .num(x), .num(y), .num(sx), .num(sy), .num_or_null(rho), upper_limit,
      as.double(c(components, burn_in, samples, thin, seed)), keep_chain
    ),
    "fit_line_bayes"
  )
}

# Read a value/uncertainty pair; this creates no correlated input handle.
parse_uncertain <- function(text, implied_last_digit = FALSE) {
  pair <- .unc_check(.Call(C_parse, text, implied_last_digit), "parse_uncertain")
  setNames(pair, c("value", "uncertainty"))
}
