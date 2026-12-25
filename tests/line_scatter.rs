//! Line fits with intrinsic scatter: replay of `tests/fixtures/line_scatter.json` (made by
//! `tools/oracle/gen_line_scatter.py`), the invariances of the methods, and invalid inputs.
#![cfg(feature = "alloc")]
use ricemath_uncertain::fit::{FitError, fit_line_york};
use ricemath_uncertain::line_scatter::{
    BcesLine, fit_line_bces, fit_line_scatter, fit_line_scatter_ml, line_chi2, line_ln_likelihood,
    line_scatter_at_chi2,
};
use serde_json::Value;

fn fixture() -> Value {
    let path = format!(
        "{}/tests/fixtures/line_scatter.json",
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

fn strs(v: &Value) -> Vec<f64> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|a| a.as_str().unwrap().parse().unwrap())
        .collect()
}

fn s(v: &Value) -> f64 {
    v.as_str().unwrap().parse().unwrap()
}

fn close(got: &[f64], want: &[f64], tol: f64) {
    let scale = want.iter().fold(0.0_f64, |m, w| m.max(w.abs()));
    for (g, w) in got.iter().zip(want) {
        assert!((g - w).abs() <= tol * scale, "got {g} want {w}");
    }
}

struct Data {
    x: Vec<f64>,
    y: Vec<f64>,
    sx: Vec<f64>,
    sy: Vec<f64>,
    rho: Option<Vec<f64>>,
}

fn data(case: &Value) -> Data {
    Data {
        x: nums(&case["x"]),
        y: nums(&case["y"]),
        sx: nums(&case["sx"]),
        sy: nums(&case["sy"]),
        rho: case["rho"].as_array().map(|_| nums(&case["rho"])),
    }
}

fn bces(d: &Data, line: BcesLine) -> ([f64; 2], [f64; 4], f64) {
    let (mut p, mut c) = ([0.0; 2], [0.0; 4]);
    let st = fit_line_bces(
        &d.x,
        &d.y,
        &d.sx,
        &d.sy,
        d.rho.as_deref(),
        line,
        &mut p,
        &mut c,
    )
    .unwrap();
    (p, c, st.intrinsic_variance)
}

const LINES: [(&str, BcesLine); 4] = [
    ("YOnX", BcesLine::YOnX),
    ("XOnY", BcesLine::XOnY),
    ("Bisector", BcesLine::Bisector),
    ("Orthogonal", BcesLine::Orthogonal),
];

#[test]
fn replay_bces_chi2_likelihood_and_maximum() {
    let f = fixture();
    let tol = f["header"]["tolerance_rel"].as_f64().unwrap();
    for case in f["cases"].as_array().unwrap() {
        let d = data(case);
        for (name, line) in LINES {
            let want = &case["bces"][name];
            let (p, c, iv) = bces(&d, line);
            close(&p, &strs(&want["params"]), tol);
            close(&c, &strs(&want["cov"]), tol);
            close(&[iv], &[s(&want["intrinsic_variance"])], tol);
        }
        let e = &case["eval"];
        let (a, b, eps) = (
            e["a"].as_f64().unwrap(),
            e["b"].as_f64().unwrap(),
            e["eps"].as_f64().unwrap(),
        );
        let r = d.rho.as_deref();
        let chi = line_chi2(&d.x, &d.y, &d.sx, &d.sy, r, &[a, b], eps).unwrap();
        close(&[chi], &[s(&e["chi2"])], 1e-12);
        let ll = line_ln_likelihood(&d.x, &d.y, &d.sx, &d.sy, r, &[a, b], eps).unwrap();
        close(&[ll], &[s(&e["ln_likelihood"])], 1e-12);
        let (mut p, mut c) = ([0.0; 2], [0.0; 4]);
        let m = fit_line_scatter_ml(&d.x, &d.y, &d.sx, &d.sy, r, &mut p, &mut c).unwrap();
        let want = &case["ml"];
        close(&p, &[s(&want["a"]), s(&want["b"])], tol);
        close(&[m.intrinsic_variance], &[s(&want["s"])], tol);
        close(&[m.ln_likelihood], &[s(&want["ln_likelihood"])], tol);
        assert!(m.intrinsic_variance_sd.unwrap() > 0.0);
    }
}

fn as_f64(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap())
}

fn first() -> Data {
    data(&fixture()["cases"][1])
}

#[test]
fn bces_lines_coincide_without_errors_and_scatter() {
    let x: Vec<f64> = (0..8).map(f64::from).collect();
    let y: Vec<f64> = x.iter().map(|v| 1.0 + 2.0 * v).collect();
    let z = vec![0.0; 8];
    let mut slopes = Vec::new();
    for (_, line) in LINES {
        let (mut p, mut c) = ([0.0; 2], [0.0; 4]);
        fit_line_bces(&x, &y, &z, &z, None, line, &mut p, &mut c).unwrap();
        slopes.push(p);
    }
    for p in &slopes {
        assert!((p[0] - 1.0).abs() < 1e-10 && (p[1] - 2.0).abs() < 1e-10);
    }
}

#[test]
fn bces_exchange_of_x_and_y_inverts_slopes() {
    let d = first();
    let sw = Data {
        x: d.y.clone(),
        y: d.x.clone(),
        sx: d.sy.clone(),
        sy: d.sx.clone(),
        rho: d.rho.clone(),
    };
    let inv = |a: BcesLine, b: BcesLine| {
        let (p, ..) = bces(&d, a);
        let (q, ..) = bces(&sw, b);
        assert!((p[1] * q[1] - 1.0).abs() < 1e-9, "{a:?}: {} {}", p[1], q[1]);
    };
    inv(BcesLine::YOnX, BcesLine::XOnY);
    inv(BcesLine::XOnY, BcesLine::YOnX);
    inv(BcesLine::Bisector, BcesLine::Bisector);
    inv(BcesLine::Orthogonal, BcesLine::Orthogonal);
}

#[test]
fn bces_sign_change_of_y() {
    let d = first();
    let n = Data {
        y: d.y.iter().map(|v| -v).collect(),
        rho: d.rho.as_ref().map(|r| r.iter().map(|v| -v).collect()),
        ..first()
    };
    for (_, line) in LINES {
        let (p, c, _) = bces(&d, line);
        let (q, e, _) = bces(&n, line);
        assert!((p[0] + q[0]).abs() < 1e-9 && (p[1] + q[1]).abs() < 1e-9);
        close(&e, &c, 1e-9);
    }
}

#[test]
fn bces_negative_slope_variance_uses_absolute_value() {
    // The sign change of y gives a negative slope; the variance must keep its value, which
    // holds only when the derivative factors of the orthogonal line use |b4|.
    let d = first();
    let n = Data {
        y: d.y.iter().map(|v| -v).collect(),
        rho: None,
        ..first()
    };
    let m = Data {
        rho: None,
        ..first()
    };
    let (p, c, _) = bces(&m, BcesLine::Orthogonal);
    let (q, e, _) = bces(&n, BcesLine::Orthogonal);
    assert!(q[1] < 0.0 && p[1] > 0.0);
    close(&e, &c, 1e-9);
}

#[test]
fn scatter_at_zero_equals_york_and_chi2_is_dof() {
    let d = first();
    let r = d.rho.as_deref();
    let (mut p0, mut c0) = ([0.0; 2], [0.0; 4]);
    let st = fit_line_york(&d.x, &d.y, &d.sx, &d.sy, r, false, &mut p0, &mut c0).unwrap();
    let (mut p, mut c) = ([0.0; 2], [0.0; 4]);
    let big =
        line_scatter_at_chi2(&d.x, &d.y, &d.sx, &d.sy, r, st.chi2 * 2.0, &mut p, &mut c).unwrap();
    assert_eq!(big.intrinsic_sd, 0.0);
    assert_eq!((p, c), (p0, c0));
    let nu = d.x.len() - 2;
    let fit =
        line_scatter_at_chi2(&d.x, &d.y, &d.sx, &d.sy, r, as_f64(nu), &mut p, &mut c).unwrap();
    assert!(fit.intrinsic_sd > 0.0 && fit.dof == nu);
    let chi = line_chi2(&d.x, &d.y, &d.sx, &d.sy, r, &p, fit.intrinsic_sd).unwrap();
    assert!((chi - as_f64(nu)).abs() < 1e-8, "{chi}");
}

#[test]
fn equal_sy_without_x_error_gives_least_squares() {
    let d = first();
    let n = d.x.len();
    let sx = vec![0.0; n];
    let sy = vec![0.5; n];
    let nf = as_f64(n);
    let (xm, ym) = (d.x.iter().sum::<f64>() / nf, d.y.iter().sum::<f64>() / nf);
    let sxx: f64 = d.x.iter().map(|v| (v - xm).powi(2)).sum();
    let b =
        d.x.iter()
            .zip(&d.y)
            .map(|(u, v)| (u - xm) * (v - ym))
            .sum::<f64>()
            / sxx;
    let a = ym - b * xm;
    let rss: f64 =
        d.x.iter()
            .zip(&d.y)
            .map(|(u, v)| (v - a - b * u).powi(2))
            .sum();
    let (mut p, mut c) = ([0.0; 2], [0.0; 4]);
    let fit = line_scatter_at_chi2(&d.x, &d.y, &sx, &sy, None, nf - 2.0, &mut p, &mut c).unwrap();
    assert!((p[0] - a).abs() < 1e-8 && (p[1] - b).abs() < 1e-8);
    let total = fit.intrinsic_sd.powi(2) + 0.25;
    assert!((total - rss / (nf - 2.0)).abs() < 1e-8);
    let m = fit_line_scatter_ml(&d.x, &d.y, &sx, &sy, None, &mut p, &mut c).unwrap();
    assert!((p[0] - a).abs() < 1e-7 && (p[1] - b).abs() < 1e-7);
    assert!((m.intrinsic_variance + 0.25 - rss / nf).abs() < 1e-7);
}

#[test]
fn ml_point_is_a_local_maximum() {
    let d = first();
    let r = d.rho.as_deref();
    let (mut p, mut c) = ([0.0; 2], [0.0; 4]);
    let m = fit_line_scatter_ml(&d.x, &d.y, &d.sx, &d.sy, r, &mut p, &mut c).unwrap();
    let at = |a: f64, b: f64, sd: f64| {
        line_ln_likelihood(&d.x, &d.y, &d.sx, &d.sy, r, &[a, b], sd).unwrap()
    };
    let best = at(p[0], p[1], m.intrinsic_sd);
    assert!((best - m.ln_likelihood).abs() < 1e-9);
    let sd = m.intrinsic_sd;
    for (da, db, ds) in [
        (1e-3, 0.0, 0.0),
        (-1e-3, 0.0, 0.0),
        (0.0, 1e-3, 0.0),
        (0.0, -1e-3, 0.0),
        (0.0, 0.0, 1e-3),
        (0.0, 0.0, -1e-3),
    ] {
        assert!(at(p[0] + da, p[1] + db, sd + ds) <= best + 1e-12);
    }
}

#[test]
fn invalid_inputs_give_errors() {
    let d = first();
    let n = d.x.len();
    let b = |x: &[f64], y: &[f64], sx: &[f64], sy: &[f64], rho: Option<&[f64]>| {
        fit_line_bces(
            x,
            y,
            sx,
            sy,
            rho,
            BcesLine::YOnX,
            &mut [0.0; 2],
            &mut [0.0; 4],
        )
        .err()
    };
    assert_eq!(
        b(&d.x[..2], &d.y[..2], &d.sx[..2], &d.sy[..2], None),
        Some(FitError::TooFewPoints)
    );
    assert_eq!(
        b(&d.x, &d.y[..n - 1], &d.sx, &d.sy, None),
        Some(FitError::DimensionMismatch)
    );
    let mut bad = d.sx.clone();
    bad[0] = -1.0;
    assert_eq!(
        b(&d.x, &d.y, &bad, &d.sy, None),
        Some(FitError::InvalidUncertainty)
    );
    let mut nan = d.y.clone();
    nan[0] = f64::NAN;
    assert_eq!(b(&d.x, &nan, &d.sx, &d.sy, None), Some(FitError::NonFinite));
    assert_eq!(
        b(&d.x, &d.y, &d.sx, &d.sy, Some(&vec![1.0; n])),
        Some(FitError::InvalidUncertainty)
    );
    // All x equal: the corrected variance is not above 0.
    assert_eq!(
        b(&vec![1.0; n], &d.y, &vec![0.0; n], &d.sy, None),
        Some(FitError::Singular)
    );
}

#[test]
fn invalid_inputs_give_errors_for_chi2_and_scatter() {
    let d = first();
    let r = d.rho.as_deref();
    let (mut p, mut c) = ([0.0; 2], [0.0; 4]);
    let n = d.x.len();
    // chi2 and likelihood: negative scatter, non-finite parameter, zero sy.
    assert_eq!(
        line_chi2(&d.x, &d.y, &d.sx, &d.sy, r, &[0.0, 1.0], -1.0),
        Err(FitError::InvalidUncertainty)
    );
    assert_eq!(
        line_chi2(&d.x, &d.y, &d.sx, &d.sy, r, &[f64::NAN, 1.0], 0.0),
        Err(FitError::NonFinite)
    );
    assert_eq!(
        line_ln_likelihood(&d.x, &d.y, &d.sx, &vec![0.0; n], r, &[0.0, 1.0], 0.0),
        Err(FitError::InvalidUncertainty)
    );
    // scatter at chi2: target not above 0, too few points.
    for t in [0.0, -1.0, f64::NAN] {
        assert_eq!(
            line_scatter_at_chi2(&d.x, &d.y, &d.sx, &d.sy, r, t, &mut p, &mut c),
            Err(FitError::InvalidUncertainty)
        );
    }
    assert_eq!(
        line_scatter_at_chi2(
            &d.x[..2],
            &d.y[..2],
            &d.sx[..2],
            &d.sy[..2],
            None,
            1.0,
            &mut p,
            &mut c
        ),
        Err(FitError::TooFewPoints)
    );
    // maximum likelihood needs 4 points.
    assert_eq!(
        fit_line_scatter_ml(
            &d.x[..3],
            &d.y[..3],
            &d.sx[..3],
            &d.sy[..3],
            None,
            &mut p,
            &mut c
        ),
        Err(FitError::TooFewPoints)
    );
}

/// Given scatter data, when `fit_line_scatter` runs, then the reduced chi squared is 1 and the
/// result equals `line_scatter_at_chi2` with the target `n - 2`; fewer than 3 points fail.
#[test]
fn scatter_reduced_chi2_is_one() {
    let x = [0.0, 1.0, 2.0, 3.0, 4.0, 5.0];
    let y = [0.3, 1.4, 1.6, 3.5, 3.4, 5.4];
    let (sx, sy) = ([0.0; 6], [0.1; 6]);
    let (mut p, mut c) = ([0.0; 2], [0.0; 4]);
    let f = fit_line_scatter(&x, &y, &sx, &sy, None, &mut p, &mut c).unwrap();
    let (mut p2, mut c2) = ([0.0; 2], [0.0; 4]);
    let g = line_scatter_at_chi2(&x, &y, &sx, &sy, None, 4.0, &mut p2, &mut c2).unwrap();
    assert!(f.intrinsic_sd > 0.0 && (f.chi2 - 4.0).abs() < 1e-6 && f.dof == 4);
    assert_eq!(f.intrinsic_sd.to_bits(), g.intrinsic_sd.to_bits());
    assert_eq!(p, p2);
    let r = fit_line_scatter(&x[..2], &y[..2], &sx[..2], &sy[..2], None, &mut p, &mut c);
    assert!(r.is_err());
}
