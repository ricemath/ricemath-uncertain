/* Included in the callback harness to replay the numeric additions without a new build step. */
#include "xll_abi.h"
#include "ricemath_uncertain.h"
#include <minwindef.h>
#include <libloaderapi.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

typedef XLOPER12 *(WINAPI *gaps_udf_fn)(XLOPER12 *, XLOPER12 *);
int language_gaps_check(HMODULE module);

static int gaps_equal(const XLOPER12 *out, const double *expected, size_t count) {
    if (out == NULL || out->xltype != xltypeMulti || out->val.array.rows != 1 ||
        out->val.array.columns != (int32_t)count) { return 0; }
    for (size_t i = 0; i < count; ++i) {
        if (out->val.array.lparray[i].xltype != xltypeNum ||
            memcmp(&out->val.array.lparray[i].val.num, &expected[i], sizeof(double)) != 0) { return 0; }
    }
    return 1;
}

/* Given the plain-API data, when both UDFs run, then all result bits replay unchanged. */
static int gaps_replay(gaps_udf_fn mean, gaps_udf_fn weights, XLOPER12 *values, XLOPER12 *sigma) {
    FILE *file = fopen("tests/data/plain_api.tsv", "r");
    if (file == NULL) { puts("XLL numeric replay: missing plain API data"); return 1; }
    char line[4096]; unsigned seen = 0; int failed = 0;
    while (fgets(line, sizeof(line), file) != NULL) {
        if (strncmp(line, "weighted_mean_scaled(&values, &sigma)\t", strlen("weighted_mean_scaled(&values, &sigma)\t")) == 0) {
            double row[6] = {0}; size_t dof = 0;
            int fields = sscanf(line, "weighted_mean_scaled(&values, &sigma)\tOk(CombineResult { mean: %lf, u_internal: %lf, chi2: %lf, dof: %zu, birge_ratio: %lf, u_external: %lf })",
                                &row[0], &row[1], &row[2], &dof, &row[4], &row[5]);
            row[3] = (double)dof; ++seen;
            if (fields != 6 || !gaps_equal(mean(values, sigma), row, 6)) { failed = 1; }
        }
        if (strncmp(line, "with(&[0.0; 4], |out| weights_of_mean(&sigma, out))\t", strlen("with(&[0.0; 4], |out| weights_of_mean(&sigma, out))\t")) == 0) {
            double row[4] = {0};
            int fields = sscanf(line, "with(&[0.0; 4], |out| weights_of_mean(&sigma, out))\t(Ok(()), [%lf, %lf, %lf, %lf])", &row[0], &row[1], &row[2], &row[3]);
            ++seen;
            if (fields != 4 || !gaps_equal(weights(sigma, NULL), row, 4)) { failed = 1; }
        }
    }
    if (ferror(file) != 0) { failed = 1; }
    (void)fclose(file);
    printf("XLL numeric replay: %u rows, %d failures\n", seen, failed);
    return failed != 0 || seen != 2;
}

/* Given valid and malformed ranges, when the numeric UDFs run, then direct C bits and cell errors match. */
int language_gaps_check(HMODULE module) {
    union { FARPROC raw; gaps_udf_fn call; } mean = {.raw = GetProcAddress(module, "xll_weighted_mean_scaled")};
    union { FARPROC raw; gaps_udf_fn call; } weights = {.raw = GetProcAddress(module, "xll_weights_of_mean")};
    if (mean.raw == NULL || weights.raw == NULL) { return 1; }
    /* Inputs from tests/plain_api.rs; expected outputs are read from its committed data. */
    const double data[4] = {10.31, 10.47, 10.22, 10.58};
    const double uncertainty[4] = {0.13, 0.09, 0.17, 0.11};
    XLOPER12 v[4] = {{{0}, 0}}; XLOPER12 u[4] = {{{0}, 0}};
    for (size_t i = 0; i < 4; ++i) {
        v[i].xltype = xltypeNum; v[i].val.num = data[i];
        u[i].xltype = xltypeNum; u[i].val.num = uncertainty[i];
    }
    XLOPER12 values = {.val.array = {v, 1, 4}, .xltype = xltypeMulti};
    XLOPER12 sigma = {.val.array = {u, 1, 4}, .xltype = xltypeMulti};
    int failed = gaps_replay(mean.call, weights.call, &values, &sigma);
    rm_uncertain_combine_result stats = {0}; double w[4] = {0};
    if (rm_uncertain_weighted_mean_scaled(data, uncertainty, 4, &stats) != 0 ||
        rm_uncertain_weights_of_mean(uncertainty, 4, w) != 0) { return 1; }
    const double row[6] = {stats.mean, stats.u_internal, stats.chi2, (double)stats.dof, stats.birge_ratio, stats.u_external};
    failed |= !gaps_equal(mean.call(&values, &sigma), row, 6);
    failed |= !gaps_equal(weights.call(&sigma, NULL), w, 4);
    /* A single input has no scatter; scaled uncertainty must retain its input deviation. */
    values.val.array.columns = 1; sigma.val.array.columns = 1;
    if (rm_uncertain_weighted_mean_scaled(data, uncertainty, 1, &stats) != 0) { return 1; }
    const double single[6] = {stats.mean, stats.u_internal, stats.chi2, (double)stats.dof, stats.birge_ratio, stats.u_external};
    failed |= !gaps_equal(mean.call(&values, &sigma), single, 6);
    sigma.val.array.columns = 4;
    const XLOPER12 *out = mean.call(&values, &sigma);
    failed |= out->xltype != xltypeErr || out->val.err != xlerrNum;
    u[0].val.num = 0;
    out = weights.call(&sigma, NULL);
    failed |= out->xltype != xltypeErr || out->val.err != xlerrValue;
    u[0].xltype = xltypeStr;
    out = weights.call(&sigma, NULL);
    failed |= out->xltype != xltypeErr || out->val.err != xlerrNum;
    out = weights.call(NULL, NULL);
    failed |= out->xltype != xltypeErr || out->val.err != xlerrValue;
    return failed;
}
