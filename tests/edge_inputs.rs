//! Special-float and slice boundaries for the public propagation APIs.
#![cfg(feature = "alloc")]

use core::{fmt::Debug, panic::UnwindSafe};
use ricemath_uncertain::{
    Uncertain, UncertainError, UncertainN, correlated_values, correlation, covariance,
    covariance_matrix, erf, erfc, gamma,
};

const E: [f64; 8] = [
    f64::NAN,
    f64::INFINITY,
    f64::NEG_INFINITY,
    -0.0,
    0.0,
    f64::from_bits(1),
    f64::MAX,
    -f64::MAX,
];

fn checked<T>(name: &str, inputs: impl Debug, f: impl FnOnce() -> T + UnwindSafe) -> T {
    std::panic::catch_unwind(f).unwrap_or_else(|_| panic!("{name} panicked for {inputs:?}"))
}

// Given special floats, when a propagation function runs, then its nominal is
// bit-identical to the exact-input call and its deviation is nonnegative or NaN.
macro_rules! pair {
    ($name:expr, $context:expr, $actual:expr, $exact:expr) => {
        checked($name, $context, || {
            let (actual, exact) = ($actual, $exact);
            assert_eq!(actual.nominal().to_bits(), exact.nominal().to_bits());
            let s = actual.std_dev();
            assert!(s.is_nan() || s >= 0.0);
            let v = actual.variance();
            assert!(v.is_nan() || v >= 0.0);
            let _ = actual.derivatives();
        });
    };
}

macro_rules! unary {
    ($x:ident, $exact:ident, $context:expr; $($method:ident),+ $(,)?) => {$(
        pair!(stringify!($method), $context, $x.$method(), $exact.$method());
    )+};
}

macro_rules! elementary {
    ($x:ident, $exact:ident, $context:expr) => {
        unary!($x, $exact, $context; exp, exp2, exp_m1, ln, ln_1p, log10, log2,
            sqrt, cbrt, sin, cos, tan, asin, acos, atan, sinh, cosh, tanh,
            asinh, acosh, atanh, abs);
        for p in [i32::MIN, -1, 0, 1, 2, i32::MAX] {
            pair!("powi", ($context, p), $x.powi(p), $exact.powi(p));
        }
    };
}

#[test]
fn constructor_special_floats() {
    for n in E {
        for s in E {
            checked("Uncertain::new", (n, s), || {
                let result = Uncertain::new(n, s);
                if s.is_nan() || s < 0.0 {
                    assert!(matches!(result, Err(UncertainError::InvalidStdDev)));
                } else {
                    let x = result.unwrap();
                    assert_eq!(x.nominal().to_bits(), n.to_bits());
                    assert_eq!(x.std_dev(), s.abs());
                    assert_eq!(x.derivatives().map(|(_, d)| d).collect::<Vec<_>>(), [1.0]);
                }
                let exact = Uncertain::exact(n);
                assert_eq!(exact.nominal().to_bits(), n.to_bits());
                assert_eq!(exact.std_dev(), 0.0);
                assert_eq!(exact.variance(), 0.0);
                assert_eq!(exact.derivatives().len(), 0);
            });
        }
    }
}

#[test]
fn allocated_functions_special_floats() {
    for n in E {
        for s in [0.0, 1.0, f64::INFINITY] {
            let x = checked("new", (n, s), || Uncertain::new(n, s).unwrap());
            let exact = checked("exact", n, || Uncertain::exact(n));
            elementary!(x, exact, (n, s));
            pair!("neg", (n, s), -&x, -&exact);
            pair!("erf", (n, s), erf(&x), erf(&exact));
            pair!("erfc", (n, s), erfc(&x), erfc(&exact));
            pair!("gamma", (n, s), gamma(&x), gamma(&exact));
            for m in E {
                pair!("log", (n, s, m), x.log(m), exact.log(m));
                pair!("powf", (n, s, m), x.powf(m), exact.powf(m));
                for t in [0.0, 1.0, f64::INFINITY] {
                    let y = checked("new", (m, t), || Uncertain::new(m, t).unwrap());
                    let e = checked("exact", m, || Uncertain::exact(m));
                    let context = (n, s, m, t);
                    pair!("pow", context, x.pow(&y), exact.pow(&e));
                    pair!("atan2", context, x.atan2(&y), exact.atan2(&e));
                    pair!("hypot", context, x.hypot(&y), exact.hypot(&e));
                    pair!("add", context, &x + &y, &exact + &e);
                    pair!("sub", context, &x - &y, &exact - &e);
                    pair!("mul", context, &x * &y, &exact * &e);
                    pair!("div", context, &x / &y, &exact / &e);
                    checked("covariance/correlation", context, || {
                        assert_eq!(covariance(&x, &y), 0.0); // Independent identities.
                        let r = correlation(&x, &y);
                        if s == 0.0 || t == 0.0 {
                            assert!(r.is_nan());
                        } else {
                            assert_eq!(r, 0.0);
                        }
                        let matrix = covariance_matrix(&[x.clone(), y.clone()]);
                        assert_eq!(matrix, vec![vec![s * s, 0.0], vec![0.0, t * t]]);
                        assert_eq!(covariance(&x, &x), s * s);
                        let r = correlation(&x, &x);
                        if s.to_bits() == 1.0_f64.to_bits() {
                            assert_eq!(r, 1.0);
                        } else {
                            assert!(r.is_nan());
                        }
                        assert!(correlation(&exact, &exact).is_nan());
                    });
                }
            }
        }
    }
}

#[test]
fn covariance_slice_boundaries() {
    checked("covariance_matrix", "empty", || {
        assert_eq!(covariance_matrix(&[]).len(), 0);
    });
    checked("correlated_values", "empty", || {
        assert_eq!(correlated_values(&[], &[]).unwrap().len(), 0);
    });
    for (cov, error) in [
        (vec![vec![1.0]], UncertainError::DimensionMismatch),
        (
            vec![vec![1.0, 0.0], vec![1.0]],
            UncertainError::DimensionMismatch,
        ),
        (
            vec![vec![1.0, 0.5], vec![0.4, 1.0]],
            UncertainError::NotSymmetric,
        ),
        (
            vec![vec![1.0, 2.0], vec![2.0, 1.0]],
            UncertainError::NotPositiveSemidefinite,
        ),
    ] {
        checked("correlated_values", &cov, || {
            assert_eq!(correlated_values(&[1.0, 2.0], &cov).unwrap_err(), error);
        });
    }
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        for i in 0..2 {
            for j in 0..2 {
                let mut cov = vec![vec![1.0, 0.0], vec![0.0, 1.0]];
                cov[i][j] = bad;
                checked("correlated_values", &cov, || {
                    assert_eq!(
                        correlated_values(&[1.0, 2.0], &cov).unwrap_err(),
                        UncertainError::NonFiniteCovariance
                    );
                });
            }
        }
    }
    for n in E {
        checked("correlated_values", n, || {
            let values = correlated_values(&[n, n], &[vec![0.0; 2], vec![0.0; 2]]).unwrap();
            for x in values {
                assert_eq!(x.nominal().to_bits(), n.to_bits());
                assert_eq!(x.std_dev(), 0.0);
            }
        });
    }
}

macro_rules! fixed_tests {
    ($name:ident, $float:ident) => {
        #[test]
        fn $name() {
            type U = UncertainN<$float, 2>;
            let edges = [$float::NAN, $float::INFINITY, $float::NEG_INFINITY, -0.0, 0.0,
                $float::from_bits(1), $float::MAX, -$float::MAX];
            for n in edges {
                for index in [0, 1, 2, usize::MAX] {
                    for s in edges {
                        checked("UncertainN::input", (n, index, s), || {
                            let result = U::input(index, n, s);
                            assert_eq!(result.is_none(), index >= 2 || s.is_nan() || s < 0.0);
                            if let Some(x) = result { assert_eq!(x.nominal().to_bits(), n.to_bits()); assert_eq!(x.std_dev(), s.abs()); }
                        });
                    }
                }
                for s in [0.0, 1.0, $float::INFINITY] {
                    let x = checked("input", (n, s), || U::input(0, n, s).unwrap());
                    let exact = checked("exact", n, || U::exact(n));
                    elementary!(x, exact, (n, s));
                    pair!("neg", (n, s), -x, -exact);
                    unary!(x, exact, (n, s); erf, erfc, gamma);
                    for m in edges {
                        pair!("log", (n, s, m), x.log(m), exact.log(m));
                        pair!("powf", (n, s, m), x.powf(m), exact.powf(m));
                        for t in [0.0, 1.0, $float::INFINITY] {
                            let y = checked("input", (m, t), || U::input(1, m, t).unwrap());
                            let e = checked("exact", m, || U::exact(m));
                            let context = (n, s, m, t);
                            pair!("pow", context, x.pow(y), exact.pow(e));
                            pair!("atan2", context, x.atan2(y), exact.atan2(e));
                            pair!("hypot", context, x.hypot(y), exact.hypot(e));
                            pair!("add", context, x + y, exact + e);
                            pair!("sub", context, x - y, exact - e);
                            pair!("mul", context, x * y, exact * e);
                            pair!("div", context, x / y, exact / e);
                            checked("fixed covariance/correlation", context, || {
                                assert_eq!(x.covariance(&y), 0.0);
                                let r = x.correlation(&y);
                                if s == 0.0 || t == 0.0 { assert!(r.is_nan()); }
                                else { assert_eq!(r, 0.0); }
                                assert_eq!(x.covariance(&x), s * s);
                                let r = x.correlation(&x);
                                if s.to_bits() == $float::to_bits(1.0) { assert_eq!(r, 1.0); }
                                else { assert!(r.is_nan()); }
                                assert!(exact.correlation(&exact).is_nan());
                                assert_eq!(exact.derivatives(), &[0.0; 2]);
                            });
                        }
                    }
                }
                checked("UncertainN::correlated", n, || {
                    let values = U::correlated([n; 2], [[0.0; 2]; 2]).unwrap();
                    for x in values { assert_eq!(x.nominal().to_bits(), n.to_bits()); assert_eq!(x.std_dev(), 0.0); }
                });
            }
            for cov in [[[1.0, 0.5], [0.4, 1.0]], [[1.0, 2.0], [2.0, 1.0]]] {
                checked("UncertainN::correlated", cov, || assert!(U::correlated([0.0; 2], cov).is_none()));
            }
            for bad in [$float::NAN, $float::INFINITY, $float::NEG_INFINITY] {
                for i in 0..2 { for j in 0..2 {
                    let mut cov = [[1.0, 0.0], [0.0, 1.0]]; cov[i][j] = bad;
                    checked("UncertainN::correlated", cov, || assert!(U::correlated([0.0; 2], cov).is_none()));
                }}
            }
        }
    };
}
fixed_tests!(fixed_f64_special_floats, f64);
fixed_tests!(fixed_f32_special_floats, f32);

#[test]
fn documented_endpoints() {
    // docs/oracle-math.md, Raw endpoint outcomes; docs/core-spec.md: undefined derivatives.
    for s in [0.0, 1.0, f64::INFINITY] {
        let zero = Uncertain::new(0.0, s).unwrap();
        let one = Uncertain::new(1.0, s).unwrap();
        let minus_one = Uncertain::new(-1.0, s).unwrap();
        let sqrt: fn(&Uncertain) -> Uncertain = Uncertain::sqrt;
        for (name, x, f, nominal) in [
            ("sqrt", &zero, sqrt, 0.0),
            ("cbrt", &zero, Uncertain::cbrt, 0.0),
            ("ln", &zero, Uncertain::ln, f64::NEG_INFINITY),
            ("ln_1p", &minus_one, Uncertain::ln_1p, f64::NEG_INFINITY),
            ("asin", &one, Uncertain::asin, core::f64::consts::FRAC_PI_2),
            (
                "asin",
                &minus_one,
                Uncertain::asin,
                -core::f64::consts::FRAC_PI_2,
            ),
            ("acos", &one, Uncertain::acos, 0.0),
            ("acos", &minus_one, Uncertain::acos, core::f64::consts::PI),
            ("acosh", &one, Uncertain::acosh, 0.0),
            ("atanh", &one, Uncertain::atanh, f64::INFINITY),
            ("atanh", &minus_one, Uncertain::atanh, f64::NEG_INFINITY),
        ] {
            checked(name, (x, s), || {
                let y = f(x);
                assert_eq!(y.nominal(), nominal);
                assert!(y.std_dev().is_nan());
            });
        }
        checked("atan2/hypot origin", s, || {
            for y in [zero.atan2(&zero), zero.hypot(&zero)] {
                assert_eq!(y.nominal(), 0.0);
                assert!(y.std_dev().is_nan());
            }
        });
        // core-spec.md requires NaN for undefined derivatives, including the abs cusp.
        checked("abs zero", s, || {
            let y = zero.abs();
            assert_eq!(y.nominal(), 0.0);
            assert!(y.std_dev().is_nan());
        });
    }
}

#[cfg(feature = "mc")]
mod mc {
    use super::*;
    use ricemath_uncertain::monte_carlo;

    #[test]
    fn monte_carlo_boundaries() {
        for samples in [0, 1, 4] {
            for s in [0.0, 1.0, f64::INFINITY] {
                let x = Uncertain::new(0.0, s).unwrap();
                checked("monte_carlo", (samples, s), || {
                    let r = monte_carlo(
                        &[x],
                        |_| {
                            assert!(
                                samples != 0 && s.is_finite(),
                                "invalid input must skip callback"
                            );
                            f64::NAN
                        },
                        samples,
                        7,
                    );
                    assert_eq!(r.samples, samples);
                    assert!(
                        [r.mean, r.std_dev, r.low, r.high]
                            .iter()
                            .all(|x| x.is_nan())
                    );
                    assert!(!r.agrees_with(&Uncertain::exact(0.0), 0.1));
                });
            }
            checked("monte_carlo empty inputs", samples, || {
                let r = monte_carlo(
                    &[],
                    |xs| {
                        assert_eq!(xs.len(), 0);
                        3.0
                    },
                    samples,
                    7,
                );
                assert_eq!(r.samples, samples);
                if samples == 0 {
                    assert!(
                        [r.mean, r.std_dev, r.low, r.high]
                            .iter()
                            .all(|x| x.is_nan())
                    );
                } else {
                    assert_eq!((r.mean, r.low, r.high), (3.0, 3.0, 3.0));
                    if samples == 1 {
                        assert!(r.std_dev.is_nan());
                    } else {
                        assert_eq!(r.std_dev, 0.0);
                        for n in E {
                            for s in [0.0, 1.0, f64::INFINITY] {
                                for tolerance in E {
                                    checked("McResult::agrees_with", (n, s, tolerance), || {
                                        let linear = Uncertain::new(n, s).unwrap();
                                        assert_eq!(
                                            r.agrees_with(&linear, tolerance),
                                            s == 0.0
                                                && tolerance.is_finite()
                                                && n.to_bits() == 3.0_f64.to_bits()
                                        );
                                    });
                                }
                            }
                        }
                    }
                }
            });
        }
    }
}

// not here: free: the C handle is released by the C library only
// not here: status_name: gives a text for a C status code
// not here: version: the constant `VERSION` is a text
// not here: derivative: the Rust call is `derivatives`, checked above
// not here: parse: `parse_uncertain` is checked by tests/format.rs with the generated cases
// not here: format: `format_uncertain` is checked by tests/format.rs with the generated cases
// not here: combine_work_len, fit_work_len_gls, fit_work_len_normal, line_bayes_work_len: whole-number sizes

// Given special floats and short slices, when a function of the modules combine, ratio, fit and
// line_scatter runs, then it returns a value or an error and does not panic.
#[test]
fn combine_and_ratio_special_floats() {
    use ricemath_uncertain::combine::{
        agrees_within, weighted_mean, weighted_mean_correlated, weighted_mean_of,
        weighted_mean_scaled, weights_of_mean,
    };
    use ricemath_uncertain::ratio::{ratio_interval, ratio_interval_of};
    for &e in &E {
        let v = [1.5, e, 2.5];
        let s = [0.5, 0.25, e];
        let _ = checked("weighted_mean", e, || weighted_mean(&v, &s));
        let _ = checked("weighted_mean_scaled", e, || weighted_mean_scaled(&v, &s));
        let _ = checked("weighted_mean_correlated", e, || {
            let mut w = [0.0; 24];
            weighted_mean_correlated(&v, &[e; 9], &mut w)
        });
        let _ = checked("weights_of_mean", e, || weights_of_mean(&s, &mut [0.0; 3]));
        let _ = checked("agrees_within", e, || agrees_within(e, 1.0, 2.0, e, e, e));
        let _ = checked("weighted_mean_of", e, || {
            weighted_mean_of(&[Uncertain::exact(e), Uncertain::new(1.0, 0.5).unwrap()])
        });
        let _ = checked("ratio_interval", e, || ratio_interval(e, 1.0, 2.0, e, e, e));
        let _ = checked("ratio_interval_of", e, || {
            ratio_interval_of(&Uncertain::exact(e), &Uncertain::exact(1.0), e)
        });
    }
}

// Given special floats and short slices, when a fit function runs, then it returns a value or an
// error and does not panic.
#[test]
fn fit_functions_special_floats() {
    use ricemath_uncertain::fit::{
        fit_gls, fit_line_weighted, fit_line_york, fit_linear_model, fit_parameters,
        fit_polynomial, line_predict,
    };
    for &e in &E {
        let (x, y) = ([0.5, 1.5, e, 3.5], [1.0, 2.0, 3.0, e]);
        let (sx, sy) = ([0.1, e, 0.1, 0.1], [0.2, 0.2, e, 0.2]);
        let _ = checked("fit_line_weighted", e, || {
            fit_line_weighted(&x, &y, &sy, true, &mut [0.0; 2], &mut [0.0; 4])
        });
        let _ = checked("fit_line_york", e, || {
            fit_line_york(
                &x,
                &y,
                &sx,
                &sy,
                Some(&[e; 4]),
                false,
                &mut [0.0; 2],
                &mut [0.0; 4],
            )
        });
        let _ = checked("fit_polynomial", e, || {
            let (mut p, mut c, mut w) = ([0.0; 3], [0.0; 9], [0.0; 64]);
            fit_polynomial(&x, &y, &sy, 2, true, &mut p, &mut c, &mut w)
        });
        let _ = checked("fit_linear_model", e, || {
            let (mut p, mut c, mut w) = ([0.0; 2], [0.0; 4], [0.0; 64]);
            fit_linear_model(
                &[1.0, 0.5, 1.0, 1.5, 1.0, e, 1.0, 3.5],
                2,
                &y,
                &sy,
                false,
                &mut p,
                &mut c,
                &mut w,
            )
        });
        let _ = checked("fit_gls", e, || {
            let (mut p, mut c, mut w) = ([0.0; 2], [0.0; 4], [0.0; 128]);
            fit_gls(
                &[1.0, 0.5, 1.0, 1.5, 1.0, e, 1.0, 3.5],
                2,
                &y,
                &[e; 16],
                false,
                &mut p,
                &mut c,
                &mut w,
            )
        });
        let _ = checked("line_predict", e, || line_predict(&[e, 1.0], &[e; 4], e));
        let _ = checked("fit_parameters", e, || fit_parameters(&[e, 1.0], &[e; 4]));
    }
}

// Given special floats and short slices, when a line fit with scatter runs, then it returns a
// value or an error and does not panic.
#[test]
fn line_scatter_functions_special_floats() {
    use ricemath_uncertain::line_scatter::{
        BcesLine, fit_line_bces, fit_line_scatter, fit_line_scatter_ml, line_chi2,
        line_ln_likelihood, line_scatter_at_chi2,
    };
    for &e in &E {
        let (x, y) = ([0.5, 1.5, e, 3.5], [1.0, 2.0, 3.0, e]);
        let (sx, sy) = ([0.1, e, 0.1, 0.1], [0.2, 0.2, e, 0.2]);
        let _ = checked("fit_line_bces", e, || {
            fit_line_bces(
                &x,
                &y,
                &sx,
                &sy,
                None,
                BcesLine::Bisector,
                &mut [0.0; 2],
                &mut [0.0; 4],
            )
        });
        let _ = checked("line_chi2", e, || {
            line_chi2(&x, &y, &sx, &sy, None, &[e, 1.0], e)
        });
        let _ = checked("line_ln_likelihood", e, || {
            line_ln_likelihood(&x, &y, &sx, &sy, None, &[1.0, e], e)
        });
        let _ = checked("fit_line_scatter", e, || {
            fit_line_scatter(&x, &y, &sx, &sy, None, &mut [0.0; 2], &mut [0.0; 4])
        });
        let _ = checked("line_scatter_at_chi2", e, || {
            line_scatter_at_chi2(&x, &y, &sx, &sy, None, e, &mut [0.0; 2], &mut [0.0; 4])
        });
        let _ = checked("fit_line_scatter_ml", e, || {
            fit_line_scatter_ml(&x, &y, &sx, &sy, None, &mut [0.0; 2], &mut [0.0; 4])
        });
        let _ = checked("fit_line_bayes", e, || {
            use ricemath_uncertain::line_bayes::{LineBayesData, LineBayesOptions, fit_line_bayes};
            let data = LineBayesData {
                x: &x,
                y: &y,
                sx: &sx,
                sy: &sy,
                rho: None,
                upper_limit: None,
            };
            let options = LineBayesOptions {
                components: 1,
                burn_in: 2,
                samples: 4,
                thin: 1,
                seed: 7,
            };
            let mut w = [0.0; 256];
            fit_line_bayes(&data, &options, &mut w, None, &mut [0.0; 2], &mut [0.0; 4])
        });
    }
}
// not here: batch_kernel: gives a text that names the kernel, no numbers
// not here: contains: a method with a plain bool result, pinned bit for bit in tests/plain_api.rs
// not here: from_fraction: exact whole-number ratio input, pinned in tests/plain_api.rs
// not here: propagate, propagate_many: closure-based forms of the propagation calls checked above, pinned in tests/plain_api.rs
// not here: propagate_numeric: closure-based form of the propagation calls checked above, pinned in tests/plain_api.rs
// not here: ratio_interval_of_n: pinned in tests/plain_api.rs, edge inputs checked with ratio_interval in tests/ratio.rs
// not here: work_len_correlated, work_len_gls, work_len_normal: whole-number sizes
// not here: write_uncertain: gives a text, checked by tests/format.rs with the generated cases

// not here: exact_i64: integer boundaries and rejection are checked in tests/whole_numbers.rs
