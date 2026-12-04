/* One gateway owns all handles; IDs are validated, never cast to pointers. */
#include "mex.h"
#include "ricemath_uncertain.h"
#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
typedef struct entry {
    double id;
    rm_uncertain *value;
    struct entry *next;
} entry;
static entry *handles = NULL;
/* Publish new handles only after the entire array operation succeeds. */
static entry *pending = NULL;
static double next_id = 1.0;
static void release_list(entry **list)
{
    while (*list != NULL) {
        entry *item = *list;
        *list = item->next;
        rm_uncertain_free(item->value);
        mxFree(item);
    }
}
static void fail(const char *kind, const char *detail)
{
    char identifier[128];
    release_list(&pending);
    (void)snprintf(identifier, sizeof(identifier), "ricemath:uncertain:%s", kind);
    mexErrMsgIdAndTxt(identifier, "%s", detail);
    abort(); /* The MEX error never returns; also make this visible to C analyzers. */
}
static entry *lookup(double id)
{
    for (entry *item = handles; item != NULL; item = item->next) {
        if (item->id == id) { return item; }
    }
    fail("invalid_argument", "Unknown or freed handle ID.");
    return NULL;
}
static double retain(rm_uncertain *value)
{
    entry *item = mxMalloc(sizeof(*item));
    item->id = next_id++;
    item->value = value;
    item->next = pending;
    pending = item;
    mexMakeMemoryPersistent(item);
    return item->id;
}
static void release_all(void)
{
    release_list(&pending);
    release_list(&handles);
}
static void release(double id)
{
    entry *item = lookup(id);
    entry **link = &handles;
    while (*link != item) { link = &(*link)->next; }
    *link = item->next;
    rm_uncertain_free(item->value);
    mxFree(item);
}
static int32_t integer_arg(double value)
{
    if (!isfinite(value) || value < INT32_MIN || value > INT32_MAX || trunc(value) != value) {
        fail("invalid_argument", "Expected an int32 integer.");
    }
    return (int32_t)value;
}
typedef struct binding {
    const char *name;
    int count;
    int32_t (*call)(const double *args, double *out);
} binding;
#include "ricemath_uncertain_mex_table.h"
static mxArray *function_list(void)
{
    const size_t count = sizeof(function_names) / sizeof(function_names[0]);
    mxArray *result = mxCreateCellMatrix((mwSize)count, 1);
    for (size_t index = 0; index < count; ++index) {
        mxSetCell(result, (mwIndex)index, mxCreateString(function_names[index]));
    }
    return result;
}
static const binding *find_binding(const char *name, int count)
{
    for (size_t index = 0; index < sizeof(bindings) / sizeof(bindings[0]); ++index) {
        if (strcmp(name, bindings[index].name) == 0 && count == bindings[index].count) {
            return &bindings[index];
        }
    }
    fail("invalid_argument", "Unknown function or wrong argument count.");
    return NULL;
}
static const mxArray *check_arrays(int count, const mxArray *inputs[])
{
    const mxArray *shape = inputs[0];
    for (int index = 0; index < count; ++index) {
        const mxArray *value = inputs[index];
        if (!mxIsDouble(value) || mxIsComplex(value) || mxIsSparse(value)) {
            fail("invalid_argument", "Expected full real double arrays.");
        }
        if (mxGetNumberOfElements(value) != 1) { shape = value; }
    }
    for (int index = 0; index < count; ++index) {
        const mxArray *value = inputs[index];
        if (mxGetNumberOfElements(value) == 1) { continue; }
        if (mxGetNumberOfDimensions(value) != mxGetNumberOfDimensions(shape) ||
            memcmp(mxGetDimensions(value), mxGetDimensions(shape),
                   (size_t)mxGetNumberOfDimensions(shape) * sizeof(mwSize)) != 0) {
            fail("dimension_mismatch", "Array dimensions must match or be scalar.");
        }
    }
    return shape;
}
static mxArray *apply(const binding *operation, const mxArray *inputs[])
{
    const mxArray *shape = check_arrays(operation->count, inputs);
    mxArray *result = mxCreateNumericArray(mxGetNumberOfDimensions(shape),
                                           mxGetDimensions(shape), mxDOUBLE_CLASS, mxREAL);
    for (size_t index = 0; index < mxGetNumberOfElements(shape); ++index) {
        double args[2] = {0.0, 0.0};
        for (int arg = 0; arg < operation->count; ++arg) {
            args[arg] = mxGetPr(inputs[arg])[mxGetNumberOfElements(inputs[arg]) == 1 ? 0 : index];
        }
        const int32_t status = operation->call(args, &mxGetPr(result)[index]);
        if (status != 0) {
            const char *detail = rm_uncertain_status_name(status);
            fail(status == RM_UNCERTAIN_NOT_AN_INPUT ? "not_an_input" : detail, detail);
        }
    }
    while (pending != NULL) {
        entry *item = pending;
        pending = item->next;
        item->next = handles;
        handles = item;
    }
    return result;
}
void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    static int initialized = 0;
    char name[80];
    if (nrhs < 1 || nlhs > 1 || !mxIsChar(prhs[0]) ||
        mxGetString(prhs[0], name, sizeof(name)) != 0) {
        fail("invalid_argument", "Pass a function name and its arguments, with at most one output.");
    }
    if (initialized == 0) { mexAtExit(release_all); initialized = 1; }
    if (nrhs == 1 && strcmp(name, "version") == 0) {
        plhs[0] = mxCreateString(rm_uncertain_version());
    } else if (nrhs == 1 && strcmp(name, "functions") == 0) {
        plhs[0] = function_list();
    } else if (nrhs == 2 && strcmp(name, "status_name") == 0) {
        (void)check_arrays(1, &prhs[1]);
        if (mxGetNumberOfElements(prhs[1]) != 1) {
            fail("invalid_argument", "Status must be scalar.");
        }
        plhs[0] = mxCreateString(rm_uncertain_status_name(integer_arg(mxGetScalar(prhs[1]))));
    } else if (nrhs == 2 && strcmp(name, "free") == 0) {
        (void)check_arrays(1, &prhs[1]);
        for (size_t index = 0; index < mxGetNumberOfElements(prhs[1]); ++index) {
            release(mxGetPr(prhs[1])[index]);
        }
        plhs[0] = mxCreateDoubleMatrix(0, 0, mxREAL);
    } else {
        plhs[0] = apply(find_binding(name, nrhs - 1), &prhs[1]);
    }
}
