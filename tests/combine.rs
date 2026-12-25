//! Weighted mean and consistency: replay of `tests/fixtures/combine.json` (made by
//! `tools/oracle/gen_combine.py`), the hand case, the properties and invalid inputs.
#![cfg(feature = "alloc")]
use ricemath_uncertain::Uncertain;
use ricemath_uncertain::combine::{
    CombineError, CombineResult, agrees_within, weighted_mean, weighted_mean_correlated,
    weighted_mean_of, weighted_mean_scaled, weights_of_mean, work_len_correlated,
};
use serde_json::Value;

fn fixture() -> Value {
    let path = format!("{}/tests/fixtures/combine.json", env!("CARGO_MANIFEST_DIR"));
    serde_json::from_str(&std::fs::read_to_string(path).expect("fixture")).expect("json")
}

fn nums(case: &Value, key: &str) -> Vec<f64> {
    case[key]
        .as_array()
        .unwrap_or_else(|| panic!("{key}"))
        .iter()
        .map(|v| v.as_str().unwrap().parse::<f64>().unwrap())
        .collect()
}

fn num(case: &Value, key: &str) -> f64 {
    case[key].as_str().unwrap().parse::<f64>().unwrap()
}

fn close(got: f64, want: f64, tol: f64, what: &str) {
    if want == 0.0 {
        assert!(
            got.abs() <= tol,
            "{what}: {got} must be 0 within the tolerance"
        );
    } else {
        assert!(
            (got - want).abs() <= tol * want.abs(),
            "{what}: {got} vs {want}"
        );
    }
}

fn check(case: &Value, r: &CombineResult, tol: f64) {
    let name = case["name"].as_str().unwrap();
    close(r.mean, num(case, "mean"), tol, &format!("{name} mean"));
    close(
        r.u_internal,
        num(case, "u_internal"),
        tol,
        &format!("{name} u_internal"),
    );
    close(r.chi2, num(case, "chi2"), tol, &format!("{name} chi2"));
    assert_eq!(
        r.dof,
        usize::try_from(case["dof"].as_u64().unwrap()).unwrap(),
        "{name}"
    );
    close(
        r.birge_ratio,
        num(case, "birge_ratio"),
        tol,
        &format!("{name} birge"),
    );
}

#[test]
fn replay_every_case_within_fixture_tolerance() {
    let doc = fixture();
    let tol = doc["header"]["tolerance_rel"].as_f64().unwrap();
    let (mut plain, mut corr) = (0, 0);
    for case in doc["cases"].as_array().unwrap() {
        let x = nums(case, "x");
        if case["kind"] == "plain" {
            plain += 1;
            let u = nums(case, "u");
            let r = weighted_mean(&x, &u).unwrap();
            check(case, &r, tol);
            close(r.u_external, num(case, "u_external"), tol, "u_external");
            let s = weighted_mean_scaled(&x, &u).unwrap();
            close(s.u_external, num(case, "u_scaled"), tol, "u_scaled");
            let mut w = vec![0.0; x.len()];
            weights_of_mean(&u, &mut w).unwrap();
            for (g, h) in w.iter().zip(nums(case, "weights")) {
                close(*g, h, tol, "weight");
            }
            // A diagonal covariance gives the plain result.
            let n = x.len();
            let mut v = vec![0.0; n * n];
            for i in 0..n {
                v[i * n + i] = u[i] * u[i];
            }
            let mut work = vec![0.0; work_len_correlated(n)];
            let c = weighted_mean_correlated(&x, &v, &mut work).unwrap();
            close(c.mean, r.mean, 1e-12, "diag mean");
            close(c.u_internal, r.u_internal, 1e-12, "diag u");
        } else {
            corr += 1;
            let cov = nums(case, "cov");
            let mut work = vec![0.0; work_len_correlated(x.len())];
            let r = weighted_mean_correlated(&x, &cov, &mut work).unwrap();
            check(case, &r, tol);
            close(r.u_external, num(case, "u_external"), tol, "u_external");
        }
    }
    assert_eq!((plain, corr), (40, 20));
}

#[test]
fn hand_case() {
    let r = weighted_mean(&[10.0, 12.0], &[1.0, 2.0]).unwrap();
    assert!((r.mean - 10.4).abs() < 1e-13);
    assert!((r.u_internal - 0.8_f64.sqrt()).abs() < 1e-13);
    assert!((r.chi2 - 0.8).abs() < 1e-13);
    assert!((r.birge_ratio - 0.8_f64.sqrt()).abs() < 1e-13);
    assert!((r.u_external - 0.8).abs() < 1e-13);
    let s = weighted_mean_scaled(&[10.0, 12.0], &[1.0, 2.0]).unwrap();
    assert!((s.u_external - r.u_internal).abs() < 1e-13);
    let mut w = [0.0; 2];
    weights_of_mean(&[1.0, 2.0], &mut w).unwrap();
    assert!((w[0] - 0.8).abs() < 1e-15 && (w[1] - 0.2).abs() < 1e-15);
}

#[test]
fn one_input_and_equal_values() {
    let r = weighted_mean(&[5.0], &[0.5]).unwrap();
    assert_eq!(
        (r.mean, r.u_internal, r.dof, r.birge_ratio, r.u_external),
        (5.0, 0.5, 0, 1.0, 0.5)
    );
    let e = weighted_mean(&[3.0, 3.0, 3.0], &[1.0, 2.0, 4.0]).unwrap();
    assert_eq!((e.mean, e.chi2, e.u_external), (3.0, 0.0, 0.0));
}

#[test]
fn full_correlation_keeps_the_uncertainty() {
    // r = 1 and equal u: V is singular, so use r very close to 1 and check u stays near u.
    let rho = 1.0 - 1e-9;
    let v = [1.0, rho, rho, 1.0];
    let mut work = [0.0; 8];
    let r = weighted_mean_correlated(&[1.0, 1.0], &v, &mut work).unwrap();
    let want = f64::midpoint(1.0, rho).sqrt();
    assert!((r.u_internal - want).abs() < 1e-12);
    assert!(r.u_internal > 0.999);
    // Exactly r = 1 is not positive definite.
    let err = weighted_mean_correlated(&[1.0, 1.0], &[1.0, 1.0, 1.0, 1.0], &mut work);
    assert_eq!(err, Err(CombineError::NotPositiveDefinite));
}

#[test]
fn values_of_the_crate_share_sources() {
    let a = Uncertain::new(10.0, 1.0).unwrap();
    let b = Uncertain::new(12.0, 2.0).unwrap();
    let (m, r) = weighted_mean_of(&[a.clone(), b.clone()]).unwrap();
    assert!((m.nominal() - 10.4).abs() < 1e-12);
    assert!((m.std_dev() - r.u_internal).abs() < 1e-12);
    // The mean keeps its correlation with the inputs.
    assert!(ricemath_uncertain::correlation(&m, &a) > 0.0);
    // Two values made from one input are fully correlated: no unique mean.
    let c = a.clone() + 1.0;
    assert_eq!(
        weighted_mean_of(&[a, c]).unwrap_err(),
        CombineError::NotPositiveDefinite
    );
    assert_eq!(weighted_mean_of(&[]).unwrap_err(), CombineError::Empty);
}

#[test]
fn agreement() {
    assert!(agrees_within(10.0, 1.0, 12.0, 1.0, 0.0, 2.0).unwrap());
    assert!(!agrees_within(10.0, 1.0, 12.0, 1.0, 0.0, 1.0).unwrap());
    // Positive correlation shrinks the uncertainty of the difference.
    assert!(!agrees_within(10.0, 1.0, 10.5, 1.0, 0.9, 1.0).unwrap());
    assert!(agrees_within(10.0, 1.0, 10.5, 1.0, 0.0, 1.0).unwrap());
    assert!(agrees_within(1.0, 1.0, 1.0, 1.0, 1.0, 0.0).unwrap());
    for bad in [
        agrees_within(1.0, 0.0, 1.0, 1.0, 0.0, 1.0),
        agrees_within(1.0, 1.0, 1.0, f64::NAN, 0.0, 1.0),
        agrees_within(1.0, 1.0, 1.0, 1.0, 1.5, 1.0),
        agrees_within(1.0, 1.0, 1.0, 1.0, 0.0, -1.0),
    ] {
        assert_eq!(bad, Err(CombineError::InvalidUncertainty));
    }
    assert_eq!(
        agrees_within(f64::NAN, 1.0, 1.0, 1.0, 0.0, 1.0),
        Err(CombineError::NonFinite)
    );
}

#[test]
fn invalid_inputs() {
    use CombineError::{DimensionMismatch, Empty, InvalidUncertainty, NonFinite, WorkTooSmall};
    assert_eq!(weighted_mean(&[], &[]), Err(Empty));
    assert_eq!(weighted_mean(&[1.0], &[1.0, 2.0]), Err(DimensionMismatch));
    assert_eq!(
        weighted_mean(&[1.0, 2.0], &[1.0, 0.0]),
        Err(InvalidUncertainty)
    );
    assert_eq!(
        weighted_mean(&[1.0, 2.0], &[1.0, -1.0]),
        Err(InvalidUncertainty)
    );
    assert_eq!(
        weighted_mean(&[1.0, 2.0], &[1.0, f64::INFINITY]),
        Err(InvalidUncertainty)
    );
    assert_eq!(
        weighted_mean(&[1.0, 2.0], &[1.0, f64::NAN]),
        Err(InvalidUncertainty)
    );
    assert_eq!(weighted_mean(&[f64::NAN, 2.0], &[1.0, 1.0]), Err(NonFinite));
    assert_eq!(weighted_mean_scaled(&[], &[]), Err(Empty));
    assert_eq!(
        weighted_mean_scaled(&[1.0], &[0.0]),
        Err(InvalidUncertainty)
    );
    let mut w = [0.0; 1];
    assert_eq!(weights_of_mean(&[], &mut w), Err(Empty));
    assert_eq!(weights_of_mean(&[1.0, 2.0], &mut w), Err(DimensionMismatch));
    assert_eq!(weights_of_mean(&[-1.0], &mut w), Err(InvalidUncertainty));
    let mut work = [0.0; 8];
    assert_eq!(weighted_mean_correlated(&[], &[], &mut work), Err(Empty));
    assert_eq!(
        weighted_mean_correlated(&[1.0, 2.0], &[1.0], &mut work),
        Err(DimensionMismatch)
    );
    assert_eq!(
        weighted_mean_correlated(&[1.0, 2.0], &[1.0, 0.0, 0.0, 1.0], &mut work[..7]),
        Err(WorkTooSmall)
    );
    assert_eq!(
        weighted_mean_correlated(&[1.0, f64::NAN], &[1.0, 0.0, 0.0, 1.0], &mut work),
        Err(NonFinite)
    );
    assert_eq!(
        weighted_mean_correlated(&[1.0, 2.0], &[1.0, 0.0, 0.0, -1.0], &mut work),
        Err(CombineError::NotPositiveDefinite)
    );
}
