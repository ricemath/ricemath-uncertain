# Uncertain numbers for R. Each value is an external pointer to a handle of the C library.
# A status other than 0 from the C library becomes an R error of class "uncertain_error".

.unc_error <- function(status, what) {
  name <- .Call(C_status_name, as.integer(status))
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

#' @noRd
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
  covariance <- matrix(as.double(covariance), nrow = length(nominals))
  values <- .unc_check(.Call(C_correlated_values, nominals, covariance), "correlated_values")
  lapply(values, function(v) structure(v, class = "uncertain"))
}

covariance_matrix <- function(values) {
  if (!is.list(values) || !all(vapply(values, is_uncertain, logical(1)))) {
    stop("values must be a list of uncertain numbers", call. = FALSE)
  }
  .unc_check(.Call(C_covariance_matrix, unclass_list(values)), "covariance_matrix")
}

unclass_list <- function(values) lapply(values, unclass)

monte_carlo <- function(inputs, f, samples, seed) {
  if (!is.list(inputs) || !all(vapply(inputs, is_uncertain, logical(1)))) {
    stop("inputs must be a list of uncertain numbers", call. = FALSE)
  }
  f <- match.fun(f)
  result <- .Call(C_monte_carlo, unclass_list(inputs), f, samples, seed, environment())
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
