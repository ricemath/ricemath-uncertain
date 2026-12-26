/* Fits, weighted means and line fits: struct results, included by mex_core.c. */
static void check_status(int32_t status)
{
    if (status != 0) { fail(rm_uncertain_status_name(status), "Operation failed."); }
}
/* A real vector (or matrix) argument with exactly count elements; count < 0 takes any. */
static const double *real_arg(const mxArray *value, long count)
{
    static const double empty[8] = {0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0};
    (void)check_arrays(1, &value);
    if (count >= 0 && mxGetNumberOfElements(value) != (size_t)count) {
        fail("dimension_mismatch", "Argument length does not match the data length.");
    }
    return mxGetNumberOfElements(value) == 0 ? empty : mxGetPr(value);
}
/* An optional correlation vector: [] means none. */
static const double *optional_arg(const mxArray *value, size_t n)
{
    if (mxGetNumberOfElements(value) == 0 && mxIsDouble(value)) { return NULL; }
    return real_arg(value, (long)n);
}
static double scalar_arg(const mxArray *value)
{
    return real_arg(value, 1)[0];
}
static size_t length_of(const mxArray *value)
{
    (void)check_arrays(1, &value);
    return mxGetNumberOfElements(value);
}
/* Copy a MATLAB (column-major) r by c matrix to a row-major buffer. */
static double *row_major(const mxArray *value, size_t rows, size_t cols)
{
    const double *source = real_arg(value, (long)(rows * cols));
    double *out = (double *)mxCalloc(rows * cols == 0 ? 1 : rows * cols, sizeof(double));
    for (size_t r = 0; r < rows; ++r) {
        for (size_t c = 0; c < cols; ++c) { out[r * cols + c] = source[c * rows + r]; }
    }
    return out;
}
static mxArray *column(const double *values, size_t n)
{
    mxArray *result = mxCreateDoubleMatrix((mwSize)n, 1, mxREAL);
    if (n != 0) { memcpy(mxGetPr(result), values, n * sizeof(double)); }
    return result;
}
static mxArray *square(const double *row_values, size_t n)
{
    mxArray *result = mxCreateDoubleMatrix((mwSize)n, (mwSize)n, mxREAL);
    for (size_t r = 0; r < n; ++r) {
        for (size_t c = 0; c < n; ++c) { mxGetPr(result)[c * n + r] = row_values[r * n + c]; }
    }
    return result;
}
static mxArray *number(double value) { return mxCreateDoubleScalar(value); }
static mxArray *record(const char *const *names, mxArray *const *values, int count)
{
    const char *keys[8] = {NULL};
    for (int index = 0; index < count && index < 8; ++index) { keys[index] = names[index]; }
    mxArray *result = mxCreateStructMatrix(1, 1, count, keys);
    for (int index = 0; index < count; ++index) { mxSetFieldByNumber(result, 0, index, values[index]); }
    return result;
}
static mxArray *fit_record(const double *params, const double *cov, size_t p, const rm_uncertain_fit_stats *s)
{
    static const char *const names[] = {"params", "cov", "chi2", "dof", "scale"};
    mxArray *values[] = {column(params, p), square(cov, p), number(s->chi2), number((double)s->dof),
                         number(s->scale)};
    return record(names, values, 5);
}
static mxArray *combine_record(const rm_uncertain_combine_result *r, mxArray *handle)
{
    static const char *const names[] = {"mean", "u_internal", "chi2", "dof", "birge_ratio",
                                        "u_external", "value"};
    mxArray *values[] = {number(r->mean), number(r->u_internal), number(r->chi2), number((double)r->dof),
                         number(r->birge_ratio), number(r->u_external), handle};
    return record(names, values, handle == NULL ? 6 : 7);
}
static int32_t scale_arg(const mxArray *value) { return scalar_arg(value) != 0.0 ? 1 : 0; }
static mxArray *fit_data_call(const char *name, int count, const mxArray *in[])
{
    double params[16] = {0.0}, cov[256] = {0.0};
    rm_uncertain_fit_stats stats = {0};
    const size_t n = length_of(in[0]);
    if (strcmp(name, "fit_line_weighted") == 0 && count == 4) {
        check_status(rm_uncertain_fit_line_weighted(real_arg(in[0], -1), real_arg(in[1], (long)n),
            real_arg(in[2], (long)n), n, scale_arg(in[3]), params, cov, &stats));
        return fit_record(params, cov, 2, &stats);
    }
    if (strcmp(name, "fit_line_york") == 0 && count == 6) {
        check_status(rm_uncertain_fit_line_york(real_arg(in[0], -1), real_arg(in[1], (long)n),
            real_arg(in[2], (long)n), real_arg(in[3], (long)n), optional_arg(in[4], n), n,
            scale_arg(in[5]), params, cov, &stats));
        return fit_record(params, cov, 2, &stats);
    }
    if (strcmp(name, "fit_polynomial") == 0 && count == 5) {
        const size_t degree = count_arg(in[3]);
        size_t work_len = 0;
        if (degree > 14) { fail("dimension_mismatch", "Degree is too large for this gateway."); }
        check_status(rm_uncertain_fit_work_len_normal(degree + 1, &work_len));
        double *work = (double *)mxCalloc(work_len == 0 ? 1 : work_len, sizeof(double));
        const int32_t status = rm_uncertain_fit_polynomial(real_arg(in[0], -1), real_arg(in[1], (long)n),
            real_arg(in[2], (long)n), n, degree, scale_arg(in[4]), params, cov, work, work_len, &stats);
        mxFree(work);
        check_status(status);
        return fit_record(params, cov, degree + 1, &stats);
    }
    fail("invalid_argument", "Unknown function or wrong argument count.");
    return NULL;
}
static mxArray *model_call(const char *name, int count, const mxArray *in[])
{
    double params[16] = {0.0}, cov[256] = {0.0};
    rm_uncertain_fit_stats stats = {0};
    const int general = strcmp(name, "fit_gls") == 0;
    if (count != 4 || (!general && strcmp(name, "fit_linear_model") != 0)) {
        fail("invalid_argument", "Unknown function or wrong argument count.");
    }
    const size_t n = length_of(in[1]);
    const size_t p = mxGetN(in[0]);
    size_t work_len = 0;
    if (p > 15 || mxGetM(in[0]) != n) { fail("dimension_mismatch", "Design must be n by p, p at most 15."); }
    double *design = row_major(in[0], n, p);
    double *spread = general ? row_major(in[2], n, n) : NULL;
    if (general) { check_status(rm_uncertain_fit_work_len_gls(n, p, &work_len)); }
    else { check_status(rm_uncertain_fit_work_len_normal(p, &work_len)); }
    double *work = (double *)mxCalloc(work_len == 0 ? 1 : work_len, sizeof(double));
    const int32_t status = general
        ? rm_uncertain_fit_gls(design, p, real_arg(in[1], -1), spread, n, scale_arg(in[3]), params, cov,
                               work, work_len, &stats)
        : rm_uncertain_fit_linear_model(design, p, real_arg(in[1], -1), real_arg(in[2], (long)n), n,
                                        scale_arg(in[3]), params, cov, work, work_len, &stats);
    mxFree(work);
    mxFree(design);
    if (spread != NULL) { mxFree(spread); }
    check_status(status);
    return fit_record(params, cov, p, &stats);
}
static mxArray *line_call(const char *name, int count, const mxArray *in[])
{
    double params[2] = {0.0}, cov[4] = {0.0}, out = 0.0, value = 0.0, spread = 0.0;
    if (strcmp(name, "line_predict") == 0 && count == 3) {
        double *matrix = row_major(in[1], 2, 2);
        const int32_t status = rm_uncertain_line_predict(real_arg(in[0], 2), matrix, scalar_arg(in[2]),
                                                         &value, &spread);
        mxFree(matrix);
        check_status(status);
        static const char *const names[] = {"value", "std_dev"};
        mxArray *values[] = {number(value), number(spread)};
        return record(names, values, 2);
    }
    const size_t n = length_of(in[0]);
    const double *x = real_arg(in[0], -1), *y = real_arg(in[1], (long)n);
    const double *sx = real_arg(in[2], (long)n), *sy = real_arg(in[3], (long)n);
    const double *rho = optional_arg(in[4], n);
    if (strcmp(name, "fit_line_bces") == 0 && count == 6) {
        rm_uncertain_bces_stats stats = {0};
        check_status(rm_uncertain_fit_line_bces(x, y, sx, sy, rho, n, integer_arg(scalar_arg(in[5])),
                                                params, cov, &stats));
        static const char *const names[] = {"params", "cov", "mean_x", "mean_y", "intrinsic_variance"};
        mxArray *values[] = {column(params, 2), square(cov, 2), number(stats.mean_x),
                             number(stats.mean_y), number(stats.intrinsic_variance)};
        return record(names, values, 5);
    }
    if ((strcmp(name, "line_chi2") == 0 || strcmp(name, "line_ln_likelihood") == 0) && count == 7) {
        const int32_t status = strcmp(name, "line_chi2") == 0
            ? rm_uncertain_line_chi2(x, y, sx, sy, rho, n, real_arg(in[5], 2), scalar_arg(in[6]), &out)
            : rm_uncertain_line_ln_likelihood(x, y, sx, sy, rho, n, real_arg(in[5], 2),
                                              scalar_arg(in[6]), &out);
        check_status(status);
        return number(out);
    }
    rm_uncertain_line_scatter_fit fit = {0};
    if (strcmp(name, "fit_line_scatter") == 0 && count == 5) {
        check_status(rm_uncertain_fit_line_scatter(x, y, sx, sy, rho, n, params, cov, &fit));
    } else if (strcmp(name, "line_scatter_at_chi2") == 0 && count == 6) {
        check_status(rm_uncertain_line_scatter_at_chi2(x, y, sx, sy, rho, n, scalar_arg(in[5]),
                                                       params, cov, &fit));
    } else if (strcmp(name, "fit_line_scatter_ml") == 0 && count == 5) {
        rm_uncertain_line_scatter_ml_fit ml = {0};
        check_status(rm_uncertain_fit_line_scatter_ml(x, y, sx, sy, rho, n, params, cov, &ml));
        static const char *const names[] = {"params", "cov", "intrinsic_sd", "intrinsic_variance",
                                            "intrinsic_variance_sd", "ln_likelihood"};
        mxArray *values[] = {column(params, 2), square(cov, 2), number(ml.intrinsic_sd),
                             number(ml.intrinsic_variance), number(ml.intrinsic_variance_sd),
                             number(ml.ln_likelihood)};
        return record(names, values, 6);
    } else {
        fail("invalid_argument", "Unknown function or wrong argument count.");
    }
    static const char *const names[] = {"params", "cov", "intrinsic_sd", "chi2", "dof"};
    mxArray *values[] = {column(params, 2), square(cov, 2), number(fit.intrinsic_sd), number(fit.chi2),
                         number((double)fit.dof)};
    return record(names, values, 5);
}
/* fit_line_bayes(x, y, sx, sy, rho, upper, options): options = [components burn_in samples thin seed]. */
static mxArray *bayes_call(int count, const mxArray *in[])
{
    double params[2] = {0.0}, cov[4] = {0.0};
    rm_uncertain_line_bayes_fit fit = {0};
    rm_uncertain_line_bayes_options options;
    size_t work_len = 0;
    if (count != 7) { fail("invalid_argument", "Unknown function or wrong argument count."); }
    const size_t n = length_of(in[0]);
    const double *setting = real_arg(in[6], 5);
    const double *upper_values = optional_arg(in[5], n);
    uint8_t *upper = NULL;
    options.components = (size_t)setting[0]; options.burn_in = (size_t)setting[1];
    options.samples = (size_t)setting[2]; options.thin = (size_t)setting[3];
    options.seed = (uint64_t)setting[4];
    if (setting[0] < 0.0 || setting[1] < 0.0 || setting[2] < 0.0 || setting[3] < 0.0 || setting[4] < 0.0 ||
        setting[2] > 1e7 || setting[0] > 1e4) {
        fail("invalid_argument", "Options must be small nonnegative integers.");
    }
    if (upper_values != NULL) {
        upper = (uint8_t *)mxCalloc(n == 0 ? 1 : n, 1);
        for (size_t i = 0; i < n; ++i) { upper[i] = upper_values[i] != 0.0 ? 1 : 0; }
    }
    check_status(rm_uncertain_line_bayes_work_len(n, options.components, &work_len));
    double *work = (double *)mxCalloc(work_len == 0 ? 1 : work_len, sizeof(double));
    mxArray *chain = mxCreateDoubleMatrix(3, (mwSize)options.samples, mxREAL);
    const int32_t status = rm_uncertain_fit_line_bayes(real_arg(in[0], -1), real_arg(in[1], (long)n),
        real_arg(in[2], (long)n), real_arg(in[3], (long)n), optional_arg(in[4], n), upper, n, &options,
        work, work_len, options.samples == 0 ? NULL : mxGetPr(chain), 3 * options.samples, params, cov, &fit);
    mxFree(work);
    if (upper != NULL) { mxFree(upper); }
    if (status != 0) { mxDestroyArray(chain); }
    check_status(status);
    static const char *const names[] = {"params", "cov", "scatter_mean", "scatter_sd", "samples", "chain"};
    mxArray *values[] = {column(params, 2), square(cov, 2), number(fit.scatter_mean),
                         number(fit.scatter_sd), number((double)fit.samples), chain};
    return record(names, values, 6);
}
static mxArray *mean_call(const char *name, int count, const mxArray *in[])
{
    rm_uncertain_combine_result result = {0};
    if (strcmp(name, "weighted_mean_of") == 0 && count == 1) {
        rm_uncertain *mean = NULL;
        rm_uncertain **values = handle_vector(in[0]);
        const int32_t status = rm_uncertain_weighted_mean_of((const rm_uncertain *const *)values,
                                                             mxGetNumberOfElements(in[0]), &mean, &result);
        mxFree((void *)values);
        check_status(status);
        mxArray *shown = number(retain(mean));
        publish();
        return combine_record(&result, shown);
    }
    const size_t n = length_of(in[0]);
    const double *first = real_arg(in[0], -1);
    if (strcmp(name, "weights_of_mean") == 0 && count == 1) {
        double *weights = (double *)mxCalloc(n == 0 ? 1 : n, sizeof(double));
        const int32_t status = rm_uncertain_weights_of_mean(first, n, weights);
        mxArray *shown = column(weights, n);
        mxFree(weights);
        if (status != 0) { mxDestroyArray(shown); }
        check_status(status);
        return shown;
    }
    if (count != 2) { fail("invalid_argument", "Unknown function or wrong argument count."); }
    if (strcmp(name, "weighted_mean") == 0 || strcmp(name, "weighted_mean_scaled") == 0) {
        const double *u = real_arg(in[1], (long)n);
        check_status(strcmp(name, "weighted_mean") == 0 ? rm_uncertain_weighted_mean(first, u, n, &result)
                                                        : rm_uncertain_weighted_mean_scaled(first, u, n, &result));
        return combine_record(&result, NULL);
    }
    size_t work_len = 0;
    if (strcmp(name, "weighted_mean_correlated") != 0) {
        fail("invalid_argument", "Unknown function or wrong argument count.");
    }
    check_status(rm_uncertain_combine_work_len(n, &work_len));
    double *spread = row_major(in[1], n, n);
    double *work = (double *)mxCalloc(work_len == 0 ? 1 : work_len, sizeof(double));
    const int32_t status = rm_uncertain_weighted_mean_correlated(first, spread, n, work, work_len, &result);
    mxFree(work);
    mxFree(spread);
    check_status(status);
    return combine_record(&result, NULL);
}
/* The ratio interval: kind as text, then low and high; a limit that does not exist is NaN. */
static mxArray *ratio_call(const char *name, int count, const mxArray *in[])
{
    static const char *const kinds[] = {"Bounded", "Outside", "AtMost", "AtLeast", "Unlimited"};
    rm_uncertain_ratio_result result = {0};
    if (strcmp(name, "ratio_interval") == 0 && count == 6) {
        check_status(rm_uncertain_ratio_interval(scalar_arg(in[0]), scalar_arg(in[1]), scalar_arg(in[2]),
                                                 scalar_arg(in[3]), scalar_arg(in[4]), scalar_arg(in[5]),
                                                 &result));
    } else if (strcmp(name, "ratio_interval_of") == 0 && count == 3) {
        check_status(rm_uncertain_ratio_interval_of(lookup(scalar_arg(in[0]))->value,
                                                    lookup(scalar_arg(in[1]))->value,
                                                    scalar_arg(in[2]), &result));
    } else {
        fail("invalid_argument", "Wrong number of arguments for the ratio interval.");
    }
    static const char *const names[] = {"kind", "low", "high"};
    mxArray *values[] = {mxCreateString(kinds[result.kind >= 0 && result.kind <= 4 ? result.kind : 4]),
                         number(result.low), number(result.high)};
    return record(names, values, 3);
}
static int is_stats_name(const char *name)
{
    static const char *const names[] = {"fit_line_weighted", "fit_line_york", "fit_polynomial",
        "fit_linear_model", "fit_gls", "line_predict", "fit_line_bces", "line_chi2", "line_ln_likelihood",
        "fit_line_scatter", "line_scatter_at_chi2", "fit_line_scatter_ml", "fit_line_bayes",
        "weighted_mean", "weighted_mean_scaled", "weighted_mean_correlated", "weights_of_mean",
        "weighted_mean_of", "ratio_interval", "ratio_interval_of"};
    for (size_t index = 0; index < sizeof(names) / sizeof(names[0]); ++index) {
        if (strcmp(name, names[index]) == 0) { return 1; }
    }
    return 0;
}
static mxArray *stats_call(const char *name, int count, const mxArray *in[])
{
    mxArray *result = NULL;
    if (strncmp(name, "ratio", 5) == 0) { result = ratio_call(name, count, in); }
    else if (strncmp(name, "weigh", 5) == 0) { result = mean_call(name, count, in); }
    else if (strcmp(name, "fit_line_bayes") == 0) { result = bayes_call(count, in); }
    else if (strncmp(name, "fit_line_w", 10) == 0 || strcmp(name, "fit_line_york") == 0 ||
             strcmp(name, "fit_polynomial") == 0) { result = fit_data_call(name, count, in); }
    else if (strcmp(name, "fit_linear_model") == 0 || strcmp(name, "fit_gls") == 0) {
        result = model_call(name, count, in);
    } else { result = line_call(name, count, in); }
    publish();
    return result;
}
