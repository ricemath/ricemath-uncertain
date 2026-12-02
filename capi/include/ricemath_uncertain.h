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
const char *rm_uncertain_version(void); /* Core version text. */

#ifdef __cplusplus
}
#endif
#endif
