/* Given the callback host, when opened, then all rows register exactly once.
 * Given serialized shared inputs, when each UDF runs, then C result bits match;
 * independent, exact, malformed and coercion-failure cases cover boundaries. */
#include "xll_abi.h"
#include "ricemath_uncertain.h"
#include <stdint.h>
#include <windows.h>
#include <minwindef.h>
#include <libloaderapi.h>
#include <winnt.h>
#include <errhandlingapi.h>
#include <stringapiset.h>
#include <winnls.h>
#include <stdio.h>
#include <string.h>
/* The fixed gate source list builds the document checks through the harness. */
#ifdef __clang__
int docs_check(HMODULE module);
#else
#include "docs.c"
#endif
int replay(HMODULE module, const char *path);
int replay_ratio(HMODULE module, const char *path);
#ifdef __clang__
int language_gaps_check(HMODULE module);
#else
#include "language_gaps.c"
#endif
static unsigned registrations;
static unsigned frees;
static unsigned failures;
static int reject_coercion;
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
static const char *const ids[] = {
#define UDF(name, id, shape, help) "UNCERTAIN." #id,
#include "udf_list.h"
#undef UDF
};
static const char *const types[] = {
#define UDF(name, id, shape, help) type_##shape,
#include "udf_list.h"
#undef UDF
};
static void check(int ok) { if (ok == 0) { ++failures; } }
static int equal_text(const XLOPER12 *value, const char *text) {
    size_t length = strlen(text);
    if (value->xltype != xltypeStr || value->val.str == NULL || value->val.str[0] != length) { return 0; }
    for (size_t i = 0; i < length; ++i) { if (value->val.str[i + 1] != (unsigned char)text[i]) { return 0; } }
    return 1;
}
XLL_EXPORT int WINAPI MdCallBack12(int fn, XLOPER12 *result, int count, XLOPER12 **args);
XLL_EXPORT int WINAPI MdCallBack12(int fn, XLOPER12 *result, int count, XLOPER12 **args) {
    static XCHAR module[] = {7, 'h', 'a', 'r', 'n', 'e', 's', 's'};
    if (fn == xlGetName) { result->xltype = xltypeStr; result->val.str = module; return xlretSuccess; }
    if (fn == xlFree) { ++frees; return xlretSuccess; }
    if (fn == xlCoerce) {
        if (reject_coercion != 0 || count != 2 || args[0] == NULL || args[0]->xltype != xltypeMulti) { return 1; }
        *result = *args[0]; return xlretSuccess;
    }
    if (fn == xlfRegister) {
        check(count == 12);
        if (count != 12 || registrations >= sizeof(ids) / sizeof(ids[0])) { return 1; }
        check(equal_text(args[2], types[registrations])); check(equal_text(args[3], ids[registrations]));
        check(equal_text(args[4], "a,b")); check(equal_text(args[6], "ricemath uncertain"));
        check(args[9]->xltype == xltypeStr && args[9]->val.str[0] != 0); ++registrations;
        result->xltype = xltypeNum; result->val.num = (double)registrations; return xlretSuccess;
    }
    return 1;
}
static uint64_t bits(double number) {
    uint64_t value = 0; memcpy(&value, &number, sizeof(value)); return value;
}
typedef XLOPER12 *(WINAPI *udf_fn)(XLOPER12 *, XLOPER12 *);
typedef int32_t (*c_fn)(const rm_uncertain *, const rm_uncertain *, double *);
static void exercise(HMODULE module, const char *symbol, c_fn native) {
    union { FARPROC raw; udf_fn call; } udf = { .raw = GetProcAddress(module, symbol) };
    check(udf.raw != NULL); if (udf.raw == NULL) { return; }
    XLOPER12 cells[4] = { {.val.num = 3, .xltype = xltypeNum}, {.val.num = 0, .xltype = xltypeNum},
                         {.val.num = 1, .xltype = xltypeNum}, {.val.num = 2, .xltype = xltypeNum} };
    XLOPER12 range = {.val.array = {cells, 2, 2}, .xltype = xltypeMulti};
    rm_uncertain *input = NULL;
    check(rm_uncertain_new(3, 2, &input) == RM_UNCERTAIN_OK);
    double expected = 0;
    check(native(input, input, &expected) == RM_UNCERTAIN_OK);
    check(expected == (native == rm_uncertain_covariance ? 4 : 1));
    const XLOPER12 *out = udf.call(&range, &range);
    check(out->xltype == xltypeNum && bits(expected) == bits(out->val.num));
    rm_uncertain *independent = NULL;
    check(rm_uncertain_new(3, 2, &independent) == RM_UNCERTAIN_OK);
    check(native(input, independent, &expected) == RM_UNCERTAIN_OK);
    XLOPER12 other_cells[4]; memcpy(other_cells, cells, sizeof(cells)); other_cells[2].val.num = 2;
    XLOPER12 other = {.val.array = {other_cells, 2, 2}, .xltype = xltypeMulti};
    out = udf.call(&range, &other);
    check(out->xltype == xltypeNum && bits(expected) == bits(out->val.num));
    other_cells[2].val.num = 1; other_cells[3].val.num = -2;
    rm_uncertain *negative = NULL; check(rm_uncertain_neg(input, &negative) == RM_UNCERTAIN_OK);
    check(native(input, negative, &expected) == RM_UNCERTAIN_OK); out = udf.call(&range, &other);
    check(out->xltype == xltypeNum && bits(expected) == bits(out->val.num)); rm_uncertain_free(negative);
    other.val.array.rows = 1;
    out = udf.call(&other, &other);
    check(native == rm_uncertain_covariance ? out->xltype == xltypeNum && out->val.num == 0 : out->xltype == xltypeErr && out->val.err == xlerrNum);
    cells[2].val.num = -1; out = udf.call(&range, &range);
    check(out->xltype == xltypeErr && out->val.err == xlerrNum);
    range.val.array.rows = 0; out = udf.call(&range, &range);
    check(out->xltype == xltypeErr && out->val.err == xlerrNum);
    reject_coercion = 1; out = udf.call(&range, &range); reject_coercion = 0;
    check(out->xltype == xltypeErr && out->val.err == xlerrValue);
    rm_uncertain_free(independent); rm_uncertain_free(input);
}
/* Given any scoped C export, when its UDF row is absent, then name it and fail. */
static void coverage(HMODULE module) {
    const char *const expected[] = {"covariance", "correlation", "covariance_matrix", "correlated_values", "erf", "erfc", "gamma",
        "abs", "acos", "acosh", "agrees_within", "asinh", "atan", "atan2", "atanh", "cbrt", "cos", "cosh", "div", "exp2", "exp_m1",
        "hypot", "ln_1p", "log", "log10", "log2", "neg", "pow", "powf", "powi", "sinh", "std_dev", "sub", "tan", "tanh", "weighted_mean", "weighted_mean_scaled", "weights_of_mean", "ratio_interval", "asin", "exp", "ln", "sin", "sqrt", "add", "mul"};
    const char *const rows[] = {
#define UDF(name, id, shape, help) #name,
#include "udf_list.h"
#undef UDF
    };
    for (size_t i = 0; i < sizeof(expected)/sizeof(expected[0]); ++i) {
        int found = 0;
        for (size_t j = 0; j < sizeof(rows)/sizeof(rows[0]); ++j) { if (strcmp(expected[i], rows[j]) == 0) { found = 1; } }
        char symbol[100]; (void)snprintf(symbol, sizeof(symbol), "xll_%s", expected[i]);
        if (!found || GetProcAddress(module, symbol) == NULL) { printf("Missing UDF: rm_uncertain_%s\n", expected[i]); check(0); }
    }
}
/* Given a valid affine value, when each new shape runs, then C bits match. */
static void new_shapes(HMODULE module) {
    XLOPER12 cells[] = {{.val.num=3,.xltype=xltypeNum},{.val.num=0,.xltype=xltypeNum},{.val.num=1,.xltype=xltypeNum},{.val.num=2,.xltype=xltypeNum}};
    XLOPER12 value = {.val.array={cells,1,4},.xltype=xltypeMulti}; rm_uncertain *x = NULL;
    check(rm_uncertain_new(3,2,&x) == 0); double expected = 0;
#define TEST_UNARY(name) { rm_uncertain *y = NULL; check(rm_uncertain_##name(x,&y) == 0); check(rm_uncertain_nominal(y,&expected) == 0); union { FARPROC raw; udf_fn call; } udf = {.raw=GetProcAddress(module,"xll_" #name)}; if (udf.raw != NULL) { const XLOPER12 *out=udf.call(&value,NULL); check(out->xltype==xltypeMulti && bits(out->val.array.lparray[0].val.num)==bits(expected)); } rm_uncertain_free(y); }
    TEST_UNARY(erf) TEST_UNARY(erfc) TEST_UNARY(gamma)
#undef TEST_UNARY
    union { FARPROC raw; udf_fn call; } matrix = {.raw=GetProcAddress(module,"xll_covariance_matrix")};
    check(rm_uncertain_covariance_matrix(&x,1,&expected)==0);
    if (matrix.raw != NULL) { const XLOPER12 *out=matrix.call(&value,NULL); check(out->xltype==xltypeMulti && bits(out->val.array.lparray[0].val.num)==bits(expected)); }
    XLOPER12 nom = {.val.array={cells,1,1},.xltype=xltypeMulti};
    XLOPER12 cov = {.val.array={cells+3,1,1},.xltype=xltypeMulti}; rm_uncertain *y = NULL; double mean=3; double variance=2;
    check(rm_uncertain_correlated_values(&mean,&variance,1,&y)==0); check(rm_uncertain_std_dev(y,&expected)==0);
    union { FARPROC raw; udf_fn call; } correlated = {.raw=GetProcAddress(module,"xll_correlated_values")};
    if (correlated.raw != NULL) { const XLOPER12 *out=correlated.call(&nom,&cov); check(out->xltype==xltypeMulti && bits(out->val.array.lparray[3].val.num)==bits(expected)); }
    rm_uncertain_free(x); rm_uncertain_free(y);
}
/* Given an empty range, when any scoped UDF runs, then the caller gets an Excel error. */
static void invalid_inputs(HMODULE module) {
    const char *const names[] = {
#define UDF(name, id, shape, help) #name,
#include "udf_list.h"
#undef UDF
    };
    XLOPER12 cell = {.val.num = 1, .xltype = xltypeNum};
    XLOPER12 empty = {.val.array = {&cell, 0, 0}, .xltype = xltypeMulti};
    for (size_t i = 0; i < sizeof(names) / sizeof(names[0]); ++i) {
        char symbol[100]; (void)snprintf(symbol, sizeof(symbol), "xll_%s", names[i]);
        union { FARPROC raw; udf_fn call; } udf = {.raw = GetProcAddress(module, symbol)};
        check(udf.raw != NULL); if (udf.raw == NULL) { continue; }
        const XLOPER12 *out = udf.call(&empty, &empty);
        check(out->xltype == xltypeErr);
        if (out->xltype != xltypeErr) { printf("Invalid input accepted: %s\n", names[i]); }
    }
}
/* Given plain numbers and a valid affine value, when the new scalar UDFs run, then C bits match. */
static void scalar_functions(HMODULE module) {
    XLOPER12 cells[] = {{.val.num=3,.xltype=xltypeNum},{.val.num=0,.xltype=xltypeNum},{.val.num=1,.xltype=xltypeNum},{.val.num=2,.xltype=xltypeNum}};
    XLOPER12 value = {.val.array={cells,1,4},.xltype=xltypeMulti}; rm_uncertain *x = NULL; double expected = 0;
    check(rm_uncertain_new(3,2,&x) == 0); check(rm_uncertain_std_dev(x,&expected) == 0);
    union { FARPROC raw; udf_fn call; } deviation = {.raw=GetProcAddress(module,"xll_std_dev")};
    if (deviation.raw != NULL) { const XLOPER12 *out=deviation.call(&value,NULL); check(out->xltype==xltypeNum && bits(out->val.num)==bits(expected)); }
    rm_uncertain_free(x);
    XLOPER12 v[] = {{.val.num=1,.xltype=xltypeNum},{.val.num=2,.xltype=xltypeNum},{.val.num=4,.xltype=xltypeNum}};
    XLOPER12 u[] = {{.val.num=0.5,.xltype=xltypeNum},{.val.num=1,.xltype=xltypeNum},{.val.num=2,.xltype=xltypeNum}};
    XLOPER12 values = {.val.array={v,1,3},.xltype=xltypeMulti}; XLOPER12 sigmas = {.val.array={u,1,3},.xltype=xltypeMulti};
    const double plain_v[] = {1, 2, 4}; const double plain_u[] = {0.5, 1, 2}; rm_uncertain_combine_result fit = {0};
    check(rm_uncertain_weighted_mean(plain_v, plain_u, 3, &fit) == 0);
    union { FARPROC raw; udf_fn call; } mean = {.raw=GetProcAddress(module,"xll_weighted_mean")};
    if (mean.raw != NULL) {
        const XLOPER12 *out = mean.call(&values, &sigmas);
        check(out->xltype==xltypeMulti && out->val.array.columns==6 && bits(out->val.array.lparray[0].val.num)==bits(fit.mean) && bits(out->val.array.lparray[5].val.num)==bits(fit.u_external));
        sigmas.val.array.columns = 2; out = mean.call(&values, &sigmas); check(out->xltype==xltypeErr);
    }
    XLOPER12 left[] = {{.val.num=1,.xltype=xltypeNum},{.val.num=0.1,.xltype=xltypeNum},{.val.num=1.05,.xltype=xltypeNum},{.val.num=0.1,.xltype=xltypeNum}};
    XLOPER12 right[] = {{.val.num=0,.xltype=xltypeNum},{.val.num=2,.xltype=xltypeNum}};
    XLOPER12 first = {.val.array={left,1,4},.xltype=xltypeMulti}; XLOPER12 second = {.val.array={right,1,2},.xltype=xltypeMulti};
    int32_t flag = -1; check(rm_uncertain_agrees_within(1,0.1,1.05,0.1,0,2,&flag) == 0);
    union { FARPROC raw; udf_fn call; } agrees = {.raw=GetProcAddress(module,"xll_agrees_within")};
    if (agrees.raw != NULL) {
        const XLOPER12 *out = agrees.call(&first, &second); check(out->xltype==xltypeNum && out->val.num==(double)flag && flag == 1);
        right[1].val.num = -1; out = agrees.call(&first, &second); check(out->xltype==xltypeErr);
    }
}
static void lifecycle(HMODULE module) {
    union { FARPROC raw; XLOPER12 *(WINAPI *call)(const XLOPER12 *); } info = {.raw = GetProcAddress(module, "xlAddInManagerInfo12")};
    union { FARPROC raw; int (WINAPI *call)(void); } close = {.raw = GetProcAddress(module, "xlAutoClose")};
    check(info.raw != NULL); check(close.raw != NULL);
    if (info.raw != NULL) {
        XLOPER12 action = {.val.w = 1, .xltype = xltypeInt};
        check(equal_text(info.call(&action), "ricemath uncertain"));
        action.xltype = xltypeNum; action.val.num = 1;
        check(equal_text(info.call(&action), "ricemath uncertain"));
        action.val.num = 0; const XLOPER12 *invalid = info.call(&action);
        check(invalid->xltype == xltypeErr && invalid->val.err == xlerrValue);
    }
    if (close.raw != NULL) { check(close.call() == 1); check(close.call() == 1); }
}
int main(int argc, char **argv) {
    if (argc < 2) { return 2; }
    WCHAR path[32768];
    if (MultiByteToWideChar(CP_UTF8, 0, argv[1], -1, path, 32768) == 0) { return 2; }
    HMODULE module = LoadLibraryW(path);
    if (module == NULL) { printf("XLL load failed: %lu\n", GetLastError()); return 1; }
    union { FARPROC raw; int (WINAPI *call)(void); } open = {.raw = GetProcAddress(module, "xlAutoOpen")};
    check(open.raw != NULL); if (open.raw != NULL) { check(open.call() == 1); }
    check(registrations == sizeof(ids) / sizeof(ids[0])); coverage(module);
#define exercise_pair(name) exercise(module, "xll_" #name, rm_uncertain_##name)
#define exercise_unary(name)
#define exercise_matrix(name)
#define exercise_correlated(name)
#define exercise_binary(name)
#define exercise_real_power(name)
#define exercise_whole_power(name)
#define exercise_scalar(name)
#define exercise_weights(name)
#define exercise_combine(name)
#define exercise_agree(name)
#define exercise_ratio(name)
#define UDF(name, id, shape, help) exercise_##shape(name);
#include "udf_list.h"
#undef UDF
    check(replay(module, argc >= 3 ? argv[2] : NULL) == 0);
    check(replay_ratio(module, argc >= 5 ? argv[4] : NULL) == 0);
    check(language_gaps_check(module) == 0);
    new_shapes(module); scalar_functions(module); invalid_inputs(module); check(docs_check(module) == 0); check(frees > 0); lifecycle(module); check(FreeLibrary(module) != 0);
    printf("XLL: %u registrations, %u failures\n", registrations, failures);
    return failures == 0 ? 0 : 1;
}
