//! Bayesian line fit: replay of `tests/fixtures/line_bayes.json` (made by
//! `tools/oracle/gen_line_bayes.py`), the closed-form posterior of exact data, and invalid inputs.
#![cfg(feature = "alloc")]
use ricemath_uncertain::fit::FitError;
use ricemath_uncertain::line_bayes::{
    LineBayesData, LineBayesFit, LineBayesOptions, fit_line_bayes, line_bayes_work_len,
};
use serde_json::Value;

fn fixture() -> Value {
    let path = format!(
        "{}/tests/fixtures/line_bayes.json",
        env!("CARGO_MANIFEST_DIR")
    );
    serde_json::from_str(&std::fs::read_to_string(path).expect("fixture")).expect("json")
}

fn nums(v: &Value) -> Vec<f64> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|a| a.as_f64().unwrap())
        .collect()
}

fn bools(v: &Value) -> Vec<bool> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|a| a.as_bool().unwrap())
        .collect()
}

type Run = ([f64; 2], [f64; 4], LineBayesFit);

fn run(
    d: &LineBayesData<'_>,
    o: &LineBayesOptions,
    chain: Option<&mut [f64]>,
) -> Result<Run, FitError> {
    let mut work = vec![0.0; line_bayes_work_len(d.x.len(), o.components)];
    let (mut p, mut c) = ([0.0; 2], [0.0; 4]);
    let fit = fit_line_bayes(d, o, &mut work, chain, &mut p, &mut c)?;
    Ok((p, c, fit))
}

#[test]
fn work_len_is_four_n_plus_seven_k() {
    assert_eq!(line_bayes_work_len(10, 3), 61);
    assert_eq!(line_bayes_work_len(0, 1), 7);
}

#[test]
fn first_fifty_sweeps_agree_with_the_independent_generator() {
    let f = fixture();
    let c = &f["chain"];
    let (x, y, sx, sy) = (nums(&c["x"]), nums(&c["y"]), nums(&c["sx"]), nums(&c["sy"]));
    let (rho, ul) = (nums(&c["rho"]), bools(&c["upper"]));
    let data = LineBayesData {
        x: &x,
        y: &y,
        sx: &sx,
        sy: &sy,
        rho: Some(&rho),
        upper_limit: Some(&ul),
    };
    let o = LineBayesOptions {
        components: 3,
        burn_in: 0,
        samples: 50,
        thin: 1,
        seed: c["seed"].as_u64().unwrap(),
    };
    let mut got = vec![0.0; 150];
    run(&data, &o, Some(&mut got)).unwrap();
    let tol = f["tolerance_chain_rel"].as_f64().unwrap();
    for (i, row) in c["chain"].as_array().unwrap().iter().enumerate() {
        for (j, w) in nums(row).iter().enumerate() {
            let g = got[3 * i + j];
            assert!(
                (g - w).abs() <= tol * w.abs().max(1.0),
                "sweep {i} item {j}: {g} vs {w}"
            );
        }
    }
}

#[test]
fn exact_data_have_the_closed_form_posterior() {
    let f = fixture();
    let c = &f["closed"];
    let (x, y) = (nums(&c["x"]), nums(&c["y"]));
    let n = x.len();
    let zero = vec![0.0; n];
    let data = LineBayesData {
        x: &x,
        y: &y,
        sx: &zero,
        sy: &zero,
        rho: None,
        upper_limit: None,
    };
    let (slope, var, s2) = (
        c["slope_mean"].as_f64().unwrap(),
        c["slope_var"].as_f64().unwrap(),
        c["sigma2_mean"].as_f64().unwrap(),
    );
    let (mut mb, mut vb, mut ms) = (0.0, 0.0, 0.0);
    let seeds = [1_u64, 2, 3, 4];
    for &seed in &seeds {
        let o = LineBayesOptions {
            burn_in: 200,
            samples: 6000,
            seed,
            ..LineBayesOptions::default()
        };
        let mut ch = vec![0.0; 3 * o.samples];
        let (p, cv, _) = run(&data, &o, Some(&mut ch)).unwrap();
        mb += p[1] / 4.0;
        vb += cv[3] / 4.0;
        ms += ch.chunks(3).map(|r| r[2]).sum::<f64>() / 6000.0 / 4.0;
    }
    assert!(
        (mb - slope).abs() <= 0.05 * var.sqrt(),
        "slope {mb} vs {slope}"
    );
    assert!((vb / var - 1.0).abs() <= 0.1, "variance {vb} vs {var}");
    assert!((ms / s2 - 1.0).abs() <= 0.04, "sigma2 {ms} vs {s2}");
}

#[test]
fn upper_limits_agree_with_the_grid_posterior() {
    let f = fixture();
    let g = &f["grid"];
    let (x, y, sy, ul) = (
        nums(&g["x"]),
        nums(&g["y"]),
        nums(&g["sy"]),
        bools(&g["upper"]),
    );
    let zero = vec![0.0; x.len()];
    let data = LineBayesData {
        x: &x,
        y: &y,
        sx: &zero,
        sy: &sy,
        rho: None,
        upper_limit: Some(&ul),
    };
    let (mut a, mut b, mut s) = ([0.0; 3], [0.0; 3], [0.0; 2]);
    let seeds = [11_u64, 12, 13];
    for &seed in &seeds {
        let o = LineBayesOptions {
            burn_in: 1000,
            samples: 20000,
            seed,
            ..LineBayesOptions::default()
        };
        let (p, c, fit) = run(&data, &o, None).unwrap();
        a[0] += p[0] / 3.0;
        a[1] += c[0].sqrt() / 3.0;
        b[0] += p[1] / 3.0;
        b[1] += c[3].sqrt() / 3.0;
        s[0] += fit.scatter_mean / 3.0;
        s[1] += fit.scatter_sd / 3.0;
    }
    let want = |k: &str| nums(&g[k]);
    let (wa, wb, ws) = (want("alpha"), want("beta"), want("sigma"));
    assert!(
        (a[0] - wa[0]).abs() <= 0.1 * wa[1],
        "alpha {} vs {}",
        a[0],
        wa[0]
    );
    assert!(
        (a[1] / wa[1] - 1.0).abs() <= 0.1,
        "alpha sd {} vs {}",
        a[1],
        wa[1]
    );
    assert!(
        (b[0] - wb[0]).abs() <= 0.1 * wb[1],
        "beta {} vs {}",
        b[0],
        wb[0]
    );
    assert!(
        (b[1] / wb[1] - 1.0).abs() <= 0.1,
        "beta sd {} vs {}",
        b[1],
        wb[1]
    );
    assert!(
        (s[0] - ws[0]).abs() <= 0.15 * ws[1],
        "sigma {} vs {}",
        s[0],
        ws[0]
    );
    assert!(
        (s[1] / ws[1] - 1.0).abs() <= 0.15,
        "sigma sd {} vs {}",
        s[1],
        ws[1]
    );
}

fn small() -> (Vec<f64>, Vec<f64>) {
    let x: Vec<f64> = (0..8).map(f64::from).collect();
    let y: Vec<f64> = x
        .iter()
        .map(|v| 1.0 + 2.0 * v + 0.3 * (v * 1.7).sin())
        .collect();
    (x, y)
}

#[test]
fn same_seed_same_bits_and_other_seed_differs() {
    let (x, y) = small();
    let (sx, sy) = (vec![0.1; 8], vec![0.2; 8]);
    let data = LineBayesData {
        x: &x,
        y: &y,
        sx: &sx,
        sy: &sy,
        rho: None,
        upper_limit: None,
    };
    let mk = |seed| LineBayesOptions {
        burn_in: 50,
        samples: 100,
        seed,
        ..LineBayesOptions::default()
    };
    let r1 = run(&data, &mk(5), None).unwrap();
    let r2 = run(&data, &mk(5), None).unwrap();
    let r3 = run(&data, &mk(6), None).unwrap();
    assert_eq!(r1.0.map(f64::to_bits), r2.0.map(f64::to_bits));
    assert_eq!(r1.2.scatter_sd.to_bits(), r2.2.scatter_sd.to_bits());
    assert_ne!(r1.0[1].to_bits(), r3.0[1].to_bits());
}

#[test]
fn thin_keeps_every_thin_th_sweep() {
    let (x, y) = small();
    let (sx, sy) = (vec![0.1; 8], vec![0.2; 8]);
    let data = LineBayesData {
        x: &x,
        y: &y,
        sx: &sx,
        sy: &sy,
        rho: None,
        upper_limit: None,
    };
    let base = LineBayesOptions {
        components: 2,
        burn_in: 3,
        samples: 4,
        thin: 1,
        seed: 9,
    };
    let mut all = [0.0; 3 * 4 * 2];
    let thin = LineBayesOptions {
        thin: 2,
        samples: 4,
        ..base
    };
    run(&data, &thin, Some(&mut all[..12])).unwrap();
    let long = LineBayesOptions { samples: 8, ..base };
    let mut ref_chain = vec![0.0; 24];
    run(&data, &long, Some(&mut ref_chain)).unwrap();
    // The thinned chain keeps sweeps 2, 4, 6, 8 (one based) of the kept sweeps.
    for k in 0..4 {
        assert_eq!(all[3 * k].to_bits(), ref_chain[3 * (2 * k + 1)].to_bits());
    }
}

#[test]
fn invalid_inputs_give_errors() {
    let (x, y) = small();
    let (sx, sy) = (vec![0.1; 8], vec![0.2; 8]);
    let o = LineBayesOptions {
        burn_in: 5,
        samples: 10,
        ..LineBayesOptions::default()
    };
    let ok = |d: &LineBayesData<'_>, o: &LineBayesOptions| run(d, o, None).err();
    let base = LineBayesData {
        x: &x,
        y: &y,
        sx: &sx,
        sy: &sy,
        rho: None,
        upper_limit: None,
    };
    assert_eq!(ok(&base, &o), None);
    assert_eq!(
        ok(&LineBayesData { y: &y[..7], ..base }, &o),
        Some(FitError::DimensionMismatch)
    );
    assert_eq!(
        ok(
            &LineBayesData {
                x: &x[..4],
                y: &y[..4],
                sx: &sx[..4],
                sy: &sy[..4],
                ..base
            },
            &o
        ),
        Some(FitError::TooFewPoints)
    );
    for bad in [
        LineBayesOptions { components: 0, ..o },
        LineBayesOptions { thin: 0, ..o },
        LineBayesOptions { samples: 1, ..o },
    ] {
        assert_eq!(ok(&base, &bad), Some(FitError::NoDegreesOfFreedom));
    }
    let mut xn = x.clone();
    xn[0] = f64::NAN;
    assert_eq!(
        ok(&LineBayesData { x: &xn, ..base }, &o),
        Some(FitError::NonFinite)
    );
}

#[test]
fn invalid_inputs_give_errors_for_values_and_limits() {
    let (x, y) = small();
    let (sx, sy) = (vec![0.1; 8], vec![0.2; 8]);
    let o = LineBayesOptions {
        burn_in: 5,
        samples: 10,
        ..LineBayesOptions::default()
    };
    let ok = |d: &LineBayesData<'_>, o: &LineBayesOptions| run(d, o, None).err();
    let base = LineBayesData {
        x: &x,
        y: &y,
        sx: &sx,
        sy: &sy,
        rho: None,
        upper_limit: None,
    };
    let neg = vec![-0.1; 8];
    assert_eq!(
        ok(&LineBayesData { sx: &neg, ..base }, &o),
        Some(FitError::InvalidUncertainty)
    );
    let bad_rho = vec![1.0; 8];
    assert_eq!(
        ok(
            &LineBayesData {
                rho: Some(&bad_rho),
                ..base
            },
            &o
        ),
        Some(FitError::InvalidUncertainty)
    );
    let mut ul = vec![false; 8];
    ul[7] = true;
    let zero = vec![0.0; 8];
    assert_eq!(
        ok(
            &LineBayesData {
                sy: &zero,
                upper_limit: Some(&ul),
                ..base
            },
            &o
        ),
        Some(FitError::InvalidUncertainty)
    );
    let rho = vec![0.2; 8];
    assert_eq!(
        ok(
            &LineBayesData {
                rho: Some(&rho),
                upper_limit: Some(&ul),
                ..base
            },
            &o
        ),
        Some(FitError::InvalidUncertainty)
    );
    let many = vec![true; 8];
    assert_eq!(
        ok(
            &LineBayesData {
                upper_limit: Some(&many),
                ..base
            },
            &o
        ),
        Some(FitError::TooFewPoints)
    );
}

#[test]
fn short_work_or_chain_slice_gives_an_error() {
    let (x, y) = small();
    let (sx, sy) = (vec![0.1; 8], vec![0.2; 8]);
    let data = LineBayesData {
        x: &x,
        y: &y,
        sx: &sx,
        sy: &sy,
        rho: None,
        upper_limit: None,
    };
    let o = LineBayesOptions {
        burn_in: 5,
        samples: 10,
        ..LineBayesOptions::default()
    };
    let (mut p, mut c) = ([0.0; 2], [0.0; 4]);
    let mut work = vec![0.0; line_bayes_work_len(8, 3) - 1];
    assert_eq!(
        fit_line_bayes(&data, &o, &mut work, None, &mut p, &mut c).err(),
        Some(FitError::WorkTooSmall)
    );
    let mut work = vec![0.0; line_bayes_work_len(8, 3)];
    let mut short = vec![0.0; 29];
    assert_eq!(
        fit_line_bayes(&data, &o, &mut work, Some(&mut short), &mut p, &mut c).err(),
        Some(FitError::WorkTooSmall)
    );
}
