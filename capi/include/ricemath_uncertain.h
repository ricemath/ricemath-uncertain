#ifndef RICEMATH_UNCERTAIN_H
#define RICEMATH_UNCERTAIN_H

#include <stddef.h>
#include <stdint.h>

/* A handle owns a value and its correlation information. Each output handle
 * belongs to the caller: free it exactly once with rm_uncertain_free, and never
 * use it after freeing it. Cloning preserves correlations.
 * Status table: 0 ok; 1 invalid_std_dev; 2 dimension_mismatch;
 * 3 non_finite_covariance; 4 not_symmetric; 5 null_pointer; 6 panic;
 * 7 unknown_error; 8 not_positive_semidefinite; 9 var_id_exhausted; 10 not an input.
 * On an error nothing is written. Null input or output pointers give status 5,
 * except rm_uncertain_free(NULL), which does nothing.
 * Inputs must be live handles or aligned, readable arrays of the stated size;
 * outputs must be aligned and writable. out may point to an input handle's
 * variable; keep the original handle so it can still be freed.
 * No global state exists other than the core's atomic input counter. Calls can
 * run at the same time; do not free a handle while another thread uses it.
 * Failed allocation stops the process. Floating-point domain errors can give
 * NaN or infinity; undefined derivatives can give NaN standard deviation.
 * Returned strings are static, NUL-terminated, and must not be freed.
 */
typedef struct rm_uncertain rm_uncertain;
typedef double (*rm_uncertain_mc_fn)(const double *x, size_t n, void *user_data);
typedef struct rm_uncertain_mc_result {
    double mean;
    double std_dev;
    double low;
    double high;
    size_t samples;
} rm_uncertain_mc_result;

#define RM_UNCERTAIN_OK 0
#define RM_UNCERTAIN_INVALID_STD_DEV 1
#define RM_UNCERTAIN_DIMENSION_MISMATCH 2
#define RM_UNCERTAIN_NON_FINITE_COVARIANCE 3
#define RM_UNCERTAIN_NOT_SYMMETRIC 4
#define RM_UNCERTAIN_NULL_POINTER 5
#define RM_UNCERTAIN_PANIC 6
#define RM_UNCERTAIN_UNKNOWN_ERROR 7
#define RM_UNCERTAIN_NOT_POSITIVE_SEMIDEFINITE 8
#define RM_UNCERTAIN_VAR_ID_EXHAUSTED 9
#define RM_UNCERTAIN_NOT_AN_INPUT 10

#ifdef __cplusplus
extern "C" {
#endif

const char *rm_uncertain_status_name(int32_t status); /* Status text, or "unknown". */
int32_t rm_uncertain_new(double nominal, double std_dev, rm_uncertain **out); /* Independent input. */
/* BEGIN generated integer constructor: tools/gen_header_i64.py */
#define RM_UNCERTAIN_INEXACT_INTEGER 33
/* Exact integer or status 33; failure leaves out unchanged. */
int32_t rm_uncertain_exact_i64(int64_t value, rm_uncertain **out);
/* END generated integer constructor */
int32_t rm_uncertain_exact(double value, rm_uncertain **out); /* Value with zero uncertainty. */
void rm_uncertain_free(rm_uncertain *x); /* Frees one owned handle; null does nothing. */
int32_t rm_uncertain_clone(const rm_uncertain *x, rm_uncertain **out); /* Clone retaining correlations. */
int32_t rm_uncertain_neg(const rm_uncertain *x, rm_uncertain **out); /* Negates a value. */
int32_t rm_uncertain_add(const rm_uncertain *a, const rm_uncertain *b, rm_uncertain **out); /* Adds values. */
int32_t rm_uncertain_sub(const rm_uncertain *a, const rm_uncertain *b, rm_uncertain **out); /* Subtracts b from a. */
int32_t rm_uncertain_mul(const rm_uncertain *a, const rm_uncertain *b, rm_uncertain **out); /* Multiplies values. */
int32_t rm_uncertain_div(const rm_uncertain *a, const rm_uncertain *b, rm_uncertain **out); /* Divides a by b. */
int32_t rm_uncertain_nominal(const rm_uncertain *x, double *out); /* Nominal value. */
int32_t rm_uncertain_std_dev(const rm_uncertain *x, double *out); /* Standard deviation. */
int32_t rm_uncertain_variance(const rm_uncertain *x, double *out); /* Variance. */
int32_t rm_uncertain_derivative(const rm_uncertain *value, const rm_uncertain *input, double *out); /* d value / d input; input needs exactly one independent input, else status 10. */
int32_t rm_uncertain_covariance(const rm_uncertain *a, const rm_uncertain *b, double *out); /* Covariance. */
int32_t rm_uncertain_correlation(const rm_uncertain *a, const rm_uncertain *b, double *out); /* Correlation; NaN for zero deviation. */
int32_t rm_uncertain_exp(const rm_uncertain *x, rm_uncertain **out); /* Natural exponential. */
int32_t rm_uncertain_exp2(const rm_uncertain *x, rm_uncertain **out); /* Base-two exponential. */
int32_t rm_uncertain_exp_m1(const rm_uncertain *x, rm_uncertain **out); /* exp(x) minus one. */
int32_t rm_uncertain_ln(const rm_uncertain *x, rm_uncertain **out); /* Natural logarithm. */
int32_t rm_uncertain_ln_1p(const rm_uncertain *x, rm_uncertain **out); /* Natural log of one plus x. */
int32_t rm_uncertain_log10(const rm_uncertain *x, rm_uncertain **out); /* Base-ten logarithm. */
int32_t rm_uncertain_log2(const rm_uncertain *x, rm_uncertain **out); /* Base-two logarithm. */
int32_t rm_uncertain_sqrt(const rm_uncertain *x, rm_uncertain **out); /* Square root. */
int32_t rm_uncertain_cbrt(const rm_uncertain *x, rm_uncertain **out); /* Cube root. */
int32_t rm_uncertain_sin(const rm_uncertain *x, rm_uncertain **out); /* Sine. */
int32_t rm_uncertain_cos(const rm_uncertain *x, rm_uncertain **out); /* Cosine. */
int32_t rm_uncertain_tan(const rm_uncertain *x, rm_uncertain **out); /* Tangent. */
int32_t rm_uncertain_asin(const rm_uncertain *x, rm_uncertain **out); /* Inverse sine. */
int32_t rm_uncertain_acos(const rm_uncertain *x, rm_uncertain **out); /* Inverse cosine. */
int32_t rm_uncertain_atan(const rm_uncertain *x, rm_uncertain **out); /* Inverse tangent. */
int32_t rm_uncertain_sinh(const rm_uncertain *x, rm_uncertain **out); /* Hyperbolic sine. */
int32_t rm_uncertain_cosh(const rm_uncertain *x, rm_uncertain **out); /* Hyperbolic cosine. */
int32_t rm_uncertain_tanh(const rm_uncertain *x, rm_uncertain **out); /* Hyperbolic tangent. */
int32_t rm_uncertain_asinh(const rm_uncertain *x, rm_uncertain **out); /* Inverse hyperbolic sine. */
int32_t rm_uncertain_acosh(const rm_uncertain *x, rm_uncertain **out); /* Inverse hyperbolic cosine. */
int32_t rm_uncertain_atanh(const rm_uncertain *x, rm_uncertain **out); /* Inverse hyperbolic tangent. */
int32_t rm_uncertain_abs(const rm_uncertain *x, rm_uncertain **out); /* Absolute value. */
int32_t rm_uncertain_erf(const rm_uncertain *x, rm_uncertain **out); /* Error function. */
int32_t rm_uncertain_erfc(const rm_uncertain *x, rm_uncertain **out); /* Complementary error function. */
int32_t rm_uncertain_gamma(const rm_uncertain *x, rm_uncertain **out); /* Gamma function. */
int32_t rm_uncertain_log(const rm_uncertain *x, double base, rm_uncertain **out); /* Logarithm in base. */
int32_t rm_uncertain_powf(const rm_uncertain *x, double exponent, rm_uncertain **out); /* Real power. */
int32_t rm_uncertain_powi(const rm_uncertain *x, int32_t exponent, rm_uncertain **out); /* Integer power. */
int32_t rm_uncertain_pow(const rm_uncertain *a, const rm_uncertain *b, rm_uncertain **out); /* Uncertain power. */
int32_t rm_uncertain_atan2(const rm_uncertain *a, const rm_uncertain *b, rm_uncertain **out); /* atan2(a, b). */
int32_t rm_uncertain_hypot(const rm_uncertain *a, const rm_uncertain *b, rm_uncertain **out); /* Hypotenuse. */
/* Creates n handles from n nominals and a row-major n*n covariance matrix. */
int32_t rm_uncertain_correlated_values(const double *nominals, const double *cov, size_t n, rm_uncertain **out);
/* Writes the row-major n*n covariance matrix of n values to out. */
int32_t rm_uncertain_covariance_matrix(rm_uncertain *const *values, size_t n, double *out);
/* Monte Carlo mode: null inputs, f, out or elements give 5 (even for n=0);
 * oversized n gives 2 after checking top-level nulls. Errors leave out unchanged.
 * Zero samples or an unfactorable covariance gives NaN fields with status 0.
 * Otherwise f runs exactly samples times, on the calling thread, sequentially.
 * x has n doubles, valid only during the callback. f must not unwind and may call
 * this library. user_data passes unchanged; the library never reads it. */
int32_t rm_uncertain_monte_carlo(rm_uncertain *const *inputs, size_t n, rm_uncertain_mc_fn f, void *user_data, size_t samples, uint64_t seed, rm_uncertain_mc_result *out);
/* Fits of data with uncertainties (all double; Rust has no float form).
 * Status 11 fit_too_few_points; 12 fit_non_finite; 13 fit_invalid_uncertainty;
 * 14 fit_singular; 15 fit_not_positive_definite; 16 fit_work_too_small;
 * 17 fit_no_degrees_of_freedom; 18 fit_no_convergence; length mismatch gives 2.
 * scale nonzero multiplies cov by chi2/dof. Matrices are row-major. On an error
 * no output is written. Fits take no callback. */
typedef struct rm_uncertain_fit_stats {
    double chi2;
    size_t dof;
    double scale;
} rm_uncertain_fit_stats;
int32_t rm_uncertain_fit_work_len_normal(size_t p, size_t *out); /* p*p doubles of work. */
int32_t rm_uncertain_fit_work_len_gls(size_t n, size_t p, size_t *out); /* n*n + n*p + n + p*p doubles. */
int32_t rm_uncertain_fit_line_weighted(const double *x, const double *y, const double *sy, size_t n, int32_t scale, double *params, double *cov, rm_uncertain_fit_stats *stats); /* params 2, cov 4. */
int32_t rm_uncertain_fit_line_york(const double *x, const double *y, const double *sx, const double *sy, const double *rho, size_t n, int32_t scale, double *params, double *cov, rm_uncertain_fit_stats *stats); /* rho may be NULL. */
int32_t rm_uncertain_fit_polynomial(const double *x, const double *y, const double *sy, size_t n, size_t degree, int32_t scale, double *params, double *cov, double *work, size_t work_len, rm_uncertain_fit_stats *stats); /* params degree+1, cov (degree+1)^2. */
int32_t rm_uncertain_fit_linear_model(const double *design, size_t p, const double *y, const double *sy, size_t n, int32_t scale, double *params, double *cov, double *work, size_t work_len, rm_uncertain_fit_stats *stats); /* design n by p. */
int32_t rm_uncertain_fit_gls(const double *design, size_t p, const double *y, const double *cov_y, size_t n, int32_t scale, double *params, double *cov, double *work, size_t work_len, rm_uncertain_fit_stats *stats); /* cov_y n by n. */
int32_t rm_uncertain_line_predict(const double *params, const double *cov, double x, double *value, double *std_dev); /* Line value and deviation at x. */
int32_t rm_uncertain_fit_parameters(const double *params, const double *cov, size_t p, rm_uncertain **out); /* p correlated handles. */
/* Text and weighted mean. Status 19 format_negative_uncertainty; 20 format_failed;
 * 21 parse_error; 22 combine_empty; 23 combine_non_finite; 24 combine_invalid_uncertainty;
 * 25 combine_not_positive_definite; 26 combine_work_too_small; 27 invalid_option.
 * Option codes: digits 1..3; style 0 "+/-", 1 "±", 2 parenthesis, 3 LaTeX, 4 percent;
 * exponent 0 auto, 1 never, 2 always, 3 engineering. Length mismatch gives 2. Errors write nothing.
 * Format writes UTF-8 and a NUL into buf when *needed < cap; *needed is the length without the NUL,
 * so a second call with a buffer of *needed + 1 bytes works. buf may be NULL.
 * Parse error kinds: 0 empty, 1 no digits, 2 two points, 3 bad exponent, 4 missing ")",
 * 5 negative uncertainty, 6 unexpected character (also bad UTF-8), 7 trailing text, 8 too long,
 * 9 invalid uncertainty; err_pos is a byte position; err_kind and err_pos may be NULL.
 * No function here takes a callback. There is no float form of the weighted mean. */
typedef struct rm_uncertain_format_options {
    int32_t digits;
    int32_t style;
    int32_t exponent;
    int32_t always_sign;
} rm_uncertain_format_options;
typedef struct rm_uncertain_combine_result {
    double mean;
    double u_internal;
    double chi2;
    size_t dof;
    double birge_ratio;
    double u_external;
} rm_uncertain_combine_result;
int32_t rm_uncertain_format(double value, double uncertainty, const rm_uncertain_format_options *options, uint8_t *buf, size_t cap, size_t *needed); /* Value with uncertainty as text. */
int32_t rm_uncertain_format_f32(float value, float uncertainty, const rm_uncertain_format_options *options, uint8_t *buf, size_t cap, size_t *needed); /* Same for float. */
int32_t rm_uncertain_parse(const uint8_t *text, size_t len, int32_t implied_last_digit, double *value, double *uncertainty, int32_t *err_kind, size_t *err_pos); /* Reads text. */
int32_t rm_uncertain_weighted_mean(const double *values, const double *u, size_t n, rm_uncertain_combine_result *out); /* Quotes u_internal * birge_ratio. */
int32_t rm_uncertain_weighted_mean_scaled(const double *values, const double *u, size_t n, rm_uncertain_combine_result *out); /* Quotes u_internal * max(1, birge_ratio). */
int32_t rm_uncertain_combine_work_len(size_t n, size_t *out); /* n*n + 2*n doubles. */
int32_t rm_uncertain_weighted_mean_correlated(const double *values, const double *cov, size_t n, double *work, size_t work_len, rm_uncertain_combine_result *out); /* cov row-major n by n. */
int32_t rm_uncertain_weights_of_mean(const double *u, size_t n, double *weights); /* Weights sum to 1. */
int32_t rm_uncertain_agrees_within(double a, double u_a, double b, double u_b, double correlation, double k, int32_t *agrees); /* 1 when within k sigma. */
int32_t rm_uncertain_weighted_mean_of(const rm_uncertain *const *values, size_t n, rm_uncertain **out, rm_uncertain_combine_result *stats); /* stats may be NULL. */
/* Line fits with intrinsic scatter and with upper limits. Same statuses as the fits above;
 * rho (and upper_limit) may be NULL; params has 2 and cov 4 (row-major) doubles; on an error
 * no output is written. No function takes a callback. */
typedef struct rm_uncertain_bces_stats {
    double mean_x;
    double mean_y;
    double intrinsic_variance; /* y squared; can be negative. */
} rm_uncertain_bces_stats;
typedef struct rm_uncertain_line_scatter_fit {
    double intrinsic_sd;
    double chi2;
    size_t dof;
} rm_uncertain_line_scatter_fit;
typedef struct rm_uncertain_line_scatter_ml_fit {
    double intrinsic_sd;
    double intrinsic_variance;
    double intrinsic_variance_sd; /* NaN when Rust gives none. */
    double ln_likelihood;
} rm_uncertain_line_scatter_ml_fit;
typedef struct rm_uncertain_line_bayes_options {
    size_t components; /* Rust default 3. */
    size_t burn_in;    /* Rust default 5000. */
    size_t samples;    /* Rust default 20000. */
    size_t thin;       /* Rust default 1. */
    uint64_t seed;     /* Rust default 0. */
} rm_uncertain_line_bayes_options;
typedef struct rm_uncertain_line_bayes_fit {
    double scatter_mean;
    double scatter_sd;
    size_t samples;
} rm_uncertain_line_bayes_fit;
int32_t rm_uncertain_fit_line_bces(const double *x, const double *y, const double *sx, const double *sy, const double *rho, size_t n, int32_t line, double *params, double *cov, rm_uncertain_bces_stats *stats); /* line: 0 Y on X, 1 X on Y, 2 bisector, 3 orthogonal; else status 2. */
int32_t rm_uncertain_line_chi2(const double *x, const double *y, const double *sx, const double *sy, const double *rho, size_t n, const double *params, double intrinsic_sd, double *out); /* Chi squared of a line. */
int32_t rm_uncertain_line_ln_likelihood(const double *x, const double *y, const double *sx, const double *sy, const double *rho, size_t n, const double *params, double intrinsic_sd, double *out); /* Log likelihood of a line. */
int32_t rm_uncertain_fit_line_scatter(const double *x, const double *y, const double *sx, const double *sy, const double *rho, size_t n, double *params, double *cov, rm_uncertain_line_scatter_fit *out); /* Scatter with chi2 per dof 1. */
int32_t rm_uncertain_line_scatter_at_chi2(const double *x, const double *y, const double *sx, const double *sy, const double *rho, size_t n, double target_chi2, double *params, double *cov, rm_uncertain_line_scatter_fit *out); /* Scatter for a chi2 target. */
int32_t rm_uncertain_fit_line_scatter_ml(const double *x, const double *y, const double *sx, const double *sy, const double *rho, size_t n, double *params, double *cov, rm_uncertain_line_scatter_ml_fit *out); /* Maximum likelihood. */
int32_t rm_uncertain_line_bayes_work_len(size_t n, size_t components, size_t *out); /* 4 n + 7 components doubles. */
int32_t rm_uncertain_fit_line_bayes(const double *x, const double *y, const double *sx, const double *sy, const double *rho, const uint8_t *upper_limit, size_t n, const rm_uncertain_line_bayes_options *options, double *work, size_t work_len, double *chain, size_t chain_len, double *params, double *cov, rm_uncertain_line_bayes_fit *out); /* upper_limit: one byte per point; chain NULL or 3 * samples doubles. */
const char *rm_uncertain_version(void); /* Core version text. */

/* Ratio interval of a / b at the factor k. Statuses: 28 ratio_non_finite;
 * 29 ratio_negative_std_dev; 30 ratio_invalid_correlation; 31 ratio_invalid_factor;
 * 32 ratio_zero_denominator. kind BOUNDED: every r with low <= r <= high.
 * OUTSIDE: every r <= low or r >= high (b may be 0); do not read it as a range.
 * AT_MOST: every r <= high, low is NaN. AT_LEAST: every r >= low, high is NaN.
 * UNLIMITED: every r, low and high are NaN. A limit that does not exist is NaN. */
enum {
    RM_UNCERTAIN_RATIO_BOUNDED = 0,
    RM_UNCERTAIN_RATIO_OUTSIDE = 1,
    RM_UNCERTAIN_RATIO_AT_MOST = 2,
    RM_UNCERTAIN_RATIO_AT_LEAST = 3,
    RM_UNCERTAIN_RATIO_UNLIMITED = 4
};
typedef struct rm_uncertain_ratio_result {
    int32_t kind;
    double low;
    double high;
} rm_uncertain_ratio_result;
int32_t rm_uncertain_ratio_interval(double a, double u_a, double b, double u_b, double correlation, double k, rm_uncertain_ratio_result *out);
int32_t rm_uncertain_ratio_interval_of(const rm_uncertain *a, const rm_uncertain *b, double k, rm_uncertain_ratio_result *out); /* Correlation from shared inputs. */

#ifdef __cplusplus
}
#endif

#endif
