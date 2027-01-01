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
static void publish(void)
{
    while (pending != NULL) {
        entry *item = pending;
        pending = item->next;
        item->next = handles;
        handles = item;
    }
}
static mxArray *apply(const binding *operation, const mxArray *inputs[])
{
    const mxArray *shape = check_arrays(operation->count, inputs);
    mxArray *result = mxCreateNumericArray(mxGetNumberOfDimensions(shape),
                                           mxGetDimensions(shape), mxDOUBLE_CLASS, mxREAL);
    for (size_t index = 0; index < mxGetNumberOfElements(shape); ++index) {
        double args[6] = {0.0, 0.0, 0.0, 0.0, 0.0, 0.0};
        for (int arg = 0; arg < operation->count; ++arg) {
            args[arg] = mxGetPr(inputs[arg])[mxGetNumberOfElements(inputs[arg]) == 1 ? 0 : index];
        }
        const int32_t status = operation->call(args, &mxGetPr(result)[index]);
        if (status != 0) {
            const char *detail = rm_uncertain_status_name(status);
            fail(status == RM_UNCERTAIN_NOT_AN_INPUT ? "not_an_input" : detail, detail);
        }
    }
    publish();
    return result;
}
/* Empty slices still need non-null pointers under the C contract. */
static void vector_arg(const mxArray *value)
{
    (void)check_arrays(1, &value);
    if (mxGetNumberOfDimensions(value) != 2 ||
        (mxGetNumberOfElements(value) != 0 && mxGetM(value) != 1 && mxGetN(value) != 1)) {
        fail("invalid_argument", "Expected a real vector.");
    }
}
static size_t count_arg(const mxArray *value)
{
    vector_arg(value);
    const double number = mxGetScalar(value);
    if (mxGetNumberOfElements(value) != 1 || !isfinite(number) || number < 0.0 ||
        number > 9007199254740991.0 || number >= (double)SIZE_MAX || trunc(number) != number) {
        fail("invalid_argument", "Expected a nonnegative exactly represented integer.");
    }
    return (size_t)number;
}
static uint64_t seed_arg(const mxArray *value)
{
    if (mxIsUint64(value) && !mxIsComplex(value) && !mxIsSparse(value) &&
        mxGetNumberOfElements(value) == 1) { return *(const uint64_t *)mxGetData(value); }
    return (uint64_t)count_arg(value);
}
static rm_uncertain **handle_vector(const mxArray *value)
{
    vector_arg(value);
    const double *ids = mxGetPr(value);
    const size_t n = mxGetNumberOfElements(value);
    for (size_t i = 0; i < n; ++i) { (void)lookup(ids[i]); }
    rm_uncertain **values = (rm_uncertain **)mxCalloc(n == 0 ? 1 : n, sizeof(rm_uncertain *));
    for (size_t i = 0; i < n; ++i) { values[i] = lookup(ids[i])->value; }
    return values;
}
static size_t square_size(size_t n)
{
    if (n != 0 && n > (SIZE_MAX / sizeof(double)) / n) {
        fail("dimension_mismatch", "Covariance dimensions are too large.");
    }
    return n * n;
}
static mxArray *slice_call(const char *name, const mxArray *inputs[])
{
    vector_arg(inputs[0]);
    const size_t n = mxGetNumberOfElements(inputs[0]);
    const size_t entries = square_size(n);
    const int correlated = strcmp(name, "correlated_values") == 0;
    const size_t length = correlated != 0 ? n : entries;
    double empty = 0.0;
    const double *first = n == 0 ? &empty : mxGetPr(inputs[0]);
    int32_t status;
    mxArray *result = mxCreateDoubleMatrix((mwSize)length, 1, mxREAL);
    if (correlated != 0) {
        vector_arg(inputs[1]);
        const double *cov = entries == 0 ? &empty : mxGetPr(inputs[1]);
        if (mxGetNumberOfElements(inputs[1]) != entries) {
            fail("dimension_mismatch", "Covariance needs n*n entries.");
        }
        rm_uncertain **values = (rm_uncertain **)mxCalloc(n == 0 ? 1 : n, sizeof(rm_uncertain *));
        status = rm_uncertain_correlated_values(first, cov, n, values);
        if (status == 0) {
            for (size_t i = 0; i < n; ++i) { mxGetPr(result)[i] = retain(values[i]); }
        }
        mxFree((void *)values);
    } else {
        rm_uncertain **values = handle_vector(inputs[0]);
        status = rm_uncertain_covariance_matrix(values, n, entries == 0 ? &empty : mxGetPr(result));
        mxFree((void *)values);
    }
    if (status != 0) { fail(rm_uncertain_status_name(status), "Slice operation failed."); }
    publish();
    return result;
}
/* Only a guarded MATLAB handle is called while Rust is on the stack. */
static double callback(const double *values, size_t n, void *context)
{
    mxArray *args[2] = {context, mxCreateDoubleMatrix((mwSize)n, 1, mxREAL)};
    mxArray *result = NULL;
    if (n != 0) { memcpy(mxGetPr(args[1]), values, n * sizeof(double)); }
    const int status = mexCallMATLAB(1, &result, 2, args, "feval");
    const double value = status == 0 && result != NULL ? mxGetScalar(result) : (double)NAN;
    mxDestroyArray(args[1]);
    if (result != NULL) { mxDestroyArray(result); }
    return value;
}
static mxArray *monte_carlo_call(const mxArray *inputs[])
{
    if (!mxIsClass(inputs[1], "function_handle")) {
        fail("invalid_argument", "Expected a guarded function handle.");
    }
    const size_t samples = count_arg(inputs[2]);
    const uint64_t seed = seed_arg(inputs[3]);
    rm_uncertain **values = handle_vector(inputs[0]);
    mxArray *guarded = mxDuplicateArray(inputs[1]);
    rm_uncertain_mc_result summary = {0};
    const int32_t status = rm_uncertain_monte_carlo(values, mxGetNumberOfElements(inputs[0]),
                                                  callback, guarded, samples, seed, &summary);
    mxDestroyArray(guarded);
    mxFree((void *)values);
    if (status != 0) { fail(rm_uncertain_status_name(status), "Monte Carlo operation failed."); }
    mxArray *result = mxCreateDoubleMatrix(5, 1, mxREAL);
    double *out = mxGetPr(result);
    out[0] = summary.mean; out[1] = summary.std_dev; out[2] = summary.low;
    out[3] = summary.high; out[4] = (double)summary.samples;
    return result;
}
#include "mex_stats.h"
static mxArray *dispatch(const char *name, int count, const mxArray *inputs[])
{
    if (is_stats_name(name)) { return stats_call(name, count, inputs); }
    if ((count == 2 && strcmp(name, "correlated_values") == 0) ||
        (count == 1 && strcmp(name, "covariance_matrix") == 0)) {
        return slice_call(name, inputs);
    }
    if (count == 4 && strcmp(name, "monte_carlo") == 0) { return monte_carlo_call(inputs); }
    return apply(find_binding(name, count), inputs);
}
/* Text operations take scalars and UTF-8 text, without handle ownership. */
static double text_scalar(const mxArray *value)
{
    (void)check_arrays(1, &value);
    if (mxGetNumberOfElements(value) != 1) {
        fail("invalid_argument", "Text options and values must be double scalars.");
    }
    return mxGetScalar(value);
}
static mxArray *format_call(const mxArray *inputs[])
{
    double value = text_scalar(inputs[0]);
    double uncertainty = text_scalar(inputs[1]);
    rm_uncertain_format_options options;
    options.digits = integer_arg(text_scalar(inputs[2]));
    options.style = integer_arg(text_scalar(inputs[3]));
    options.exponent = integer_arg(text_scalar(inputs[4]));
    options.always_sign = integer_arg(text_scalar(inputs[5]));
    size_t needed = 0;
    int32_t status = rm_uncertain_format(value, uncertainty, &options, NULL, 0, &needed);
    if (status != 0) { fail(rm_uncertain_status_name(status), "Cannot format value."); }
    uint8_t *buffer = mxMalloc(needed + 1);
    status = rm_uncertain_format(value, uncertainty, &options, buffer, needed + 1, &needed);
    if (status != 0) { mxFree(buffer); fail(rm_uncertain_status_name(status), "Cannot format value."); }
    mxArray *out = mxCreateString((const char *)buffer);
    mxFree(buffer);
    return out;
}
static mxArray *parse_call(const mxArray *inputs[])
{
    if (!mxIsChar(inputs[0]) || mxGetM(inputs[0]) > 1) {
        fail("invalid_argument", "Text must be one character row.");
    }
    char *text = mxArrayToString(inputs[0]);
    if (text == NULL) { fail("invalid_argument", "Cannot encode text."); }
    mxArray *out = mxCreateDoubleMatrix(1, 2, mxREAL);
    int32_t status = rm_uncertain_parse((const uint8_t *)text, strlen(text),
        integer_arg(text_scalar(inputs[1])), mxGetPr(out), mxGetPr(out) + 1, NULL, NULL);
    mxFree(text);
    if (status != 0) { mxDestroyArray(out); fail(rm_uncertain_status_name(status), "Cannot parse text."); }
    return out;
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
    } else if (nrhs == 7 && strcmp(name, "format") == 0) {
        plhs[0] = format_call(&prhs[1]);
    } else if (nrhs == 3 && strcmp(name, "parse") == 0) {
        plhs[0] = parse_call(&prhs[1]);
    } else {
        plhs[0] = dispatch(name, nrhs - 1, &prhs[1]);
    }
}
