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

static const R_CallMethodDef CALL_METHODS[] = {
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
    {NULL, NULL, 0},
};

void R_init_ricemathuncertain(DllInfo *dll)
{
    handle_tag = Rf_install("ricemath_uncertain_handle");
    R_registerRoutines(dll, NULL, CALL_METHODS, NULL, NULL);
    R_useDynamicSymbols(dll, FALSE);
}
