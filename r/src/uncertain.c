/* .Call wrappers over the C library (capi/include/ricemath_uncertain.h).
 * A status other than 0 comes back to R as a length-one integer vector. The R code turns it
 * into an error condition. Handles are external pointers that free themselves when collected. */
#include <R.h>
#include <Rinternals.h>
#include <R_ext/Rdynload.h>
#include <math.h>
#include <string.h>

#include "ricemath_uncertain.h"

static SEXP handle_tag;

typedef int32_t (*unary_fn)(const rm_uncertain *, rm_uncertain **);
typedef int32_t (*binary_fn)(const rm_uncertain *, const rm_uncertain *, rm_uncertain **);
typedef int32_t (*read1_fn)(const rm_uncertain *, double *);
typedef int32_t (*read2_fn)(const rm_uncertain *, const rm_uncertain *, double *);

typedef struct {
    const char *name;
    unary_fn fn;
} unary_entry;
typedef struct {
    const char *name;
    binary_fn fn;
} binary_entry;
typedef struct {
    const char *name;
    read1_fn fn;
} read1_entry;
typedef struct {
    const char *name;
    read2_fn fn;
} read2_entry;

static const unary_entry UNARY[] = {
    {"neg", rm_uncertain_neg},         {"clone", rm_uncertain_clone},
    {"exp", rm_uncertain_exp},         {"exp2", rm_uncertain_exp2},
    {"exp_m1", rm_uncertain_exp_m1},   {"ln", rm_uncertain_ln},
    {"ln_1p", rm_uncertain_ln_1p},     {"log10", rm_uncertain_log10},
    {"log2", rm_uncertain_log2},       {"sqrt", rm_uncertain_sqrt},
    {"cbrt", rm_uncertain_cbrt},       {"sin", rm_uncertain_sin},
    {"cos", rm_uncertain_cos},         {"tan", rm_uncertain_tan},
    {"asin", rm_uncertain_asin},       {"acos", rm_uncertain_acos},
    {"atan", rm_uncertain_atan},       {"sinh", rm_uncertain_sinh},
    {"cosh", rm_uncertain_cosh},       {"tanh", rm_uncertain_tanh},
    {"asinh", rm_uncertain_asinh},     {"acosh", rm_uncertain_acosh},
    {"atanh", rm_uncertain_atanh},     {"abs", rm_uncertain_abs},
    {"erf", rm_uncertain_erf},         {"erfc", rm_uncertain_erfc},
    {"gamma", rm_uncertain_gamma},
};
static const binary_entry BINARY[] = {
    {"add", rm_uncertain_add},     {"sub", rm_uncertain_sub},     {"mul", rm_uncertain_mul},
    {"div", rm_uncertain_div},     {"pow", rm_uncertain_pow},     {"atan2", rm_uncertain_atan2},
    {"hypot", rm_uncertain_hypot},
};
static const read1_entry READ1[] = {
    {"nominal", rm_uncertain_nominal},
    {"std_dev", rm_uncertain_std_dev},
    {"variance", rm_uncertain_variance},
};
static const read2_entry READ2[] = {
    {"covariance", rm_uncertain_covariance},
    {"correlation", rm_uncertain_correlation},
    {"derivative", rm_uncertain_derivative},
};

#define COUNT(table) (sizeof(table) / sizeof((table)[0]))

static SEXP status_result(int32_t status)
{
    return Rf_ScalarInteger((int)status);
}

static void finalize_handle(SEXP ptr)
{
    rm_uncertain *h = (rm_uncertain *)R_ExternalPtrAddr(ptr);
    if (h != NULL) {
        rm_uncertain_free(h);
        R_ClearExternalPtr(ptr);
    }
}

static SEXP wrap_handle(rm_uncertain *h)
{
    SEXP ptr = PROTECT(R_MakeExternalPtr(h, handle_tag, R_NilValue));
    R_RegisterCFinalizerEx(ptr, finalize_handle, TRUE);
    UNPROTECT(1);
    return ptr;
}

static const rm_uncertain *get_handle(SEXP x)
{
    if (TYPEOF(x) != EXTPTRSXP || R_ExternalPtrTag(x) != handle_tag) {
        Rf_error("argument is not an uncertain number");
    }
    const rm_uncertain *h = (const rm_uncertain *)R_ExternalPtrAddr(x);
    if (h == NULL) {
        Rf_error("the uncertain number is no longer valid");
    }
    return h;
}

static double get_double(SEXP x, const char *what)
{
    if (!Rf_isReal(x) && !Rf_isInteger(x)) {
        Rf_error("%s must be a number", what);
    }
    if (XLENGTH(x) != 1) {
        Rf_error("%s must have length one", what);
    }
    return Rf_asReal(x);
}

static const char *get_name(SEXP x)
{
    if (!Rf_isString(x) || XLENGTH(x) != 1) {
        Rf_error("function name must be a single string");
    }
    return CHAR(STRING_ELT(x, 0));
}

static SEXP handle_or_status(int32_t status, rm_uncertain *out)
{
    if (status != RM_UNCERTAIN_OK) {
        return status_result(status);
    }
    return wrap_handle(out);
}

SEXP C_status_name(SEXP status)
{
    if (XLENGTH(status) != 1) {
        Rf_error("status must have length one");
    }
    return Rf_mkString(rm_uncertain_status_name((int32_t)Rf_asInteger(status)));
}

SEXP C_version(void)
{
    return Rf_mkString(rm_uncertain_version());
}

SEXP C_new(SEXP nominal, SEXP std_dev)
{
    rm_uncertain *out = NULL;
    int32_t status = rm_uncertain_new(get_double(nominal, "nominal"), get_double(std_dev, "std_dev"), &out);
    return handle_or_status(status, out);
}

SEXP C_exact(SEXP value)
{
    rm_uncertain *out = NULL;
    int32_t status = rm_uncertain_exact(get_double(value, "value"), &out);
    return handle_or_status(status, out);
}

SEXP C_unary(SEXP x, SEXP name)
{
    const char *want = get_name(name);
    const rm_uncertain *h = get_handle(x);
    for (size_t i = 0; i < COUNT(UNARY); i++) {
        if (strcmp(UNARY[i].name, want) == 0) {
            rm_uncertain *out = NULL;
            int32_t status = UNARY[i].fn(h, &out);
            return handle_or_status(status, out);
        }
    }
    Rf_error("unknown function: %s", want);
    return R_NilValue;
}

SEXP C_binary(SEXP a, SEXP b, SEXP name)
{
    const char *want = get_name(name);
    const rm_uncertain *ha = get_handle(a);
    const rm_uncertain *hb = get_handle(b);
    for (size_t i = 0; i < COUNT(BINARY); i++) {
        if (strcmp(BINARY[i].name, want) == 0) {
            rm_uncertain *out = NULL;
            int32_t status = BINARY[i].fn(ha, hb, &out);
            return handle_or_status(status, out);
        }
    }
    Rf_error("unknown function: %s", want);
    return R_NilValue;
}

SEXP C_log(SEXP x, SEXP base)
{
    rm_uncertain *out = NULL;
    int32_t status = rm_uncertain_log(get_handle(x), get_double(base, "base"), &out);
    return handle_or_status(status, out);
}

SEXP C_powf(SEXP x, SEXP exponent)
{
    rm_uncertain *out = NULL;
    int32_t status = rm_uncertain_powf(get_handle(x), get_double(exponent, "exponent"), &out);
    return handle_or_status(status, out);
}

SEXP C_powi(SEXP x, SEXP exponent)
{
    double e = get_double(exponent, "exponent");
    if (!(fabs(e) <= 2147483647.0) || e != floor(e)) {
        Rf_error("exponent must be a whole number that fits in 32 bits");
    }
    rm_uncertain *out = NULL;
    int32_t status = rm_uncertain_powi(get_handle(x), (int32_t)e, &out);
    return handle_or_status(status, out);
}

SEXP C_read1(SEXP x, SEXP name)
{
    const char *want = get_name(name);
    const rm_uncertain *h = get_handle(x);
    for (size_t i = 0; i < COUNT(READ1); i++) {
        if (strcmp(READ1[i].name, want) == 0) {
            double v = 0.0;
            int32_t status = READ1[i].fn(h, &v);
            return status == RM_UNCERTAIN_OK ? Rf_ScalarReal(v) : status_result(status);
        }
    }
    Rf_error("unknown function: %s", want);
    return R_NilValue;
}

SEXP C_read2(SEXP a, SEXP b, SEXP name)
{
    const char *want = get_name(name);
    const rm_uncertain *ha = get_handle(a);
    const rm_uncertain *hb = get_handle(b);
    for (size_t i = 0; i < COUNT(READ2); i++) {
        if (strcmp(READ2[i].name, want) == 0) {
            double v = 0.0;
            int32_t status = READ2[i].fn(ha, hb, &v);
            return status == RM_UNCERTAIN_OK ? Rf_ScalarReal(v) : status_result(status);
        }
    }
    Rf_error("unknown function: %s", want);
    return R_NilValue;
}

/* nominals: numeric vector of length n. cov: numeric matrix n by n. The result is a list of
 * handles, or a status. R stores a matrix by column, the C library reads it by row. */
SEXP C_correlated_values(SEXP nominals, SEXP cov)
{
    if (!Rf_isReal(nominals) || !Rf_isReal(cov)) {
        Rf_error("nominals and covariance must be numeric");
    }
    R_xlen_t n = XLENGTH(nominals);
    if (XLENGTH(cov) != n * n) {
        return status_result(RM_UNCERTAIN_DIMENSION_MISMATCH);
    }
    if (n == 0) {
        return Rf_allocVector(VECSXP, 0);
    }
    double *row_major = (double *)R_alloc((size_t)(n * n), sizeof(double));
    for (R_xlen_t i = 0; i < n; i++) {
        for (R_xlen_t j = 0; j < n; j++) {
            row_major[i * n + j] = REAL(cov)[j * n + i];
        }
    }
    rm_uncertain **outs = (rm_uncertain **)R_alloc((size_t)n, sizeof(rm_uncertain *));
    int32_t status = rm_uncertain_correlated_values(REAL(nominals), row_major, (size_t)n, outs);
    if (status != RM_UNCERTAIN_OK) {
        return status_result(status);
    }
    SEXP list = PROTECT(Rf_allocVector(VECSXP, n));
    for (R_xlen_t i = 0; i < n; i++) {
        SET_VECTOR_ELT(list, i, wrap_handle(outs[i]));
    }
    UNPROTECT(1);
    return list;
}

SEXP C_covariance_matrix(SEXP values)
{
    if (TYPEOF(values) != VECSXP) {
        Rf_error("values must be a list of uncertain numbers");
    }
    R_xlen_t n = XLENGTH(values);
    if (n == 0) {
        return Rf_allocMatrix(REALSXP, 0, 0);
    }
    rm_uncertain **hs = (rm_uncertain **)R_alloc((size_t)n, sizeof(rm_uncertain *));
    for (R_xlen_t i = 0; i < n; i++) {
        hs[i] = (rm_uncertain *)get_handle(VECTOR_ELT(values, i));
    }
    double *row_major = (double *)R_alloc((size_t)(n * n), sizeof(double));
    int32_t status = rm_uncertain_covariance_matrix(hs, (size_t)n, row_major);
    if (status != RM_UNCERTAIN_OK) {
        return status_result(status);
    }
    SEXP out = PROTECT(Rf_allocMatrix(REALSXP, (int)n, (int)n));
    for (R_xlen_t i = 0; i < n; i++) {
        for (R_xlen_t j = 0; j < n; j++) {
            REAL(out)[j * n + i] = row_major[i * n + j];
        }
    }
    UNPROTECT(1);
    return out;
}

typedef struct {
    SEXP fn;
    SEXP env;
    int failed;
    R_xlen_t n;
    const double *x;
    double result;
} mc_state;

/* Runs under R_ToplevelExec, so an R error cannot unwind through the C library. */
static void mc_call(void *data)
{
    mc_state *st = (mc_state *)data;
    SEXP args = PROTECT(Rf_allocVector(REALSXP, st->n));
    for (R_xlen_t i = 0; i < st->n; i++) {
        REAL(args)[i] = st->x[i];
    }
    SEXP call = PROTECT(Rf_lang2(st->fn, args));
    SEXP res = PROTECT(Rf_eval(call, st->env));
    if ((!Rf_isReal(res) && !Rf_isInteger(res)) || XLENGTH(res) != 1) {
        Rf_error("the function must return one number");
    }
    st->result = Rf_asReal(res);
    UNPROTECT(3);
}

static double mc_trampoline(const double *x, size_t n, void *user_data)
{
    mc_state *st = (mc_state *)user_data;
    if (st->failed) {
        return NAN;
    }
    st->n = (R_xlen_t)n;
    st->x = x;
    st->result = NAN;
    if (!R_ToplevelExec(mc_call, st)) {
        st->failed = 1;
        return NAN;
    }
    return st->result;
}

/* Returns a list(mean, std_dev, low, high, samples), a status, or the string "callback" when
 * the R function failed. */
SEXP C_monte_carlo(SEXP values, SEXP fn, SEXP samples, SEXP seed, SEXP env)
{
    if (TYPEOF(values) != VECSXP) {
        Rf_error("inputs must be a list of uncertain numbers");
    }
    if (!Rf_isFunction(fn)) {
        Rf_error("f must be a function");
    }
    double s = get_double(samples, "samples");
    double sd = get_double(seed, "seed");
    if (!(s >= 0.0) || s != floor(s) || s > 9007199254740992.0) {
        Rf_error("samples must be a whole number of zero or more");
    }
    if (!(sd >= 0.0) || sd != floor(sd) || sd > 9007199254740992.0) {
        Rf_error("seed must be a whole number of zero or more, and at most 2^53");
    }
    R_xlen_t n = XLENGTH(values);
    rm_uncertain **hs = (rm_uncertain **)R_alloc((size_t)(n > 0 ? n : 1), sizeof(rm_uncertain *));
    for (R_xlen_t i = 0; i < n; i++) {
        hs[i] = (rm_uncertain *)get_handle(VECTOR_ELT(values, i));
    }
    mc_state st = {fn, env, 0, 0, NULL, NAN};
    rm_uncertain_mc_result res = {0.0, 0.0, 0.0, 0.0, 0};
    int32_t status = rm_uncertain_monte_carlo(hs, (size_t)n, mc_trampoline, &st, (size_t)s, (uint64_t)sd, &res);
    if (st.failed) {
        return Rf_mkString("callback");
    }
    if (status != RM_UNCERTAIN_OK) {
        return status_result(status);
    }
    SEXP out = PROTECT(Rf_allocVector(VECSXP, 5));
    SEXP names = PROTECT(Rf_allocVector(STRSXP, 5));
    const char *labels[5] = {"mean", "std_dev", "low", "high", "samples"};
    for (int i = 0; i < 5; i++) {
        SET_STRING_ELT(names, i, Rf_mkChar(labels[i]));
    }
    SET_VECTOR_ELT(out, 0, Rf_ScalarReal(res.mean));
    SET_VECTOR_ELT(out, 1, Rf_ScalarReal(res.std_dev));
    SET_VECTOR_ELT(out, 2, Rf_ScalarReal(res.low));
    SET_VECTOR_ELT(out, 3, Rf_ScalarReal(res.high));
    SET_VECTOR_ELT(out, 4, Rf_ScalarReal((double)res.samples));
    Rf_setAttrib(out, R_NamesSymbol, names);
    UNPROTECT(2);
    return out;
}


/* ---- Fits and weighted means. Vectors are R doubles; a matrix arrives as a column-major
 * R matrix and is turned into row-major for the C library. A length mismatch gives status 2. */
#define MISMATCH status_result(RM_UNCERTAIN_DIMENSION_MISMATCH)

static const double *vec_arg(SEXP x, const char *what)
{
    if (!Rf_isReal(x)) {
        Rf_error("%s must be a numeric vector", what);
    }
    return REAL(x);
}

/* NULL gives NULL; a numeric vector must have n elements (else *bad is set). */
static const double *opt_vec(SEXP x, R_xlen_t n, int *bad, const char *what)
{
    if (x == R_NilValue) {
        return NULL;
    }
    if (!Rf_isReal(x)) {
        Rf_error("%s must be a numeric vector or NULL", what);
    }
    if (XLENGTH(x) != n) {
        *bad = 1;
    }
    return REAL(x);
}

static double *rowmajor(SEXP m, R_xlen_t rows, R_xlen_t cols, int *bad, const char *what)
{
    if (!Rf_isReal(m)) {
        Rf_error("%s must be a numeric matrix", what);
    }
    if (XLENGTH(m) != rows * cols) {
        *bad = 1;
        return NULL;
    }
    double *out = (double *)R_alloc((size_t)(rows * cols > 0 ? rows * cols : 1), sizeof(double));
    for (R_xlen_t i = 0; i < rows; i++) {
        for (R_xlen_t j = 0; j < cols; j++) {
            out[i * cols + j] = REAL(m)[j * rows + i];
        }
    }
    return out;
}

static SEXP colmajor(const double *a, R_xlen_t rows, R_xlen_t cols)
{
    SEXP out = PROTECT(Rf_allocMatrix(REALSXP, (int)rows, (int)cols));
    for (R_xlen_t i = 0; i < rows; i++) {
        for (R_xlen_t j = 0; j < cols; j++) {
            REAL(out)[j * rows + i] = a[i * cols + j];
        }
    }
    UNPROTECT(1);
    return out;
}

static SEXP real_vec(const double *a, R_xlen_t n)
{
    SEXP out = PROTECT(Rf_allocVector(REALSXP, n));
    for (R_xlen_t i = 0; i < n; i++) {
        REAL(out)[i] = a[i];
    }
    UNPROTECT(1);
    return out;
}

/* A named list; the items are already protected by the caller (they are unprotected here). */
static SEXP named_list(int n, const char *const *labels, SEXP *items)
{
    SEXP out = PROTECT(Rf_allocVector(VECSXP, n));
    SEXP names = PROTECT(Rf_allocVector(STRSXP, n));
    for (int i = 0; i < n; i++) {
        SET_VECTOR_ELT(out, i, items[i]);
        SET_STRING_ELT(names, i, Rf_mkChar(labels[i]));
    }
    Rf_setAttrib(out, R_NamesSymbol, names);
    UNPROTECT(2);
    return out;
}

static int get_flag(SEXP x, const char *what)
{
    if (Rf_isLogical(x) && XLENGTH(x) == 1 && LOGICAL(x)[0] != NA_LOGICAL) {
        return LOGICAL(x)[0] != 0;
    }
    return (int)get_double(x, what) != 0;
}

/* Result of a line fit: list(params, cov, <extra items>). */
static SEXP fit_result(const double *params, const double *cov, R_xlen_t p, const char *const *labels,
                       SEXP *extra, int n_extra)
{
    const char *all_labels[8];
    SEXP items[8];
    SEXP keep[8];
    all_labels[0] = "params";
    all_labels[1] = "cov";
    items[0] = keep[0] = PROTECT(real_vec(params, p));
    items[1] = keep[1] = PROTECT(colmajor(cov, p, p));
    for (int i = 0; i < n_extra; i++) {
        all_labels[2 + i] = labels[i];
        items[2 + i] = extra[i];
    }
    SEXP out = named_list(2 + n_extra, all_labels, items);
    UNPROTECT(2);
    return out;
}

static SEXP stats_items(const rm_uncertain_fit_stats *st, const double *params, const double *cov, R_xlen_t p)
{
    static const char *const labels[] = {"chi2", "dof", "scale"};
    SEXP extra[3];
    extra[0] = PROTECT(Rf_ScalarReal(st->chi2));
    extra[1] = PROTECT(Rf_ScalarReal((double)st->dof));
    extra[2] = PROTECT(Rf_ScalarReal(st->scale));
    SEXP out = fit_result(params, cov, p, labels, extra, 3);
    UNPROTECT(3);
    return out;
}

SEXP C_fit_line_weighted(SEXP x, SEXP y, SEXP sy, SEXP scale)
{
    R_xlen_t n = XLENGTH(x);
    int bad = 0;
    const double *px = vec_arg(x, "x");
    const double *py = opt_vec(y, n, &bad, "y");
    const double *ps = opt_vec(sy, n, &bad, "sy");
    if (bad || !py || !ps) {
        return MISMATCH;
    }
    double params[2], cov[4];
    rm_uncertain_fit_stats st;
    int32_t status = rm_uncertain_fit_line_weighted(px, py, ps, (size_t)n, get_flag(scale, "scale"), params, cov, &st);
    return status == RM_UNCERTAIN_OK ? stats_items(&st, params, cov, 2) : status_result(status);
}

SEXP C_fit_line_york(SEXP x, SEXP y, SEXP sx, SEXP sy, SEXP rho, SEXP scale)
{
    R_xlen_t n = XLENGTH(x);
    int bad = 0;
    const double *px = vec_arg(x, "x");
    const double *py = opt_vec(y, n, &bad, "y");
    const double *psx = opt_vec(sx, n, &bad, "sx");
    const double *psy = opt_vec(sy, n, &bad, "sy");
    const double *pr = opt_vec(rho, n, &bad, "rho");
    if (bad || !py || !psx || !psy) {
        return MISMATCH;
    }
    double params[2], cov[4];
    rm_uncertain_fit_stats st;
    int32_t status = rm_uncertain_fit_line_york(px, py, psx, psy, pr, (size_t)n, get_flag(scale, "scale"), params, cov, &st);
    return status == RM_UNCERTAIN_OK ? stats_items(&st, params, cov, 2) : status_result(status);
}

SEXP C_fit_polynomial(SEXP x, SEXP y, SEXP sy, SEXP degree, SEXP scale)
{
    R_xlen_t n = XLENGTH(x);
    double d = get_double(degree, "degree");
    if (!(d >= 0.0) || d != floor(d) || d > 1000.0) {
        Rf_error("degree must be a whole number from 0 to 1000");
    }
    size_t p = (size_t)d + 1;
    int bad = 0;
    const double *px = vec_arg(x, "x");
    const double *py = opt_vec(y, n, &bad, "y");
    const double *ps = opt_vec(sy, n, &bad, "sy");
    if (bad || !py || !ps) {
        return MISMATCH;
    }
    size_t wlen = 0;
    rm_uncertain_fit_work_len_normal(p, &wlen);
    double *work = (double *)R_alloc(wlen > 0 ? wlen : 1, sizeof(double));
    double *params = (double *)R_alloc(p, sizeof(double));
    double *cov = (double *)R_alloc(p * p, sizeof(double));
    rm_uncertain_fit_stats st;
    int32_t status = rm_uncertain_fit_polynomial(px, py, ps, (size_t)n, (size_t)d, get_flag(scale, "scale"), params, cov, work, wlen, &st);
    return status == RM_UNCERTAIN_OK ? stats_items(&st, params, cov, (R_xlen_t)p) : status_result(status);
}

SEXP C_fit_linear_model(SEXP design, SEXP y, SEXP sy, SEXP scale)
{
    SEXP dim = Rf_getAttrib(design, R_DimSymbol);
    if (!Rf_isReal(design) || Rf_length(dim) != 2) {
        Rf_error("design must be a numeric matrix");
    }
    R_xlen_t n = INTEGER(dim)[0], p = INTEGER(dim)[1];
    int bad = 0;
    double *rm = rowmajor(design, n, p, &bad, "design");
    const double *py = opt_vec(y, n, &bad, "y");
    const double *ps = opt_vec(sy, n, &bad, "sy");
    if (bad || !py || !ps) {
        return MISMATCH;
    }
    size_t wlen = 0;
    rm_uncertain_fit_work_len_normal((size_t)p, &wlen);
    double *work = (double *)R_alloc(wlen > 0 ? wlen : 1, sizeof(double));
    double *params = (double *)R_alloc((size_t)(p > 0 ? p : 1), sizeof(double));
    double *cov = (double *)R_alloc((size_t)(p * p > 0 ? p * p : 1), sizeof(double));
    rm_uncertain_fit_stats st;
    int32_t status = rm_uncertain_fit_linear_model(rm, (size_t)p, py, ps, (size_t)n, get_flag(scale, "scale"), params, cov, work, wlen, &st);
    return status == RM_UNCERTAIN_OK ? stats_items(&st, params, cov, p) : status_result(status);
}

SEXP C_fit_gls(SEXP design, SEXP y, SEXP cov_y, SEXP scale)
{
    SEXP dim = Rf_getAttrib(design, R_DimSymbol);
    if (!Rf_isReal(design) || Rf_length(dim) != 2) {
        Rf_error("design must be a numeric matrix");
    }
    R_xlen_t n = INTEGER(dim)[0], p = INTEGER(dim)[1];
    int bad = 0;
    double *rm = rowmajor(design, n, p, &bad, "design");
    const double *py = opt_vec(y, n, &bad, "y");
    double *rc = rowmajor(cov_y, n, n, &bad, "cov_y");
    if (bad || !py) {
        return MISMATCH;
    }
    size_t wlen = 0;
    rm_uncertain_fit_work_len_gls((size_t)n, (size_t)p, &wlen);
    double *work = (double *)R_alloc(wlen > 0 ? wlen : 1, sizeof(double));
    double *params = (double *)R_alloc((size_t)(p > 0 ? p : 1), sizeof(double));
    double *cov = (double *)R_alloc((size_t)(p * p > 0 ? p * p : 1), sizeof(double));
    rm_uncertain_fit_stats st;
    int32_t status = rm_uncertain_fit_gls(rm, (size_t)p, py, rc, (size_t)n, get_flag(scale, "scale"), params, cov, work, wlen, &st);
    return status == RM_UNCERTAIN_OK ? stats_items(&st, params, cov, p) : status_result(status);
}

SEXP C_line_predict(SEXP params, SEXP cov, SEXP x)
{
    int bad = 0;
    const double *pp = opt_vec(params, 2, &bad, "params");
    double *rc = rowmajor(cov, 2, 2, &bad, "cov");
    if (bad || !pp) {
        return MISMATCH;
    }
    double value = 0.0, sd = 0.0;
    int32_t status = rm_uncertain_line_predict(pp, rc, get_double(x, "x"), &value, &sd);
    if (status != RM_UNCERTAIN_OK) {
        return status_result(status);
    }
    static const char *const labels[] = {"value", "std_dev"};
    SEXP items[2];
    items[0] = PROTECT(Rf_ScalarReal(value));
    items[1] = PROTECT(Rf_ScalarReal(sd));
    SEXP out = named_list(2, labels, items);
    UNPROTECT(2);
    return out;
}

SEXP C_fit_parameters(SEXP params, SEXP cov)
{
    R_xlen_t p = XLENGTH(params);
    int bad = 0;
    const double *pp = vec_arg(params, "params");
    double *rc = rowmajor(cov, p, p, &bad, "cov");
    if (bad) {
        return MISMATCH;
    }
    if (p == 0) {
        return Rf_allocVector(VECSXP, 0);
    }
    rm_uncertain **outs = (rm_uncertain **)R_alloc((size_t)p, sizeof(rm_uncertain *));
    int32_t status = rm_uncertain_fit_parameters(pp, rc, (size_t)p, outs);
    if (status != RM_UNCERTAIN_OK) {
        return status_result(status);
    }
    SEXP list = PROTECT(Rf_allocVector(VECSXP, p));
    for (R_xlen_t i = 0; i < p; i++) {
        SET_VECTOR_ELT(list, i, wrap_handle(outs[i]));
    }
    UNPROTECT(1);
    return list;
}

static SEXP combine_items(const rm_uncertain_combine_result *r)
{
    static const char *const labels[] = {"mean", "u_internal", "chi2", "dof", "birge_ratio", "u_external"};
    SEXP items[6];
    items[0] = PROTECT(Rf_ScalarReal(r->mean));
    items[1] = PROTECT(Rf_ScalarReal(r->u_internal));
    items[2] = PROTECT(Rf_ScalarReal(r->chi2));
    items[3] = PROTECT(Rf_ScalarReal((double)r->dof));
    items[4] = PROTECT(Rf_ScalarReal(r->birge_ratio));
    items[5] = PROTECT(Rf_ScalarReal(r->u_external));
    SEXP out = named_list(6, labels, items);
    UNPROTECT(6);
    return out;
}

/* scaled: 0 quotes u_internal * birge_ratio, 1 quotes u_internal * max(1, birge_ratio). */
SEXP C_weighted_mean(SEXP values, SEXP u, SEXP scaled)
{
    R_xlen_t n = XLENGTH(values);
    int bad = 0;
    const double *pv = vec_arg(values, "values");
    const double *pu = opt_vec(u, n, &bad, "u");
    if (bad || !pu) {
        return MISMATCH;
    }
    rm_uncertain_combine_result r;
    int32_t status = get_flag(scaled, "scaled") ? rm_uncertain_weighted_mean_scaled(pv, pu, (size_t)n, &r)
                                                : rm_uncertain_weighted_mean(pv, pu, (size_t)n, &r);
    return status == RM_UNCERTAIN_OK ? combine_items(&r) : status_result(status);
}

SEXP C_weighted_mean_correlated(SEXP values, SEXP cov)
{
    R_xlen_t n = XLENGTH(values);
    int bad = 0;
    const double *pv = vec_arg(values, "values");
    double *rc = rowmajor(cov, n, n, &bad, "cov");
    if (bad) {
        return MISMATCH;
    }
    size_t wlen = 0;
    rm_uncertain_combine_work_len((size_t)n, &wlen);
    double *work = (double *)R_alloc(wlen > 0 ? wlen : 1, sizeof(double));
    rm_uncertain_combine_result r;
    int32_t status = rm_uncertain_weighted_mean_correlated(pv, rc, (size_t)n, work, wlen, &r);
    return status == RM_UNCERTAIN_OK ? combine_items(&r) : status_result(status);
}

SEXP C_weights_of_mean(SEXP u)
{
    R_xlen_t n = XLENGTH(u);
    const double *pu = vec_arg(u, "u");
    double *w = (double *)R_alloc((size_t)(n > 0 ? n : 1), sizeof(double));
    int32_t status = rm_uncertain_weights_of_mean(pu, (size_t)n, w);
    return status == RM_UNCERTAIN_OK ? real_vec(w, n) : status_result(status);
}

SEXP C_agrees_within(SEXP a, SEXP ua, SEXP b, SEXP ub, SEXP correlation, SEXP k)
{
    int32_t agrees = 0;
    int32_t status = rm_uncertain_agrees_within(get_double(a, "a"), get_double(ua, "u_a"), get_double(b, "b"),
                                                get_double(ub, "u_b"), get_double(correlation, "correlation"),
                                                get_double(k, "k"), &agrees);
    return status == RM_UNCERTAIN_OK ? Rf_ScalarLogical(agrees != 0) : status_result(status);
}

/* Returns list(kind = integer, low, high); the R side names the kind and turns NaN into NA. */
static SEXP ratio_items(const rm_uncertain_ratio_result *r)
{
    static const char *const labels[] = {"kind", "low", "high"};
    SEXP items[3];
    items[0] = PROTECT(Rf_ScalarInteger((int)r->kind));
    items[1] = PROTECT(Rf_ScalarReal(r->low));
    items[2] = PROTECT(Rf_ScalarReal(r->high));
    SEXP out = named_list(3, labels, items);
    UNPROTECT(3);
    return out;
}

SEXP C_ratio_interval(SEXP a, SEXP ua, SEXP b, SEXP ub, SEXP correlation, SEXP k)
{
    rm_uncertain_ratio_result r;
    int32_t status = rm_uncertain_ratio_interval(get_double(a, "a"), get_double(ua, "u_a"), get_double(b, "b"),
                                                 get_double(ub, "u_b"), get_double(correlation, "correlation"),
                                                 get_double(k, "k"), &r);
    return status == RM_UNCERTAIN_OK ? ratio_items(&r) : status_result(status);
}

SEXP C_ratio_interval_of(SEXP a, SEXP b, SEXP k)
{
    rm_uncertain_ratio_result r;
    int32_t status = rm_uncertain_ratio_interval_of(get_handle(a), get_handle(b), get_double(k, "k"), &r);
    return status == RM_UNCERTAIN_OK ? ratio_items(&r) : status_result(status);
}

/* Returns list(value = handle, stats = list). */
SEXP C_weighted_mean_of(SEXP values)
{
    if (TYPEOF(values) != VECSXP) {
        Rf_error("values must be a list of uncertain numbers");
    }
    R_xlen_t n = XLENGTH(values);
    const rm_uncertain **hs = (const rm_uncertain **)R_alloc((size_t)(n > 0 ? n : 1), sizeof(rm_uncertain *));
    for (R_xlen_t i = 0; i < n; i++) {
        hs[i] = get_handle(VECTOR_ELT(values, i));
    }
    rm_uncertain *out = NULL;
    rm_uncertain_combine_result r;
    int32_t status = rm_uncertain_weighted_mean_of(hs, (size_t)n, &out, &r);
    if (status != RM_UNCERTAIN_OK) {
        return status_result(status);
    }
    static const char *const labels[] = {"value", "stats"};
    SEXP items[2];
    items[0] = PROTECT(wrap_handle(out));
    items[1] = PROTECT(combine_items(&r));
    SEXP res = named_list(2, labels, items);
    UNPROTECT(2);
    return res;
}

/* ---- Line fits with scatter. x, y, sx, sy have n points; rho may be NULL. */
typedef struct {
    R_xlen_t n;
    const double *x, *y, *sx, *sy, *rho;
    int bad;
} line_data;

static line_data line_args(SEXP x, SEXP y, SEXP sx, SEXP sy, SEXP rho)
{
    line_data d;
    d.n = XLENGTH(x);
    d.bad = 0;
    d.x = vec_arg(x, "x");
    d.y = opt_vec(y, d.n, &d.bad, "y");
    d.sx = opt_vec(sx, d.n, &d.bad, "sx");
    d.sy = opt_vec(sy, d.n, &d.bad, "sy");
    d.rho = opt_vec(rho, d.n, &d.bad, "rho");
    if (!d.y || !d.sx || !d.sy) {
        d.bad = 1;
    }
    return d;
}

SEXP C_fit_line_bces(SEXP x, SEXP y, SEXP sx, SEXP sy, SEXP rho, SEXP line)
{
    line_data d = line_args(x, y, sx, sy, rho);
    if (d.bad) {
        return MISMATCH;
    }
    double params[2], cov[4];
    rm_uncertain_bces_stats st;
    int32_t status = rm_uncertain_fit_line_bces(d.x, d.y, d.sx, d.sy, d.rho, (size_t)d.n, (int32_t)get_double(line, "line"), params, cov, &st);
    if (status != RM_UNCERTAIN_OK) {
        return status_result(status);
    }
    static const char *const labels[] = {"mean_x", "mean_y", "intrinsic_variance"};
    SEXP extra[3];
    extra[0] = PROTECT(Rf_ScalarReal(st.mean_x));
    extra[1] = PROTECT(Rf_ScalarReal(st.mean_y));
    extra[2] = PROTECT(Rf_ScalarReal(st.intrinsic_variance));
    SEXP out = fit_result(params, cov, 2, labels, extra, 3);
    UNPROTECT(3);
    return out;
}

/* which: 0 chi2, 1 ln likelihood. */
SEXP C_line_score(SEXP x, SEXP y, SEXP sx, SEXP sy, SEXP rho, SEXP params, SEXP intrinsic_sd, SEXP which)
{
    line_data d = line_args(x, y, sx, sy, rho);
    int bad = d.bad;
    const double *pp = opt_vec(params, 2, &bad, "params");
    if (bad || !pp) {
        return MISMATCH;
    }
    double out = 0.0;
    double s = get_double(intrinsic_sd, "intrinsic_sd");
    int32_t status = get_flag(which, "which")
                         ? rm_uncertain_line_ln_likelihood(d.x, d.y, d.sx, d.sy, d.rho, (size_t)d.n, pp, s, &out)
                         : rm_uncertain_line_chi2(d.x, d.y, d.sx, d.sy, d.rho, (size_t)d.n, pp, s, &out);
    return status == RM_UNCERTAIN_OK ? Rf_ScalarReal(out) : status_result(status);
}

static SEXP scatter_items(const rm_uncertain_line_scatter_fit *f, const double *params, const double *cov)
{
    static const char *const labels[] = {"intrinsic_sd", "chi2", "dof"};
    SEXP extra[3];
    extra[0] = PROTECT(Rf_ScalarReal(f->intrinsic_sd));
    extra[1] = PROTECT(Rf_ScalarReal(f->chi2));
    extra[2] = PROTECT(Rf_ScalarReal((double)f->dof));
    SEXP out = fit_result(params, cov, 2, labels, extra, 3);
    UNPROTECT(3);
    return out;
}

/* target: NULL for the fit with chi2 per dof 1, else the chi2 target. */
SEXP C_fit_line_scatter(SEXP x, SEXP y, SEXP sx, SEXP sy, SEXP rho, SEXP target)
{
    line_data d = line_args(x, y, sx, sy, rho);
    if (d.bad) {
        return MISMATCH;
    }
    double params[2], cov[4];
    rm_uncertain_line_scatter_fit f;
    int32_t status = target == R_NilValue
                         ? rm_uncertain_fit_line_scatter(d.x, d.y, d.sx, d.sy, d.rho, (size_t)d.n, params, cov, &f)
                         : rm_uncertain_line_scatter_at_chi2(d.x, d.y, d.sx, d.sy, d.rho, (size_t)d.n,
                                                             get_double(target, "target_chi2"), params, cov, &f);
    return status == RM_UNCERTAIN_OK ? scatter_items(&f, params, cov) : status_result(status);
}

SEXP C_fit_line_scatter_ml(SEXP x, SEXP y, SEXP sx, SEXP sy, SEXP rho)
{
    line_data d = line_args(x, y, sx, sy, rho);
    if (d.bad) {
        return MISMATCH;
    }
    double params[2], cov[4];
    rm_uncertain_line_scatter_ml_fit f;
    int32_t status = rm_uncertain_fit_line_scatter_ml(d.x, d.y, d.sx, d.sy, d.rho, (size_t)d.n, params, cov, &f);
    if (status != RM_UNCERTAIN_OK) {
        return status_result(status);
    }
    static const char *const labels[] = {"intrinsic_sd", "intrinsic_variance", "intrinsic_variance_sd", "ln_likelihood"};
    SEXP extra[4];
    extra[0] = PROTECT(Rf_ScalarReal(f.intrinsic_sd));
    extra[1] = PROTECT(Rf_ScalarReal(f.intrinsic_variance));
    extra[2] = PROTECT(Rf_ScalarReal(f.intrinsic_variance_sd));
    extra[3] = PROTECT(Rf_ScalarReal(f.ln_likelihood));
    SEXP out = fit_result(params, cov, 2, labels, extra, 4);
    UNPROTECT(4);
    return out;
}

/* upper: NULL or a logical vector; options: numeric(5) = components, burn_in, samples, thin, seed;
 * keep_chain: nonzero returns the chain (3 columns). */
SEXP C_fit_line_bayes(SEXP x, SEXP y, SEXP sx, SEXP sy, SEXP rho, SEXP upper, SEXP options, SEXP keep_chain)
{
    line_data d = line_args(x, y, sx, sy, rho);
    if (d.bad) {
        return MISMATCH;
    }
    if (!Rf_isReal(options) || XLENGTH(options) != 5) {
        Rf_error("options must be five numbers");
    }
    for (int i = 0; i < 5; i++) {
        double v = REAL(options)[i];
        if (!(v >= 0.0) || v != floor(v) || v > 9007199254740992.0) {
            Rf_error("each option must be a whole number of zero or more, and at most 2^53");
        }
    }
    uint8_t *up = NULL;
    if (upper != R_NilValue) {
        if (!Rf_isLogical(upper)) {
            Rf_error("upper_limit must be a logical vector or NULL");
        }
        if (XLENGTH(upper) != d.n) {
            return MISMATCH;
        }
        up = (uint8_t *)R_alloc((size_t)(d.n > 0 ? d.n : 1), 1);
        for (R_xlen_t i = 0; i < d.n; i++) {
            up[i] = LOGICAL(upper)[i] == 1;
        }
    }
    rm_uncertain_line_bayes_options o;
    o.components = (size_t)REAL(options)[0];
    o.burn_in = (size_t)REAL(options)[1];
    o.samples = (size_t)REAL(options)[2];
    o.thin = (size_t)REAL(options)[3];
    o.seed = (uint64_t)REAL(options)[4];
    size_t wlen = 0;
    int32_t status = rm_uncertain_line_bayes_work_len((size_t)d.n, o.components, &wlen);
    if (status != RM_UNCERTAIN_OK) {
        return status_result(status);
    }
    double *work = (double *)R_alloc(wlen > 0 ? wlen : 1, sizeof(double));
    int chain_wanted = get_flag(keep_chain, "keep_chain");
    size_t clen = chain_wanted ? 3 * o.samples : 0;
    double *chain = chain_wanted ? (double *)R_alloc(clen > 0 ? clen : 1, sizeof(double)) : NULL;
    double params[2], cov[4];
    rm_uncertain_line_bayes_fit f;
    status = rm_uncertain_fit_line_bayes(d.x, d.y, d.sx, d.sy, d.rho, up, (size_t)d.n, &o, work, wlen, chain, clen, params, cov, &f);
    if (status != RM_UNCERTAIN_OK) {
        return status_result(status);
    }
    static const char *const labels[] = {"scatter_mean", "scatter_sd", "samples", "chain"};
    SEXP extra[4];
    extra[0] = PROTECT(Rf_ScalarReal(f.scatter_mean));
    extra[1] = PROTECT(Rf_ScalarReal(f.scatter_sd));
    extra[2] = PROTECT(Rf_ScalarReal((double)f.samples));
    extra[3] = PROTECT(chain_wanted ? colmajor(chain, (R_xlen_t)f.samples, 3) : R_NilValue);
    SEXP out = fit_result(params, cov, 2, labels, extra, 4);
    UNPROTECT(4);
    return out;
}

static SEXP C_parse(SEXP text, SEXP implied)
{
    if (TYPEOF(text) != STRSXP || XLENGTH(text) != 1 || STRING_ELT(text, 0) == NA_STRING) {
        Rf_error("text must be one non-missing string");
    }
    const char *bytes = Rf_translateCharUTF8(STRING_ELT(text, 0));
    double value = 0.0, uncertainty = 0.0;
    int32_t status = rm_uncertain_parse((const uint8_t *)bytes, strlen(bytes),
        get_flag(implied, "implied_last_digit"), &value, &uncertainty, NULL, NULL);
    if (status != RM_UNCERTAIN_OK) { return status_result(status); }
    SEXP out = PROTECT(Rf_allocVector(REALSXP, 2));
    REAL(out)[0] = value;
    REAL(out)[1] = uncertainty;
    UNPROTECT(1);
    return out;
}

static const R_CallMethodDef CALL_METHODS[] = {
    {"C_parse", (DL_FUNC)&C_parse, 2},
    {"C_status_name", (DL_FUNC)&C_status_name, 1},
    {"C_version", (DL_FUNC)&C_version, 0},
    {"C_new", (DL_FUNC)&C_new, 2},
    {"C_exact", (DL_FUNC)&C_exact, 1},
    {"C_unary", (DL_FUNC)&C_unary, 2},
    {"C_binary", (DL_FUNC)&C_binary, 3},
    {"C_log", (DL_FUNC)&C_log, 2},
    {"C_powf", (DL_FUNC)&C_powf, 2},
    {"C_powi", (DL_FUNC)&C_powi, 2},
    {"C_read1", (DL_FUNC)&C_read1, 2},
    {"C_read2", (DL_FUNC)&C_read2, 3},
    {"C_correlated_values", (DL_FUNC)&C_correlated_values, 2},
    {"C_covariance_matrix", (DL_FUNC)&C_covariance_matrix, 1},
    {"C_monte_carlo", (DL_FUNC)&C_monte_carlo, 5},
    {"C_fit_line_weighted", (DL_FUNC)&C_fit_line_weighted, 4},
    {"C_fit_line_york", (DL_FUNC)&C_fit_line_york, 6},
    {"C_fit_polynomial", (DL_FUNC)&C_fit_polynomial, 5},
    {"C_fit_linear_model", (DL_FUNC)&C_fit_linear_model, 4},
    {"C_fit_gls", (DL_FUNC)&C_fit_gls, 4},
    {"C_line_predict", (DL_FUNC)&C_line_predict, 3},
    {"C_fit_parameters", (DL_FUNC)&C_fit_parameters, 2},
    {"C_weighted_mean", (DL_FUNC)&C_weighted_mean, 3},
    {"C_weighted_mean_correlated", (DL_FUNC)&C_weighted_mean_correlated, 2},
    {"C_weights_of_mean", (DL_FUNC)&C_weights_of_mean, 1},
    {"C_agrees_within", (DL_FUNC)&C_agrees_within, 6},
    {"C_ratio_interval", (DL_FUNC)&C_ratio_interval, 6},
    {"C_ratio_interval_of", (DL_FUNC)&C_ratio_interval_of, 3},
    {"C_weighted_mean_of", (DL_FUNC)&C_weighted_mean_of, 1},
    {"C_fit_line_bces", (DL_FUNC)&C_fit_line_bces, 6},
    {"C_line_score", (DL_FUNC)&C_line_score, 8},
    {"C_fit_line_scatter", (DL_FUNC)&C_fit_line_scatter, 6},
    {"C_fit_line_scatter_ml", (DL_FUNC)&C_fit_line_scatter_ml, 5},
    {"C_fit_line_bayes", (DL_FUNC)&C_fit_line_bayes, 8},
    {NULL, NULL, 0},
};

void R_init_ricemathuncertain(DllInfo *dll)
{
    handle_tag = Rf_install("ricemath_uncertain_handle");
    R_registerRoutines(dll, NULL, CALL_METHODS, NULL, NULL);
    R_useDynamicSymbols(dll, FALSE);
}
