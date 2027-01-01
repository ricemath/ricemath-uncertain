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
  call test_coverage()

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
    st = rm_uncertain_exact_i64(9007199254740992_c_int64_t, c)
    call expect(st == RM_OK, "exact_i64 2^53 status")
    st = rm_uncertain_nominal(c, v)
    call expect(abs(v - 9007199254740992.0_c_double) <= 0.0_c_double, "exact_i64 2^53 nominal")
    st = rm_uncertain_std_dev(c, v)
    call expect(abs(v) <= 0.0_c_double, "exact_i64 2^53 std_dev")
    call rm_uncertain_free(c)
    c = c_null_ptr
    st = rm_uncertain_exact_i64(9007199254740993_c_int64_t, c)
    call expect(st == RM_INEXACT_INTEGER .and. .not. c_associated(c), "exact_i64 refuses 2^53 + 1")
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

  ! Largest difference of two groups, scaled by the largest absolute entry of the wanted group.
  real(c_double) function group_error(got, want)
    real(c_double), intent(in) :: got(:), want(:)
    real(c_double) :: scale
    scale = maxval(abs(want))
    if (scale <= 0.0_c_double) scale = 1.0_c_double
    group_error = maxval(abs(got - want)) / scale
  end function group_error

  ! Replay of the combine, fit and line-fit fixtures (file replay_stats.txt beside RM_REPLAY).
  subroutine test_stats_replay()
    character(len=1024) :: path
    character(len=:), allocatable :: line
    character(len=16) :: tag
    real(c_double), allocatable, target :: v(:)
    real(c_double) :: tol
    integer :: unit, ios, length, slash, ni, ne, k, count, bad
    allocate (character(len=20000) :: line)
    allocate (v(4000))
    call get_environment_variable("RM_REPLAY", path, length)
    slash = index(path(1:length), "/", back=.true.)
    open (newunit=unit, file=path(1:slash) // "replay_stats.txt", status="old", action="read", iostat=ios)
    call expect(ios == 0, "stats replay file opens")
    if (ios /= 0) return
    count = 0
    bad = 0
    do
      read (unit, '(a)', iostat=ios) line
      if (ios /= 0) exit
      read (line, *) tag, ni, ne, (v(k), k=1, ni + ne), tol
      if (.not. stats_case(trim(tag), v, ni, ne, tol)) then
        bad = bad + 1
        print '(2a)', "stats replay differs: ", trim(tag)
      end if
      count = count + 1
    end do
    close (unit)
    call expect(count > 40, "stats replay case count")
    call expect(bad == 0, "stats replay: every case agrees with the fixtures")
  end subroutine test_stats_replay

  ! A limit that does not exist is NaN in both the result and the fixture; a limit that exists
  ! must agree within tol times the larger absolute limit.
  logical function ratio_limit_ok(got, want, both, tol) result(ok)
    use, intrinsic :: ieee_arithmetic, only: ieee_is_nan
    real(c_double), intent(in) :: got, want, both(2), tol
    real(c_double) :: scale
    scale = 0.0_c_double
    if (.not. ieee_is_nan(both(1))) scale = abs(both(1))
    if (.not. ieee_is_nan(both(2))) scale = max(scale, abs(both(2)))
    if (ieee_is_nan(want)) then
      ok = ieee_is_nan(got)
    else
      ok = .not. ieee_is_nan(got) .and. abs(got - want) <= tol * scale
    end if
  end function ratio_limit_ok

  logical function stats_case(tag, v, ni, ne, tol) result(ok)
    character(len=*), intent(in) :: tag
    real(c_double), target, intent(in) :: v(:)
    integer, intent(in) :: ni, ne
    real(c_double), intent(in) :: tol
    real(c_double), allocatable, target :: work(:), p(:), c(:), w(:), chain(:)
    integer(c_int8_t), allocatable, target :: upper(:)
    real(c_double) :: e(ne), chi
    type(rm_combine_result) :: res
    type(rm_ratio_result) :: rr
    type(rm_fit_stats) :: fs
    type(rm_bces_stats) :: bs
    type(rm_line_scatter_ml_fit) :: ml
    type(rm_line_bayes_options) :: opt
    type(rm_line_bayes_fit) :: bf
    integer(c_size_t) :: wl
    integer :: n, q, line, o, j
    integer(c_int32_t) :: st
    logical :: has_rho
    ok = .true.
    n = nint(v(1))
    e = v(ni + 1:ni + ne)
    select case (tag)
    case ("plain")
      st = rm_uncertain_weighted_mean(v(2:n + 1), v(n + 2:2 * n + 1), int(n, c_size_t), res)
      ok = st == RM_OK .and. agrees(res%mean, e(1), tol) .and. agrees(res%u_internal, e(2), tol) &
        .and. agrees(res%chi2, e(3), tol) .and. res%dof == nint(e(4)) &
        .and. agrees(res%birge_ratio, e(5), tol) .and. agrees(res%u_external, e(6), tol)
      st = rm_uncertain_weighted_mean_scaled(v(2:n + 1), v(n + 2:2 * n + 1), int(n, c_size_t), res)
      ok = ok .and. st == RM_OK .and. agrees(res%u_external, e(7), tol)
      allocate (w(n))
      st = rm_uncertain_weights_of_mean(v(n + 2:2 * n + 1), int(n, c_size_t), w)
      ok = ok .and. st == RM_OK .and. all([(agrees(w(j), e(7 + j), tol), j=1, n)])
    case ("corr")
      st = rm_uncertain_combine_work_len(int(n, c_size_t), wl)
      allocate (work(wl))
      st = rm_uncertain_weighted_mean_correlated(v(2:n + 1), v(n + 2:n + 1 + n * n), int(n, c_size_t), &
        work, wl, res)
      ok = st == RM_OK .and. agrees(res%mean, e(1), tol) .and. agrees(res%u_internal, e(2), tol) &
        .and. agrees(res%chi2, e(3), tol) .and. res%dof == nint(e(4)) &
        .and. agrees(res%birge_ratio, e(5), tol) .and. agrees(res%u_external, e(6), tol)
    case ("wline", "york", "poly", "lmodel", "gls")
      q = 2
      if (tag == "poly") q = nint(v(2)) + 1
      if (tag == "lmodel" .or. tag == "gls") q = nint(v(2))
      allocate (p(q), c(q * q))
      select case (tag)
      case ("wline")
        st = rm_uncertain_fit_line_weighted(v(2:n + 1), v(n + 2:2 * n + 1), v(2 * n + 2:3 * n + 1), &
          int(n, c_size_t), 0_c_int32_t, p, c, fs)
      case ("york")
        st = rm_uncertain_fit_line_york(v(2:n + 1), v(n + 2:2 * n + 1), v(2 * n + 2:3 * n + 1), &
          v(3 * n + 2:4 * n + 1), c_loc(v(4 * n + 2)), int(n, c_size_t), 0_c_int32_t, p, c, fs)
      case ("poly")
        st = rm_uncertain_fit_work_len_normal(int(q, c_size_t), wl)
        allocate (work(wl))
        st = rm_uncertain_fit_polynomial(v(3:n + 2), v(n + 3:2 * n + 2), v(2 * n + 3:3 * n + 2), &
          int(n, c_size_t), int(q - 1, c_size_t), 0_c_int32_t, p, c, work, wl, fs)
      case ("lmodel")
        st = rm_uncertain_fit_work_len_normal(int(q, c_size_t), wl)
        allocate (work(wl))
        st = rm_uncertain_fit_linear_model(v(3 + 3 * n:2 + 3 * n + n * q), int(q, c_size_t), &
          v(n + 3:2 * n + 2), v(2 * n + 3:3 * n + 2), int(n, c_size_t), 0_c_int32_t, p, c, work, wl, fs)
      case default
        st = rm_uncertain_fit_work_len_gls(int(n, c_size_t), int(q, c_size_t), wl)
        allocate (work(wl))
        st = rm_uncertain_fit_gls(v(3 + 2 * n + n * n:2 + 2 * n + n * n + n * q), int(q, c_size_t), &
          v(n + 3:2 * n + 2), v(2 * n + 3:2 * n + 2 + n * n), int(n, c_size_t), 0_c_int32_t, p, c, &
          work, wl, fs)
      end select
      chi = fs%chi2
      ok = st == RM_OK .and. group_error(p, e(1:q)) <= tol .and. group_error(c, e(q + 1:q + q * q)) <= tol &
        .and. group_error([chi], e(q + q * q + 1:q + q * q + 1)) <= tol &
        .and. fs%dof == nint(e(q + q * q + 2))
    case ("ratio")
      st = rm_uncertain_ratio_interval(v(1), v(2), v(3), v(4), v(5), v(6), rr)
      ok = st == RM_OK .and. rr%kind == nint(e(1)) .and. ratio_limit_ok(rr%low, e(2), e(2:3), tol) &
        .and. ratio_limit_ok(rr%high, e(3), e(2:3), tol)
    case ("bces", "eval", "ml")
      has_rho = nint(v(2)) == 1
      if (has_rho) then
        o = 2 + 4 * n
      end if
      allocate (p(2), c(4))
      if (tag == "bces") then
        do line = 0, 3
          if (has_rho) then
            st = rm_uncertain_fit_line_bces(v(3:n + 2), v(n + 3:2 * n + 2), v(2 * n + 3:3 * n + 2), &
              v(3 * n + 3:4 * n + 2), c_loc(v(4 * n + 3)), int(n, c_size_t), line, p, c, bs)
          else
            st = rm_uncertain_fit_line_bces(v(3:n + 2), v(n + 3:2 * n + 2), v(2 * n + 3:3 * n + 2), &
              v(3 * n + 3:4 * n + 2), c_null_ptr, int(n, c_size_t), line, p, c, bs)
          end if
          o = 7 * line
          ok = ok .and. st == RM_OK .and. group_error(p, e(o + 1:o + 2)) <= tol &
            .and. group_error(c, e(o + 3:o + 6)) <= tol &
            .and. group_error([bs%intrinsic_variance], e(o + 7:o + 7)) <= tol
        end do
      else if (tag == "eval") then
        p = v(ni - 2:ni - 1)
        if (has_rho) then
          st = rm_uncertain_line_chi2(v(3:n + 2), v(n + 3:2 * n + 2), v(2 * n + 3:3 * n + 2), &
            v(3 * n + 3:4 * n + 2), c_loc(v(4 * n + 3)), int(n, c_size_t), p, v(ni), chi)
          ok = st == RM_OK .and. agrees(chi, e(1), tol)
          st = rm_uncertain_line_ln_likelihood(v(3:n + 2), v(n + 3:2 * n + 2), v(2 * n + 3:3 * n + 2), &
            v(3 * n + 3:4 * n + 2), c_loc(v(4 * n + 3)), int(n, c_size_t), p, v(ni), chi)
        else
          st = rm_uncertain_line_chi2(v(3:n + 2), v(n + 3:2 * n + 2), v(2 * n + 3:3 * n + 2), &
            v(3 * n + 3:4 * n + 2), c_null_ptr, int(n, c_size_t), p, v(ni), chi)
          ok = st == RM_OK .and. agrees(chi, e(1), tol)
          st = rm_uncertain_line_ln_likelihood(v(3:n + 2), v(n + 3:2 * n + 2), v(2 * n + 3:3 * n + 2), &
            v(3 * n + 3:4 * n + 2), c_null_ptr, int(n, c_size_t), p, v(ni), chi)
        end if
        ok = ok .and. st == RM_OK .and. agrees(chi, e(2), tol)
      else
        if (has_rho) then
          st = rm_uncertain_fit_line_scatter_ml(v(3:n + 2), v(n + 3:2 * n + 2), v(2 * n + 3:3 * n + 2), &
            v(3 * n + 3:4 * n + 2), c_loc(v(4 * n + 3)), int(n, c_size_t), p, c, ml)
        else
          st = rm_uncertain_fit_line_scatter_ml(v(3:n + 2), v(n + 3:2 * n + 2), v(2 * n + 3:3 * n + 2), &
            v(3 * n + 3:4 * n + 2), c_null_ptr, int(n, c_size_t), p, c, ml)
        end if
        ok = st == RM_OK .and. group_error(p, e(1:2)) <= tol &
          .and. group_error([ml%intrinsic_variance], e(3:3)) <= tol &
          .and. group_error([ml%ln_likelihood], e(4:4)) <= tol
      end if
    case ("chain")
      ! Layout: n, seed, components, then x, y, sx, sy, rho and upper (n values each).
      allocate (upper(n), chain(150), p(2), c(4))
      upper = int(nint(v(4 + 5 * n:3 + 6 * n)), c_int8_t)
      opt = rm_line_bayes_options(int(nint(v(3)), c_size_t), 0_c_size_t, 50_c_size_t, 1_c_size_t, &
        int(nint(v(2)), c_int64_t))
      st = rm_uncertain_line_bayes_work_len(int(n, c_size_t), opt%components, wl)
      allocate (work(wl))
      st = rm_uncertain_fit_line_bayes(v(4:n + 3), v(n + 4:2 * n + 3), v(2 * n + 4:3 * n + 3), &
        v(3 * n + 4:4 * n + 3), c_loc(v(4 * n + 4)), c_loc(upper), int(n, c_size_t), opt, work, wl, &
        c_loc(chain), 150_c_size_t, p, c, bf)
      ok = st == RM_OK .and. bf%samples == 50
      do j = 1, 150
        ok = ok .and. abs(chain(j) - e(j)) <= tol * max(abs(e(j)), 1.0_c_double)
      end do
    case default
      ok = .false.
    end select
  end function stats_case

  ! Two values that share an input: the call on handles equals the call on numbers with the
  ! correlation that the shared input causes. a = x + y and b = x, so rho = u_x / u_a.
  subroutine test_ratio_shared()
    type(c_ptr) :: x, y, a, b
    type(rm_ratio_result) :: by_handle, by_number
    real(c_double) :: na, ua, nb, ub, rho
    integer(c_int32_t) :: st
    st = rm_uncertain_new(10.0_c_double, 0.5_c_double, x)
    st = rm_uncertain_new(1.0_c_double, 0.3_c_double, y)
    st = rm_uncertain_add(x, y, a)
    b = x
    st = rm_uncertain_nominal(a, na)
    st = rm_uncertain_std_dev(a, ua)
    st = rm_uncertain_nominal(b, nb)
    st = rm_uncertain_std_dev(b, ub)
    rho = ub * ub / (ua * ub)
    st = rm_uncertain_ratio_interval_of(a, b, 2.0_c_double, by_handle)
    call expect(st == RM_OK, "ratio_interval_of status")
    st = rm_uncertain_ratio_interval(na, ua, nb, ub, rho, 2.0_c_double, by_number)
    call expect(by_handle%kind == by_number%kind .and. near(by_handle%low, by_number%low, 1.0e-9_c_double) &
      .and. near(by_handle%high, by_number%high, 1.0e-9_c_double), "ratio_interval_of uses the shared correlation")
    call rm_uncertain_free(a)
    call rm_uncertain_free(y)
    call rm_uncertain_free(x)
  end subroutine test_ratio_shared

  ! Direct checks of functions with no fixture: prediction, parameters, agreement, text, handles.
  subroutine test_stats_direct()
    real(c_double) :: params(2), cov(4), val, sd, x(6), y(6), sx(6), sy(6), p2(2), c2(4)
    real(c_double) :: mean_of
    type(rm_line_scatter_fit) :: f, g
    type(c_ptr) :: h(2), m
    integer(c_int32_t) :: st, agree
    type(rm_combine_result), target :: stats
    type(rm_ratio_result) :: rr
    type(rm_format_options) :: fo
    character(kind=c_char), target :: buf(64), text(7)
    real(c_double) :: pv, pu
    integer(c_int32_t) :: kind
    integer(c_size_t) :: needed, pos
    integer :: i
    params = [1.0_c_double, 2.0_c_double]
    cov = [0.0_c_double, 0.0_c_double, 0.0_c_double, 0.0_c_double]
    st = rm_uncertain_line_predict(params, cov, 3.0_c_double, val, sd)
    call expect(st == RM_OK .and. near(val, 7.0_c_double, 1.0e-15_c_double) .and. abs(sd) < 1.0e-300_c_double, &
      "line_predict")
    cov = [0.04_c_double, 0.0_c_double, 0.0_c_double, 0.09_c_double]
    st = rm_uncertain_fit_parameters(params, cov, 2_c_size_t, h)
    st = rm_uncertain_std_dev(h(2), sd)
    call expect(near(sd, 0.3_c_double, 1.0e-14_c_double), "fit_parameters std_dev")
    call rm_uncertain_free(h(1))
    call rm_uncertain_free(h(2))
    st = rm_uncertain_agrees_within(1.0_c_double, 0.1_c_double, 1.05_c_double, 0.1_c_double, &
      0.0_c_double, 2.0_c_double, agree)
    call expect(st == RM_OK .and. agree == 1, "agrees_within inside")
    st = rm_uncertain_agrees_within(1.0_c_double, 0.1_c_double, 3.0_c_double, 0.1_c_double, &
      0.0_c_double, 2.0_c_double, agree)
    call expect(st == RM_OK .and. agree == 0, "agrees_within outside")
    st = rm_uncertain_ratio_interval(1.0_c_double, 0.1_c_double, 2.0_c_double, 0.1_c_double, &
      0.0_c_double, 2.0_c_double, rr)
    call expect(st == RM_OK .and. rr%kind == RM_RATIO_BOUNDED .and. rr%low < 0.5_c_double &
      .and. rr%high > 0.5_c_double, "ratio_interval bounded")
    st = rm_uncertain_ratio_interval(1.0_c_double, 0.1_c_double, 0.0_c_double, 1.0_c_double, &
      0.0_c_double, 2.0_c_double, rr)
    call expect(st == RM_OK .and. rr%kind /= RM_RATIO_BOUNDED, "ratio_interval b near zero is not bounded")
    call test_ratio_shared()
    st = rm_uncertain_new(1.0_c_double, 0.1_c_double, h(1))
    st = rm_uncertain_new(3.0_c_double, 0.1_c_double, h(2))
    st = rm_uncertain_weighted_mean_of(h, 2_c_size_t, m, c_loc(stats))
    st = rm_uncertain_nominal(m, mean_of)
    call expect(st == RM_OK .and. near(mean_of, 2.0_c_double, 1.0e-12_c_double) .and. stats%dof == 1, &
      "weighted_mean_of")
    call rm_uncertain_free(m)
    call rm_uncertain_free(h(1))
    call rm_uncertain_free(h(2))
    x = [(real(i - 1, c_double), i=1, 6)]
    y = [0.3_c_double, 1.4_c_double, 1.6_c_double, 3.5_c_double, 3.4_c_double, 5.4_c_double]
    sx = 0.0_c_double
    sy = 0.1_c_double
    st = rm_uncertain_fit_line_scatter(x, y, sx, sy, c_null_ptr, 6_c_size_t, params, cov, f)
    call expect(st == RM_OK .and. f%intrinsic_sd > 0.0_c_double .and. f%dof == 4, "fit_line_scatter")
    st = rm_uncertain_line_scatter_at_chi2(x, y, sx, sy, c_null_ptr, 6_c_size_t, 4.0_c_double, p2, c2, g)
    call expect(st == RM_OK .and. near(g%intrinsic_sd, f%intrinsic_sd, 1.0e-12_c_double) &
      .and. near(p2(1), params(1), 1.0e-12_c_double) .and. near(p2(2), params(2), 1.0e-12_c_double), &
      "line_scatter_at_chi2 equals fit_line_scatter at n - 2")
    fo = rm_format_options(2_c_int32_t, 0_c_int32_t, 0_c_int32_t, 0_c_int32_t)
    st = rm_uncertain_format(1.5_c_double, 0.1_c_double, fo, c_loc(buf), 64_c_size_t, needed)
    call expect(st == RM_OK .and. needed > 0 .and. needed < 64, "format")
    st = rm_uncertain_format_f32(1.5_c_float, 0.1_c_float, fo, c_null_ptr, 0_c_size_t, needed)
    call expect(st == RM_OK .and. needed > 0, "format_f32 length")
    text = transfer("1.23(4)", text)
    st = rm_uncertain_parse(c_loc(text), 7_c_size_t, 0_c_int32_t, pv, pu, kind, pos)
    call expect(st == RM_OK .and. near(pv, 1.23_c_double, 1.0e-12_c_double) &
      .and. near(pu, 0.04_c_double, 1.0e-12_c_double), "parse")
  end subroutine test_stats_direct

  ! One invalid input for each group of new functions: the caller gets a status.
  subroutine test_stats_errors()
    real(c_double) :: x(3), y(3), sy(3), p(2), cov(4), u(2), vals(2), w(2), work(64), out, a
    type(rm_fit_stats) :: fs
    type(rm_combine_result) :: res
    type(rm_bces_stats) :: bs
    type(rm_line_scatter_fit) :: sf
    type(rm_line_scatter_ml_fit) :: ml
    type(rm_line_bayes_options) :: opt
    type(rm_line_bayes_fit) :: bf
    integer(c_int32_t) :: st, agree
    integer(c_size_t) :: wl
    type(c_ptr) :: hh(2)
    x = [0.0_c_double, 1.0_c_double, 2.0_c_double]
    y = [0.1_c_double, 1.1_c_double, 1.9_c_double]
    sy = [0.1_c_double, 0.1_c_double, 0.0_c_double]
    st = rm_uncertain_fit_line_weighted(x, y, sy, 3_c_size_t, 0_c_int32_t, p, cov, fs)
    call expect(st == RM_FIT_INVALID_UNCERTAINTY, "fit_line_weighted: zero uncertainty")
    st = rm_uncertain_fit_line_weighted(x, y, sy, 1_c_size_t, 0_c_int32_t, p, cov, fs)
    call expect(st == RM_FIT_TOO_FEW_POINTS, "fit_line_weighted: one point")
    sy = 0.1_c_double
    st = rm_uncertain_fit_line_york(x, y, sy, [-1.0_c_double, 0.1_c_double, 0.1_c_double], c_null_ptr, &
      3_c_size_t, 0_c_int32_t, p, cov, fs)
    call expect(st /= RM_OK, "fit_line_york: negative uncertainty")
    st = rm_uncertain_fit_polynomial(x, y, sy, 3_c_size_t, 2_c_size_t, 0_c_int32_t, p, cov, work(1:1), &
      1_c_size_t, fs)
    call expect(st == RM_FIT_WORK_TOO_SMALL, "fit_polynomial: short work")
    st = rm_uncertain_fit_work_len_normal(2_c_size_t, wl)
    st = rm_uncertain_fit_linear_model([1.0_c_double, 1.0_c_double, 1.0_c_double, 1.0_c_double, &
      1.0_c_double, 1.0_c_double], 2_c_size_t, y, sy, &
      3_c_size_t, 0_c_int32_t, p, cov, work, wl, fs)
    call expect(st /= RM_OK, "fit_linear_model: design too short or singular")
    st = rm_uncertain_fit_gls([1.0_c_double, 1.0_c_double, 1.0_c_double], 1_c_size_t, y, work(1:9), &
      3_c_size_t, 0_c_int32_t, p, cov, work(10:64), 1_c_size_t, fs)
    call expect(st /= RM_OK, "fit_gls: short work")
    ! line_predict has no error case in Rust (the C status is only for null pointers).
    st = rm_uncertain_line_predict([1.0_c_double, 2.0_c_double], [0.0_c_double, 0.0_c_double, 0.0_c_double, &
      0.0_c_double], 1.0_c_double, a, out)
    call expect(st == RM_OK .and. near(a, 3.0_c_double, 1.0e-15_c_double), "line_predict: value")
    st = rm_uncertain_fit_parameters(p, [1.0_c_double, 2.0_c_double, 3.0_c_double, 4.0_c_double], &
      2_c_size_t, hh)
    call expect(st /= RM_OK, "fit_parameters: covariance not symmetric")
    st = rm_uncertain_weighted_mean(vals(1:0), u(1:0), 0_c_size_t, res)
    call expect(st == RM_COMBINE_EMPTY, "weighted_mean: empty")
    u = [1.0_c_double, -1.0_c_double]
    vals = [1.0_c_double, 2.0_c_double]
    st = rm_uncertain_weighted_mean(vals, u, 2_c_size_t, res)
    call expect(st == RM_COMBINE_INVALID_UNCERTAINTY, "weighted_mean: negative uncertainty")
    st = rm_uncertain_weighted_mean_scaled(vals, u, 2_c_size_t, res)
    call expect(st == RM_COMBINE_INVALID_UNCERTAINTY, "weighted_mean_scaled: negative uncertainty")
    st = rm_uncertain_weights_of_mean(u, 2_c_size_t, w)
    call expect(st == RM_COMBINE_INVALID_UNCERTAINTY, "weights_of_mean: negative uncertainty")
    st = rm_uncertain_weighted_mean_correlated(vals, [1.0_c_double, 0.0_c_double, 0.0_c_double], &
      2_c_size_t, work, 8_c_size_t, res)
    call expect(st /= RM_OK, "weighted_mean_correlated: bad covariance size or work")
    st = rm_uncertain_agrees_within(1.0_c_double, -0.1_c_double, 1.0_c_double, 0.1_c_double, &
      0.0_c_double, 2.0_c_double, agree)
    call expect(st /= RM_OK, "agrees_within: negative uncertainty")
    st = rm_uncertain_weighted_mean_of([c_null_ptr, c_null_ptr], 2_c_size_t, hh(1), c_null_ptr)
    call expect(st == RM_NULL_POINTER, "weighted_mean_of: null handles")
    st = rm_uncertain_fit_line_bces(x, y, y, sy, c_null_ptr, 3_c_size_t, 9_c_int32_t, p, cov, bs)
    call expect(st == RM_DIMENSION_MISMATCH, "fit_line_bces: unknown line")
    st = rm_uncertain_line_chi2(x, y, y, sy, c_null_ptr, 3_c_size_t, p, -1.0_c_double, out)
    call expect(st /= RM_OK, "line_chi2: negative scatter")
    st = rm_uncertain_line_ln_likelihood(x, y, y, sy, c_null_ptr, 3_c_size_t, p, -1.0_c_double, out)
    call expect(st /= RM_OK, "line_ln_likelihood: negative scatter")
    st = rm_uncertain_fit_line_scatter(x(1:2), y(1:2), y(1:2), sy(1:2), c_null_ptr, 2_c_size_t, p, cov, sf)
    call expect(st /= RM_OK, "fit_line_scatter: two points")
    st = rm_uncertain_line_scatter_at_chi2(x, y, y, sy, c_null_ptr, 3_c_size_t, 0.0_c_double, p, cov, sf)
    call expect(st /= RM_OK, "line_scatter_at_chi2: target zero")
    st = rm_uncertain_fit_line_scatter_ml(x, y, y, [0.0_c_double, 0.0_c_double, 0.0_c_double], c_null_ptr, &
      3_c_size_t, p, cov, ml)
    call expect(st /= RM_OK, "fit_line_scatter_ml: zero uncertainty")
    opt = rm_line_bayes_options(3_c_size_t, 0_c_size_t, 10_c_size_t, 1_c_size_t, 1_c_int64_t)
    st = rm_uncertain_fit_line_bayes(x, y, y, sy, c_null_ptr, c_null_ptr, 3_c_size_t, opt, work(1:1), &
      1_c_size_t, c_null_ptr, 0_c_size_t, p, cov, bf)
    call expect(st /= RM_OK, "fit_line_bayes: short work")
  end subroutine test_stats_errors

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

  ! Coverage: each function of the C header is bound in src/ricemath_uncertain.f90 under its C name.
  ! The module has no exceptions. The test runs from the folder fortran/ (fpm test).
  subroutine test_coverage()
    character(len=:), allocatable :: header, source, copy, gone
    header = slurp("../capi/include/ricemath_uncertain.h")
    source = slurp("src/ricemath_uncertain.f90")
    call expect(len(header) > 1000 .and. len(source) > 1000, "coverage: header and module are read")
    call expect(count_functions(header) > 50, "coverage: function names found in the C header")
    gone = unbound(header, source)
    call expect(len_trim(gone) == 0, "coverage: every function of the C header is bound: " // trim(gone))
    ! Given a copy of the module without two functions, the test names both.
    copy = hide(hide(source, "weights_of_mean"), "agrees_within")
    gone = unbound(header, copy)
    call expect(trim(gone) == "agrees_within weights_of_mean" .or. trim(gone) == "weights_of_mean agrees_within", &
      "coverage: a module without a function names it: " // trim(gone))
  end subroutine test_coverage

  function slurp(path) result(text)
    character(len=*), intent(in) :: path
    character(len=:), allocatable :: text
    integer :: unit, ios, size
    open (newunit=unit, file=path, status="old", action="read", access="stream", form="unformatted", iostat=ios)
    if (ios /= 0) then
      text = ""
      return
    end if
    inquire (unit=unit, size=size)
    allocate (character(len=size) :: text)
    read (unit, iostat=ios) text
    close (unit)
  end function slurp

  ! The C name is bound when the module holds bind(C, name="rm_uncertain_<name>").
  function hide(source, name) result(copy)
    character(len=*), intent(in) :: source, name
    character(len=:), allocatable :: copy
    integer :: at
    copy = source
    do
      at = index(copy, 'name="rm_uncertain_' // name // '"')
      if (at == 0) exit
      copy(at + 6:at + 6) = "X"
    end do
  end function hide

  integer function count_functions(header) result(total)
    character(len=*), intent(in) :: header
    character(len=256) :: name
    integer :: pos, from
    total = 0
    from = 1
    do
      call next_name(header, from, pos, name)
      if (pos == 0) exit
      total = total + 1
    end do
  end function count_functions

  function unbound(header, source) result(list)
    character(len=*), intent(in) :: header, source
    character(len=:), allocatable :: list
    character(len=256) :: name
    integer :: pos, from
    list = ""
    from = 1
    do
      call next_name(header, from, pos, name)
      if (pos == 0) exit
      if (index(source, 'name="rm_uncertain_' // trim(name) // '"') == 0) list = trim(list) // " " // trim(name)
    end do
    list = adjustl(list)
  end function unbound

  ! Finds the next "rm_uncertain_<name>(" of the header from position from. pos is 0 at the end.
  subroutine next_name(header, from, pos, name)
    character(len=*), intent(in) :: header
    integer, intent(inout) :: from
    integer, intent(out) :: pos
    character(len=*), intent(out) :: name
    integer :: at, last
    character(len=*), parameter :: prefix = "rm_uncertain_"
    character(len=*), parameter :: chars = "abcdefghijklmnopqrstuvwxyz0123456789_"
    pos = 0
    name = ""
    do while (from <= len(header))
      at = index(header(from:), prefix)
      if (at == 0) then
        from = len(header) + 1
        return
      end if
      at = from + at - 1
      last = at + len(prefix)
      do while (last <= len(header))
        if (index(chars, header(last:last)) == 0) exit
        last = last + 1
      end do
      from = last
      if (last <= len(header) .and. last > at + len(prefix)) then
        if (header(last:last) == "(") then
          pos = at
          name = header(at + len(prefix):last - 1)
          return
        end if
      end if
    end do
  end subroutine next_name

end program check
