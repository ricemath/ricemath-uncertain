/* DO NOT EDIT. Made by tools/gen_php.py. */
typedef struct rm_uncertain rm_uncertain;
typedef double (*rm_uncertain_mc_fn)(const double *x, size_t n, void *user_data);
typedef struct rm_uncertain_mc_result {
    double mean;
    double std_dev;
    double low;
    double high;
    size_t samples;
} rm_uncertain_mc_result;

const char *rm_uncertain_status_name(int32_t status); 
int32_t rm_uncertain_new(double nominal, double std_dev, rm_uncertain **out); 
int32_t rm_uncertain_exact(double value, rm_uncertain **out); 
int32_t rm_uncertain_exact_i64(int64_t value, rm_uncertain **out); 
void rm_uncertain_free(rm_uncertain *x); 
int32_t rm_uncertain_clone(const rm_uncertain *x, rm_uncertain **out); 
int32_t rm_uncertain_neg(const rm_uncertain *x, rm_uncertain **out); 
int32_t rm_uncertain_add(const rm_uncertain *a, const rm_uncertain *b, rm_uncertain **out); 
int32_t rm_uncertain_sub(const rm_uncertain *a, const rm_uncertain *b, rm_uncertain **out); 
int32_t rm_uncertain_mul(const rm_uncertain *a, const rm_uncertain *b, rm_uncertain **out); 
int32_t rm_uncertain_div(const rm_uncertain *a, const rm_uncertain *b, rm_uncertain **out); 
int32_t rm_uncertain_nominal(const rm_uncertain *x, double *out); 
int32_t rm_uncertain_std_dev(const rm_uncertain *x, double *out); 
int32_t rm_uncertain_variance(const rm_uncertain *x, double *out); 
int32_t rm_uncertain_derivative(const rm_uncertain *value, const rm_uncertain *input, double *out); 
int32_t rm_uncertain_covariance(const rm_uncertain *a, const rm_uncertain *b, double *out); 
int32_t rm_uncertain_correlation(const rm_uncertain *a, const rm_uncertain *b, double *out); 
int32_t rm_uncertain_exp(const rm_uncertain *x, rm_uncertain **out); 
int32_t rm_uncertain_exp2(const rm_uncertain *x, rm_uncertain **out); 
int32_t rm_uncertain_exp_m1(const rm_uncertain *x, rm_uncertain **out); 
int32_t rm_uncertain_ln(const rm_uncertain *x, rm_uncertain **out); 
int32_t rm_uncertain_ln_1p(const rm_uncertain *x, rm_uncertain **out); 
int32_t rm_uncertain_log10(const rm_uncertain *x, rm_uncertain **out); 
int32_t rm_uncertain_log2(const rm_uncertain *x, rm_uncertain **out); 
int32_t rm_uncertain_sqrt(const rm_uncertain *x, rm_uncertain **out); 
int32_t rm_uncertain_cbrt(const rm_uncertain *x, rm_uncertain **out); 
int32_t rm_uncertain_sin(const rm_uncertain *x, rm_uncertain **out); 
int32_t rm_uncertain_cos(const rm_uncertain *x, rm_uncertain **out); 
int32_t rm_uncertain_tan(const rm_uncertain *x, rm_uncertain **out); 
int32_t rm_uncertain_asin(const rm_uncertain *x, rm_uncertain **out); 
int32_t rm_uncertain_acos(const rm_uncertain *x, rm_uncertain **out); 
int32_t rm_uncertain_atan(const rm_uncertain *x, rm_uncertain **out); 
int32_t rm_uncertain_sinh(const rm_uncertain *x, rm_uncertain **out); 
int32_t rm_uncertain_cosh(const rm_uncertain *x, rm_uncertain **out); 
int32_t rm_uncertain_tanh(const rm_uncertain *x, rm_uncertain **out); 
int32_t rm_uncertain_asinh(const rm_uncertain *x, rm_uncertain **out); 
int32_t rm_uncertain_acosh(const rm_uncertain *x, rm_uncertain **out); 
int32_t rm_uncertain_atanh(const rm_uncertain *x, rm_uncertain **out); 
int32_t rm_uncertain_abs(const rm_uncertain *x, rm_uncertain **out); 
int32_t rm_uncertain_erf(const rm_uncertain *x, rm_uncertain **out); 
int32_t rm_uncertain_erfc(const rm_uncertain *x, rm_uncertain **out); 
int32_t rm_uncertain_gamma(const rm_uncertain *x, rm_uncertain **out); 
int32_t rm_uncertain_log(const rm_uncertain *x, double base, rm_uncertain **out); 
int32_t rm_uncertain_powf(const rm_uncertain *x, double exponent, rm_uncertain **out); 
int32_t rm_uncertain_powi(const rm_uncertain *x, int32_t exponent, rm_uncertain **out); 
int32_t rm_uncertain_pow(const rm_uncertain *a, const rm_uncertain *b, rm_uncertain **out); 
int32_t rm_uncertain_atan2(const rm_uncertain *a, const rm_uncertain *b, rm_uncertain **out); 
int32_t rm_uncertain_hypot(const rm_uncertain *a, const rm_uncertain *b, rm_uncertain **out); 

int32_t rm_uncertain_correlated_values(const double *nominals, const double *cov, size_t n, rm_uncertain **out);

int32_t rm_uncertain_covariance_matrix(rm_uncertain *const *values, size_t n, double *out);

int32_t rm_uncertain_monte_carlo(rm_uncertain *const *inputs, size_t n, rm_uncertain_mc_fn f, void *user_data, size_t samples, uint64_t seed, rm_uncertain_mc_result *out);

typedef struct rm_uncertain_fit_stats {
    double chi2;
    size_t dof;
    double scale;
} rm_uncertain_fit_stats;
int32_t rm_uncertain_fit_work_len_normal(size_t p, size_t *out); 
int32_t rm_uncertain_fit_work_len_gls(size_t n, size_t p, size_t *out); 
int32_t rm_uncertain_fit_line_weighted(const double *x, const double *y, const double *sy, size_t n, int32_t scale, double *params, double *cov, rm_uncertain_fit_stats *stats); 
int32_t rm_uncertain_fit_line_york(const double *x, const double *y, const double *sx, const double *sy, const double *rho, size_t n, int32_t scale, double *params, double *cov, rm_uncertain_fit_stats *stats); 
int32_t rm_uncertain_fit_polynomial(const double *x, const double *y, const double *sy, size_t n, size_t degree, int32_t scale, double *params, double *cov, double *work, size_t work_len, rm_uncertain_fit_stats *stats); 
int32_t rm_uncertain_fit_linear_model(const double *design, size_t p, const double *y, const double *sy, size_t n, int32_t scale, double *params, double *cov, double *work, size_t work_len, rm_uncertain_fit_stats *stats); 
int32_t rm_uncertain_fit_gls(const double *design, size_t p, const double *y, const double *cov_y, size_t n, int32_t scale, double *params, double *cov, double *work, size_t work_len, rm_uncertain_fit_stats *stats); 
int32_t rm_uncertain_line_predict(const double *params, const double *cov, double x, double *value, double *std_dev); 
int32_t rm_uncertain_fit_parameters(const double *params, const double *cov, size_t p, rm_uncertain **out); 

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
int32_t rm_uncertain_format(double value, double uncertainty, const rm_uncertain_format_options *options, uint8_t *buf, size_t cap, size_t *needed); 
int32_t rm_uncertain_format_f32(float value, float uncertainty, const rm_uncertain_format_options *options, uint8_t *buf, size_t cap, size_t *needed); 
int32_t rm_uncertain_parse(const uint8_t *text, size_t len, int32_t implied_last_digit, double *value, double *uncertainty, int32_t *err_kind, size_t *err_pos); 
int32_t rm_uncertain_weighted_mean(const double *values, const double *u, size_t n, rm_uncertain_combine_result *out); 
int32_t rm_uncertain_weighted_mean_scaled(const double *values, const double *u, size_t n, rm_uncertain_combine_result *out); 
int32_t rm_uncertain_combine_work_len(size_t n, size_t *out); 
int32_t rm_uncertain_weighted_mean_correlated(const double *values, const double *cov, size_t n, double *work, size_t work_len, rm_uncertain_combine_result *out); 
int32_t rm_uncertain_weights_of_mean(const double *u, size_t n, double *weights); 
int32_t rm_uncertain_agrees_within(double a, double u_a, double b, double u_b, double correlation, double k, int32_t *agrees); 
int32_t rm_uncertain_weighted_mean_of(const rm_uncertain *const *values, size_t n, rm_uncertain **out, rm_uncertain_combine_result *stats); 

typedef struct rm_uncertain_bces_stats {
    double mean_x;
    double mean_y;
    double intrinsic_variance; 
} rm_uncertain_bces_stats;
typedef struct rm_uncertain_line_scatter_fit {
    double intrinsic_sd;
    double chi2;
    size_t dof;
} rm_uncertain_line_scatter_fit;
typedef struct rm_uncertain_line_scatter_ml_fit {
    double intrinsic_sd;
    double intrinsic_variance;
    double intrinsic_variance_sd; 
    double ln_likelihood;
} rm_uncertain_line_scatter_ml_fit;
typedef struct rm_uncertain_line_bayes_options {
    size_t components; 
    size_t burn_in;    
    size_t samples;    
    size_t thin;       
    uint64_t seed;     
} rm_uncertain_line_bayes_options;
typedef struct rm_uncertain_line_bayes_fit {
    double scatter_mean;
    double scatter_sd;
    size_t samples;
} rm_uncertain_line_bayes_fit;
int32_t rm_uncertain_fit_line_bces(const double *x, const double *y, const double *sx, const double *sy, const double *rho, size_t n, int32_t line, double *params, double *cov, rm_uncertain_bces_stats *stats); 
int32_t rm_uncertain_line_chi2(const double *x, const double *y, const double *sx, const double *sy, const double *rho, size_t n, const double *params, double intrinsic_sd, double *out); 
int32_t rm_uncertain_line_ln_likelihood(const double *x, const double *y, const double *sx, const double *sy, const double *rho, size_t n, const double *params, double intrinsic_sd, double *out); 
int32_t rm_uncertain_fit_line_scatter(const double *x, const double *y, const double *sx, const double *sy, const double *rho, size_t n, double *params, double *cov, rm_uncertain_line_scatter_fit *out); 
int32_t rm_uncertain_line_scatter_at_chi2(const double *x, const double *y, const double *sx, const double *sy, const double *rho, size_t n, double target_chi2, double *params, double *cov, rm_uncertain_line_scatter_fit *out); 
int32_t rm_uncertain_fit_line_scatter_ml(const double *x, const double *y, const double *sx, const double *sy, const double *rho, size_t n, double *params, double *cov, rm_uncertain_line_scatter_ml_fit *out); 
int32_t rm_uncertain_line_bayes_work_len(size_t n, size_t components, size_t *out); 
int32_t rm_uncertain_fit_line_bayes(const double *x, const double *y, const double *sx, const double *sy, const double *rho, const uint8_t *upper_limit, size_t n, const rm_uncertain_line_bayes_options *options, double *work, size_t work_len, double *chain, size_t chain_len, double *params, double *cov, rm_uncertain_line_bayes_fit *out); 
const char *rm_uncertain_version(void); 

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
int32_t rm_uncertain_ratio_interval_of(const rm_uncertain *a, const rm_uncertain *b, double k, rm_uncertain_ratio_result *out);
