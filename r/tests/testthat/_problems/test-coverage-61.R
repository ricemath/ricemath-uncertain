# Extracted from test-coverage.R:61

# setup ------------------------------------------------------------------------
library(testthat)
test_env <- simulate_test_env(package = "ricemathuncertain", path = "..")
attach(test_env, warn.conflicts = FALSE)

# prequel ----------------------------------------------------------------------
r_names <- c(
  new = "uncertain_new", exact = "uncertain_exact", pow = "uncertain_pow", powi = "uncertain_powi",
  powf = "uncertain_powf", log = "uncertain_log", atan2 = "atan2_uncertain", hypot = "hypot_uncertain",
  version = "library_version"
)
exceptions <- c(
  add = "operator + (Ops.uncertain)", sub = "operator - (Ops.uncertain)",
  mul = "operator * (Ops.uncertain)", div = "operator / (Ops.uncertain)",
  neg = "unary operator - (Ops.uncertain)",
  abs = "Math group generic abs()", acos = "Math group generic", acosh = "Math group generic",
  asin = "Math group generic", asinh = "Math group generic", atan = "Math group generic",
  atanh = "Math group generic", cos = "Math group generic", cosh = "Math group generic",
  exp = "Math group generic", exp_m1 = "Math group generic expm1()", gamma = "Math group generic",
  ln = "Math group generic log()", ln_1p = "Math group generic log1p()", log10 = "Math group generic",
  log2 = "Math group generic", sin = "Math group generic", sinh = "Math group generic",
  sqrt = "Math group generic", tan = "Math group generic", tanh = "Math group generic",
  clone = "R values are never changed in place, so a copy is the same object",
  free = "an R finalizer frees each handle when it is collected",
  status_name = "internal: the status of each call becomes an uncertain_error",
  fit_work_len_normal = "internal: the package makes the work space itself",
  fit_work_len_gls = "internal: the package makes the work space itself",
  combine_work_len = "internal: the package makes the work space itself",
  line_bayes_work_len = "internal: the package makes the work space itself",
  format = "format() method format.uncertain (default options only)",
  format_f32 = "R has only double numbers, no float form",
  parse = "text parse is not offered by R; use as.numeric on the parts"
)
c_functions <- function(header_text) {
  hits <- regmatches(header_text, gregexpr("rm_uncertain_[a-z0-9_]+\\(", header_text))[[1L]]
  sort(unique(sub("\\($", "", sub("^rm_uncertain_", "", hits))))
}
missing_from_r <- function(header_text, exports) {
  names <- c_functions(header_text)
  wanted <- ifelse(names %in% names(r_names), r_names[names], names)
  names[!(wanted %in% exports) & !(names %in% names(exceptions))]
}
read_header <- function() {
  root <- repo_root()
  if (is.null(root)) {
    testthat::skip("the repository header is not next to this package")
  }
  paste(readLines(file.path(root, "capi", "include", "ricemath_uncertain.h"), warn = FALSE), collapse = "\n")
}

# test -------------------------------------------------------------------------
exports <- setdiff(getNamespaceExports("ricemathuncertain"), c("fit_gls", "weighted_mean_of"))
expect_identical(missing_from_r(read_header(), exports), c("fit_gls", "weighted_mean_of"))
