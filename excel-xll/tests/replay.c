/* Given generated R/END records, when replayed through loaded exports, then
 * every registered result matches binary64 bits or the mapped Excel error. */
#include "xll_abi.h"
#include <inttypes.h>
#include <float.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
int replay(HMODULE module, const char *path);
static int read_array(FILE *file, XLOPER12 *value) {
    int rows = 0; int columns = 0;
    if (fscanf(file, "%d %d", &rows, &columns) != 2 || rows < 0 || columns < 0 || rows > 4096 || columns > 4096) { return 0; }
    size_t count = (size_t)rows * (size_t)columns;
    value->xltype = xltypeMulti; value->val.array.rows = rows; value->val.array.columns = columns;
    value->val.array.lparray = calloc(count + 1, sizeof(XLOPER12));
    if (value->val.array.lparray == NULL) { return 0; }
    if (count == 0) { char none[2]; return fscanf(file, "%1s", none) == 1 && strcmp(none, "-") == 0; }
    for (size_t i = 0; i < count; ++i) {
        uint64_t bits = 0; char field[32];
        if (fscanf(file, "%31s", field) != 1 || strcmp(field, "-") == 0 || sscanf(field, "%" SCNx64, &bits) != 1) { return 0; }
        value->val.array.lparray[i].xltype = xltypeNum;
        memcpy(&value->val.array.lparray[i].val.num, &bits, sizeof(bits));
    }
    return 1;
}
static int matches(const XLOPER12 *actual, const XLOPER12 *expected, int status) {
    size_t count = (size_t)expected->val.array.rows * (size_t)expected->val.array.columns;
    int error = status == 0 ? 0 : (status <= 4 || status == 8 ? xlerrNum : xlerrValue);
    for (size_t i = 0; i < count; ++i) { if (!(expected->val.array.lparray[i].val.num >= -DBL_MAX && expected->val.array.lparray[i].val.num <= DBL_MAX)) { error = xlerrNum; } }
    if (error != 0) { return actual->xltype == xltypeErr && actual->val.err == error; }
    if (count == 1 && actual->xltype == xltypeNum) { return memcmp(&actual->val.num, &expected->val.array.lparray[0].val.num, sizeof(double)) == 0; }
    if (actual->xltype != xltypeMulti || actual->val.array.rows != expected->val.array.rows || actual->val.array.columns != expected->val.array.columns) { return 0; }
    for (size_t i = 0; i < count; ++i) {
        if (actual->val.array.lparray[i].xltype != xltypeNum || memcmp(&actual->val.array.lparray[i].val.num, &expected->val.array.lparray[i].val.num, sizeof(double)) != 0) { return 0; }
    }
    return 1;
}
int replay(HMODULE module, const char *path) {
    FILE *file = path == NULL ? NULL : fopen(path, "r");
    if (file == NULL) { puts("XLL replay: missing results file"); return 1; }
    unsigned rows = 0; unsigned skipped = 0; unsigned differences = 0; unsigned end = 0;
    char record[16];
    while (fscanf(file, "%15s", record) == 1) {
        if (strcmp(record, "END") == 0) { unsigned total = 0; end = (unsigned)(fscanf(file, "%u", &total) == 1 && total == rows + skipped); break; }
        char name[96]; int status = 0; XLOPER12 a = {0}; XLOPER12 b = {0}; XLOPER12 expected = {0};
        int valid = strcmp(record, "R") == 0 && fscanf(file, "%95s %d", name, &status) == 2;
        valid = valid && read_array(file, &a) && read_array(file, &b) && read_array(file, &expected);
        if (valid != 0) {
            char symbol[100]; (void)snprintf(symbol, sizeof(symbol), "xll_%s", name);
            union { FARPROC raw; XLOPER12 *(WINAPI *call)(XLOPER12 *, XLOPER12 *); } udf = {.raw = GetProcAddress(module, symbol)};
            if (udf.raw == NULL) { ++skipped; }
            else { ++rows; if (!matches(udf.call(&a, &b), &expected, status)) { if (differences < 10) { printf("XLL replay difference %u: %s\n", rows, name); } ++differences; } }
        }
        free(a.val.array.lparray); free(b.val.array.lparray); free(expected.val.array.lparray);
        if (valid == 0) { ++differences; break; }
    }
    (void)fclose(file);
    printf("XLL replay: %u replayed, %u unregistered, %u differences\n", rows, skipped, differences);
    return differences != 0 || end == 0 || rows == 0;
}
