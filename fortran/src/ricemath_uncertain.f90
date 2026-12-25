! Fortran binding of the C library of capi/ (header ricemath_uncertain.h).
! A value is an opaque handle of type(c_ptr). Free each output handle exactly once
! with rm_uncertain_free. Every function that can fail returns a status: 0 is ok.
! Outputs hold no value after an error. The C library never stops the process on
! bad input; it returns a status.
module ricemath_uncertain
  use, intrinsic :: iso_c_binding
  implicit none
  private
  public :: c_ptr, c_null_ptr, c_associated, c_funptr, c_funloc
  public :: rm_mc_result, rm_status_name, rm_version
  public :: RM_OK, RM_INVALID_STD_DEV, RM_DIMENSION_MISMATCH, RM_NON_FINITE_COVARIANCE
  public :: RM_NOT_SYMMETRIC, RM_NULL_POINTER, RM_PANIC, RM_UNKNOWN_ERROR
  public :: RM_NOT_POSITIVE_SEMIDEFINITE, RM_VAR_ID_EXHAUSTED, RM_NOT_AN_INPUT
  public :: rm_uncertain_free, rm_uncertain_status_name_c, rm_uncertain_version_c
  public :: rm_uncertain_clone, rm_uncertain_neg, rm_uncertain_exp, rm_uncertain_exp2
  public :: rm_uncertain_exp_m1, rm_uncertain_ln, rm_uncertain_ln_1p, rm_uncertain_log10
  public :: rm_uncertain_log2, rm_uncertain_sqrt, rm_uncertain_cbrt, rm_uncertain_sin
  public :: rm_uncertain_cos, rm_uncertain_tan, rm_uncertain_asin, rm_uncertain_acos
  public :: rm_uncertain_atan, rm_uncertain_sinh, rm_uncertain_cosh, rm_uncertain_tanh
  public :: rm_uncertain_asinh, rm_uncertain_acosh, rm_uncertain_atanh, rm_uncertain_abs
  public :: rm_uncertain_erf, rm_uncertain_erfc, rm_uncertain_gamma, rm_uncertain_add
  public :: rm_uncertain_sub, rm_uncertain_mul, rm_uncertain_div, rm_uncertain_pow
  public :: rm_uncertain_atan2, rm_uncertain_hypot, rm_uncertain_new, rm_uncertain_exact
  public :: rm_uncertain_nominal, rm_uncertain_std_dev, rm_uncertain_variance, rm_uncertain_derivative
  public :: rm_uncertain_covariance, rm_uncertain_correlation, rm_uncertain_log, rm_uncertain_powf
  public :: rm_uncertain_powi, rm_uncertain_correlated_values, rm_uncertain_covariance_matrix, rm_uncertain_monte_carlo

  public :: rm_uncertain_fit_work_len_normal, rm_uncertain_fit_work_len_gls
  public :: rm_uncertain_fit_line_weighted, rm_uncertain_fit_line_york, rm_uncertain_fit_polynomial
  public :: rm_uncertain_fit_linear_model, rm_uncertain_fit_gls, rm_uncertain_line_predict
  public :: rm_uncertain_fit_parameters, rm_uncertain_format, rm_uncertain_format_f32, rm_uncertain_parse
  public :: rm_uncertain_weighted_mean, rm_uncertain_weighted_mean_scaled, rm_uncertain_combine_work_len
  public :: rm_uncertain_weighted_mean_correlated, rm_uncertain_weights_of_mean
  public :: rm_uncertain_agrees_within, rm_uncertain_weighted_mean_of
  public :: rm_uncertain_fit_line_bces, rm_uncertain_line_chi2, rm_uncertain_line_ln_likelihood
  public :: rm_uncertain_fit_line_scatter, rm_uncertain_line_scatter_at_chi2
  public :: rm_uncertain_fit_line_scatter_ml, rm_uncertain_line_bayes_work_len, rm_uncertain_fit_line_bayes
  public :: rm_fit_stats, rm_format_options, rm_combine_result, rm_bces_stats
  public :: rm_line_scatter_fit, rm_line_scatter_ml_fit, rm_line_bayes_options, rm_line_bayes_fit
  public :: RM_FIT_TOO_FEW_POINTS, RM_FIT_NON_FINITE, RM_FIT_INVALID_UNCERTAINTY, RM_FIT_SINGULAR
  public :: RM_FIT_NOT_POSITIVE_DEFINITE, RM_FIT_WORK_TOO_SMALL, RM_FIT_NO_DEGREES_OF_FREEDOM
  public :: RM_FIT_NO_CONVERGENCE, RM_FORMAT_NEGATIVE_UNCERTAINTY, RM_FORMAT_FAILED, RM_PARSE_ERROR
  public :: RM_COMBINE_EMPTY, RM_COMBINE_NON_FINITE, RM_COMBINE_INVALID_UNCERTAINTY
  public :: RM_COMBINE_NOT_POSITIVE_DEFINITE, RM_COMBINE_WORK_TOO_SMALL, RM_INVALID_OPTION

  ! Statuses 11 to 27 of the fit, text and weighted-mean functions.
  integer(c_int32_t), parameter :: RM_FIT_TOO_FEW_POINTS = 11, RM_FIT_NON_FINITE = 12, &
    RM_FIT_INVALID_UNCERTAINTY = 13, RM_FIT_SINGULAR = 14, RM_FIT_NOT_POSITIVE_DEFINITE = 15, &
    RM_FIT_WORK_TOO_SMALL = 16, RM_FIT_NO_DEGREES_OF_FREEDOM = 17, RM_FIT_NO_CONVERGENCE = 18, &
    RM_FORMAT_NEGATIVE_UNCERTAINTY = 19, RM_FORMAT_FAILED = 20, RM_PARSE_ERROR = 21, &
    RM_COMBINE_EMPTY = 22, RM_COMBINE_NON_FINITE = 23, RM_COMBINE_INVALID_UNCERTAINTY = 24, &
    RM_COMBINE_NOT_POSITIVE_DEFINITE = 25, RM_COMBINE_WORK_TOO_SMALL = 26, RM_INVALID_OPTION = 27

  type, bind(C) :: rm_fit_stats
    real(c_double) :: chi2
    integer(c_size_t) :: dof
    real(c_double) :: scale
  end type rm_fit_stats
  type, bind(C) :: rm_format_options
    integer(c_int32_t) :: digits, style, exponent, always_sign
  end type rm_format_options
  type, bind(C) :: rm_combine_result
    real(c_double) :: mean, u_internal, chi2
    integer(c_size_t) :: dof
    real(c_double) :: birge_ratio, u_external
  end type rm_combine_result
  type, bind(C) :: rm_bces_stats
    real(c_double) :: mean_x, mean_y, intrinsic_variance
  end type rm_bces_stats
  type, bind(C) :: rm_line_scatter_fit
    real(c_double) :: intrinsic_sd, chi2
    integer(c_size_t) :: dof
  end type rm_line_scatter_fit
  type, bind(C) :: rm_line_scatter_ml_fit
    real(c_double) :: intrinsic_sd, intrinsic_variance, intrinsic_variance_sd, ln_likelihood
  end type rm_line_scatter_ml_fit
  type, bind(C) :: rm_line_bayes_options
    integer(c_size_t) :: components, burn_in, samples, thin
    integer(c_int64_t) :: seed
  end type rm_line_bayes_options
  type, bind(C) :: rm_line_bayes_fit
    real(c_double) :: scatter_mean, scatter_sd
    integer(c_size_t) :: samples
  end type rm_line_bayes_fit

  integer(c_int32_t), parameter :: RM_OK = 0, RM_INVALID_STD_DEV = 1, &
    RM_DIMENSION_MISMATCH = 2, RM_NON_FINITE_COVARIANCE = 3, RM_NOT_SYMMETRIC = 4, &
    RM_NULL_POINTER = 5, RM_PANIC = 6, RM_UNKNOWN_ERROR = 7, &
    RM_NOT_POSITIVE_SEMIDEFINITE = 8, RM_VAR_ID_EXHAUSTED = 9, RM_NOT_AN_INPUT = 10

  type, bind(C) :: rm_mc_result
    real(c_double) :: mean, std_dev, low, high
    integer(c_size_t) :: samples
  end type rm_mc_result

  interface
    function rm_uncertain_status_name_c(status) bind(C, name="rm_uncertain_status_name")
      import :: c_ptr, c_int32_t
      type(c_ptr) :: rm_uncertain_status_name_c
      integer(c_int32_t), value :: status
    end function
    function rm_uncertain_version_c() bind(C, name="rm_uncertain_version")
      import :: c_ptr
      type(c_ptr) :: rm_uncertain_version_c
    end function
    subroutine rm_uncertain_free(x) bind(C, name="rm_uncertain_free")
      import :: c_ptr
      type(c_ptr), value :: x
    end subroutine
    function rm_uncertain_clone(x, out) bind(C, name="rm_uncertain_clone")
      import :: c_ptr, c_int32_t, c_double, c_size_t, c_int64_t
      integer(c_int32_t) :: rm_uncertain_clone
      type(c_ptr), value :: x
      type(c_ptr), intent(out) :: out
    end function rm_uncertain_clone

    function rm_uncertain_neg(x, out) bind(C, name="rm_uncertain_neg")
      import :: c_ptr, c_int32_t, c_double, c_size_t, c_int64_t
      integer(c_int32_t) :: rm_uncertain_neg
      type(c_ptr), value :: x
      type(c_ptr), intent(out) :: out
    end function rm_uncertain_neg

    function rm_uncertain_exp(x, out) bind(C, name="rm_uncertain_exp")
      import :: c_ptr, c_int32_t, c_double, c_size_t, c_int64_t
      integer(c_int32_t) :: rm_uncertain_exp
      type(c_ptr), value :: x
      type(c_ptr), intent(out) :: out
    end function rm_uncertain_exp

    function rm_uncertain_exp2(x, out) bind(C, name="rm_uncertain_exp2")
      import :: c_ptr, c_int32_t, c_double, c_size_t, c_int64_t
      integer(c_int32_t) :: rm_uncertain_exp2
      type(c_ptr), value :: x
      type(c_ptr), intent(out) :: out
    end function rm_uncertain_exp2

    function rm_uncertain_exp_m1(x, out) bind(C, name="rm_uncertain_exp_m1")
      import :: c_ptr, c_int32_t, c_double, c_size_t, c_int64_t
      integer(c_int32_t) :: rm_uncertain_exp_m1
      type(c_ptr), value :: x
      type(c_ptr), intent(out) :: out
    end function rm_uncertain_exp_m1

    function rm_uncertain_ln(x, out) bind(C, name="rm_uncertain_ln")
      import :: c_ptr, c_int32_t, c_double, c_size_t, c_int64_t
      integer(c_int32_t) :: rm_uncertain_ln
      type(c_ptr), value :: x
      type(c_ptr), intent(out) :: out
    end function rm_uncertain_ln

    function rm_uncertain_ln_1p(x, out) bind(C, name="rm_uncertain_ln_1p")
      import :: c_ptr, c_int32_t, c_double, c_size_t, c_int64_t
      integer(c_int32_t) :: rm_uncertain_ln_1p
      type(c_ptr), value :: x
      type(c_ptr), intent(out) :: out
    end function rm_uncertain_ln_1p

    function rm_uncertain_log10(x, out) bind(C, name="rm_uncertain_log10")
      import :: c_ptr, c_int32_t, c_double, c_size_t, c_int64_t
      integer(c_int32_t) :: rm_uncertain_log10
      type(c_ptr), value :: x
      type(c_ptr), intent(out) :: out
    end function rm_uncertain_log10

    function rm_uncertain_log2(x, out) bind(C, name="rm_uncertain_log2")
      import :: c_ptr, c_int32_t, c_double, c_size_t, c_int64_t
      integer(c_int32_t) :: rm_uncertain_log2
      type(c_ptr), value :: x
      type(c_ptr), intent(out) :: out
    end function rm_uncertain_log2

    function rm_uncertain_sqrt(x, out) bind(C, name="rm_uncertain_sqrt")
      import :: c_ptr, c_int32_t, c_double, c_size_t, c_int64_t
      integer(c_int32_t) :: rm_uncertain_sqrt
      type(c_ptr), value :: x
      type(c_ptr), intent(out) :: out
    end function rm_uncertain_sqrt

    function rm_uncertain_cbrt(x, out) bind(C, name="rm_uncertain_cbrt")
      import :: c_ptr, c_int32_t, c_double, c_size_t, c_int64_t
      integer(c_int32_t) :: rm_uncertain_cbrt
      type(c_ptr), value :: x
      type(c_ptr), intent(out) :: out
    end function rm_uncertain_cbrt

    function rm_uncertain_sin(x, out) bind(C, name="rm_uncertain_sin")
      import :: c_ptr, c_int32_t, c_double, c_size_t, c_int64_t
      integer(c_int32_t) :: rm_uncertain_sin
      type(c_ptr), value :: x
      type(c_ptr), intent(out) :: out
    end function rm_uncertain_sin

    function rm_uncertain_cos(x, out) bind(C, name="rm_uncertain_cos")
      import :: c_ptr, c_int32_t, c_double, c_size_t, c_int64_t
      integer(c_int32_t) :: rm_uncertain_cos
      type(c_ptr), value :: x
      type(c_ptr), intent(out) :: out
    end function rm_uncertain_cos

    function rm_uncertain_tan(x, out) bind(C, name="rm_uncertain_tan")
      import :: c_ptr, c_int32_t, c_double, c_size_t, c_int64_t
      integer(c_int32_t) :: rm_uncertain_tan
      type(c_ptr), value :: x
      type(c_ptr), intent(out) :: out
    end function rm_uncertain_tan

    function rm_uncertain_asin(x, out) bind(C, name="rm_uncertain_asin")
      import :: c_ptr, c_int32_t, c_double, c_size_t, c_int64_t
      integer(c_int32_t) :: rm_uncertain_asin
      type(c_ptr), value :: x
      type(c_ptr), intent(out) :: out
    end function rm_uncertain_asin

    function rm_uncertain_acos(x, out) bind(C, name="rm_uncertain_acos")
      import :: c_ptr, c_int32_t, c_double, c_size_t, c_int64_t
      integer(c_int32_t) :: rm_uncertain_acos
      type(c_ptr), value :: x
      type(c_ptr), intent(out) :: out
    end function rm_uncertain_acos

    function rm_uncertain_atan(x, out) bind(C, name="rm_uncertain_atan")
      import :: c_ptr, c_int32_t, c_double, c_size_t, c_int64_t
      integer(c_int32_t) :: rm_uncertain_atan
      type(c_ptr), value :: x
      type(c_ptr), intent(out) :: out
    end function rm_uncertain_atan

    function rm_uncertain_sinh(x, out) bind(C, name="rm_uncertain_sinh")
      import :: c_ptr, c_int32_t, c_double, c_size_t, c_int64_t
      integer(c_int32_t) :: rm_uncertain_sinh
      type(c_ptr), value :: x
      type(c_ptr), intent(out) :: out
    end function rm_uncertain_sinh

    function rm_uncertain_cosh(x, out) bind(C, name="rm_uncertain_cosh")
      import :: c_ptr, c_int32_t, c_double, c_size_t, c_int64_t
      integer(c_int32_t) :: rm_uncertain_cosh
      type(c_ptr), value :: x
      type(c_ptr), intent(out) :: out
    end function rm_uncertain_cosh

    function rm_uncertain_tanh(x, out) bind(C, name="rm_uncertain_tanh")
      import :: c_ptr, c_int32_t, c_double, c_size_t, c_int64_t
      integer(c_int32_t) :: rm_uncertain_tanh
      type(c_ptr), value :: x
      type(c_ptr), intent(out) :: out
    end function rm_uncertain_tanh

    function rm_uncertain_asinh(x, out) bind(C, name="rm_uncertain_asinh")
      import :: c_ptr, c_int32_t, c_double, c_size_t, c_int64_t
      integer(c_int32_t) :: rm_uncertain_asinh
      type(c_ptr), value :: x
      type(c_ptr), intent(out) :: out
    end function rm_uncertain_asinh

    function rm_uncertain_acosh(x, out) bind(C, name="rm_uncertain_acosh")
      import :: c_ptr, c_int32_t, c_double, c_size_t, c_int64_t
      integer(c_int32_t) :: rm_uncertain_acosh
      type(c_ptr), value :: x
      type(c_ptr), intent(out) :: out
    end function rm_uncertain_acosh

    function rm_uncertain_atanh(x, out) bind(C, name="rm_uncertain_atanh")
      import :: c_ptr, c_int32_t, c_double, c_size_t, c_int64_t
      integer(c_int32_t) :: rm_uncertain_atanh
      type(c_ptr), value :: x
      type(c_ptr), intent(out) :: out
    end function rm_uncertain_atanh

    function rm_uncertain_abs(x, out) bind(C, name="rm_uncertain_abs")
      import :: c_ptr, c_int32_t, c_double, c_size_t, c_int64_t
      integer(c_int32_t) :: rm_uncertain_abs
      type(c_ptr), value :: x
      type(c_ptr), intent(out) :: out
    end function rm_uncertain_abs

    function rm_uncertain_erf(x, out) bind(C, name="rm_uncertain_erf")
      import :: c_ptr, c_int32_t, c_double, c_size_t, c_int64_t
      integer(c_int32_t) :: rm_uncertain_erf
      type(c_ptr), value :: x
      type(c_ptr), intent(out) :: out
    end function rm_uncertain_erf

    function rm_uncertain_erfc(x, out) bind(C, name="rm_uncertain_erfc")
      import :: c_ptr, c_int32_t, c_double, c_size_t, c_int64_t
      integer(c_int32_t) :: rm_uncertain_erfc
      type(c_ptr), value :: x
      type(c_ptr), intent(out) :: out
    end function rm_uncertain_erfc

    function rm_uncertain_gamma(x, out) bind(C, name="rm_uncertain_gamma")
      import :: c_ptr, c_int32_t, c_double, c_size_t, c_int64_t
      integer(c_int32_t) :: rm_uncertain_gamma
      type(c_ptr), value :: x
      type(c_ptr), intent(out) :: out
    end function rm_uncertain_gamma

    function rm_uncertain_add(a, b, out) bind(C, name="rm_uncertain_add")
      import :: c_ptr, c_int32_t, c_double, c_size_t, c_int64_t
      integer(c_int32_t) :: rm_uncertain_add
      type(c_ptr), value :: a, b
      type(c_ptr), intent(out) :: out
    end function rm_uncertain_add

    function rm_uncertain_sub(a, b, out) bind(C, name="rm_uncertain_sub")
      import :: c_ptr, c_int32_t, c_double, c_size_t, c_int64_t
      integer(c_int32_t) :: rm_uncertain_sub
      type(c_ptr), value :: a, b
      type(c_ptr), intent(out) :: out
    end function rm_uncertain_sub

    function rm_uncertain_mul(a, b, out) bind(C, name="rm_uncertain_mul")
      import :: c_ptr, c_int32_t, c_double, c_size_t, c_int64_t
      integer(c_int32_t) :: rm_uncertain_mul
      type(c_ptr), value :: a, b
      type(c_ptr), intent(out) :: out
    end function rm_uncertain_mul

    function rm_uncertain_div(a, b, out) bind(C, name="rm_uncertain_div")
      import :: c_ptr, c_int32_t, c_double, c_size_t, c_int64_t
      integer(c_int32_t) :: rm_uncertain_div
      type(c_ptr), value :: a, b
      type(c_ptr), intent(out) :: out
    end function rm_uncertain_div

    function rm_uncertain_pow(a, b, out) bind(C, name="rm_uncertain_pow")
      import :: c_ptr, c_int32_t, c_double, c_size_t, c_int64_t
      integer(c_int32_t) :: rm_uncertain_pow
      type(c_ptr), value :: a, b
      type(c_ptr), intent(out) :: out
    end function rm_uncertain_pow

    function rm_uncertain_atan2(a, b, out) bind(C, name="rm_uncertain_atan2")
      import :: c_ptr, c_int32_t, c_double, c_size_t, c_int64_t
      integer(c_int32_t) :: rm_uncertain_atan2
      type(c_ptr), value :: a, b
      type(c_ptr), intent(out) :: out
    end function rm_uncertain_atan2

    function rm_uncertain_hypot(a, b, out) bind(C, name="rm_uncertain_hypot")
      import :: c_ptr, c_int32_t, c_double, c_size_t, c_int64_t
      integer(c_int32_t) :: rm_uncertain_hypot
      type(c_ptr), value :: a, b
      type(c_ptr), intent(out) :: out
    end function rm_uncertain_hypot

    function rm_uncertain_new(nominal, std_dev, out) bind(C, name="rm_uncertain_new")
      import :: c_ptr, c_int32_t, c_double, c_size_t, c_int64_t
      integer(c_int32_t) :: rm_uncertain_new
      real(c_double), value :: nominal, std_dev
      type(c_ptr), intent(out) :: out
    end function rm_uncertain_new

    function rm_uncertain_exact(value, out) bind(C, name="rm_uncertain_exact")
      import :: c_ptr, c_int32_t, c_double, c_size_t, c_int64_t
      integer(c_int32_t) :: rm_uncertain_exact
      real(c_double), value :: value
      type(c_ptr), intent(out) :: out
    end function rm_uncertain_exact

    function rm_uncertain_nominal(x, out) bind(C, name="rm_uncertain_nominal")
      import :: c_ptr, c_int32_t, c_double, c_size_t, c_int64_t
      integer(c_int32_t) :: rm_uncertain_nominal
      type(c_ptr), value :: x
      real(c_double), intent(out) :: out
    end function rm_uncertain_nominal

    function rm_uncertain_std_dev(x, out) bind(C, name="rm_uncertain_std_dev")
      import :: c_ptr, c_int32_t, c_double, c_size_t, c_int64_t
      integer(c_int32_t) :: rm_uncertain_std_dev
      type(c_ptr), value :: x
      real(c_double), intent(out) :: out
    end function rm_uncertain_std_dev

    function rm_uncertain_variance(x, out) bind(C, name="rm_uncertain_variance")
      import :: c_ptr, c_int32_t, c_double, c_size_t, c_int64_t
      integer(c_int32_t) :: rm_uncertain_variance
      type(c_ptr), value :: x
      real(c_double), intent(out) :: out
    end function rm_uncertain_variance

    function rm_uncertain_derivative(a, b, out) bind(C, name="rm_uncertain_derivative")
      import :: c_ptr, c_int32_t, c_double, c_size_t, c_int64_t
      integer(c_int32_t) :: rm_uncertain_derivative
      type(c_ptr), value :: a, b
      real(c_double), intent(out) :: out
    end function rm_uncertain_derivative

    function rm_uncertain_covariance(a, b, out) bind(C, name="rm_uncertain_covariance")
      import :: c_ptr, c_int32_t, c_double, c_size_t, c_int64_t
      integer(c_int32_t) :: rm_uncertain_covariance
      type(c_ptr), value :: a, b
      real(c_double), intent(out) :: out
    end function rm_uncertain_covariance

    function rm_uncertain_correlation(a, b, out) bind(C, name="rm_uncertain_correlation")
      import :: c_ptr, c_int32_t, c_double, c_size_t, c_int64_t
      integer(c_int32_t) :: rm_uncertain_correlation
      type(c_ptr), value :: a, b
      real(c_double), intent(out) :: out
    end function rm_uncertain_correlation

    function rm_uncertain_log(x, base, out) bind(C, name="rm_uncertain_log")
      import :: c_ptr, c_int32_t, c_double, c_size_t, c_int64_t
      integer(c_int32_t) :: rm_uncertain_log
      type(c_ptr), value :: x
      real(c_double), value :: base
      type(c_ptr), intent(out) :: out
    end function rm_uncertain_log

    function rm_uncertain_powf(x, exponent, out) bind(C, name="rm_uncertain_powf")
      import :: c_ptr, c_int32_t, c_double, c_size_t, c_int64_t
      integer(c_int32_t) :: rm_uncertain_powf
      type(c_ptr), value :: x
      real(c_double), value :: exponent
      type(c_ptr), intent(out) :: out
    end function rm_uncertain_powf

    function rm_uncertain_powi(x, exponent, out) bind(C, name="rm_uncertain_powi")
      import :: c_ptr, c_int32_t, c_double, c_size_t, c_int64_t
      integer(c_int32_t) :: rm_uncertain_powi
      type(c_ptr), value :: x
      integer(c_int32_t), value :: exponent
      type(c_ptr), intent(out) :: out
    end function rm_uncertain_powi

    function rm_uncertain_correlated_values(nominals, cov, n, out) bind(C, name="rm_uncertain_correlated_values")
      import :: c_ptr, c_int32_t, c_double, c_size_t, c_int64_t
      integer(c_int32_t) :: rm_uncertain_correlated_values
      real(c_double), intent(in) :: nominals(*), cov(*)
      integer(c_size_t), value :: n
      type(c_ptr), intent(out) :: out(*)
    end function rm_uncertain_correlated_values

    function rm_uncertain_covariance_matrix(values, n, out) bind(C, name="rm_uncertain_covariance_matrix")
      import :: c_ptr, c_int32_t, c_double, c_size_t, c_int64_t
      integer(c_int32_t) :: rm_uncertain_covariance_matrix
      type(c_ptr), intent(in) :: values(*)
      integer(c_size_t), value :: n
      real(c_double), intent(out) :: out(*)
    end function rm_uncertain_covariance_matrix

    function rm_uncertain_monte_carlo(inputs, n, f, user_data, samples, seed, out) &
      bind(C, name="rm_uncertain_monte_carlo")
      import :: c_ptr, c_funptr, c_int32_t, c_double, c_size_t, c_int64_t, rm_mc_result
      integer(c_int32_t) :: rm_uncertain_monte_carlo
      type(c_ptr), intent(in) :: inputs(*)
      integer(c_size_t), value :: n
      type(c_funptr), value :: f
      type(c_ptr), value :: user_data
      integer(c_size_t), value :: samples
      integer(c_int64_t), value :: seed
      type(rm_mc_result), intent(out) :: out
    end function rm_uncertain_monte_carlo
  end interface

contains

  ! Status text of a status number, as a Fortran string.
  function rm_status_name(status) result(text)
    integer(c_int32_t), intent(in) :: status
    character(len=:), allocatable :: text
    text = c_to_string(rm_uncertain_status_name_c(status))
  end function rm_status_name

  ! Version text of the C library.
  function rm_version() result(text)
    character(len=:), allocatable :: text
    text = c_to_string(rm_uncertain_version_c())
  end function rm_version

  function c_to_string(p) result(text)
    type(c_ptr), intent(in) :: p
    character(len=:), allocatable :: text
    character(kind=c_char), pointer :: chars(:)
    integer :: n
    if (.not. c_associated(p)) then
      text = ""
      return
    end if
    call c_f_pointer(p, chars, [4096])
    n = 0
    do while (n < 4096)
      if (chars(n + 1) == c_null_char) exit
      n = n + 1
    end do
    allocate (character(len=n) :: text)
    text = transfer(chars(1:n), text)
  end function c_to_string

end module ricemath_uncertain
