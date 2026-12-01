#include "ricemath_uncertain.h"
#include <math.h>
#include <stdio.h>
#include <string.h>

static unsigned checks;
static int failed;

static void check(int ok, const char *name, const char *part)
{
    ++checks;
    if (!ok) {
        printf("FAIL: %s %s\n", name, part);
        failed = 1;
    }
}

/* Relative tolerance is specified in the C smoke work packet, section 5. */
static int near(double got, double want)
{
    return fabs(got - want) <= 1e-12 * fabs(want);
}

typedef int32_t (*reader)(const rm_uncertain *, double *);

static double read_value(reader get, const rm_uncertain *x, const char *name)
{
    double value = NAN;
    check(get(x, &value) == RM_UNCERTAIN_OK, name, "read status");
    return value;
}

static void inspect(const rm_uncertain *x, const char *name, double want, double dev)
{
    double got = read_value(rm_uncertain_nominal, x, name);
    double sigma = read_value(rm_uncertain_std_dev, x, name);
    check(near(got, want), name, "nominal");
    check(dev < 0.0 ? isfinite(sigma) && sigma > 0.0 : near(sigma, dev),
          name, "standard deviation");
}

/* Each invocation owns and frees its result, including on a failed check. */
#define RESULT(name, call, want, dev) do { \
    rm_uncertain *r = NULL; \
    int32_t status = (call); \
    check(status == RM_UNCERTAIN_OK, name, "status"); \
    inspect(r, name, want, dev); \
    rm_uncertain_free(r); \
} while (0)

typedef int32_t (*unary)(const rm_uncertain *, rm_uncertain **);
static const struct {
    const char *name;
    unary apply;
    double (*reference)(double);
    double input;
} cases[] = {
    {"exp", rm_uncertain_exp, exp, 0.5},
    {"exp2", rm_uncertain_exp2, exp2, 0.5},
    {"exp_m1", rm_uncertain_exp_m1, expm1, 0.5},
    {"ln", rm_uncertain_ln, log, 0.5},
    {"ln_1p", rm_uncertain_ln_1p, log1p, 0.5},
    {"log10", rm_uncertain_log10, log10, 0.5},
    {"log2", rm_uncertain_log2, log2, 0.5},
    {"sqrt", rm_uncertain_sqrt, sqrt, 0.5},
    {"cbrt", rm_uncertain_cbrt, cbrt, 0.5},
    {"sin", rm_uncertain_sin, sin, 0.5},
    {"cos", rm_uncertain_cos, cos, 0.5},
    {"tan", rm_uncertain_tan, tan, 0.5},
    {"asin", rm_uncertain_asin, asin, 0.5},
    {"acos", rm_uncertain_acos, acos, 0.5},
    {"atan", rm_uncertain_atan, atan, 0.5},
    {"sinh", rm_uncertain_sinh, sinh, 0.5},
    {"cosh", rm_uncertain_cosh, cosh, 0.5},
    {"tanh", rm_uncertain_tanh, tanh, 0.5},
    {"asinh", rm_uncertain_asinh, asinh, 0.5},
    {"acosh", rm_uncertain_acosh, acosh, 1.5},
    {"atanh", rm_uncertain_atanh, atanh, 0.5},
    {"abs", rm_uncertain_abs, fabs, 0.5},
    {"erf", rm_uncertain_erf, erf, 0.5},
    {"erfc", rm_uncertain_erfc, erfc, 0.5},
    {"gamma", rm_uncertain_gamma, tgamma, 0.5}
};

static double sum_count(const double *x, size_t n, void *user_data)
{
    double sum = 0.0;
    size_t i;
    ++*(unsigned long *)user_data;
    for (i = 0; i < n; ++i) {
        sum += x[i];
    }
    return sum;
}

<<<<<<< HEAD
/* Compare floating-point object bytes without including struct padding. */
static int same_double_bits(double first, double second)
{
    unsigned char first_bytes[sizeof first];
    unsigned char second_bytes[sizeof second];
    memcpy(first_bytes, &first, sizeof first);
    memcpy(second_bytes, &second, sizeof second);
    return memcmp(first_bytes, second_bytes, sizeof first_bytes) == 0;
}

static void check_monte_carlo(rm_uncertain *x, rm_uncertain *y)
{
    rm_uncertain *inputs[] = {x, y};
    rm_uncertain_mc_result first = {0};
    rm_uncertain_mc_result second = {0};
    unsigned long count = 0;
    check(rm_uncertain_monte_carlo(inputs, 2, sum_count, &count, 1000, 7, &first) == 0,
          "monte carlo", "first status");
    check(rm_uncertain_monte_carlo(inputs, 2, sum_count, &count, 1000, 7, &second) == 0,
          "monte carlo", "second status");
    check(first.samples == 1000 && second.samples == 1000, "monte carlo", "samples");
    check(count == 2000, "monte carlo", "callback count");
    check(first.low <= first.mean && first.mean <= first.high, "monte carlo", "quantiles");
    check(same_double_bits(first.mean, second.mean) &&
          same_double_bits(first.std_dev, second.std_dev) &&
          same_double_bits(first.low, second.low) &&
          same_double_bits(first.high, second.high) &&
          first.samples == second.samples, "monte carlo", "same seed bits");
    check(rm_uncertain_monte_carlo(inputs, 2, NULL, &count, 1000, 7, &second) == 5,
          "monte carlo", "null callback");
}

static void check_unary_math(void)
{
    for (size_t i = 0; i < sizeof cases / sizeof cases[0]; ++i) {
=======
/* Copy only the double representation; never compare struct padding. */
static int same_double_bits(double a, double b)
{
    unsigned char left[sizeof a];
    unsigned char right[sizeof b];
    memcpy(left, &a, sizeof a);
    memcpy(right, &b, sizeof b);
    return memcmp(left, right, sizeof left) == 0;
}

static void check_monte_carlo(rm_uncertain *x, rm_uncertain *y)
{
    rm_uncertain *inputs[] = {x, y};
    rm_uncertain_mc_result first = {0};
    rm_uncertain_mc_result second = {0};
    unsigned long count = 0;
    check(rm_uncertain_monte_carlo(inputs, 2, sum_count, &count, 1000, 7, &first) == 0,
          "monte carlo", "first status");
    check(rm_uncertain_monte_carlo(inputs, 2, sum_count, &count, 1000, 7, &second) == 0,
          "monte carlo", "second status");
    check(first.samples == 1000 && second.samples == 1000, "monte carlo", "samples");
    check(count == 2000, "monte carlo", "callback count");
    check(first.low <= first.mean && first.mean <= first.high, "monte carlo", "quantiles");
    /* Compare fields without reading any struct padding. */
    check(same_double_bits(first.mean, second.mean) &&
          same_double_bits(first.std_dev, second.std_dev) &&
          same_double_bits(first.low, second.low) &&
          same_double_bits(first.high, second.high) &&
          first.samples == second.samples, "monte carlo", "same seed bits");
    check(rm_uncertain_monte_carlo(inputs, 2, NULL, &count, 1000, 7, &second) == 5,
          "monte carlo", "null callback");
}

static void check_math(const rm_uncertain *x, const rm_uncertain *y)
{
    size_t i;
    for (i = 0; i < sizeof cases / sizeof cases[0]; ++i) {
>>>>>>> origin/dev-003
        rm_uncertain *input = NULL;
        check(rm_uncertain_new(cases[i].input, 0.1, &input) == 0,
              cases[i].name, "input status");
        RESULT(cases[i].name, cases[i].apply(input, &r),
               cases[i].reference(cases[i].input), -1.0);
        rm_uncertain_free(input);
    }
<<<<<<< HEAD
}
=======
    RESULT("log", rm_uncertain_log(x, 2.0, &r), log(3.0) / log(2.0), -1.0);
    RESULT("powf", rm_uncertain_powf(x, 2.5, &r), pow(3.0, 2.5), -1.0);
    RESULT("powi", rm_uncertain_powi(x, 3, &r), pow(3.0, 3.0), -1.0);
    RESULT("pow", rm_uncertain_pow(x, y, &r), pow(3.0, 2.0), -1.0);
    RESULT("atan2", rm_uncertain_atan2(x, y, &r), atan2(3.0, 2.0), -1.0);
    RESULT("hypot", rm_uncertain_hypot(x, y, &r), hypot(3.0, 2.0), -1.0);
}

static void check_errors_and_covariance(rm_uncertain *x, rm_uncertain *y)
{
    rm_uncertain *out;
    rm_uncertain *pair[2] = {NULL, NULL};
    double cov = NAN;
    const double nominals[] = {1.0, 2.0};
    const double matrix[] = {0.04, 0.01, 0.01, 0.09};
    const double asymmetric[] = {1.0, 0.5, 0.0, 1.0};
    const char *names[] = {"ok", "invalid_std_dev", "dimension_mismatch",
        "non_finite_covariance", "not_symmetric", "null_pointer", "panic",
        "unknown_error", "not_positive_semidefinite", "var_id_exhausted"};
    const int32_t codes[] = {RM_UNCERTAIN_OK, RM_UNCERTAIN_INVALID_STD_DEV,
        RM_UNCERTAIN_DIMENSION_MISMATCH, RM_UNCERTAIN_NON_FINITE_COVARIANCE,
        RM_UNCERTAIN_NOT_SYMMETRIC, RM_UNCERTAIN_NULL_POINTER, RM_UNCERTAIN_PANIC,
        RM_UNCERTAIN_UNKNOWN_ERROR, RM_UNCERTAIN_NOT_POSITIVE_SEMIDEFINITE,
        RM_UNCERTAIN_VAR_ID_EXHAUSTED};
    size_t i;
>>>>>>> origin/dev-003

static void check_correlated(rm_uncertain *x, rm_uncertain *y)
{
    rm_uncertain *pair[2] = {NULL, NULL};
    double cov = NAN;
    const double nominals[] = {1.0, 2.0};
    const double matrix[] = {0.04, 0.01, 0.01, 0.09};
    const double asymmetric[] = {1.0, 0.5, 0.0, 1.0};
    check(rm_uncertain_correlated_values(nominals, matrix, 2, pair) == 0,
          "correlated", "status");
    check(rm_uncertain_covariance(pair[0], pair[1], &cov) == 0,
          "correlated covariance", "status");
    check(near(cov, 0.01), "correlated covariance", "value");
    check(near(read_value(rm_uncertain_std_dev, pair[1], "correlated deviation"), 0.3),
          "correlated deviation", "value");
    double m[4];
    check(rm_uncertain_covariance_matrix(pair, 2, m) == 0, "covariance matrix", "status");
    check(near(m[0], 0.04), "covariance matrix", "first variance");
    check(near(m[1], 0.01), "covariance matrix", "covariance");
    check(m[1] == m[2], "covariance matrix", "symmetry");
    check(near(m[3], 0.09), "covariance matrix", "second variance");
    check(rm_uncertain_covariance_matrix(pair, 2, NULL) == 5,
          "covariance matrix", "null output");
    rm_uncertain_free(pair[0]);
    rm_uncertain_free(pair[1]);
    pair[0] = x;
    pair[1] = y;
    check(rm_uncertain_correlated_values(nominals, asymmetric, 2, pair) == 4,
          "asymmetric", "status");
    check(pair[0] == x && pair[1] == y, "asymmetric", "outputs unchanged");
}

static void check_status_names(void)
{
    const char *names[] = {"ok", "invalid_std_dev", "dimension_mismatch",
        "non_finite_covariance", "not_symmetric", "null_pointer", "panic",
        "unknown_error", "not_positive_semidefinite", "var_id_exhausted"};
    const int32_t codes[] = {RM_UNCERTAIN_OK, RM_UNCERTAIN_INVALID_STD_DEV,
        RM_UNCERTAIN_DIMENSION_MISMATCH, RM_UNCERTAIN_NON_FINITE_COVARIANCE,
        RM_UNCERTAIN_NOT_SYMMETRIC, RM_UNCERTAIN_NULL_POINTER, RM_UNCERTAIN_PANIC,
        RM_UNCERTAIN_UNKNOWN_ERROR, RM_UNCERTAIN_NOT_POSITIVE_SEMIDEFINITE,
        RM_UNCERTAIN_VAR_ID_EXHAUSTED};

    for (size_t i = 0; i < sizeof names / sizeof names[0]; ++i) {
        check(codes[i] == (int32_t)i, names[i], "status code");
        check(strcmp(rm_uncertain_status_name((int32_t)i), names[i]) == 0,
              names[i], "status text");
    }
    check(strcmp(rm_uncertain_status_name(99), "unknown") == 0, "unknown", "status text");
    check(rm_uncertain_version()[0] != '\0', "version", "not empty");
}

int main(void)
{
    rm_uncertain *x = NULL;
    rm_uncertain *y = NULL;
    rm_uncertain *clone = NULL;
    rm_uncertain *exact = NULL;
    rm_uncertain *out;
    double cov = NAN;
    double corr = NAN;
    check(rm_uncertain_new(3.0, 0.4, &x) == 0, "new x", "status");
    check(rm_uncertain_new(2.0, 0.3, &y) == 0, "new y", "status");
    check_monte_carlo(x, y);
    RESULT("add", rm_uncertain_add(x, y, &r), 5.0, hypot(0.4, 0.3));
    RESULT("mul", rm_uncertain_mul(x, y, &r), 6.0, hypot(2.0 * 0.4, 3.0 * 0.3));
    RESULT("sub self", rm_uncertain_sub(x, x, &r), 0.0, 0.0);
    RESULT("div", rm_uncertain_div(x, y, &r), 1.5, -1.0);
    RESULT("neg", rm_uncertain_neg(x, &r), -3.0, 0.4);
    check(rm_uncertain_covariance(x, x, &cov) == 0, "covariance self", "status");
    check(near(cov, read_value(rm_uncertain_variance, x, "variance")),
          "covariance self", "equals variance");
    check(rm_uncertain_correlation(x, x, &corr) == 0, "correlation self", "status");
    check(near(corr, 1.0), "correlation self", "value");
    check(rm_uncertain_correlation(x, y, &corr) == 0, "correlation independent", "status");
    check(near(corr, 0.0), "correlation independent", "value");
    clone = x;
    check(rm_uncertain_clone(clone, &clone) == 0, "clone aliased output", "status");
    /* On error clone still aliases x and must not be freed twice. */
    if (clone == x) {
        clone = NULL;
    }
    RESULT("clone difference", rm_uncertain_sub(clone, x, &r), 0.0, 0.0);
    check(rm_uncertain_exact(7.0, &exact) == 0, "exact", "status");
    inspect(exact, "exact", 7.0, 0.0);

    check_unary_math();
    RESULT("log", rm_uncertain_log(x, 2.0, &r), log(3.0) / log(2.0), -1.0);
    RESULT("powf", rm_uncertain_powf(x, 2.5, &r), pow(3.0, 2.5), -1.0);
    RESULT("powi", rm_uncertain_powi(x, 3, &r), pow(3.0, 3.0), -1.0);
    RESULT("pow", rm_uncertain_pow(x, y, &r), pow(3.0, 2.0), -1.0);
    RESULT("atan2", rm_uncertain_atan2(x, y, &r), atan2(3.0, 2.0), -1.0);
    RESULT("hypot", rm_uncertain_hypot(x, y, &r), hypot(3.0, 2.0), -1.0);

    check_correlated(x, y);
    out = x;
    check(rm_uncertain_new(1.0, -1.0, &out) == 1, "invalid deviation", "status");
    check(out == x, "invalid deviation", "output unchanged");
    check(rm_uncertain_new(1.0, 1.0, NULL) == 5, "null output", "status");
    check(rm_uncertain_neg(NULL, &out) == 5, "null input", "status");
    check(out == x, "null input", "output unchanged");
    rm_uncertain_free(NULL);
<<<<<<< HEAD
    check_status_names();
=======
    for (i = 0; i < sizeof names / sizeof names[0]; ++i) {
        check(codes[i] == (int32_t)i, names[i], "status code");
        check(strcmp(rm_uncertain_status_name((int32_t)i), names[i]) == 0,
              names[i], "status text");
    }
    check(strcmp(rm_uncertain_status_name(99), "unknown") == 0, "unknown", "status text");
    check(rm_uncertain_version()[0] != '\0', "version", "not empty");
}

int main(void)
{
    rm_uncertain *x = NULL;
    rm_uncertain *y = NULL;
    rm_uncertain *clone = NULL;
    rm_uncertain *exact = NULL;
    double cov = NAN;
    double corr = NAN;
    check(rm_uncertain_new(3.0, 0.4, &x) == 0, "new x", "status");
    check(rm_uncertain_new(2.0, 0.3, &y) == 0, "new y", "status");
    check_monte_carlo(x, y);
    RESULT("add", rm_uncertain_add(x, y, &r), 5.0, hypot(0.4, 0.3));
    RESULT("mul", rm_uncertain_mul(x, y, &r), 6.0, hypot(2.0 * 0.4, 3.0 * 0.3));
    RESULT("sub self", rm_uncertain_sub(x, x, &r), 0.0, 0.0);
    RESULT("div", rm_uncertain_div(x, y, &r), 1.5, -1.0);
    RESULT("neg", rm_uncertain_neg(x, &r), -3.0, 0.4);
    check(rm_uncertain_covariance(x, x, &cov) == 0, "covariance self", "status");
    check(near(cov, read_value(rm_uncertain_variance, x, "variance")),
          "covariance self", "equals variance");
    check(rm_uncertain_correlation(x, x, &corr) == 0, "correlation self", "status");
    check(near(corr, 1.0), "correlation self", "value");
    check(rm_uncertain_correlation(x, y, &corr) == 0, "correlation independent", "status");
    check(near(corr, 0.0), "correlation independent", "value");
    clone = x;
    check(rm_uncertain_clone(clone, &clone) == 0, "clone aliased output", "status");
    /* On error clone still aliases x and must not be freed twice. */
    if (clone == x) {
        clone = NULL;
    }
    RESULT("clone difference", rm_uncertain_sub(clone, x, &r), 0.0, 0.0);
    check(rm_uncertain_exact(7.0, &exact) == 0, "exact", "status");
    inspect(exact, "exact", 7.0, 0.0);

    check_math(x, y);

    check_errors_and_covariance(x, y);
>>>>>>> origin/dev-003
    rm_uncertain_free(exact);
    rm_uncertain_free(clone);
    rm_uncertain_free(x);
    rm_uncertain_free(y);
    printf("C smoke: %u checks\n", checks);
    return failed;
}
