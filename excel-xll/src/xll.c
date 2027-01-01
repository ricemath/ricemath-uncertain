#include "xll_abi.h"
#include "ricemath_uncertain.h"
#include <stdint.h>
#include <stdatomic.h>
#include <minwindef.h>
#include <libloaderapi.h>
#include <float.h>
#include <math.h>
#include <stdlib.h>
#include <string.h>
static excel12_fn excel;
static _Thread_local XLOPER12 result;
static XLOPER12 *error_result(int32_t error) {
    result.xltype = xltypeErr; result.val.err = error; return &result;
}
static XLOPER12 text(const char *source, XCHAR *buffer) {
    size_t length = strlen(source);
    if (length > 255) { length = 255; }
    buffer[0] = (XCHAR)length;
    for (size_t i = 0; i < length; ++i) { buffer[i + 1] = (unsigned char)source[i]; }
    XLOPER12 value = {.val.str = buffer, .xltype = xltypeStr}; return value;
}
static void release(XLOPER12 *value) {
    XLOPER12 *args[] = {value}; (void)excel(xlFree, NULL, 1, args);
}
static int register_udf(const XLOPER12 *module, const char *symbol, const char *id, const char *type, const char *help) {
    XCHAR buffers[9][256];
    XLOPER12 values[] = {*module, text(symbol, buffers[0]), text(type, buffers[1]),
        text(id, buffers[2]), text("a,b", buffers[3]), {.val.num = 1, .xltype = xltypeNum},
        text("ricemath uncertain", buffers[4]), text("", buffers[5]), text("", buffers[6]), text(help, buffers[7]),
        text("First uncertain value, in its original units; no numeric range restriction.", buffers[8]), {.val.num = 0, .xltype = xltypeNum}};
    XCHAR last[256]; values[11] = text("Second uncertain value, in its original units; no numeric range restriction.", last);
    XLOPER12 *args[12]; for (size_t i = 0; i < 12; ++i) { args[i] = &values[i]; }
    XLOPER12 registered = {0};
    int status = excel(xlfRegister, &registered, 12, args);
    int ok = status == xlretSuccess && registered.xltype == xltypeNum;
    if ((registered.xltype & xlbitXLFree) != 0) { release(&registered); }
    return ok;
}
#define type_pair "QQQ$"
#define type_unary "QQ$"
#define type_matrix "QQ$"
#define type_correlated "QQQ$"
#define type_binary "QQQ$"
#define type_real_power "QQQ$"
#define type_whole_power "QQQ$"
#define type_scalar "QQ$"
#define type_combine "QQQ$"
#define type_weights "QQ$"
#define type_agree "QQQ$"
#define type_ratio "QQQ$"
XLL_EXPORT int WINAPI xlAutoOpen(void) {
    union { FARPROC raw; excel12_fn call; } callback = {.raw = GetProcAddress(GetModuleHandleW(NULL), "MdCallBack12")};
    excel = callback.call; if (excel == NULL) { return 0; }
    XLOPER12 module = {0}; if (excel(xlGetName, &module, 0, NULL) != xlretSuccess) { return 0; }
    int ok = 1;
#define UDF(name, id, shape, help) ok &= register_udf(&module, "xll_" #name, "UNCERTAIN." #id, type_##shape, help);
#include "udf_list.h"
#undef UDF
    release(&module); return ok;
}
XLL_EXPORT int WINAPI xlAutoClose(void) { return 1; }
XLL_EXPORT XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action) {
    static _Thread_local XCHAR buffer[256];
    if (action == NULL || !((action->xltype == xltypeInt && action->val.w == 1) ||
        (action->xltype == xltypeNum && action->val.num == 1))) { return error_result(xlerrValue); }
    result = text("ricemath uncertain", buffer); return &result;
}
typedef struct { double identity; rm_uncertain *value; } input;
typedef struct { input *entries; size_t count; size_t capacity; } inputs;
static int32_t term(inputs *pool, double identity, double coefficient, rm_uncertain **out) {
    size_t i = 0;
    while (i < pool->count && pool->entries[i].identity != identity) { ++i; }
    if (i == pool->count) {
        if (i >= pool->capacity) { return RM_UNCERTAIN_DIMENSION_MISMATCH; }
        int32_t status = rm_uncertain_new(0, 1, &pool->entries[i].value);
        if (status != RM_UNCERTAIN_OK) { return status; }
        pool->entries[i].identity = identity; ++pool->count;
    }
    rm_uncertain *factor = NULL;
    int32_t status = rm_uncertain_exact(coefficient, &factor);
    if (status == RM_UNCERTAIN_OK) { status = rm_uncertain_mul(pool->entries[i].value, factor, out); }
    rm_uncertain_free(factor); return status;
}
static int valid_range(const XLOPER12 *range) {
    return (range->xltype & ~(uint32_t)(xlbitXLFree | xlbitDLLFree)) == xltypeMulti && range->val.array.rows >= 1 &&
        range->val.array.rows <= 1048576 && range->val.array.columns <= 16384 && (range->val.array.columns == 2 || (range->val.array.rows == 1 && range->val.array.columns >= 2 && range->val.array.columns % 2 == 0)) && range->val.array.lparray != NULL;
}
static int32_t decode(const XLOPER12 *range, inputs *pool, rm_uncertain **out) {
    const XLOPER12 *cells = range->val.array.lparray;
    size_t rows = (size_t)range->val.array.rows * (size_t)range->val.array.columns / 2;
    if (cells[0].xltype != xltypeNum || cells[1].xltype != xltypeNum || cells[1].val.num != 0) { return RM_UNCERTAIN_DIMENSION_MISMATCH; }
    int32_t status = rm_uncertain_exact(cells[0].val.num, out);
    double previous = 0;
    for (size_t row = 1; row < rows && status == RM_UNCERTAIN_OK; ++row) {
        size_t index = row * 2;
        if (cells[index].xltype != xltypeNum || cells[index + 1].xltype != xltypeNum) { return RM_UNCERTAIN_DIMENSION_MISMATCH; }
        double identity = cells[index].val.num;
        if (!(identity >= -DBL_MAX && identity <= DBL_MAX) || identity <= previous || identity > 9007199254740991.0 || floor(identity) != identity) { return RM_UNCERTAIN_DIMENSION_MISMATCH; }
        previous = identity;
        rm_uncertain *part = NULL; rm_uncertain *sum = NULL;
        status = term(pool, identity, cells[index + 1].val.num, &part);
        if (status == RM_UNCERTAIN_OK) { status = rm_uncertain_add(*out, part, &sum); }
        rm_uncertain_free(part);
        if (status == RM_UNCERTAIN_OK) { rm_uncertain_free(*out); *out = sum; }
    }
    return status;
}
typedef int32_t (*pair_fn)(const rm_uncertain *, const rm_uncertain *, double *);
static int32_t excel_error(int32_t status) {
    return status <= RM_UNCERTAIN_NOT_SYMMETRIC || status == RM_UNCERTAIN_NOT_POSITIVE_SEMIDEFINITE ? xlerrNum : xlerrValue;
}
static XLOPER12 *pair(XLOPER12 *a, XLOPER12 *b, pair_fn function) {
    if (excel == NULL || a == NULL || b == NULL) { return error_result(xlerrValue); }
    XLOPER12 multi = {.val.w = xltypeMulti, .xltype = xltypeInt};
    XLOPER12 left = {0}; XLOPER12 right = {0};
    XLOPER12 *args[] = {a, &multi};
    if (excel(xlCoerce, &left, 2, args) != xlretSuccess) { return error_result(xlerrValue); }
    args[0] = b;
    if (excel(xlCoerce, &right, 2, args) != xlretSuccess) { release(&left); return error_result(xlerrValue); }
    int32_t status = RM_UNCERTAIN_DIMENSION_MISMATCH;
    inputs pool = {0}; rm_uncertain *x = NULL; rm_uncertain *y = NULL; double number = NAN;
    if (valid_range(&left) != 0 && valid_range(&right) != 0) {
        pool.capacity = (size_t)left.val.array.rows * (size_t)left.val.array.columns + (size_t)right.val.array.rows * (size_t)right.val.array.columns;
        pool.entries = calloc(pool.capacity, sizeof(*pool.entries));
        if (pool.entries != NULL) {
            status = decode(&left, &pool, &x);
            if (status == RM_UNCERTAIN_OK) { status = decode(&right, &pool, &y); }
            if (status == RM_UNCERTAIN_OK) { status = function(x, y, &number); }
        } else { status = RM_UNCERTAIN_UNKNOWN_ERROR; }
    }
    rm_uncertain_free(x); rm_uncertain_free(y);
    for (size_t i = 0; i < pool.count; ++i) { rm_uncertain_free(pool.entries[i].value); }
    free(pool.entries); release(&left); release(&right);
    if (status != RM_UNCERTAIN_OK) { return error_result(excel_error(status)); }
    if (!(number >= -DBL_MAX && number <= DBL_MAX)) { return error_result(xlerrNum); }
    result.xltype = xltypeNum; result.val.num = number; return &result;
}
/* Flattened affine rows [nominal,0,id,coefficient,...]; slices share identity columns. Results last until the next call on this thread. */
static _Thread_local XLOPER12 *cells;
static XLOPER12 *numbers(const double *values, size_t rows, size_t columns) {
    if (values == NULL) { return error_result(xlerrValue); }
    size_t count = rows * columns;
    for (size_t i = 0; i < count; ++i) { if (!(values[i] >= -DBL_MAX && values[i] <= DBL_MAX)) { return error_result(xlerrNum); } }
    free(cells); cells = calloc(count + 1, sizeof(*cells));
    if (cells == NULL) { return error_result(xlerrValue); }
    for (size_t i = 0; i < count; ++i) { cells[i].xltype = xltypeNum; cells[i].val.num = values[i]; }
    result.xltype = xltypeMulti; result.val.array.lparray = cells;
    result.val.array.rows = (int32_t)rows; result.val.array.columns = (int32_t)columns; return &result;
}
static int coerce(XLOPER12 *source, XLOPER12 *out) {
    XLOPER12 kind = {.val.w = xltypeMulti, .xltype = xltypeInt}; XLOPER12 *args[] = {source, &kind};
    return excel != NULL && source != NULL && excel(xlCoerce, out, 2, args) == xlretSuccess &&
        (out->xltype & ~(uint32_t)xlbitXLFree) == xltypeMulti && out->val.array.lparray != NULL;
}
static void clear_pool(inputs *pool) {
    for (size_t i = 0; i < pool->count; ++i) { rm_uncertain_free(pool->entries[i].value); }
    free(pool->entries);
}
static int32_t numeric_values_of(const XLOPER12 *range, size_t count, double *out) {
    for (size_t i = 0; i < count; ++i) {
        if (range->val.array.lparray[i].xltype != xltypeNum) { return RM_UNCERTAIN_DIMENSION_MISMATCH; }
        out[i] = range->val.array.lparray[i].val.num;
    }
    return 0;
}
typedef int32_t (*unary_fn)(const rm_uncertain *, rm_uncertain **);
typedef int32_t (*binary_fn)(const rm_uncertain *, const rm_uncertain *, rm_uncertain **);
typedef int32_t (*real_fn)(const rm_uncertain *, double, rm_uncertain **);
typedef int32_t (*int_fn)(const rm_uncertain *, int32_t, rm_uncertain **);
typedef struct { unary_fn one; binary_fn two; real_fn real; int_fn whole; } transform_op;
/* Reads a number given as a number cell or as a one-cell range; anything else is #VALUE!. */
static int scalar_argument(XLOPER12 *source, double *out) {
    if (source == NULL) { return 0; }
    if (source->xltype == xltypeNum) { *out = source->val.num; return 1; }
    if (source->xltype == xltypeInt) { *out = (double)source->val.w; return 1; }
    if (source->xltype == xltypeMulti && source->val.array.rows == 1 && source->val.array.columns == 1 &&
        source->val.array.lparray != NULL && source->val.array.lparray[0].xltype == xltypeNum) {
        *out = source->val.array.lparray[0].val.num; return 1;
    }
    return 0;
}
static int32_t apply(const transform_op *op, const rm_uncertain *x, const rm_uncertain *z, double number, rm_uncertain **y) {
    if (op->one != NULL) { return op->one(x, y); }
    if (op->two != NULL) { return op->two(x, z, y); }
    if (op->real != NULL) { return op->real(x, number, y); }
    if (!(number >= -2147483648.0 && number <= 2147483647.0) || floor(number) != number) { return RM_UNCERTAIN_DIMENSION_MISMATCH; }
    return op->whole(x, (int32_t)number, y);
}
/* Decodes the ranges into one pool, applies the operation and flattens value and derivatives into values. */
static int32_t evaluate(const transform_op *op, const XLOPER12 *range, const XLOPER12 *other, double number, inputs *pool, double *values) {
    rm_uncertain *x = NULL; rm_uncertain *z = NULL; rm_uncertain *y = NULL;
    int32_t status = decode(range, pool, &x);
    if (status == 0 && other != NULL) { status = decode(other, pool, &z); }
    if (status == 0) { status = apply(op, x, z, number, &y); }
    if (status == 0) { status = rm_uncertain_nominal(y, &values[0]); }
    for (size_t i = 0; i < pool->count && status == 0; ++i) {
        values[2 + 2*i] = pool->entries[i].identity;
        status = rm_uncertain_derivative(y, pool->entries[i].value, &values[3 + 2*i]);
    }
    rm_uncertain_free(x); rm_uncertain_free(z); rm_uncertain_free(y); return status;
}
static size_t cell_count(const XLOPER12 *range) {
    return valid_range(range) ? (size_t)range->val.array.rows * (size_t)range->val.array.columns : 0;
}
static XLOPER12 *transform(XLOPER12 *a, XLOPER12 *b, const transform_op *op) {
    XLOPER12 range = {0}; XLOPER12 other = {0}; double number = 0;
    if (!coerce(a, &range)) { return error_result(xlerrValue); }
    int has_other = op->two != NULL;
    if (has_other && !coerce(b, &other)) { release(&range); return error_result(xlerrValue); }
    if (op->one == NULL && !has_other && !scalar_argument(b, &number)) { release(&range); return error_result(xlerrValue); }
    inputs pool = {0};
    size_t cells_a = cell_count(&range); size_t cells_b = has_other ? cell_count(&other) : 0;
    pool.capacity = cells_a + cells_b;
    pool.entries = calloc(pool.capacity + 1, sizeof(*pool.entries));
    double *values = calloc(pool.capacity * 2 + 2, sizeof(double));
    int32_t status = RM_UNCERTAIN_DIMENSION_MISMATCH;
    if (pool.entries != NULL && values != NULL && cells_a != 0 && (!has_other || cells_b != 0)) {
        status = evaluate(op, &range, has_other ? &other : NULL, number, &pool, values);
    }
    XLOPER12 *out = status == 0 ? numbers(values, 1, 2 + 2*pool.count) : error_result(excel_error(status));
    free(values); clear_pool(&pool);
    release(&range); if (has_other) { release(&other); }
    return out;
}
static XLOPER12 *unary(XLOPER12 *a, XLOPER12 *b, unary_fn function) {
    (void)b; const transform_op op = {.one = function}; return transform(a, NULL, &op);
}
static XLOPER12 *binary(XLOPER12 *a, XLOPER12 *b, binary_fn function) {
    const transform_op op = {.two = function}; return transform(a, b, &op);
}
static XLOPER12 *real_power(XLOPER12 *a, XLOPER12 *b, real_fn function) {
    const transform_op op = {.real = function}; return transform(a, b, &op);
}
static XLOPER12 *whole_power(XLOPER12 *a, XLOPER12 *b, int_fn function) {
    const transform_op op = {.whole = function}; return transform(a, b, &op);
}
typedef int32_t (*scalar_fn)(const rm_uncertain *, double *);
static XLOPER12 *scalar(XLOPER12 *a, XLOPER12 *b, scalar_fn function) {
    (void)b; XLOPER12 range = {0};
    if (!coerce(a, &range)) { return error_result(xlerrValue); }
    inputs pool = {0}; rm_uncertain *x = NULL; double number = NAN;
    pool.capacity = valid_range(&range) ? (size_t)range.val.array.rows * (size_t)range.val.array.columns : 0;
    pool.entries = calloc(pool.capacity + 1, sizeof(*pool.entries));
    int32_t status = RM_UNCERTAIN_DIMENSION_MISMATCH;
    if (pool.entries != NULL && pool.capacity != 0) {
        status = decode(&range, &pool, &x);
        if (status == 0) { status = function(x, &number); }
    }
    XLOPER12 *out;
    if (status != 0) { out = error_result(excel_error(status)); }
    else if (!(number >= -DBL_MAX && number <= DBL_MAX)) { out = error_result(xlerrNum); }
    else { result.xltype = xltypeNum; result.val.num = number; out = &result; }
    rm_uncertain_free(x); clear_pool(&pool); release(&range); return out;
}
/* Plain numbers of a range, in row order; any non-number cell is rejected. */
static double *plain_numbers(const XLOPER12 *range, size_t *count) {
    if (range->val.array.rows <= 0 || range->val.array.columns <= 0) { return NULL; }
    *count = (size_t)range->val.array.rows * (size_t)range->val.array.columns;
    double *out = calloc(*count + 1, sizeof(double));
    if (out != NULL && numeric_values_of(range, *count, out) != 0) { free(out); return NULL; }
    return out;
}
typedef int32_t (*combine_fn)(const double *, const double *, size_t, rm_uncertain_combine_result *);
static XLOPER12 *combine(XLOPER12 *a, XLOPER12 *b, combine_fn function) {
    XLOPER12 first = {0}; XLOPER12 second = {0};
    if (!coerce(a, &first)) { return error_result(xlerrValue); }
    if (!coerce(b, &second)) { release(&first); return error_result(xlerrValue); }
    size_t n = 0; size_t m = 0;
    double *values = plain_numbers(&first, &n); double *sigma = plain_numbers(&second, &m);
    int32_t status = RM_UNCERTAIN_DIMENSION_MISMATCH; rm_uncertain_combine_result fit = {0};
    if (values != NULL && sigma != NULL && n == m) { status = function(values, sigma, n, &fit); }
    const double row[6] = {fit.mean, fit.u_internal, fit.chi2, (double)fit.dof, fit.birge_ratio, fit.u_external};
    XLOPER12 *out = status == 0 ? numbers(row, 1, 6) : error_result(excel_error(status));
    free(values); free(sigma); release(&first); release(&second); return out;
}
typedef int32_t (*weights_fn)(const double *, size_t, double *);
static XLOPER12 *weights(XLOPER12 *a, XLOPER12 *b, weights_fn function) {
    (void)b; XLOPER12 range = {0};
    if (!coerce(a, &range)) { return error_result(xlerrValue); }
    size_t n = 0; double *sigma = plain_numbers(&range, &n);
    double *values = calloc(n + 1, sizeof(double));
    int32_t status = RM_UNCERTAIN_DIMENSION_MISMATCH;
    if (sigma != NULL && values != NULL && n <= 16384) { status = function(sigma, n, values); }
    XLOPER12 *out = status == 0 ? numbers(values, 1, n) : error_result(excel_error(status));
    free(sigma); free(values); release(&range); return out;
}
typedef int32_t (*agree_fn)(double, double, double, double, double, double, int32_t *);
static XLOPER12 *agree(XLOPER12 *a, XLOPER12 *b, agree_fn function) {
    XLOPER12 first = {0}; XLOPER12 second = {0};
    if (!coerce(a, &first)) { return error_result(xlerrValue); }
    if (!coerce(b, &second)) { release(&first); return error_result(xlerrValue); }
    size_t n = 0; size_t m = 0;
    double *left = plain_numbers(&first, &n); double *right = plain_numbers(&second, &m);
    int32_t status = RM_UNCERTAIN_DIMENSION_MISMATCH; int32_t flag = 0;
    if (left != NULL && right != NULL && n == 4 && m == 2) { status = function(left[0], left[1], left[2], left[3], right[0], right[1], &flag); }
    XLOPER12 *out;
    if (status != 0) { out = error_result(excel_error(status)); }
    else { result.xltype = xltypeNum; result.val.num = (double)flag; out = &result; }
    free(left); free(right); release(&first); release(&second); return out;
}
typedef int32_t (*ratio_fn)(double, double, double, double, double, double, rm_uncertain_ratio_result *);
/* One row of three cells: the kind (0 Bounded, 1 Outside, 2 AtMost, 3 AtLeast, 4 Unlimited), then low and high.
   A limit that does not exist is the error value #N/A, never a number. */
static XLOPER12 *ratio(XLOPER12 *a, XLOPER12 *b, ratio_fn function) {
    XLOPER12 first = {0}; XLOPER12 second = {0};
    if (!coerce(a, &first)) { return error_result(xlerrValue); }
    if (!coerce(b, &second)) { release(&first); return error_result(xlerrValue); }
    size_t n = 0; size_t m = 0;
    double *left = plain_numbers(&first, &n); double *right = plain_numbers(&second, &m);
    int32_t status = RM_UNCERTAIN_DIMENSION_MISMATCH; rm_uncertain_ratio_result interval = {0};
    if (left != NULL && right != NULL && n == 4 && m == 2) { status = function(left[0], left[1], left[2], left[3], right[0], right[1], &interval); }
    XLOPER12 *out = error_result(excel_error(status));
    if (status == RM_UNCERTAIN_OK) {
        free(cells); cells = calloc(4, sizeof(*cells));
        if (cells != NULL) {
            const double limits[2] = {interval.low, interval.high};
            cells[0].xltype = xltypeNum; cells[0].val.num = (double)interval.kind;
            for (size_t i = 0; i < 2; ++i) {
                if (isnan(limits[i])) { cells[i + 1].xltype = xltypeErr; cells[i + 1].val.err = xlerrNA; }
                else { cells[i + 1].xltype = xltypeNum; cells[i + 1].val.num = limits[i]; }
            }
            result.xltype = xltypeMulti; result.val.array.lparray = cells;
            result.val.array.rows = 1; result.val.array.columns = 3; out = &result;
        }
    }
    free(left); free(right); release(&first); release(&second); return out;
}
typedef int32_t (*matrix_fn)(rm_uncertain *const *, size_t, double *);
static XLOPER12 *matrix(XLOPER12 *a, XLOPER12 *b, matrix_fn function) {
    (void)b; XLOPER12 range = {0};
    if (!coerce(a, &range)) { return error_result(xlerrValue); }
    size_t n = range.val.array.rows > 0 && range.val.array.rows <= 4096 ? (size_t)range.val.array.rows : 0;
    inputs pool = {0}; pool.capacity = n * (size_t)(range.val.array.columns > 0 ? range.val.array.columns : 0);
    pool.entries = calloc(pool.capacity + 1, sizeof(*pool.entries));
    rm_uncertain **handles = (rm_uncertain **)calloc(n + 1, sizeof(rm_uncertain *)); double *values = calloc(n*n + 1, sizeof(double));
    int32_t status = RM_UNCERTAIN_DIMENSION_MISMATCH;
    if (n != 0 && pool.entries != NULL && handles != NULL && values != NULL && range.val.array.columns >= 2) {
        status = 0;
        for (size_t i = 0; i < n && status == 0; ++i) {
            XLOPER12 row = range; row.val.array.rows = 1; row.val.array.lparray += i * (size_t)range.val.array.columns;
            status = valid_range(&row) ? decode(&row, &pool, &handles[i]) : RM_UNCERTAIN_DIMENSION_MISMATCH;
        }
        if (status == 0) { status = function(handles, n, values); }
    }
    XLOPER12 *out = status == 0 ? numbers(values, n, n) : error_result(excel_error(status));
    if (handles != NULL) { for (size_t i = 0; i < n; ++i) { rm_uncertain_free(handles[i]); } }
    free((void *)handles); free(values); clear_pool(&pool); release(&range); return out;
}
static double core_sqrt(double value) {
    rm_uncertain *x = NULL; rm_uncertain *y = NULL; double out = NAN;
    if (rm_uncertain_exact(value, &x) == 0 && rm_uncertain_sqrt(x, &y) == 0) { (void)rm_uncertain_nominal(y, &out); }
    rm_uncertain_free(x); rm_uncertain_free(y); return out;
}
static void factor_covariance(const double *values, size_t n, double *lower) {
    for (size_t i = 0; i < n; ++i) {
        for (size_t j = 0; j <= i; ++j) {
            double residual = i == j ? values[i*n+i] : 0.5*values[i*n+j] + 0.5*values[j*n+i];
            for (size_t k = 0; k < j; ++k) { residual -= lower[i*n+k]*lower[j*n+k]; }
            if (i == j) { lower[i*n+j] = core_sqrt(residual > 0 ? residual : 0); }
            else if (lower[j*n+j] != 0) { lower[i*n+j] = residual/lower[j*n+j]; }
        }
    }
}
static int32_t encode_correlated(const double *means, const double *values, size_t n, double *lower, double *encoded, uint64_t identity) {
    factor_covariance(values, n, lower);
    for (size_t i = 0; i < n; ++i) {
        encoded[i*(2+2*n)] = means[i];
        for (size_t j = 0; j < n; ++j) {
            encoded[i*(2+2*n)+2+2*j] = (double)(identity+j);
            size_t index = i*n+j;
            if (index >= n*n) { return RM_UNCERTAIN_DIMENSION_MISMATCH; }
            encoded[i*(2+2*n)+3+2*j] = lower[index];
        }
    }
    return RM_UNCERTAIN_OK;
}
typedef int32_t (*correlated_fn)(const double *, const double *, size_t, rm_uncertain **);
/* Upper-half identities are reserved for newly constructed correlated batches. */
static _Atomic uint64_t next_identity = UINT64_C(4503599627370496);
static XLOPER12 *correlated(XLOPER12 *a, XLOPER12 *b, correlated_fn function) {
    XLOPER12 nom = {0}; XLOPER12 cov = {0};
    if (!coerce(a, &nom)) { return error_result(xlerrValue); }
    if (!coerce(b, &cov)) { release(&nom); return error_result(xlerrValue); }
    size_t n = cov.val.array.rows > 0 && cov.val.array.rows <= 4096 ? (size_t)cov.val.array.rows : 0;
    double *means = calloc(n + 1, sizeof(double)); double *values = calloc(n*n + 1, sizeof(double));
    double *lower = calloc(n*n + 1, sizeof(double)); double *encoded = calloc((n+1)*(2+2*n), sizeof(double));
    rm_uncertain **handles = (rm_uncertain **)calloc(n + 1, sizeof(rm_uncertain *)); int32_t status = RM_UNCERTAIN_DIMENSION_MISMATCH;
    if (n != 0 && cov.val.array.columns == (int32_t)n && nom.val.array.rows > 0 && nom.val.array.columns > 0 &&
        (size_t)nom.val.array.rows * (size_t)nom.val.array.columns == n && means != NULL && values != NULL && lower != NULL && encoded != NULL && handles != NULL) {
        status = numeric_values_of(&cov, n*n, values);
        if (status == 0) { status = numeric_values_of(&nom, n, means); }
        if (status == 0) { status = function(means, values, n, handles); }
        if (status == 0) {
            uint64_t identity = atomic_fetch_add(&next_identity, n);
            if (identity > UINT64_C(9007199254740991) - n) { status = RM_UNCERTAIN_VAR_ID_EXHAUSTED; }
            else { status = encode_correlated(means, values, n, lower, encoded, identity); }
        }
    }
    XLOPER12 *out = status == 0 ? numbers(encoded, n, 2+2*n) : error_result(excel_error(status));
    if (handles != NULL) { for (size_t i = 0; i < n; ++i) { rm_uncertain_free(handles[i]); } }
    free((void *)handles); free(means); free(values); free(lower); free(encoded); release(&nom); release(&cov); return out;
}
typedef XLOPER12 *xll_oper;
#define UDF(name, id, shape, help) XLL_EXPORT xll_oper WINAPI xll_##name(xll_oper a, xll_oper b) { return (shape)(a, b, rm_uncertain_##name); }
#include "udf_list.h"
#undef UDF
