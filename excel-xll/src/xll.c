#include "xll_abi.h"
#include "ricemath_uncertain.h"
#include <stddef.h>
#include <stdint.h>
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
static int register_udf(const XLOPER12 *module, const char *symbol, const char *id, const char *help) {
    XCHAR buffers[9][256];
    XLOPER12 values[] = {*module, text(symbol, buffers[0]), text("QQQ$", buffers[1]),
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
XLL_EXPORT int WINAPI xlAutoOpen(void) {
    union { FARPROC raw; excel12_fn call; } callback = {.raw = GetProcAddress(GetModuleHandleW(NULL), "MdCallBack12")};
    excel = callback.call; if (excel == NULL) { return 0; }
    XLOPER12 module = {0}; if (excel(xlGetName, &module, 0, NULL) != xlretSuccess) { return 0; }
    int ok = 1;
#define UDF(name, id, shape, help) ok &= register_udf(&module, "xll_" #name, "UNCERTAIN." #id, help);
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
        range->val.array.rows <= 1048576 && range->val.array.columns == 2 && range->val.array.lparray != NULL;
}
static int32_t decode(const XLOPER12 *range, inputs *pool, rm_uncertain **out) {
    const XLOPER12 *cells = range->val.array.lparray;
    size_t rows = (size_t)range->val.array.rows;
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
        pool.capacity = (size_t)left.val.array.rows + (size_t)right.val.array.rows;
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
#define UDF(name, id, shape, help) XLL_EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 *a, XLOPER12 *b) { return shape(a, b, rm_uncertain_##name); } // NOLINT(bugprone-macro-parentheses): X-macro defines a function.
#include "udf_list.h"
#undef UDF
