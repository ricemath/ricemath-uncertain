//! Fits through the C boundary: replay of `tests/fixtures/fit.json` with the tolerance of
//! `tests/fit.rs`, one invalid input per limit, and unchanged outputs after an error.
use ricemath_uncertain_capi::*;
use serde_json::Value;

/// One C call per `unsafe` block.
macro_rules! c {
    ($e:expr) => {
        // SAFETY: each call site passes live arrays or handles of the stated length, writable outputs, or null as the test intends.
        unsafe { $e }
    };
}

type Outcome<T> = Result<T, Box<dyn core::error::Error + Send + Sync>>;

fn nums(case: &Value, key: &str) -> Outcome<Vec<f64>> {
    case[key]
        .as_array()
        .ok_or(key.to_owned())?
        .iter()
        .map(|v| Ok(v.as_str().ok_or("string")?.parse::<f64>()?))
        .collect()
}

/// Largest difference, relative to the largest absolute entry of the group.
fn rel(got: &[f64], want: &[f64]) -> f64 {
    let scale = want.iter().fold(0.0_f64, |m, v| m.max(v.abs()));
    got.iter()
        .zip(want)
        .fold(0.0_f64, |m, (g, w)| m.max((g - w).abs() / scale))
}

#[test]
fn replay_every_case_within_fixture_tolerance() -> Outcome<()> {
    let path = format!("{}/../tests/fixtures/fit.json", env!("CARGO_MANIFEST_DIR"));
    let doc: Value = serde_json::from_str(&std::fs::read_to_string(path)?)?;
    let tol = doc["header"]["tolerance_rel"].as_f64().ok_or("tolerance")?;
    for case in doc["cases"].as_array().ok_or("cases")? {
        let name = case["name"].as_str().ok_or("name")?;
        let (x, y) = (nums(case, "x")?, nums(case, "y")?);
        let (want_p, want_c) = (nums(case, "params")?, nums(case, "cov")?);
        let want_chi2: f64 = case["chi2"].as_str().ok_or("chi2")?.parse()?;
        let (n, p) = (y.len(), want_p.len());
        let (mut params, mut cov) = (vec![0.0; p], vec![0.0; p * p]);
        let mut stats = RmUncertainFitStats {
            chi2: 0.0,
            dof: 0,
            scale: 0.0,
        };
        let (mut wn, mut wg) = (0, 0);
        // SAFETY: the outputs are writable.
        {
            assert_eq!(c!(rm_uncertain_fit_work_len_normal(p, &raw mut wn)), 0);
            assert_eq!(c!(rm_uncertain_fit_work_len_gls(n, p, &raw mut wg)), 0);
        }
        let mut work = vec![0.0; wn.max(wg)];
        let wl = work.len();
        let (pp, cp, wp, sp) = (
            params.as_mut_ptr(),
            cov.as_mut_ptr(),
            work.as_mut_ptr(),
            &raw mut stats,
        );
        // SAFETY: every array has the length that the function documents.
        let code = {
            match case["kind"].as_str().ok_or("kind")? {
                "weighted_line" => c!(rm_uncertain_fit_line_weighted(
                    x.as_ptr(),
                    y.as_ptr(),
                    nums(case, "sy")?.as_ptr(),
                    n,
                    0,
                    pp,
                    cp,
                    sp,
                )),
                "york" => c!(rm_uncertain_fit_line_york(
                    x.as_ptr(),
                    y.as_ptr(),
                    nums(case, "sx")?.as_ptr(),
                    nums(case, "sy")?.as_ptr(),
                    nums(case, "rho")?.as_ptr(),
                    n,
                    0,
                    pp,
                    cp,
                    sp,
                )),
                "polynomial" => c!(rm_uncertain_fit_polynomial(
                    x.as_ptr(),
                    y.as_ptr(),
                    nums(case, "sy")?.as_ptr(),
                    n,
                    p - 1,
                    0,
                    pp,
                    cp,
                    wp,
                    wl,
                    sp,
                )),
                "linear_model" => c!(rm_uncertain_fit_linear_model(
                    nums(case, "design")?.as_ptr(),
                    p,
                    y.as_ptr(),
                    nums(case, "sy")?.as_ptr(),
                    n,
                    0,
                    pp,
                    cp,
                    wp,
                    wl,
                    sp,
                )),
                "gls" => c!(rm_uncertain_fit_gls(
                    nums(case, "design")?.as_ptr(),
                    p,
                    y.as_ptr(),
                    nums(case, "covy")?.as_ptr(),
                    n,
                    0,
                    pp,
                    cp,
                    wp,
                    wl,
                    sp,
                )),
                other => return Err(other.to_owned().into()),
            }
        };
        assert_eq!(code, RM_UNCERTAIN_OK, "{name}");
        assert_eq!(
            stats.dof as u64,
            case["dof"].as_u64().ok_or("dof")?,
            "{name}"
        );
        assert!(rel(&params, &want_p) <= tol, "{name} params");
        assert!(rel(&cov, &want_c) <= tol, "{name} cov");
        assert!(rel(&[stats.chi2], &[want_chi2]) <= tol, "{name} chi2");
    }
    Ok(())
}

#[test]
fn invalid_input_gives_a_code_and_writes_nothing() {
    let x = [0.0, 1.0, 2.0];
    let y = [1.0, 2.0, 3.0];
    let bad = [0.0, 1.0, 1.0]; // a zero uncertainty
    let (mut params, mut cov) = ([-7.0; 2], [-7.0; 4]);
    let mut stats = RmUncertainFitStats {
        chi2: -7.0,
        dof: 99,
        scale: -7.0,
    };
    // SAFETY: arrays have 3, 2, 4 entries and one stats record.
    let code = {
        c!(rm_uncertain_fit_line_weighted(
            x.as_ptr(),
            y.as_ptr(),
            bad.as_ptr(),
            3,
            0,
            params.as_mut_ptr(),
            cov.as_mut_ptr(),
            &raw mut stats,
        ))
    };
    assert_eq!(code, RM_UNCERTAIN_FIT_INVALID_UNCERTAINTY);
    assert_eq!((params, cov, stats.dof), ([-7.0; 2], [-7.0; 4], 99));
    // SAFETY: a null input is reported, not read.
    let code = {
        c!(rm_uncertain_fit_line_weighted(
            core::ptr::null(),
            y.as_ptr(),
            y.as_ptr(),
            3,
            0,
            params.as_mut_ptr(),
            cov.as_mut_ptr(),
            &raw mut stats,
        ))
    };
    assert_eq!(code, RM_UNCERTAIN_NULL_POINTER);
    // SAFETY: one point for a line is too few; the arrays are valid.
    let code = {
        c!(rm_uncertain_fit_line_weighted(
            x.as_ptr(),
            y.as_ptr(),
            y.as_ptr(),
            1,
            0,
            params.as_mut_ptr(),
            cov.as_mut_ptr(),
            &raw mut stats,
        ))
    };
    assert_eq!(code, RM_UNCERTAIN_FIT_TOO_FEW_POINTS);
}

#[test]
fn predict_and_parameters_work() {
    let (params, cov) = ([1.0, 2.0], [0.01, 0.0, 0.0, 0.04]);
    let (mut value, mut sd) = (0.0, 0.0);
    // SAFETY: arrays have 2 and 4 entries.
    let code = {
        c!(rm_uncertain_line_predict(
            params.as_ptr(),
            cov.as_ptr(),
            3.0,
            &raw mut value,
            &raw mut sd,
        ))
    };
    assert_eq!(code, RM_UNCERTAIN_OK);
    assert_eq!(value, 7.0);
    assert!((sd - (0.01_f64 + 9.0 * 0.04).sqrt()).abs() < 1e-15);
    let mut out = [core::ptr::null_mut(); 2];
    // SAFETY: arrays have 2, 4 and 2 entries.
    let code = {
        c!(rm_uncertain_fit_parameters(
            params.as_ptr(),
            cov.as_ptr(),
            2,
            out.as_mut_ptr()
        ))
    };
    assert_eq!(code, RM_UNCERTAIN_OK);
    let mut s = 0.0;
    // SAFETY: the handle is live; it is freed once.
    {
        assert_eq!(
            c!(rm_uncertain_std_dev(out[1], &raw mut s)),
            RM_UNCERTAIN_OK
        );
        c!(rm_uncertain_free(out[0]));
        c!(rm_uncertain_free(out[1]));
    }
    assert!((s - 0.2).abs() < 1e-15);
}
