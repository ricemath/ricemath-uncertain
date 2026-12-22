//! Analytic, numerical, and structural validation of the allocated core.
#![cfg(feature = "alloc")]

use ricemath_uncertain::{
    Uncertain, UncertainError, correlated_values, correlation, covariance, covariance_matrix,
};

// Numerical tolerances and finite-difference step: docs/core-spec.md.
const SPEC: &str = include_str!("../docs/core-spec.md");
fn spec_number(marker: &str) -> f64 {
    SPEC.split(marker)
        .nth(1)
        .unwrap()
        .split_whitespace()
        .next()
        .unwrap()
        .parse()
        .unwrap()
}
fn close(a: f64, b: f64) {
    let tolerance = spec_number("relative tolerance ");
    assert!((a - b).abs() <= tolerance * b.abs().max(1.0), "{a} != {b}");
}
fn input(n: f64, s: f64) -> Uncertain {
    Uncertain::new(n, s).unwrap()
}

#[test]
fn identities_and_input_derivatives() {
    let x = input(3.0, 0.4);
    let y = input(4.0, 0.3);
    let zero = &x - &x;
    assert_eq!(zero.nominal(), 0.0);
    assert_eq!(zero.std_dev(), 0.0);
    assert_eq!(zero.derivatives().len(), 0);
    let one = &x / &x;
    assert_eq!(one.nominal(), 1.0);
    assert_eq!(one.std_dev(), 0.0);
    close((&x + &y).std_dev(), libm::hypot(0.4, 0.3));
    close((2.0 * &x).std_dev(), 2.0 * x.std_dev());
    close(covariance(&x, &(&x + &y)), x.variance());
    assert_eq!(x.derivatives().next().unwrap().1, 1.0);
    assert_eq!((2.0 * &x).derivatives().next().unwrap().1, 2.0);
    assert_eq!(
        x.derivatives().next().unwrap().0,
        x.clone().derivatives().next().unwrap().0
    );
    assert_ne!(
        x.derivatives().next().unwrap().0,
        y.derivatives().next().unwrap().0
    );
    let interleaved = (&y + &x) + (&x - &y);
    assert_eq!(
        interleaved.derivatives().collect::<Vec<_>>(),
        (2.0 * &x).derivatives().collect::<Vec<_>>()
    );
    close(correlation(&x, &x), 1.0);
    close(correlation(&x, &(-&x)), -1.0);
    assert_eq!(covariance(&x, &y), 0.0);
    assert!(correlation(&Uncertain::exact(1.0), &x).is_nan());
    assert!(correlation(&input(1.0, 0.0), &x).is_nan());
    for sigma in [1e-200, 1e200] {
        let large_or_small = input(1.0, sigma);
        close(correlation(&large_or_small, &large_or_small), 1.0);
        close(correlation(&large_or_small, &(-&large_or_small)), -1.0);
        assert_eq!(large_or_small.std_dev(), sigma);
    }
    assert_eq!(Uncertain::exact(1.0).variance(), 0.0);
    assert_eq!(Uncertain::exact(1.0).derivatives().len(), 0);
}

macro_rules! operator_form_test {
    ($name:ident, $op:tt, $assign:tt, $nominal:expr) => {
        #[test]
        fn $name() {
            let x = input(6.0, 0.2);
            let y = input(2.0, 0.3);
            let expected = &x $op &y;
            let variants = [x.clone() $op y.clone(), x.clone() $op &y, &x $op y.clone()];
            for v in variants { close(v.nominal(), $nominal); assert_eq!((&v - &expected).variance(), 0.0); }
            let mut a = x.clone(); a $assign y.clone();
            let mut b = x.clone(); b $assign &y;
            assert_eq!((&a - &expected).variance(), 0.0);
            assert_eq!((&b - &expected).variance(), 0.0);
            let scalar_expected = &x $op Uncertain::exact(2.0);
            for v in [x.clone() $op 2.0, &x $op 2.0, x.clone() $op &2.0, &x $op &2.0] {
                close(v.nominal(), scalar_expected.nominal());
                assert_eq!((&v - &scalar_expected).variance(), 0.0);
            }
            let left_expected = Uncertain::exact(2.0) $op &x;
            for v in [2.0 $op x.clone(), 2.0 $op &x, &2.0 $op x.clone(), &2.0 $op &x] {
                close(v.nominal(), left_expected.nominal());
                assert_eq!((&v - &left_expected).variance(), 0.0);
            }
            let mut a = x.clone(); a $assign 2.0;
            let mut b = x.clone(); b $assign &2.0;
            assert_eq!((&a - &scalar_expected).variance(), 0.0);
            assert_eq!((&b - &scalar_expected).variance(), 0.0);
        }
    };
}
operator_form_test!(operator_forms_add, +, +=, 8.0);
operator_form_test!(operator_forms_sub, -, -=, 4.0);
operator_form_test!(operator_forms_mul, *, *=, 12.0);
operator_form_test!(operator_forms_div, /, /=, 3.0);

#[test]
fn operator_forms() {
    let x = input(6.0, 0.2);
    let y = input(2.0, 0.3);
    assert_eq!((-x.clone()).nominal(), -6.0);
    assert_eq!((-&x).std_dev(), x.std_dev());
    close(
        (x / y).variance(),
        (0.2_f64 / 2.0).powi(2) + (6.0_f64 * 0.3 / 4.0).powi(2),
    );
}

// Independent numerical route uses only plain f64 expressions, never propagated derivatives.
#[test]
fn numerical_route() {
    type Case = (fn(f64, f64) -> f64, fn(&Uncertain, &Uncertain) -> Uncertain);
    let step = spec_number("use a step of ");
    let tolerance = spec_number("and relative tolerance ");
    let cases: [Case; 9] = [
        (|a, b| a + b, |a, b| a + b),
        (|a, b| a - b, |a, b| a - b),
        (|a, b| a * b, |a, b| a * b),
        (|a, b| a / b, |a, b| a / b),
        (|a, _| -a, |a, _| -a),
        (|a, _| 2.0 / a, |a, _| 2.0 / a),
        (|a, _| a * 2.0, |a, _| a * 2.0),
        (|a, _| 2.0 - a, |a, _| 2.0 - a),
        (|a, b| (a + b) / (a - b), |a, b| (a + b) / (a - b)),
    ];
    for (f, propagate) in cases {
        let (a, b, sa, sb) = (3.2, 1.3, 0.2, 0.4);
        let da = (f(a + step, b) - f(a - step, b)) / (2.0 * step);
        let db = (f(a, b + step) - f(a, b - step)) / (2.0 * step);
        let x = input(a, sa);
        let y = input(b, sb);
        let value = propagate(&x, &y);
        close(value.nominal(), f(a, b));
        let expected = (da * sa).powi(2) + (db * sb).powi(2);
        assert!((value.variance() - expected).abs() <= tolerance * expected.abs().max(1.0));
        assert!((value.std_dev() - libm::sqrt(expected)).abs() <= tolerance);
        // Numerical cross-covariance with the first independent coordinate.
        assert!((covariance(&value, &x) - da * sa * sa).abs() <= tolerance);
        let expected_correlation = da * sa / libm::sqrt(expected);
        assert!((correlation(&value, &x) - expected_correlation).abs() <= tolerance);
        for (id, d) in value.derivatives() {
            let numerical = if id == x.derivatives().next().unwrap().0 {
                da
            } else {
                db
            };
            assert!((d - numerical).abs() <= tolerance * numerical.abs().max(1.0));
        }
    }
}

/// Exact conversion of an integer below 2^53 to `f64`, so the value is the same as an `as` cast.
fn exact_f64(x: u64) -> f64 {
    f64::from(u32::try_from(x >> 32).unwrap()) * 4_294_967_296.0
        + f64::from(u32::try_from(x & 0xffff_ffff).unwrap())
}

fn round_trip(cov: &[Vec<f64>]) {
    let nominal: Vec<_> = (0..cov.len()).map(|i| exact_f64(i as u64)).collect();
    let values = correlated_values(&nominal, cov).unwrap();
    let actual = covariance_matrix(&values);
    let scale = cov
        .iter()
        .flatten()
        .copied()
        .map(f64::abs)
        .fold(0.0, f64::max);
    let tolerance = spec_number("relative tolerance ");
    for i in 0..cov.len() {
        assert_eq!(values[i].nominal(), nominal[i]);
        for j in 0..cov.len() {
            assert!(
                (actual[i][j] - cov[i][j]).abs() <= tolerance * scale,
                "entry {i},{j}: {} != {}",
                actual[i][j],
                cov[i][j]
            );
        }
    }
}

#[test]
fn matrix_cases() {
    round_trip(&[]);
    round_trip(&[vec![0.0]]);
    round_trip(&[vec![4.0]]);
    for scale in [1.0, 1e-200, 1e200] {
        round_trip(&[
            vec![4.0 * scale, 2.0 * scale],
            vec![2.0 * scale, 9.0 * scale],
        ]);
        round_trip(&[vec![4.0 * scale, -2.0 * scale], vec![-2.0 * scale, scale]]);
        round_trip(&[vec![0.0, 0.0], vec![0.0, scale]]);
    }
    // Independent route: a Gram matrix of manually declared vector coordinates.
    let rows = [[2.0, 0.0, 0.0], [1.0, 3.0, 0.0], [-1.0, 2.0, 4.0]];
    let gram: Vec<Vec<f64>> = rows
        .iter()
        .map(|a| {
            rows.iter()
                .map(|b| a.iter().zip(b).map(|(x, y)| x * y).sum())
                .collect()
        })
        .collect();
    round_trip(&gram);
    let x = input(2.0, 0.3);
    let values = [x.clone(), 2.0 * &x, -&x];
    let m = covariance_matrix(&values);
    for (i, a) in [1.0, 2.0, -1.0].iter().enumerate() {
        for (j, b) in [1.0, 2.0, -1.0].iter().enumerate() {
            close(m[i][j], a * b * 0.3 * 0.3);
        }
    }
}

#[test]
fn invalid_inputs() {
    assert_eq!(
        Uncertain::new(0.0, -1.0).unwrap_err(),
        UncertainError::InvalidStdDev
    );
    assert_eq!(
        Uncertain::new(0.0, f64::NAN).unwrap_err(),
        UncertainError::InvalidStdDev
    );
    assert!(input(0.0, f64::INFINITY).std_dev().is_infinite());
    assert_eq!(input(0.0, -0.0).std_dev(), 0.0);
    let cases = [
        (vec![], UncertainError::DimensionMismatch),
        (
            vec![vec![1.0], vec![0.0]],
            UncertainError::DimensionMismatch,
        ),
        (
            vec![vec![1.0, 1.0], vec![0.0, 1.0]],
            UncertainError::NotSymmetric,
        ),
        (
            vec![vec![-1.0, 0.0], vec![0.0, 1.0]],
            UncertainError::NotPositiveSemidefinite,
        ),
        (
            vec![vec![0.0, 1.0], vec![1.0, 1.0]],
            UncertainError::NotPositiveSemidefinite,
        ),
        (
            vec![vec![1.0, 2.0], vec![2.0, 1.0]],
            UncertainError::NotPositiveSemidefinite,
        ),
        (
            vec![vec![f64::NAN, 0.0], vec![0.0, 1.0]],
            UncertainError::NonFiniteCovariance,
        ),
        (
            vec![vec![1.0, 0.0], vec![0.0, f64::INFINITY]],
            UncertainError::NonFiniteCovariance,
        ),
    ];
    for (matrix, error) in cases {
        assert_eq!(correlated_values(&[0.0, 0.0], &matrix).unwrap_err(), error);
        assert_ne!(error.to_string(), "");
    }
    assert_ne!(UncertainError::InvalidStdDev.to_string(), "");
    assert_ne!(UncertainError::VarIdExhausted.to_string(), "");
    let undefined = &input(0.0, 1.0) / &input(0.0, 1.0);
    assert!(undefined.nominal().is_nan());
    assert!(undefined.std_dev().is_nan());
}

#[test]
fn deterministic_quadratic_forms() {
    let rows = [[1.0, 0.0, 0.0], [0.5, 2.0, 0.0], [-0.3, 0.7, 1.5]];
    let matrix: Vec<Vec<f64>> = rows
        .iter()
        .map(|a| {
            rows.iter()
                .map(|b| a.iter().zip(b).map(|(x, y)| x * y).sum())
                .collect()
        })
        .collect();
    let values = correlated_values(&[1.0, 2.0, 3.0], &matrix).unwrap();
    let mut seed = 0x1234_5678_9abc_def0_u64;
    let mut random = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        exact_f64(seed >> 11) / 9_007_199_254_740_992.0 * 2.0 - 1.0
    };
    for _ in 0..1_000 {
        let c = [random(), random(), random()];
        let linear = &values[0] * c[0] + &values[1] * c[1] + &values[2] * c[2];
        let mut quadratic = 0.0;
        for i in 0..3 {
            for j in 0..3 {
                quadratic += c[i] * matrix[i][j] * c[j];
            }
        }
        close(linear.variance(), quadratic);
        close(linear.nominal(), c[0] + 2.0 * c[1] + 3.0 * c[2]);
        // Second analytic route: project coefficients onto the original Gram coordinates.
        let projected: f64 = (0..3)
            .map(|k| {
                let d: f64 = (0..3).map(|i| c[i] * rows[i][k]).sum();
                d * d
            })
            .sum();
        close(linear.variance(), projected);
    }
}
