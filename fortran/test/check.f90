! Callback of the Monte Carlo test, outside the program so it needs no trampoline.
module check_callbacks
  use, intrinsic :: iso_c_binding
  implicit none
contains

  function sum_fn(x, n, user_data) bind(C) result(r)
  type(c_ptr), value :: x
  integer(c_size_t), value :: n
  type(c_ptr), value :: user_data
  real(c_double) :: r
  real(c_double), pointer :: xs(:)
  call c_f_pointer(x, xs, [int(n)])
  r = sum(xs)
  if (c_associated(user_data)) r = r + 0.0_c_double
end function sum_fn

end module check_callbacks

! Tests of the Fortran binding: direct checks, error status, and a replay of the
! cases of the repository (file named by the environment variable RM_REPLAY).
program check
  use, intrinsic :: iso_c_binding
  use, intrinsic :: ieee_arithmetic, only: ieee_is_nan
  use ricemath_uncertain
  use check_callbacks, only: sum_fn
  implicit none
  integer :: failures = 0, checks = 0

  call test_basic()
  call test_every_function()
  call test_errors()
  call test_correlated()
  call test_monte_carlo()
  call test_replay()
  call test_stats_replay()
  call test_stats_direct()
  call test_stats_errors()

  print '(a,i0,a,i0,a)', "checks: ", checks, ", failures: ", failures, "."
  if (failures > 0) error stop 1

contains

  subroutine expect(ok, label)
    logical, intent(in) :: ok
    character(len=*), intent(in) :: label
    checks = checks + 1
    if (.not. ok) then
      failures = failures + 1
      print '(2a)', "FAIL: ", label
    end if
  end subroutine expect

  logical function near(a, b, tol)
    real(c_double), intent(in) :: a, b, tol
    near = abs(a - b) <= tol * max(1.0_c_double, abs(b))
  end function near

  subroutine test_basic()
    type(c_ptr) :: a, b, c
    real(c_double) :: v
    integer(c_int32_t) :: st
    st = rm_uncertain_new(10.0_c_double, 0.5_c_double, a)
    call expect(st == RM_OK, "new status")
    st = rm_uncertain_new(4.0_c_double, 0.25_c_double, b)
    st = rm_uncertain_add(a, b, c)
    st = rm_uncertain_nominal(c, v)
    call expect(near(v, 14.0_c_double, 1e-15_c_double), "add nominal")
    st = rm_uncertain_std_dev(c, v)
    call expect(near(v, sqrt(0.3125_c_double), 1e-14_c_double), "add std_dev")
    st = rm_uncertain_variance(c, v)
    call expect(near(v, 0.3125_c_double, 1e-14_c_double), "add variance")
    st = rm_uncertain_derivative(c, a, v)
    call expect(near(v, 1.0_c_double, 1e-15_c_double), "derivative")
    call rm_uncertain_free(c)
    st = rm_uncertain_exact(2.0_c_double, c)
    st = rm_uncertain_std_dev(c, v)
    call expect(v <= 0.0_c_double, "exact has no uncertainty")
    call rm_uncertain_free(c)
    call rm_uncertain_free(a)
    call rm_uncertain_free(b)
    call rm_uncertain_free(c_null_ptr)
    call expect(rm_status_name(0_c_int32_t) == "ok", "status name ok")
    call expect(len(rm_version()) > 0, "version text")
  end subroutine test_basic

  ! Every function of the header is called; the result is checked against a known value.
  subroutine test_every_function()
    type(c_ptr) :: x, y, r, k
    real(c_double) :: v, w
    integer(c_int32_t) :: st
    st = rm_uncertain_new(0.5_c_double, 0.01_c_double, x)
    st = rm_uncertain_new(2.0_c_double, 0.02_c_double, y)
    st = rm_uncertain_clone(x, r); call unary(st, r, 0.5_c_double, "clone")
    st = rm_uncertain_neg(x, r); call unary(st, r, -0.5_c_double, "neg")
    st = rm_uncertain_exp(x, r); call unary(st, r, exp(0.5_c_double), "exp")
    st = rm_uncertain_exp2(x, r); call unary(st, r, 2.0_c_double**0.5_c_double, "exp2")
    st = rm_uncertain_exp_m1(x, r); call unary(st, r, exp(0.5_c_double) - 1.0_c_double, "exp_m1")
    st = rm_uncertain_ln(x, r); call unary(st, r, log(0.5_c_double), "ln")
    st = rm_uncertain_ln_1p(x, r); call unary(st, r, log(1.5_c_double), "ln_1p")
    st = rm_uncertain_log10(x, r); call unary(st, r, log10(0.5_c_double), "log10")
    st = rm_uncertain_log2(x, r); call unary(st, r, -1.0_c_double, "log2")
    st = rm_uncertain_sqrt(x, r); call unary(st, r, sqrt(0.5_c_double), "sqrt")
    st = rm_uncertain_cbrt(x, r); call unary(st, r, 0.5_c_double**(1.0_c_double / 3.0_c_double), "cbrt")
    st = rm_uncertain_sin(x, r); call unary(st, r, sin(0.5_c_double), "sin")
    st = rm_uncertain_cos(x, r); call unary(st, r, cos(0.5_c_double), "cos")
    st = rm_uncertain_tan(x, r); call unary(st, r, tan(0.5_c_double), "tan")
    st = rm_uncertain_asin(x, r); call unary(st, r, asin(0.5_c_double), "asin")
    st = rm_uncertain_acos(x, r); call unary(st, r, acos(0.5_c_double), "acos")
    st = rm_uncertain_atan(x, r); call unary(st, r, atan(0.5_c_double), "atan")
    st = rm_uncertain_sinh(x, r); call unary(st, r, sinh(0.5_c_double), "sinh")
    st = rm_uncertain_cosh(x, r); call unary(st, r, cosh(0.5_c_double), "cosh")
    st = rm_uncertain_tanh(x, r); call unary(st, r, tanh(0.5_c_double), "tanh")
    st = rm_uncertain_asinh(x, r); call unary(st, r, asinh(0.5_c_double), "asinh")
    st = rm_uncertain_acosh(y, r); call unary(st, r, acosh(2.0_c_double), "acosh")
    st = rm_uncertain_atanh(x, r); call unary(st, r, atanh(0.5_c_double), "atanh")
    st = rm_uncertain_abs(x, r); call unary(st, r, 0.5_c_double, "abs")
    st = rm_uncertain_erf(x, r); call unary(st, r, erf(0.5_c_double), "erf")
    st = rm_uncertain_erfc(x, r); call unary(st, r, erfc(0.5_c_double), "erfc")
    st = rm_uncertain_gamma(y, r); call unary(st, r, 1.0_c_double, "gamma")
    st = rm_uncertain_log(y, 2.0_c_double, r); call unary(st, r, 1.0_c_double, "log")
    st = rm_uncertain_powf(y, 3.0_c_double, r); call unary(st, r, 8.0_c_double, "powf")
    st = rm_uncertain_powi(y, 3_c_int32_t, r); call unary(st, r, 8.0_c_double, "powi")
    st = rm_uncertain_sub(y, x, r); call unary(st, r, 1.5_c_double, "sub")
    st = rm_uncertain_mul(y, x, r); call unary(st, r, 1.0_c_double, "mul")
    st = rm_uncertain_div(y, x, r); call unary(st, r, 4.0_c_double, "div")
    st = rm_uncertain_pow(y, x, r); call unary(st, r, sqrt(2.0_c_double), "pow")
    st = rm_uncertain_atan2(y, x, r); call unary(st, r, atan2(2.0_c_double, 0.5_c_double), "atan2")
    st = rm_uncertain_hypot(y, x, r); call unary(st, r, sqrt(4.25_c_double), "hypot")
    ! Covariance of a value with itself is its variance; correlation is one.
    st = rm_uncertain_covariance(x, x, v)
    call expect(near(v, 1e-4_c_double, 1e-12_c_double), "covariance")
    st = rm_uncertain_correlation(x, x, v)
    call expect(near(v, 1.0_c_double, 1e-12_c_double), "correlation")
    st = rm_uncertain_exp(x, k)
    st = rm_uncertain_derivative(k, x, w)
    call expect(near(w, exp(0.5_c_double), 1e-13_c_double), "derivative of exp")
    call rm_uncertain_free(k)
    call rm_uncertain_free(x)
    call rm_uncertain_free(y)
  end subroutine test_every_function

  subroutine unary(status, r, expected, label)
    integer(c_int32_t), intent(in) :: status
    type(c_ptr), intent(inout) :: r
    real(c_double), intent(in) :: expected
    character(len=*), intent(in) :: label
    real(c_double) :: v
    integer(c_int32_t) :: st
    call expect(status == RM_OK, label // " status")
    st = rm_uncertain_nominal(r, v)
    call expect(near(v, expected, 1e-13_c_double), label // " nominal")
    call rm_uncertain_free(r)
  end subroutine unary

  subroutine test_errors()
    type(c_ptr) :: x, r, y
    real(c_double) :: v
    integer(c_int32_t) :: st
    ! A negative standard deviation is refused; the process goes on.
    r = c_null_ptr
    st = rm_uncertain_new(1.0_c_double, -1.0_c_double, r)
    call expect(st == RM_INVALID_STD_DEV, "negative std_dev status")
    call expect(.not. c_associated(r), "output untouched after error")
    call expect(rm_status_name(st) == "invalid_std_dev", "status text")
    ! A null handle gives status 5.
    st = rm_uncertain_exp(c_null_ptr, r)
    call expect(st == RM_NULL_POINTER, "null handle status")
    st = rm_uncertain_nominal(c_null_ptr, v)
    call expect(st == RM_NULL_POINTER, "null nominal status")
    ! Derivative with respect to a value that is not an input gives status 10.
    st = rm_uncertain_new(1.0_c_double, 0.1_c_double, x)
    st = rm_uncertain_new(2.0_c_double, 0.2_c_double, y)
    st = rm_uncertain_add(x, y, r)
    st = rm_uncertain_derivative(x, r, v)
    call expect(st == RM_NOT_AN_INPUT, "not an input status")
    call rm_uncertain_free(y)
    call rm_uncertain_free(r)
    call rm_uncertain_free(x)
    call expect(rm_status_name(99_c_int32_t) == "unknown", "unknown status text")
  end subroutine test_errors

  subroutine test_correlated()
    real(c_double) :: nom(2), cov(4), back(4)
    type(c_ptr) :: h(2), s
    real(c_double) :: v
    integer(c_int32_t) :: st
    nom = [1.0_c_double, 2.0_c_double]
    cov = [0.04_c_double, 0.01_c_double, 0.01_c_double, 0.09_c_double]
    st = rm_uncertain_correlated_values(nom, cov, 2_c_size_t, h)
    call expect(st == RM_OK, "correlated status")
    st = rm_uncertain_covariance(h(1), h(2), v)
    call expect(near(v, 0.01_c_double, 1e-12_c_double), "correlated covariance")
    st = rm_uncertain_covariance_matrix(h, 2_c_size_t, back)
    call expect(st == RM_OK .and. near(back(2), 0.01_c_double, 1e-12_c_double), "covariance matrix")
    st = rm_uncertain_add(h(1), h(2), s)
    st = rm_uncertain_variance(s, v)
    call expect(near(v, 0.04_c_double + 0.09_c_double + 0.02_c_double, 1e-12_c_double), "correlated sum")
    call rm_uncertain_free(s)
    call rm_uncertain_free(h(1))
    call rm_uncertain_free(h(2))
    ! A matrix that is not symmetric is refused.
    cov = [0.04_c_double, 0.01_c_double, 0.02_c_double, 0.09_c_double]
    st = rm_uncertain_correlated_values(nom, cov, 2_c_size_t, h)
    call expect(st == RM_NOT_SYMMETRIC, "not symmetric status")
    ! A matrix that is not positive semidefinite is refused.
    cov = [1.0_c_double, 2.0_c_double, 2.0_c_double, 1.0_c_double]
    st = rm_uncertain_correlated_values(nom, cov, 2_c_size_t, h)
    call expect(st == RM_NOT_POSITIVE_SEMIDEFINITE, "not positive semidefinite status")
  end subroutine test_correlated

  subroutine test_monte_carlo()
    type(c_ptr) :: h(2)
    type(rm_mc_result) :: res
    integer(c_int32_t) :: st
    st = rm_uncertain_new(1.0_c_double, 0.1_c_double, h(1))
    st = rm_uncertain_new(2.0_c_double, 0.2_c_double, h(2))
    st = rm_uncertain_monte_carlo(h, 2_c_size_t, c_funloc(sum_fn), c_null_ptr, &
      20000_c_size_t, 7_c_int64_t, res)
    call expect(st == RM_OK, "monte carlo status")
    call expect(res%samples == 20000_c_size_t, "monte carlo samples")
    call expect(abs(res%mean - 3.0_c_double) < 0.02_c_double, "monte carlo mean")
    call expect(abs(res%std_dev - sqrt(0.05_c_double)) < 0.01_c_double, "monte carlo std_dev")
    st = rm_uncertain_monte_carlo(h, 2_c_size_t, c_null_funptr, c_null_ptr, &
      10_c_size_t, 7_c_int64_t, res)
    call expect(st == RM_NULL_POINTER, "monte carlo null function status")
    call rm_uncertain_free(h(1))
    call rm_uncertain_free(h(2))
  end subroutine test_monte_carlo

  ! Replay: each line of the file is one case of the repository, see fortran/tools/make_replay.py.
  subroutine test_replay()
    character(len=1024) :: path
    character(len=8192) :: line
    character(len=4) :: source
    character(len=16) :: op
    integer :: unit, ios, id, i0, i1, n, replayed, bad, length, k
    real(c_double) :: constant, nom(3), cov(9), en, es, tol, an, as
    character(len=80) :: en_text, es_text
    type(c_ptr) :: h(3), r
    integer(c_int32_t) :: st
    call get_environment_variable("RM_REPLAY", path, length)
    if (length == 0) then
      call expect(.false., "RM_REPLAY names the replay file")
      return
    end if
    open (newunit=unit, file=path(1:length), status="old", action="read", iostat=ios)
    call expect(ios == 0, "replay file opens")
    if (ios /= 0) return
    replayed = 0
    bad = 0
    do
      read (unit, '(a)', iostat=ios) line
      if (ios /= 0) exit
      read (line, *) source, id, op, i0, i1, constant, n, nom(1:n), cov(1:n * n), en_text, es_text, tol
      en = to_real(en_text)
      es = to_real(es_text)
      st = rm_uncertain_correlated_values(nom, cov, int(n, c_size_t), h)
      if (st /= RM_OK) then
        bad = bad + 1
        print '(a,i0)', "replay: inputs refused, case ", id
        cycle
      end if
      st = apply(trim(op), h(i0), h(max(i1, 1)), constant, r)
      if (st == RM_OK) then
        st = rm_uncertain_nominal(r, an)
        st = rm_uncertain_std_dev(r, as)
        if (.not. (agrees(an, en, tol) .and. agrees(as, es, tol))) then
          bad = bad + 1
          if (bad < 10) print '(a,i0,2a,4es24.16)', "replay: case ", id, " ", trim(op), an, en, as, es
        end if
        call rm_uncertain_free(r)
      else
        bad = bad + 1
        print '(a,i0,2a,i0)', "replay: status case ", id, " ", trim(op), st
      end if
      do k = 1, n
        call rm_uncertain_free(h(k))
      end do
      replayed = replayed + 1
    end do
    close (unit)
    call expect(replayed > 3000, "replay case count")
    call expect(bad == 0, "replay: every case agrees with the case files")
    print '(a,i0,a,i0,a)', "replayed ", replayed, " cases, ", bad, " differ."
  end subroutine test_replay

  real(c_double) function to_real(text)
    character(len=*), intent(in) :: text
    read (text, *) to_real
  end function to_real

  logical function agrees(a, b, tol)
    real(c_double), intent(in) :: a, b, tol
    real(c_double) :: scale
    if (ieee_is_nan(b)) then
      agrees = ieee_is_nan(a)
    else
      scale = abs(b)
      if (scale <= 0.0_c_double) scale = 1.0_c_double
      agrees = abs(a - b) / scale <= tol
    end if
  end function agrees

  integer(c_int32_t) function apply(op, a, b, c, r)
    character(len=*), intent(in) :: op
    type(c_ptr), intent(in) :: a, b
    real(c_double), intent(in) :: c
    type(c_ptr), intent(out) :: r
    select case (op)
    case ("neg"); apply = rm_uncertain_neg(a, r)
    case ("add"); apply = rm_uncertain_add(a, b, r)
    case ("sub"); apply = rm_uncertain_sub(a, b, r)
    case ("mul"); apply = rm_uncertain_mul(a, b, r)
    case ("div"); apply = rm_uncertain_div(a, b, r)
    case ("abs"); apply = rm_uncertain_abs(a, r)
    case ("acos"); apply = rm_uncertain_acos(a, r)
    case ("acosh"); apply = rm_uncertain_acosh(a, r)
    case ("asin"); apply = rm_uncertain_asin(a, r)
    case ("asinh"); apply = rm_uncertain_asinh(a, r)
    case ("atan"); apply = rm_uncertain_atan(a, r)
    case ("atan2"); apply = rm_uncertain_atan2(a, b, r)
    case ("atanh"); apply = rm_uncertain_atanh(a, r)
    case ("cbrt"); apply = rm_uncertain_cbrt(a, r)
    case ("cos"); apply = rm_uncertain_cos(a, r)
    case ("cosh"); apply = rm_uncertain_cosh(a, r)
    case ("erf"); apply = rm_uncertain_erf(a, r)
    case ("erfc"); apply = rm_uncertain_erfc(a, r)
    case ("exp"); apply = rm_uncertain_exp(a, r)
    case ("exp2"); apply = rm_uncertain_exp2(a, r)
    case ("exp_m1"); apply = rm_uncertain_exp_m1(a, r)
    case ("gamma"); apply = rm_uncertain_gamma(a, r)
    case ("hypot"); apply = rm_uncertain_hypot(a, b, r)
    case ("ln"); apply = rm_uncertain_ln(a, r)
    case ("ln_1p"); apply = rm_uncertain_ln_1p(a, r)
    case ("log"); apply = rm_uncertain_log(a, c, r)
    case ("log10"); apply = rm_uncertain_log10(a, r)
    case ("log2"); apply = rm_uncertain_log2(a, r)
    case ("pow"); apply = rm_uncertain_pow(a, b, r)
    case ("powf"); apply = rm_uncertain_powf(a, c, r)
    case ("powi"); apply = rm_uncertain_powi(a, int(c, c_int32_t), r)
    case ("sin"); apply = rm_uncertain_sin(a, r)
    case ("sinh"); apply = rm_uncertain_sinh(a, r)
    case ("sqrt"); apply = rm_uncertain_sqrt(a, r)
    case ("tan"); apply = rm_uncertain_tan(a, r)
    case ("tanh"); apply = rm_uncertain_tanh(a, r)
    case default; apply = RM_UNKNOWN_ERROR
    end select
  end function apply

end program check
