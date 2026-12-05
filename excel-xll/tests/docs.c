/* Included by harness.c so the fixed gate build and lint steps check this file. */
#include "xll_abi.h"
#include <minwindef.h>
#include <libloaderapi.h>
#include <stddef.h>
#include <math.h>
#include <stdio.h>
#include <string.h>

typedef XLOPER12 *(WINAPI *docs_udf_fn)(XLOPER12 *, XLOPER12 *);

typedef struct { char text[256]; } docs_line;

static int docs_example(HMODULE module, docs_line lines[4]) {
    XLOPER12 cells[] = {
        {.val.num = 1, .xltype = xltypeNum}, {.val.num = 0, .xltype = xltypeNum},
        {.val.num = 1, .xltype = xltypeNum}, {.val.num = 0.1, .xltype = xltypeNum}
    };
    XLOPER12 value = {.val.array = {cells, 1, 4}, .xltype = xltypeMulti};
    const char *const symbols[] = {"xll_covariance", "xll_erf", "xll_gamma", "xll_correlation"};
    const char *const names[] = {"COVARIANCE(x,x)", "ERF(x)", "GAMMA(x)", "CORRELATION(exact,exact)"};
    for (size_t i = 0; i < 4; ++i) {
        union { FARPROC raw; docs_udf_fn call; } udf = {.raw = GetProcAddress(module, symbols[i])};
        if (udf.raw == NULL) { printf("XLL docs: missing export %s\n", symbols[i]); return 1; }
        if (i == 3) { value.val.array.columns = 2; }
        const XLOPER12 *out = udf.call(&value, &value);
        if (out == NULL) { return 1; }
        if (i == 0 && out->xltype == xltypeNum) {
            (void)snprintf(lines[i].text, 256, "UNCERTAIN.%s: %.12g", names[i], out->val.num);
        } else if ((i == 1 || i == 2) && out->xltype == xltypeMulti &&
                   out->val.array.rows == 1 && out->val.array.columns == 4 &&
                   out->val.array.lparray[0].xltype == xltypeNum && out->val.array.lparray[3].xltype == xltypeNum) {
            (void)snprintf(lines[i].text, 256, "UNCERTAIN.%s: %.12g +/- %.12g", names[i],
                           out->val.array.lparray[0].val.num, fabs(out->val.array.lparray[3].val.num));
        } else if (i == 3 && out->xltype == xltypeErr && out->val.err == xlerrNum) {
            (void)snprintf(lines[i].text, 256, "UNCERTAIN.%s: #NUM!", names[i]);
        } else { printf("XLL docs: unexpected result for %s\n", names[i]); return 1; }
        puts(lines[i].text);
    }
    return 0;
}

static void docs_trim(char *line) {
    size_t end = strcspn(line, "\r\n");
    if (end < 1024) { line[end] = '\0'; }
}

/* Given a document example, when an output line differs, then name its line and fail. */
static int docs_compare(FILE *file, const docs_line lines[4], unsigned *line_number) {
    char line[1024];
    if (fgets(line, sizeof(line), file) == NULL) { return 1; }
    ++*line_number; docs_trim(line);
    if (strcmp(line, "```text") != 0) { printf("XLL docs line %u: expected ```text, found %s\n", *line_number, line); return 1; }
    for (size_t i = 0; i < 4; ++i) {
        if (fgets(line, sizeof(line), file) == NULL) { line[0] = '\0'; }
        ++*line_number; docs_trim(line);
        if (strcmp(line, lines[i].text) != 0) {
            printf("XLL docs line %u: expected [%s], found [%s]\n", *line_number, lines[i].text, line); return 1;
        }
    }
    if (fgets(line, sizeof(line), file) == NULL) { return 1; }
    ++*line_number; docs_trim(line);
    if (strcmp(line, "```") != 0) { printf("XLL docs line %u: expected closing fence, found %s\n", *line_number, line); return 1; }
    return 0;
}

/* Given the registered ids and exported UDFs, when the harness runs, then the guide covers both. */
int docs_check(HMODULE module);
int docs_check(HMODULE module) {
    docs_line lines[4] = {{{0}}};
    if (docs_example(module, lines) != 0) { return 1; }
    FILE *file = fopen("docs/excel-xll.md", "r");
    if (file == NULL) { puts("XLL docs: cannot open docs/excel-xll.md"); return 1; }
    const char *const rows[] = {
#define UDF(name, id, shape, help) "| `UNCERTAIN." #id "` |",
#include "udf_list.h"
#undef UDF
    };
    unsigned seen[sizeof(rows) / sizeof(rows[0])] = {0};
    char line[1024]; unsigned line_number = 0; unsigned examples = 0; int failed = 0;
    while (fgets(line, sizeof(line), file) != NULL) {
        ++line_number; docs_trim(line);
        for (size_t i = 0; i < sizeof(rows) / sizeof(rows[0]); ++i) {
            if (strncmp(line, rows[i], strlen(rows[i])) == 0) { ++seen[i]; }
        }
        if (strcmp(line, "<!-- expected output of the XLL harness example -->") == 0) {
            ++examples; failed |= docs_compare(file, lines, &line_number);
            if (failed != 0) { break; }
        }
    }
    if (ferror(file) != 0) { failed = 1; }
    (void)fclose(file);
    if (examples != 1) { puts("XLL docs: expected exactly one example marker"); failed = 1; }
    for (size_t i = 0; i < sizeof(rows) / sizeof(rows[0]); ++i) {
        if (seen[i] != 1) { printf("XLL docs: expected one function row %s (found %u)\n", rows[i], seen[i]); failed = 1; }
    }
    return failed;
}
