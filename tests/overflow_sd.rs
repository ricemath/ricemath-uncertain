//! An overflow in a variance sum must give the true spread or an error, never 0.
use ricemath_uncertain::combine::agrees_within;
use ricemath_uncertain::fit::line_predict;

fn close(got: f64, want: f64, rel: f64) -> bool {
    (got - want).abs() <= rel * want.abs()
}

#[test]
fn line_predict_large_slope_with_zero_cov_is_not_zero() {
    // var = x^2 * 1 with x = 1e200: the square overflows; the spread is 1e200.
    let (v, s) = line_predict(&[0.0, 1.0], &[0.0, 0.0, 0.0, 1.0], 1e200);
    assert_eq!(v, 1e200);
    assert!(close(s, 1e200, 1e-9), "got {s}");
}

#[test]
fn line_predict_overflowing_terms_that_cancel_are_not_zero() {
    // Valid covariance [[1e200, -1e200], [-1e200, 1e200]] at x = 1e200:
    // var = 1e200 (1 - x)^2, so the spread is 1e300. The plain sum is inf - inf.
    let (_, s) = line_predict(&[0.0, 1.0], &[1e200, -1e200, -1e200, 1e200], 1e200);
    assert!(close(s, 1e300, 1e-9), "got {s}");
}

#[test]
fn line_predict_ordinary_case_is_unchanged() {
    let (v, s) = line_predict(&[1.0, 2.0], &[0.04, -0.01, -0.01, 0.01], 1.0);
    assert_eq!(v, 3.0);
    assert!((s * s - 0.03).abs() < 1e-12);
}

#[test]
fn agrees_within_large_uncertainties_with_negative_correlation_is_not_zero() {
    // sd = 1e200 * sqrt(1 + 1 + 1) for r = -0.5; |a - b| = 1e200 is inside 1 sd, outside 0.5 sd.
    assert!(!agrees_within(0.0, 1e200, 1e200, 1e200, -0.5, 0.5).unwrap());
    assert!(agrees_within(0.0, 1e200, 1e200, 1e200, -0.5, 1.0).unwrap());
}

#[test]
fn agrees_within_ordinary_case_is_unchanged() {
    assert!(agrees_within(10.0, 1.0, 12.0, 1.0, 0.0, 2.0).unwrap());
    assert!(!agrees_within(10.0, 1.0, 12.0, 1.0, 0.0, 1.0).unwrap());
}
