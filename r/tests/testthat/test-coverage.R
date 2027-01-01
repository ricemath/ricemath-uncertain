# Given the C header, when the exports of the package are read, then each C function has an R
# function, an R name, or an exception with a reason. A function that is missing is named.

# C name (without the prefix rm_uncertain_) -> the R function that covers it.
r_names <- c(
  parse = "parse_uncertain",
  new = "uncertain_new", exact = "uncertain_exact", pow = "uncertain_pow", powi = "uncertain_powi",
  powf = "uncertain_powf", log = "uncertain_log", atan2 = "atan2_uncertain", hypot = "hypot_uncertain",
  version = "library_version", ratio_interval = "ratio_interval", ratio_interval_of = "ratio_interval_of"
)

# C name -> reason that R has no function of that name. Each reason is a fact about R.
exceptions <- c(
  exact_i64 = "R core integers are signed 32-bit; numeric values are binary64 and cannot carry 2^53 + 1",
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
  format_f32 = "R has only double numbers, no float form"
)

c_functions <- function(header_text) {
  hits <- regmatches(header_text, gregexpr("rm_uncertain_[a-z0-9_]+\\(", header_text))[[1L]]
  sort(unique(sub("\\($", "", sub("^rm_uncertain_", "", hits))))
}

# The names of the header that have neither an R function nor an exception.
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

test_that("each C function is in the R package or has a reason", {
  expect_identical(missing_from_r(read_header(), getNamespaceExports("ricemathuncertain")), character())
})

test_that("a package without one function fails the coverage check and names the function", {
  exports <- setdiff(getNamespaceExports("ricemathuncertain"), c("fit_gls", "weighted_mean_of"))
  expect_identical(missing_from_r(read_header(), exports), c("fit_gls", "weighted_mean_of"))
})

test_that("each exception names a C function of the header", {
  expect_true(all(names(exceptions) %in% c_functions(read_header())))
  expect_true(all(names(r_names) %in% c_functions(read_header())))
})
