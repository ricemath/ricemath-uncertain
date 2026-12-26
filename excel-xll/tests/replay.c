/* Given R/END records, when replayed through loaded exports, then result bits or mapped errors match. */
#include "xll_abi.h"
#include <stdint.h>
#include <errno.h>
#include <minwindef.h>
#include <libloaderapi.h>
#include <float.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <math.h>
int replay(HMODULE module, const char *path);
static int read_integer(FILE *file, int base, uint64_t *out) {
    char field[32]; char *end = NULL;
    if (fscanf(file, "%31s", field) != 1 || field[0] == '-') { return 0; }
    errno = 0; *out = strtoull(field, &end, base);
    return errno == 0 && end != field && *end == '\0';
}
static uint64_t bits(double value) { uint64_t out = 0; memcpy(&out, &value, sizeof(out)); return out; }
static int read_array(FILE *file, XLOPER12 *value) {
    uint64_t rows = 0; uint64_t columns = 0;
    if (!read_integer(file, 10, &rows) || !read_integer(file, 10, &columns) || rows > 4096 || columns > 4096) { return 0; }
    size_t count = (size_t)rows * (size_t)columns;
    value->xltype = xltypeMulti; value->val.array.rows = (int32_t)rows; value->val.array.columns = (int32_t)columns;
    if (count > (size_t)4096 * 4096) { return 0; }
    /* Bounded buckets keep parsed dimensions out of the allocation size. */
    size_t capacity = 1;
    while (capacity < count && capacity < (size_t)4096 * 4096) { capacity *= 2; }
    value->val.array.lparray = calloc(capacity, sizeof(XLOPER12));
    if (value->val.array.lparray == NULL) { return 0; }
    if (count == 0) { char none[2]; return fscanf(file, "%1s", none) == 1 && strcmp(none, "-") == 0; }
    for (size_t i = 0; i < count; ++i) {
        uint64_t raw = 0;
        if (!read_integer(file, 16, &raw)) { return 0; }
        value->val.array.lparray[i].xltype = xltypeNum;
        memcpy(&value->val.array.lparray[i].val.num, &raw, sizeof(raw));
    }
    return 1;
}
static int matches(const XLOPER12 *actual, const XLOPER12 *expected, int status) {
    size_t count = (size_t)expected->val.array.rows * (size_t)expected->val.array.columns;
    int error = 0;
    if (status != 0) { error = status <= 4 || status == 8 ? xlerrNum : xlerrValue; }
    for (size_t i = 0; i < count; ++i) { if (!(expected->val.array.lparray[i].val.num >= -DBL_MAX && expected->val.array.lparray[i].val.num <= DBL_MAX)) { error = xlerrNum; } }
    if (error != 0) { return actual->xltype == xltypeErr && actual->val.err == error; }
    if (count == 1 && actual->xltype == xltypeNum) { return bits(actual->val.num) == bits(expected->val.array.lparray[0].val.num); }
    if (actual->xltype != xltypeMulti || actual->val.array.rows != expected->val.array.rows || actual->val.array.columns != expected->val.array.columns) { return 0; }
    for (size_t i = 0; i < count; ++i) {
        if (actual->val.array.lparray[i].xltype != xltypeNum || bits(actual->val.array.lparray[i].val.num) != bits(expected->val.array.lparray[i].val.num)) { return 0; }
    }
    return 1;
}
static void replay_row(HMODULE module, const char *name, XLOPER12 *a, XLOPER12 *b, const XLOPER12 *expected, int status, unsigned *rows, unsigned *skipped, unsigned *differences) {
    char symbol[100]; (void)snprintf(symbol, sizeof(symbol), "xll_%s", name);
    union { FARPROC raw; XLOPER12 *(WINAPI *call)(XLOPER12 *, XLOPER12 *); } udf = {.raw = GetProcAddress(module, symbol)};
    if (udf.raw == NULL) { ++*skipped; return; }
    ++*rows;
    if (!matches(udf.call(a, b), expected, status)) {
        if (*differences < 10) { printf("XLL replay difference %u: %s\n", *rows, name); }
        ++*differences;
    }
}
int replay(HMODULE module, const char *path) {
    FILE *file = path == NULL ? NULL : fopen(path, "r");
    if (file == NULL) { puts("XLL replay: missing results file"); return 1; }
    unsigned rows = 0; unsigned skipped = 0; unsigned differences = 0; unsigned end = 0;
    char record[16];
    while (fscanf(file, "%15s", record) == 1) {
        if (strcmp(record, "END") == 0) { uint64_t total = 0; end = (unsigned)(read_integer(file, 10, &total) && total == rows + skipped); break; }
        char name[96]; uint64_t status = 0; XLOPER12 a = {0}; XLOPER12 b = {0}; XLOPER12 expected = {0};
        int valid = strcmp(record, "R") == 0 && fscanf(file, "%95s", name) == 1 && read_integer(file, 10, &status) && status <= 10;
        valid = valid && read_array(file, &a) && read_array(file, &b) && read_array(file, &expected);
        if (valid != 0) { replay_row(module, name, &a, &b, &expected, (int)status, &rows, &skipped, &differences); }
        free(a.val.array.lparray); free(b.val.array.lparray); free(expected.val.array.lparray);
        if (valid == 0) { ++differences; break; }
    }
    (void)fclose(file);
    printf("XLL replay: %u replayed, %u unregistered, %u differences\n", rows, skipped, differences);
    return differences != 0 || end == 0 || rows == 0;
}
/* Given each ratio interval row, when UNCERTAIN.RATIO_INTERVAL runs, then the kind is equal, each limit agrees within
   the tolerance, and a limit that does not exist is the error value #N/A. */
int replay_ratio(HMODULE module, const char *path);
static int ratio_row_ok(const XLOPER12 *out, const double *row, double tol) {
    if (out->xltype != xltypeMulti || out->val.array.rows != 1 || out->val.array.columns != 3) { return 0; }
    const XLOPER12 *cell = out->val.array.lparray;
    if (cell[0].xltype != xltypeNum || cell[0].val.num != row[0]) { return 0; }
    double scale = 0;
    for (int i = 0; i < 2; ++i) { if (!isnan(row[7 + i]) && fabs(row[7 + i]) > scale) { scale = fabs(row[7 + i]); } }
    for (int i = 0; i < 2; ++i) {
        if (isnan(row[7 + i])) { if (cell[1 + i].xltype != xltypeErr || cell[1 + i].val.err != xlerrNA) { return 0; } }
        else if (cell[1 + i].xltype != xltypeNum || !(fabs(cell[1 + i].val.num - row[7 + i]) <= tol * scale)) { return 0; }
    }
    return 1;
}
static int read_bits(FILE *file, double *out) {
    char field[32]; char *end = NULL; uint64_t raw = 0;
    if (fscanf(file, "%31s", field) != 1) { return 0; }
    errno = 0; raw = strtoull(field, &end, 16);
    if (errno != 0 || end == field || *end != '\0') { return 0; }
    memcpy(out, &raw, sizeof(raw)); return 1;
}
static int read_ratio_row(FILE *file, double *row) {
    char kind[16];
    if (fscanf(file, "%15s", kind) != 1) { return 0; }
    row[0] = (double)strtoul(kind, NULL, 10);
    for (int i = 1; i < 9; ++i) { if (!read_bits(file, &row[i])) { return -1; } }
    return 1;
}
static int ratio_row_call(XLOPER12 *(WINAPI *call)(XLOPER12 *, XLOPER12 *), const double *row, double tol) {
    XLOPER12 left[4] = {{{0}, 0}}; XLOPER12 right[2] = {{{0}, 0}};
    for (int i = 0; i < 4; ++i) { left[i].xltype = xltypeNum; left[i].val.num = row[1 + i]; }
    for (int i = 0; i < 2; ++i) { right[i].xltype = xltypeNum; right[i].val.num = row[5 + i]; }
    XLOPER12 first = {{0}, 0}; XLOPER12 second = {{0}, 0};
    first.xltype = xltypeMulti; first.val.array.lparray = left; first.val.array.rows = 1; first.val.array.columns = 4;
    second.xltype = xltypeMulti; second.val.array.lparray = right; second.val.array.rows = 1; second.val.array.columns = 2;
    return ratio_row_ok(call(&first, &second), row, tol);
}
int replay_ratio(HMODULE module, const char *path) {
    FILE *file = path == NULL ? NULL : fopen(path, "r");
    union { FARPROC raw; XLOPER12 *(WINAPI *call)(XLOPER12 *, XLOPER12 *); } udf = {.raw = GetProcAddress(module, "xll_ratio_interval")};
    if (file == NULL || udf.raw == NULL) { puts("XLL ratio replay: missing file or export"); if (file != NULL) { (void)fclose(file); } return 1; }
    double tol = 0; unsigned rows = 0; unsigned differences = 0; double row[9];
    int got = read_bits(file, &tol) ? 1 : -1;
    while (got > 0 && (got = read_ratio_row(file, row)) > 0) {
        ++rows;
        differences += ratio_row_call(udf.call, row, tol) ? 0U : 1U;
    }
    differences += got < 0 ? 1U : 0U;
    (void)fclose(file);
    printf("XLL ratio replay: %u rows, %u differences\n", rows, differences);
    return differences != 0 || rows < 400;
}
