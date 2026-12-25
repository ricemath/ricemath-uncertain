//! Line fits with scatter and upper limits through the C boundary: replay of
//! `tests/fixtures/line_scatter.json` and `tests/fixtures/line_bayes.json` with the
//! tolerances of the Rust tests, and one invalid input per function.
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

fn nums(v: &Value) -> Outcome<Vec<f64>> {
    v.as_array()
        .ok_or("array")?
        .iter()
        .map(|a| {
            Ok(match a.as_str() {
                Some(t) => t.parse::<f64>()?,
                None => a.as_f64().ok_or("number")?,
            })
        })
        .collect()
}

fn num(v: &Value) -> Outcome<f64> {
    nums(&Value::Array(vec![v.clone()]))?
        .first()
        .copied()
        .ok_or_else(|| "empty".into())
}

fn fixture(name: &str) -> Outcome<Value> {
    let path = format!("{}/../tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"));
    Ok(serde_json::from_str(&std::fs::read_to_string(path)?)?)
}

fn close(got: &[f64], want: &[f64], tol: f64) {
    let scale = want.iter().fold(0.0_f64, |m, w| m.max(w.abs()));
    for (g, w) in got.iter().zip(want) {
        assert!((g - w).abs() <= tol * scale, "got {g} want {w}");
    }
}

fn check_bces(
    case: &Value,
    x: &[f64],
    y: &[f64],
    (sx, sy): (&[f64], &[f64]),
    rp: *const f64,
    tol: f64,
) -> Outcome<()> {
    let n = x.len();
    for (code, name) in [(0, "YOnX"), (1, "XOnY"), (2, "Bisector"), (3, "Orthogonal")] {
        let want = case["bces"].get(name).ok_or("bces")?;
        let (mut p, mut c) = ([0.0; 2], [0.0; 4]);
        let mut st = RmUncertainBcesStats {
            mean_x: 0.0,
            mean_y: 0.0,
            intrinsic_variance: 0.0,
        };
        // SAFETY: arrays have the documented lengths.
        let status = {
            c!(rm_uncertain_fit_line_bces(
                x.as_ptr(),
                y.as_ptr(),
                sx.as_ptr(),
                sy.as_ptr(),
                rp,
                n,
                code,
                p.as_mut_ptr(),
                c.as_mut_ptr(),
                &raw mut st,
            ))
        };
        assert_eq!(status, RM_UNCERTAIN_OK);
        close(&p, &nums(&want["params"])?, tol);
        close(&c, &nums(&want["cov"])?, tol);
        close(
            &[st.intrinsic_variance],
            &[num(&want["intrinsic_variance"])?],
            tol,
        );
    }
    Ok(())
}

fn check_ml_and_fit(
    case: &Value,
    x: &[f64],
    y: &[f64],
    (sx, sy): (&[f64], &[f64]),
    rp: *const f64,
    tol: f64,
) -> Outcome<()> {
    let n = x.len();
    let want = &case["ml"];
    let (mut p, mut c) = ([0.0; 2], [0.0; 4]);
    let mut ml = RmUncertainLineScatterMlFit {
        intrinsic_sd: 0.0,
        intrinsic_variance: 0.0,
        intrinsic_variance_sd: 0.0,
        ln_likelihood: 0.0,
    };
    // SAFETY: arrays have the documented lengths.
    let status = {
        c!(rm_uncertain_fit_line_scatter_ml(
            x.as_ptr(),
            y.as_ptr(),
            sx.as_ptr(),
            sy.as_ptr(),
            rp,
            n,
            p.as_mut_ptr(),
            c.as_mut_ptr(),
            &raw mut ml,
        ))
    };
    assert_eq!(status, 0);
    close(&p, &[num(&want["a"])?, num(&want["b"])?], tol);
    close(&[ml.intrinsic_variance], &[num(&want["s"])?], tol);
    close(&[ml.ln_likelihood], &[num(&want["ln_likelihood"])?], tol);
    assert!(ml.intrinsic_variance_sd > 0.0);
    // The chi squared fit and the target form agree and hit the target.
    let mut fit = RmUncertainLineScatterFit {
        intrinsic_sd: 0.0,
        chi2: 0.0,
        dof: 0,
    };
    let mut fit2 = fit;
    let (mut p2, mut c2) = ([0.0; 2], [0.0; 4]);
    // SAFETY: arrays have the documented lengths.
    {
        assert_eq!(
            c!(rm_uncertain_fit_line_scatter(
                x.as_ptr(),
                y.as_ptr(),
                sx.as_ptr(),
                sy.as_ptr(),
                rp,
                n,
                p.as_mut_ptr(),
                c.as_mut_ptr(),
                &raw mut fit
            )),
            0
        );
        assert_eq!(
            c!(rm_uncertain_line_scatter_at_chi2(
                x.as_ptr(),
                y.as_ptr(),
                sx.as_ptr(),
                sy.as_ptr(),
                rp,
                n,
                f64::from(u32::try_from(n - 2)?),
                p2.as_mut_ptr(),
                c2.as_mut_ptr(),
                &raw mut fit2
            )),
            0
        );
    }
    assert_eq!(fit.dof, n - 2);
    assert_eq!(p, p2);
    assert_eq!(fit.intrinsic_sd.to_bits(), fit2.intrinsic_sd.to_bits());
    Ok(())
}

#[test]
fn replay_scatter_fixture_within_tolerance() -> Outcome<()> {
    let f = fixture("line_scatter.json")?;
    let tol = f["header"]["tolerance_rel"].as_f64().ok_or("tol")?;
    for case in f["cases"].as_array().ok_or("cases")? {
        let (x, y) = (nums(&case["x"])?, nums(&case["y"])?);
        let (sx, sy) = (nums(&case["sx"])?, nums(&case["sy"])?);
        let rho = if case["rho"].is_null() {
            None
        } else {
            Some(nums(&case["rho"])?)
        };
        let rp = rho.as_ref().map_or(core::ptr::null(), Vec::as_ptr);
        let n = x.len();
        check_bces(case, &x, &y, (&sx, &sy), rp, tol)?;
        let e = &case["eval"];
        let line = [num(&e["a"])?, num(&e["b"])?];
        let eps = num(&e["eps"])?;
        let (mut chi, mut ll) = (0.0, 0.0);
        // SAFETY: arrays have the documented lengths.
        {
            assert_eq!(
                c!(rm_uncertain_line_chi2(
                    x.as_ptr(),
                    y.as_ptr(),
                    sx.as_ptr(),
                    sy.as_ptr(),
                    rp,
                    n,
                    line.as_ptr(),
                    eps,
                    &raw mut chi
                )),
                0
            );
            assert_eq!(
                c!(rm_uncertain_line_ln_likelihood(
                    x.as_ptr(),
                    y.as_ptr(),
                    sx.as_ptr(),
                    sy.as_ptr(),
                    rp,
                    n,
                    line.as_ptr(),
                    eps,
                    &raw mut ll
                )),
                0
            );
        }
        close(&[chi], &[num(&e["chi2"])?], 1e-12);
        close(&[ll], &[num(&e["ln_likelihood"])?], 1e-12);
        check_ml_and_fit(case, &x, &y, (&sx, &sy), rp, tol)?;
    }
    Ok(())
}

#[test]
fn invalid_scatter_inputs_give_errors_and_keep_outputs() {
    let x = [0.0, 1.0, 2.0, 3.0];
    let y = [0.0, 1.0, 2.0, 3.0];
    let sx = [0.1; 4];
    let sy = [-1.0; 4]; // negative uncertainty
    let (mut p, mut c) = ([7.0; 2], [7.0; 4]);
    let mut st = RmUncertainBcesStats {
        mean_x: 0.0,
        mean_y: 0.0,
        intrinsic_variance: 0.0,
    };
    let mut fit = RmUncertainLineScatterFit {
        intrinsic_sd: 0.0,
        chi2: 0.0,
        dof: 0,
    };
    // SAFETY: arrays have the documented lengths.
    {
        let code = c!(rm_uncertain_fit_line_bces(
            x.as_ptr(),
            y.as_ptr(),
            sx.as_ptr(),
            sy.as_ptr(),
            core::ptr::null(),
            4,
            0,
            p.as_mut_ptr(),
            c.as_mut_ptr(),
            &raw mut st,
        ));
        assert_eq!(code, RM_UNCERTAIN_FIT_INVALID_UNCERTAINTY);
        assert_eq!((p, c), ([7.0; 2], [7.0; 4]));
        let code = c!(rm_uncertain_fit_line_bces(
            x.as_ptr(),
            y.as_ptr(),
            sx.as_ptr(),
            sx.as_ptr(),
            core::ptr::null(),
            4,
            9,
            p.as_mut_ptr(),
            c.as_mut_ptr(),
            &raw mut st,
        ));
        assert_eq!(code, RM_UNCERTAIN_DIMENSION_MISMATCH);
        let code = c!(rm_uncertain_fit_line_scatter(
            x.as_ptr(),
            y.as_ptr(),
            sx.as_ptr(),
            sy.as_ptr(),
            core::ptr::null(),
            4,
            p.as_mut_ptr(),
            c.as_mut_ptr(),
            &raw mut fit,
        ));
        assert_eq!(code, RM_UNCERTAIN_FIT_INVALID_UNCERTAINTY);
        let code = c!(rm_uncertain_fit_line_scatter(
            core::ptr::null(),
            y.as_ptr(),
            sx.as_ptr(),
            sy.as_ptr(),
            core::ptr::null(),
            4,
            p.as_mut_ptr(),
            c.as_mut_ptr(),
            &raw mut fit,
        ));
        assert_eq!(code, RM_UNCERTAIN_NULL_POINTER);
    }
}

fn check_chain(c: &Value, chain: &[f64], tol: f64) -> Outcome<()> {
    for (i, row) in c["chain"].as_array().ok_or("chain")?.iter().enumerate() {
        for (j, w) in nums(row)?.iter().enumerate() {
            let g = *chain.get(3 * i + j).ok_or("chain index")?;
            assert!(
                (g - w).abs() <= tol * w.abs().max(1.0),
                "sweep {i} item {j}"
            );
        }
    }
    Ok(())
}

#[test]
fn replay_bayes_chain_and_invalid_inputs() -> Outcome<()> {
    let f = fixture("line_bayes.json")?;
    let c = &f["chain"];
    let (x, y) = (nums(&c["x"])?, nums(&c["y"])?);
    let (sx, sy, rho) = (nums(&c["sx"])?, nums(&c["sy"])?, nums(&c["rho"])?);
    let upper: Vec<u8> = c["upper"]
        .as_array()
        .ok_or("upper")?
        .iter()
        .map(|b| u8::from(b.as_bool().unwrap_or(false)))
        .collect();
    let n = x.len();
    let o = RmUncertainLineBayesOptions {
        components: 3,
        burn_in: 0,
        samples: 50,
        thin: 1,
        seed: c["seed"].as_u64().ok_or("seed")?,
    };
    let mut wl = 0;
    // SAFETY: out is writable.
    let status = { c!(rm_uncertain_line_bayes_work_len(n, 3, &raw mut wl)) };
    assert_eq!(status, 0);
    assert_eq!(wl, 4 * n + 21);
    let mut work = vec![0.0; wl];
    let mut chain = vec![0.0; 150];
    let (mut p, mut cv) = ([0.0; 2], [0.0; 4]);
    let mut out = RmUncertainLineBayesFit {
        scatter_mean: 0.0,
        scatter_sd: 0.0,
        samples: 0,
    };
    // SAFETY: arrays have the documented lengths.
    let status = {
        c!(rm_uncertain_fit_line_bayes(
            x.as_ptr(),
            y.as_ptr(),
            sx.as_ptr(),
            sy.as_ptr(),
            rho.as_ptr(),
            upper.as_ptr(),
            n,
            &raw const o,
            work.as_mut_ptr(),
            wl,
            chain.as_mut_ptr(),
            150,
            p.as_mut_ptr(),
            cv.as_mut_ptr(),
            &raw mut out,
        ))
    };
    assert_eq!(status, 0);
    assert_eq!(out.samples, 50);
    let tol = f["tolerance_chain_rel"].as_f64().ok_or("tol")?;
    check_chain(c, &chain, tol)?;
    // A work buffer that is too short gives status 16 and no output.
    let before = out;
    let mut short = vec![0.0; 3];
    // SAFETY: arrays have the documented lengths.
    let status = {
        c!(rm_uncertain_fit_line_bayes(
            x.as_ptr(),
            y.as_ptr(),
            sx.as_ptr(),
            sy.as_ptr(),
            rho.as_ptr(),
            upper.as_ptr(),
            n,
            &raw const o,
            short.as_mut_ptr(),
            3,
            core::ptr::null_mut(),
            0,
            p.as_mut_ptr(),
            cv.as_mut_ptr(),
            &raw mut out,
        ))
    };
    assert_eq!(status, RM_UNCERTAIN_FIT_WORK_TOO_SMALL);
    assert_eq!(out, before);
    Ok(())
}
