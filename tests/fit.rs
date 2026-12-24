//! Fits with uncertainties: replay of `tests/fixtures/fit.json` (made by `tools/oracle/gen_fit.py`),
//! the line with and without uncertainty in x, Monte Carlo agreement, and invalid inputs.
#![cfg(feature = "alloc")]
#![expect(
    clippy::too_many_lines,
    reason = "long list of invalid inputs and fixture kinds"
)]
use ricemath_uncertain::fit::{
    FitError, fit_gls, fit_line_weighted, fit_line_york, fit_linear_model, fit_parameters,
    fit_polynomial, line_predict, work_len_gls, work_len_normal,
};
use serde_json::Value;

fn fixture() -> Value {
    let path = format!("{}/tests/fixtures/fit.json", env!("CARGO_MANIFEST_DIR"));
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

/// Largest relative difference, scaled by the largest absolute entry of the group.
fn rel(got: &[f64], want: &[f64]) -> f64 {
    assert_eq!(got.len(), want.len());
    let scale = want.iter().fold(0.0_f64, |m, v| m.max(v.abs()));
    got.iter()
        .zip(want)
        .fold(0.0_f64, |m, (g, w)| m.max((g - w).abs() / scale))
}

#[test]
fn replay_every_case_within_fixture_tolerance() {
    let doc = fixture();
    let tol = doc["header"]["tolerance_rel"].as_f64().unwrap();
    for case in doc["cases"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let (x, y) = (nums(case, "x"), nums(case, "y"));
        let want_p = nums(case, "params");
        let want_c = nums(case, "cov");
        let want_chi2 = case["chi2"].as_str().unwrap().parse::<f64>().unwrap();
        let p = want_p.len();
        let (mut params, mut cov) = (vec![0.0; p], vec![0.0; p * p]);
        let stats = match case["kind"].as_str().unwrap() {
            "weighted_line" => {
                let (mut pa, mut ca) = ([0.0; 2], [0.0; 4]);
                let s = fit_line_weighted(&x, &y, &nums(case, "sy"), false, &mut pa, &mut ca);
                params.copy_from_slice(&pa);
                cov.copy_from_slice(&ca);
                s
            }
            "york" => {
                let (mut pa, mut ca) = ([0.0; 2], [0.0; 4]);
                let (sx, sy, rho) = (nums(case, "sx"), nums(case, "sy"), nums(case, "rho"));
                let s = fit_line_york(&x, &y, &sx, &sy, Some(&rho), false, &mut pa, &mut ca);
                params.copy_from_slice(&pa);
                cov.copy_from_slice(&ca);
                s
            }
            "polynomial" => {
                let degree = usize::try_from(case["degree"].as_u64().unwrap()).unwrap();
                let mut w = vec![0.0; work_len_normal(p)];
                fit_polynomial(
                    &x,
                    &y,
                    &nums(case, "sy"),
                    degree,
                    false,
                    &mut params,
                    &mut cov,
                    &mut w,
                )
            }
            "linear_model" => {
                let mut w = vec![0.0; work_len_normal(p)];
                let d = nums(case, "design");
                fit_linear_model(
                    &d,
                    p,
                    &y,
                    &nums(case, "sy"),
                    false,
                    &mut params,
                    &mut cov,
                    &mut w,
                )
            }
            "gls" => {
                let mut w = vec![0.0; work_len_gls(y.len(), p)];
                let d = nums(case, "design");
                fit_gls(
                    &d,
                    p,
                    &y,
                    &nums(case, "covy"),
                    false,
                    &mut params,
                    &mut cov,
                    &mut w,
                )
            }
            other => panic!("kind {other}"),
        }
        .unwrap_or_else(|e| panic!("{name}: {e}"));
        assert_eq!(
            stats.dof,
            usize::try_from(case["dof"].as_u64().unwrap()).unwrap(),
            "{name}"
        );
        assert!(
            rel(&params, &want_p) <= tol,
            "{name} params {}",
            rel(&params, &want_p)
        );
        assert!(
            rel(&cov, &want_c) <= tol,
            "{name} cov {}",
            rel(&cov, &want_c)
        );
        assert!(rel(&[stats.chi2], &[want_chi2]) <= tol, "{name} chi2");
    }
}

fn data() -> (Vec<f64>, Vec<f64>, Vec<f64>) {
    let x: Vec<f64> = (0..8).map(|i| f64::from(i) * 0.5).collect();
    let y: Vec<f64> = x
        .iter()
        .enumerate()
        .map(|(i, v)| 3.0 + 1.25 * v + if i % 2 == 0 { 0.1 } else { -0.15 })
        .collect();
    (x, y, vec![0.2; 8])
}

#[test]
fn york_without_x_uncertainty_equals_weighted_line() {
    let (x, y, sy) = data();
    let (mut p1, mut c1, mut p2, mut c2) = ([0.0; 2], [0.0; 4], [0.0; 2], [0.0; 4]);
    let s1 = fit_line_weighted(&x, &y, &sy, false, &mut p1, &mut c1).unwrap();
    let s2 = fit_line_york(&x, &y, &[0.0; 8], &sy, None, false, &mut p2, &mut c2).unwrap();
    assert!(rel(&p2, &p1) < 1e-12 && rel(&c2, &c1) < 1e-12);
    assert!((s1.chi2 - s2.chi2).abs() < 1e-10 * s1.chi2);
}

#[test]
fn prediction_includes_slope_intercept_correlation() {
    let (x, y, sy) = data();
    let (mut p, mut c) = ([0.0; 2], [0.0; 4]);
    fit_line_weighted(&x, &y, &sy, false, &mut p, &mut c).unwrap();
    let (xs, direct) = (1.7, line_predict(&p, &c, 1.7));
    let v = fit_parameters(&p, &c).unwrap();
    let uncertain = &v[0] + &(&v[1] * xs);
    assert!((uncertain.std_dev() - direct.1).abs() < 1e-12);
    // Without the correlation term the result differs.
    let wrong = (c[0] + xs * xs * c[3]).sqrt();
    assert!((wrong - direct.1).abs() > 1e-4);
    // A closed form: var of the prediction is 1/S + (x - xbar)^2 / Stt.
    let (sw, xbar) = (8.0 / 0.04, x.iter().sum::<f64>() / 8.0);
    let stt = x.iter().map(|v| (v - xbar).powi(2)).sum::<f64>() / 0.04;
    assert!((direct.1 * direct.1 - (1.0 / sw + (xs - xbar).powi(2) / stt)).abs() < 1e-12);
}

#[test]
fn scaling_by_reduced_chi2_is_explicit() {
    let (x, y, sy) = data();
    let (mut p, mut c0, mut c1) = ([0.0; 2], [0.0; 4], [0.0; 4]);
    let s0 = fit_line_weighted(&x, &y, &sy, false, &mut p, &mut c0).unwrap();
    let s1 = fit_line_weighted(&x, &y, &sy, true, &mut p, &mut c1).unwrap();
    assert_eq!(s0.scale.to_bits(), 1.0_f64.to_bits());
    assert!((s1.scale - s0.chi2 / 6.0).abs() < 1e-12);
    assert!((c1[3] - c0[3] * s1.scale).abs() < 1e-15);
}

/// Fixed-seed generator (xorshift64*) and Box-Muller; the test owns it, the crate is not used.
struct Rng(u64);
impl Rng {
    fn unit(&mut self) -> f64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        let top = u32::try_from(self.0.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 32).unwrap();
        (f64::from(top) + 0.5) / 4_294_967_296.0
    }
    fn normal(&mut self) -> f64 {
        (-2.0 * self.unit().ln()).sqrt() * (core::f64::consts::TAU * self.unit()).cos()
    }
}

#[test]
fn monte_carlo_agrees_with_reported_covariance() {
    let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
    let x_true: Vec<f64> = (0..10).map(f64::from).collect();
    let (sx, sy) = (vec![0.3; 10], vec![0.4; 10]);
    let (a0, b0) = (1.0, 0.5);
    let runs = 4000;
    let (mut sum, mut sq, mut rep) = ([0.0; 2], [0.0; 2], 0.0);
    for _ in 0..runs {
        let x: Vec<f64> = x_true.iter().map(|v| v + 0.3 * rng.normal()).collect();
        let y: Vec<f64> = x_true
            .iter()
            .map(|v| a0 + b0 * v + 0.4 * rng.normal())
            .collect();
        let (mut p, mut c) = ([0.0; 2], [0.0; 4]);
        fit_line_york(&x, &y, &sx, &sy, None, false, &mut p, &mut c).unwrap();
        for k in 0..2 {
            sum[k] += p[k];
            sq[k] += p[k] * p[k];
        }
        rep += c[3];
    }
    let n = f64::from(runs);
    let var_b = sq[1] / n - (sum[1] / n).powi(2);
    // The mean reported variance of the slope agrees with the sample variance within 8 %.
    assert!(
        (var_b / (rep / n) - 1.0).abs() < 0.08,
        "{var_b} {}",
        rep / n
    );
    assert!((sum[1] / n - b0).abs() < 0.01);
}

#[test]
fn invalid_inputs_give_errors() {
    let (x, y, sy) = data();
    let (mut p, mut c) = ([0.0; 2], [0.0; 4]);
    let mut zero = sy.clone();
    zero[3] = 0.0;
    assert_eq!(
        fit_line_weighted(&x, &y, &zero, false, &mut p, &mut c),
        Err(FitError::InvalidUncertainty)
    );
    assert_eq!(
        fit_line_weighted(&x[..1], &y[..1], &sy[..1], false, &mut p, &mut c),
        Err(FitError::TooFewPoints)
    );
    assert_eq!(
        fit_line_weighted(&x, &y[..7], &sy, false, &mut p, &mut c),
        Err(FitError::DimensionMismatch)
    );
    let mut nan = x.clone();
    nan[0] = f64::NAN;
    assert_eq!(
        fit_line_weighted(&nan, &y, &sy, false, &mut p, &mut c),
        Err(FitError::NonFinite)
    );
    assert_eq!(
        fit_line_weighted(&[1.0; 8], &y, &sy, false, &mut p, &mut c),
        Err(FitError::Singular)
    );
    assert_eq!(
        fit_line_weighted(&x[..2], &y[..2], &sy[..2], true, &mut p, &mut c),
        Err(FitError::NoDegreesOfFreedom)
    );
    // York: negative sx, rho of 1, zero sy, wrong rho length.
    let sx = [0.1; 8];
    let mut neg = sx;
    neg[0] = -0.1;
    assert_eq!(
        fit_line_york(&x, &y, &neg, &sy, None, false, &mut p, &mut c),
        Err(FitError::InvalidUncertainty)
    );
    assert_eq!(
        fit_line_york(&x, &y, &sx, &sy, Some(&[1.0; 8]), false, &mut p, &mut c),
        Err(FitError::InvalidUncertainty)
    );
    assert_eq!(
        fit_line_york(&x, &y, &sx, &zero, None, false, &mut p, &mut c),
        Err(FitError::InvalidUncertainty)
    );
    assert_eq!(
        fit_line_york(&x, &y, &sx, &sy, Some(&[0.0; 3]), false, &mut p, &mut c),
        Err(FitError::DimensionMismatch)
    );
    // Polynomial: too few points for the degree, short work, zero sy.
    let (mut pp, mut cc, mut w) = ([0.0; 4], [0.0; 16], [0.0; 16]);
    assert_eq!(
        fit_polynomial(
            &x[..3],
            &y[..3],
            &sy[..3],
            3,
            false,
            &mut pp,
            &mut cc,
            &mut w
        ),
        Err(FitError::TooFewPoints)
    );
    assert_eq!(
        fit_polynomial(&x, &y, &sy, 3, false, &mut pp, &mut cc, &mut w[..15]),
        Err(FitError::WorkTooSmall)
    );
    assert_eq!(
        fit_polynomial(&x, &y, &zero, 3, false, &mut pp, &mut cc, &mut w),
        Err(FitError::InvalidUncertainty)
    );
    // Linear model: design of the wrong size, dependent columns.
    let (mut p2, mut c2, mut w2) = ([0.0; 2], [0.0; 4], [0.0; 4]);
    assert_eq!(
        fit_linear_model(&[1.0; 15], 2, &y, &sy, false, &mut p2, &mut c2, &mut w2),
        Err(FitError::DimensionMismatch)
    );
    assert_eq!(
        fit_linear_model(&[1.0; 16], 2, &y, &sy, false, &mut p2, &mut c2, &mut w2),
        Err(FitError::Singular)
    );
    // GLS: a covariance that is not positive definite, short work.
    let design: Vec<f64> = x.iter().flat_map(|v| [1.0, *v]).collect();
    let mut bad = vec![0.0; 64];
    for i in 0..8 {
        bad[i * 9] = 1.0;
    }
    bad[1] = 2.0;
    bad[8] = 2.0;
    let mut wg = vec![0.0; work_len_gls(8, 2)];
    assert_eq!(
        fit_gls(&design, 2, &y, &bad, false, &mut p2, &mut c2, &mut wg),
        Err(FitError::NotPositiveDefinite)
    );
    assert_eq!(
        fit_gls(&design, 2, &y, &bad, false, &mut p2, &mut c2, &mut wg[..10]),
        Err(FitError::WorkTooSmall)
    );
    // fit_parameters: wrong covariance length.
    assert!(fit_parameters(&[1.0, 2.0], &[1.0; 3]).is_err());
}

#[test]
fn gls_with_diagonal_covariance_equals_linear_model() {
    let (x, y, sy) = data();
    let design: Vec<f64> = x.iter().flat_map(|v| [1.0, *v]).collect();
    let mut cov_y = vec![0.0; 64];
    for i in 0..8 {
        cov_y[i * 9] = sy[i] * sy[i];
    }
    let (mut p1, mut c1, mut w1) = ([0.0; 2], [0.0; 4], [0.0; 4]);
    let (mut p2, mut c2, mut w2) = ([0.0; 2], [0.0; 4], vec![0.0; work_len_gls(8, 2)]);
    let a = fit_linear_model(&design, 2, &y, &sy, false, &mut p1, &mut c1, &mut w1).unwrap();
    let b = fit_gls(&design, 2, &y, &cov_y, false, &mut p2, &mut c2, &mut w2).unwrap();
    assert!(rel(&p2, &p1) < 1e-12 && rel(&c2, &c1) < 1e-12);
    assert!((a.chi2 - b.chi2).abs() < 1e-10 * a.chi2);
}
