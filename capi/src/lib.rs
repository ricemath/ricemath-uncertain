#[cfg(test)]
mod tests {
    use super::*;
    use std::ptr::{null, null_mut};

    type Binary = unsafe extern "C" fn(*const RmUncertain, *const RmUncertain, *mut *mut RmUncertain) -> i32;
    type Unary = unsafe extern "C" fn(*const RmUncertain, *mut *mut RmUncertain) -> i32;
    type Query = unsafe extern "C" fn(*const RmUncertain, *mut f64) -> i32;
    type PairQuery = unsafe extern "C" fn(*const RmUncertain, *const RmUncertain, *mut f64) -> i32;
    const BINARY: [Binary; 4] = [rm_uncertain_add, rm_uncertain_sub, rm_uncertain_mul, rm_uncertain_div];
    const UNARY: [Unary; 2] = [rm_uncertain_clone, rm_uncertain_neg];
    const QUERY: [Query; 3] = [rm_uncertain_nominal, rm_uncertain_std_dev, rm_uncertain_variance];
    const PAIR_QUERY: [PairQuery; 2] = [rm_uncertain_covariance, rm_uncertain_correlation];

    struct Handle(*mut RmUncertain);
    impl Handle {
        fn new(nominal: f64, deviation: f64) -> Self {
            let mut out = null_mut();
            // SAFETY: out is writable and owns the returned handle.
            assert_eq!(unsafe { rm_uncertain_new(nominal, deviation, &mut out) }, 0);
            Self(out)
        }
        fn exact(value: f64) -> Self {
            let mut out = null_mut();
            // SAFETY: out is writable and owns the returned handle.
            assert_eq!(unsafe { rm_uncertain_exact(value, &mut out) }, 0);
            Self(out)
        }
        fn unary(&self, op: Unary) -> Self {
            let mut out = null_mut();
            // SAFETY: self is live and out is writable.
            assert_eq!(unsafe { op(self.0, &mut out) }, 0);
            Self(out)
        }
        fn binary(&self, other: &Self, op: Binary) -> Self {
            let mut out = null_mut();
            // SAFETY: both inputs are live and out is writable.
            assert_eq!(unsafe { op(self.0, other.0, &mut out) }, 0);
            Self(out)
        }
        fn query(&self, op: Query) -> f64 {
            let mut out = f64::NAN;
            // SAFETY: self is live and out is writable.
            assert_eq!(unsafe { op(self.0, &mut out) }, 0);
            out
        }
        fn pair_query(&self, other: &Self, op: PairQuery) -> f64 {
            let mut out = f64::NAN;
            // SAFETY: both inputs are live and out is writable.
            assert_eq!(unsafe { op(self.0, other.0, &mut out) }, 0);
            out
        }
    }
    impl Drop for Handle {
        fn drop(&mut self) {
            // SAFETY: this wrapper uniquely owns the handle and drops it once.
            unsafe { rm_uncertain_free(self.0) };
        }
    }

    #[test]
    fn arithmetic_matches_core_bits() {
        let (x, y) = (Handle::new(3.0, 0.4), Handle::new(2.0, 0.3));
        let (a, b) = (Uncertain::new(3.0, 0.4).unwrap(), Uncertain::new(2.0, 0.3).unwrap());
        let expected = [&a + &b, &a - &b, &a * &b, &a / &b];
        for (op, expected) in BINARY.into_iter().zip(expected) {
            let actual = x.binary(&y, op);
            assert_eq!(actual.query(rm_uncertain_nominal).to_bits(), expected.nominal().to_bits());
            assert_eq!(actual.query(rm_uncertain_std_dev).to_bits(), expected.std_dev().to_bits());
        }
        let neg = x.unary(rm_uncertain_neg);
        assert_eq!(neg.query(rm_uncertain_nominal).to_bits(), (-&a).nominal().to_bits());
        assert_eq!(neg.query(rm_uncertain_std_dev).to_bits(), (-&a).std_dev().to_bits());
    }

    #[test]
    fn arithmetic_matches_analytic_exact_scale() {
        let (x, two) = (Handle::new(4.0, 1.0), Handle::exact(2.0));
        for (op, nominal, deviation) in [(rm_uncertain_add as Binary, 6.0, 1.0), (rm_uncertain_sub, 2.0, 1.0), (rm_uncertain_mul, 8.0, 2.0), (rm_uncertain_div, 2.0, 0.5)] {
            let result = x.binary(&two, op);
            assert_eq!(result.query(rm_uncertain_nominal), nominal);
            assert_eq!(result.query(rm_uncertain_std_dev), deviation);
            assert_eq!(result.query(rm_uncertain_variance), deviation * deviation);
        }
        let neg = x.unary(rm_uncertain_neg);
        assert_eq!(neg.query(rm_uncertain_nominal), -4.0);
        assert_eq!(neg.query(rm_uncertain_std_dev), 1.0);
    }

    #[test]
    fn correlations_survive_clone_and_queries() {
        let (x, y, exact) = (Handle::new(3.0, 0.4), Handle::new(2.0, 0.3), Handle::exact(1.0));
        assert_eq!(x.binary(&x, rm_uncertain_sub).query(rm_uncertain_std_dev), 0.0);
        assert_eq!(x.unary(rm_uncertain_clone).binary(&x, rm_uncertain_sub).query(rm_uncertain_std_dev), 0.0);
        assert_eq!(x.pair_query(&x, rm_uncertain_covariance), x.query(rm_uncertain_variance));
        assert_eq!(x.pair_query(&y, rm_uncertain_correlation), 0.0);
        assert_eq!(x.pair_query(&x, rm_uncertain_correlation), 1.0);
        assert!(x.pair_query(&exact, rm_uncertain_correlation).is_nan());
        assert_eq!(exact.query(rm_uncertain_nominal), 1.0);
        assert_eq!(exact.query(rm_uncertain_std_dev), 0.0);
    }

    #[test]
    fn errors_and_null_pointers_do_not_write() {
        let x = Handle::new(3.0, 0.4);
        let mut out = x.0;
        let mut scalar = 123.0;
        // SAFETY: non-null arguments refer to live handles and writable locals;
        // null arguments deliberately exercise the documented rejection paths.
        unsafe {
            for deviation in [-1.0, f64::NAN] {
                assert_eq!(rm_uncertain_new(1.0, deviation, &mut out), 1);
                assert_eq!(out, x.0);
            }
            assert_eq!(rm_uncertain_new(1.0, 1.0, null_mut()), 5);
            assert_eq!(rm_uncertain_exact(1.0, null_mut()), 5);
            for op in UNARY {
                assert_eq!(op(null(), &mut out), 5);
                assert_eq!(out, x.0);
                assert_eq!(op(x.0, null_mut()), 5);
            }
            for op in BINARY {
                assert_eq!(op(null(), x.0, &mut out), 5);
                assert_eq!(out, x.0);
                assert_eq!(op(x.0, null(), &mut out), 5);
                assert_eq!(out, x.0);
                assert_eq!(op(x.0, x.0, null_mut()), 5);
            }
            for op in QUERY {
                assert_eq!(op(null(), &mut scalar), 5);
                assert_eq!(scalar, 123.0);
                assert_eq!(op(x.0, null_mut()), 5);
            }
            for op in PAIR_QUERY {
                assert_eq!(op(null(), x.0, &mut scalar), 5);
                assert_eq!(scalar, 123.0);
                assert_eq!(op(x.0, null(), &mut scalar), 5);
                assert_eq!(scalar, 123.0);
                assert_eq!(op(x.0, x.0, null_mut()), 5);
            }
            rm_uncertain_free(null_mut());
        }
    }

    #[test]
    fn output_may_replace_input_pointer_variable() {
        let x = Handle::new(3.0, 0.4);
        let y = Handle::new(2.0, 0.3);
        let mut out = x.0;
        // SAFETY: inputs stay live; out is a separate writable pointer variable.
        assert_eq!(unsafe { rm_uncertain_add(out, y.0, &mut out) }, 0);
        let result = Handle(out);
        assert_eq!(result.query(rm_uncertain_nominal), 5.0);
        let mut cloned = x.0;
        // SAFETY: x stays live and cloned is a writable pointer variable.
        assert_eq!(unsafe { rm_uncertain_clone(cloned, &mut cloned) }, 0);
        let cloned = Handle(cloned);
        assert_eq!(cloned.binary(&x, rm_uncertain_sub).query(rm_uncertain_std_dev), 0.0);
    }

    #[test]
    fn status_names_and_version() {
        for (status, expected) in [(0, "ok"), (1, "invalid_std_dev"), (2, "dimension_mismatch"), (3, "non_finite_covariance"), (4, "not_symmetric"), (5, "null_pointer"), (6, "panic"), (7, "unknown_error"), (8, "not_positive_semidefinite"), (9, "var_id_exhausted"), (99, "unknown"), (-1, "unknown")] {
            // SAFETY: the function returns a static NUL-terminated string.
            assert_eq!(unsafe { CStr::from_ptr(rm_uncertain_status_name(status)) }.to_str().unwrap(), expected);
        }
        // SAFETY: version returns a static NUL-terminated string.
        assert_eq!(unsafe { CStr::from_ptr(rm_uncertain_version()) }.to_str().unwrap(), ricemath_uncertain::VERSION);
        assert_eq!(CORE_VERSION.to_str().unwrap(), ricemath_uncertain::VERSION);
    }
}
