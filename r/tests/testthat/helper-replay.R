# Helpers that read the oracle files of the repository and replay them. No JSON package is
# needed: the text is rewritten into R code that builds nested lists.

repo_root <- function() {
  env <- Sys.getenv("RICEMATH_REPO_ROOT")
  candidates <- c(
    if (nzchar(env)) env,
    normalizePath(file.path(testthat::test_path(), "..", "..", ".."), mustWork = FALSE)
  )
  for (path in candidates) {
    if (file.exists(file.path(path, "tools", "oracle", "cases_arith.json"))) {
      return(path)
    }
  }
  if (nzchar(env)) {
    stop("RICEMATH_REPO_ROOT is set, but the oracle files are not there: ", env)
  }
  NULL
}

json_to_r <- function(text) {
  text <- gsub("\"([^\"]*)\"[ \t\r\n]*:", "`\\1`=", text, perl = TRUE)
  text <- gsub("[\\[{]", "list(", text, perl = TRUE)
  text <- gsub("[\\]}]", ")", text, perl = TRUE)
  text <- gsub("\\bnull\\b", "NULL", text, perl = TRUE)
  text <- gsub("\\btrue\\b", "TRUE", text, perl = TRUE)
  text <- gsub("\\bfalse\\b", "FALSE", text, perl = TRUE)
  eval(parse(text = text, keep.source = FALSE), envir = baseenv())
}

read_json_file <- function(path) {
  json_to_r(paste(readLines(path, warn = FALSE), collapse = "\n"))
}

read_jsonl_file <- function(path) {
  lines <- readLines(path, warn = FALSE)
  lines <- lines[nzchar(lines)]
  json_to_r(paste0("[", paste(lines, collapse = ","), "]"))
}

# A number as the oracle writes it: NA for "-" (no value), NaN, Inf, or a double.
oracle_number <- function(s) {
  if (is.null(s)) {
    return(NA_real_)
  }
  if (is.numeric(s)) {
    return(as.double(s))
  }
  t <- tolower(s)
  if (t == "-") {
    return(NA_real_)
  }
  if (grepl("^[+]?nan$|^-nan$", t)) {
    return(NaN)
  }
  if (grepl("^[+]?inf(inity)?$", t)) {
    return(Inf)
  }
  if (grepl("^-inf(inity)?$", t)) {
    return(-Inf)
  }
  as.double(s)
}

close_enough <- function(got, want, tol) {
  if (is.nan(want)) {
    return(is.nan(got))
  }
  if (is.infinite(want)) {
    return(identical(got, want))
  }
  scale <- if (abs(want) == 0) 1 else abs(want)
  !is.na(got) && abs(got - want) <= tol * scale
}

unary_ops <- c(
  "abs", "acos", "acosh", "asin", "asinh", "atan", "atanh", "cbrt", "cos", "cosh", "erf",
  "erfc", "exp", "exp2", "exp_m1", "gamma", "ln", "ln_1p", "log10", "log2", "sin", "sinh",
  "sqrt", "tan", "tanh", "neg"
)
binary_ops <- c("add", "sub", "mul", "div", "pow", "atan2", "hypot")

eval_node <- function(node, inputs) {
  if (!is.null(node[["input"]])) {
    return(inputs[[node[["input"]] + 1L]])
  }
  if (!is.null(node[["constant"]])) {
    return(uncertain_exact(node[["constant"]]))
  }
  args <- lapply(node[["args"]], eval_node, inputs = inputs)
  op <- node[["op"]]
  if (op %in% c("log", "powi", "powf")) {
    exponent <- nominal(args[[2L]])
    return(switch(op,
      log = uncertain_log(args[[1L]], exponent),
      powi = uncertain_powi(args[[1L]], exponent),
      powf = uncertain_powf(args[[1L]], exponent)
    ))
  }
  if (op %in% unary_ops) {
    return(ricemathuncertain:::.unary(args[[1L]], op))
  }
  if (op %in% binary_ops) {
    return(ricemathuncertain:::.binary(args[[1L]], args[[2L]], op))
  }
  stop("unknown operation in the case file: ", op)
}

# Evaluate one case with the package. Returns c(nominal, std_dev, d0, d1, ...).
evaluate_case <- function(case) {
  nominals <- as.double(unlist(case$nominals))
  n <- length(nominals)
  cov <- matrix(as.double(unlist(case$covariance)), nrow = n, byrow = TRUE)
  value <- eval_node(case$expression, correlated_values(nominals, cov))
  units <- lapply(seq_len(n), function(i) uncertain_new(nominals[[i]], 1))
  slope <- eval_node(case$expression, units)
  c(
    nominal(value), std_dev(value),
    vapply(units, function(u) derivative(slope, u), numeric(1))
  )
}

# Compare one evaluated case with one oracle row. Returns the failure texts.
compare_row <- function(got, row, case, header, label) {
  tol <- header[["tolerance_rel_by_function"]][[case[["function"]] %||% ""]]
  if (is.null(tol)) {
    tol <- header[["tolerance_rel"]]
  }
  labels <- c("nominal", "std_dev", paste0("d", seq_len(length(got) - 2L) - 1L))
  want <- c(
    oracle_number(row$nominal), oracle_number(row$std_dev),
    vapply(row$derivatives, oracle_number, numeric(1))
  )
  failures <- character()
  if (isTRUE(case$undefined_derivative)) {
    if (!is.nan(got[[2L]])) {
      failures <- c(failures, paste(label, "std_dev should be NaN"))
    }
    if (grepl(" o ", label, fixed = TRUE) && !is.na(want[[1L]]) &&
      !close_enough(got[[1L]], want[[1L]], tol)) {
      failures <- c(failures, paste(label, "endpoint nominal"))
    }
    return(failures)
  }
  for (i in seq_along(want)) {
    if (labels[[i]] %in% names(row$x_skip)) next
    if (is.na(want[[i]]) && !is.nan(want[[i]])) next
    if (!close_enough(got[[i]], want[[i]], tol)) {
      failures <- c(failures, sprintf("%s %s: got %.17g, want %.17g", label, labels[[i]], got[[i]], want[[i]]))
    }
  }
  failures
}

`%||%` <- function(a, b) if (is.null(a)) b else a

replay_kind <- function(kind) {
  root <- repo_root()
  if (is.null(root)) {
    testthat::skip("the repository oracle files are not next to this package")
  }
  cases <- read_json_file(file.path(root, "tools", "oracle", paste0("cases_", kind, ".json")))$cases
  routes <- lapply(c(x = "x", o = "o"), function(route) {
    rows <- read_jsonl_file(file.path(root, "tests", "fixtures", sprintf("%s_%s.jsonl", kind, route)))
    list(header = rows[[1L]], rows = rows[-1L])
  })
  failures <- character()
  for (k in seq_along(cases)) {
    case <- cases[[k]]
    got <- evaluate_case(case)
    for (route in names(routes)) {
      row <- routes[[route]]$rows[[k]]
      if (!identical(as.integer(row$id), as.integer(case$id))) {
        failures <- c(failures, sprintf("%s %s: oracle row out of order at %d", kind, route, k))
        next
      }
      failures <- c(failures, compare_row(
        got, row, case, routes[[route]]$header, sprintf("%s %s %d", kind, route, case$id)
      ))
    }
  }
  list(count = length(cases), rows = vapply(routes, function(r) length(r$rows), integer(1)), failures = failures)
}
