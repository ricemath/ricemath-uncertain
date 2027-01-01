//! The plain calls and their results do not change: `tests/data/plain_api.tsv` has each call and its result.
//! `{:?}` of a float is the shortest text that gives the same bits. The gate runs this test on x86-64 and on
//! ARM64, so the file also proves the same bits on both. After a wanted change run it with `WRITE_PINS=1`.
//!
//! Names of the C header that have no Rust call here (see `tests/api_names.rs`):
// not here: exact_i64: exact integer results are compared bit for bit in tests/whole_numbers.rs
// not here: free: the C handle is released by the C library only
// not here: status_name: gives a text for a C status code
// not here: version: the constant `VERSION` is a text
// not here: derivative: the Rust call is `derivatives`, pinned below
// not here: parse: `parse_uncertain` gives a text pair, pinned below
// not here: combine_work_len: `work_len_correlated`, pinned below
// not here: fit_work_len_gls: `work_len_gls`, pinned below
// not here: fit_work_len_normal: `work_len_normal`, pinned below
// not here: agrees_with: `McResult` needs the feature mc; compared in tests/mc.rs
// not here: monte_carlo: needs the feature mc; fixed-seed bits are compared in tests/mc.rs
#![cfg(feature = "alloc")]

use core::fmt::Debug;
use core::ops::{Add, Div, Mul, Neg, Sub};
use ricemath_uncertain::Fraction;
use ricemath_uncertain::combine::{
    agrees_within, weighted_mean, weighted_mean_correlated, weighted_mean_of, weighted_mean_scaled,
    weights_of_mean, work_len_correlated,
};
use ricemath_uncertain::fit::{
    fit_gls, fit_line_weighted, fit_line_york, fit_linear_model, fit_parameters, fit_polynomial,
    line_predict, work_len_gls, work_len_normal,
};
use ricemath_uncertain::format::{
    FormatOptions, ParseOptions, format_uncertain, format_uncertain_f32, parse_uncertain,
    write_uncertain,
};
use ricemath_uncertain::line_bayes::{
    LineBayesData, LineBayesOptions, fit_line_bayes, line_bayes_work_len,
};
use ricemath_uncertain::line_scatter::{
    BcesLine, fit_line_bces, fit_line_scatter, fit_line_scatter_ml, line_chi2, line_ln_likelihood,
    line_scatter_at_chi2,
};
use ricemath_uncertain::ratio::{ratio_interval, ratio_interval_of, ratio_interval_of_n};
use ricemath_uncertain::*;
use std::collections::BTreeMap;

/// The call as text, and its result. A buffer that the call fills is a part of the result.
macro_rules! pins {
    ($($call:expr;)+) => { [$((stringify!($call), text(&$call))),+] };
}

fn text(value: &impl Debug) -> String {
    format!("{value:?}")
}

/// Runs a call that fills `out`, and returns both.
fn with<T: Clone, R>(out: &[T], call: impl FnOnce(&mut [T]) -> R) -> (R, Vec<T>) {
    let mut out = out.to_vec();
    (call(&mut out), out)
}

/// The nominal value, the deviation and the derivatives (the id of a variable is not a result).
fn u(value: &Uncertain) -> (f64, f64, Vec<f64>) {
    let derivatives = value.derivatives().map(|(_, d)| d).collect();
    (value.nominal(), value.std_dev(), derivatives)
}

fn table(text: &str) -> BTreeMap<String, String> {
    text.lines()
        .filter_map(|line| line.split_once('\t'))
        .map(|(call, result)| (call.to_string(), result.to_string()))
        .collect()
}

/// The calls of `old` that are absent or have another result in `new`. A new call is not a change.
fn changes(old: &str, new: &str) -> Vec<String> {
    let new = table(new);
    table(old)
        .into_iter()
        .filter(|(call, result)| new.get(call) != Some(result))
        .map(|(call, result)| format!("{call}: was {result}, is {:?}", new.get(&call)))
        .collect()
}

const X: [f64; 6] = [0.31, 1.27, 2.43, 3.19, 4.61, 5.37];
const Y: [f64; 6] = [1.93, 3.41, 5.87, 7.12, 9.96, 11.03];
const SX: [f64; 6] = [0.11, 0.07, 0.13, 0.09, 0.12, 0.08];
const SY: [f64; 6] = [0.21, 0.17, 0.26, 0.19, 0.23, 0.18];
const RHO: [f64; 6] = [0.12, -0.21, 0.07, 0.31, -0.17, 0.02];

fn va() -> Uncertain {
    Uncertain::new(2.713, 0.0371).unwrap()
}

fn vb() -> Uncertain {
    Uncertain::new(0.8123, 0.0217).unwrap()
}

fn vc() -> Uncertain {
    Uncertain::new(-1.937, 0.0613).unwrap()
}

/// A fit that fills the parameters and the covariance of a line.
fn line(call: impl FnOnce(&mut [f64; 2], &mut [f64; 4]) -> String) -> (String, [f64; 2], [f64; 4]) {
    let (mut p, mut c) = ([0.0; 2], [0.0; 4]);
    (call(&mut p, &mut c), p, c)
}

fn unary_calls() -> Vec<(&'static str, String)> {
    let a = va();
    let m = Uncertain::new(0.4137, 0.0123).unwrap();
    let g = Uncertain::new(1.7311, 0.0419).unwrap();
    pins! {
        u(&a.exp());
        u(&a.exp2());
        u(&m.exp_m1());
        u(&a.ln());
        u(&m.ln_1p());
        u(&a.log10());
        u(&a.log2());
        u(&a.sqrt());
        u(&a.cbrt());
        u(&a.sin());
        u(&a.cos());
        u(&a.tan());
        u(&m.asin());
        u(&m.acos());
        u(&a.atan());
        u(&a.sinh());
        u(&a.cosh());
        u(&m.tanh());
        u(&a.asinh());
        u(&g.acosh());
        u(&m.atanh());
        u(&vc().abs());
        u(&a.log(7.3));
        u(&a.powi(5));
        u(&a.powf(2.37));
        u(&Neg::neg(&vc()));
        u(&erf(&m));
        u(&erfc(&m));
        u(&gamma(&g));
        u(&Clone::clone(&a));
        u(&Uncertain::exact(1.000_000_000_1));
        u(&Uncertain::new(3.1417, 0.00271).unwrap());
        (a.nominal(), a.std_dev(), a.variance());
        a.derivatives().len();
    }
    .to_vec()
}

fn binary_calls() -> Vec<(&'static str, String)> {
    let (a, b, c) = (va(), vb(), vc());
    let correlated =
        correlated_values(&[1.37, 2.91], &[vec![0.0411, 0.0113], vec![0.0113, 0.0529]]).unwrap();
    pins! {
        u(&Add::add(&a, &b));
        u(&Sub::sub(&a, &b));
        u(&Mul::mul(&a, &b));
        u(&Div::div(&a, &b));
        u(&a.pow(&b));
        u(&a.atan2(&c));
        u(&a.hypot(&c));
        covariance(&a, &b);
        covariance(&a, &Add::add(&a, &b));
        correlation(&a, &Add::add(&a, &c));
        covariance_matrix(&[a.clone(), Add::add(&a, &b), Mul::mul(&b, &c)]);
        correlated.iter().map(u).collect::<Vec<_>>();
        correlation(&correlated[0], &correlated[1]);
        UncertainN::<f64, 2>::input(0, 2.713, 0.0371).map(|x| (x.nominal(), x.std_dev(), *x.derivatives()));
        UncertainN::<f32, 2>::input(1, 2.713, 0.0371).map(|x| (x.nominal(), x.variance()));
        UncertainN::<f64, 2>::correlated([1.37, 2.91], [[0.0411, 0.0113], [0.0113, 0.0529]])
            .map(|[x, y]| (x.covariance(&y), x.correlation(&y)));
        // not here: batch_kernel: the name of the kernel depends on the features and the processor
        VERSION;
    }
    .to_vec()
}

fn combine_calls() -> Vec<(&'static str, String)> {
    let values = [10.31, 10.47, 10.22, 10.58];
    let sigma = [0.13, 0.09, 0.17, 0.11];
    let cov = [
        0.0169, 0.0021, 0.0, 0.0, 0.0021, 0.0081, 0.0013, 0.0, 0.0, 0.0013, 0.0289, 0.0017, 0.0,
        0.0, 0.0017, 0.0121,
    ];
    let ratio = (3.37, 0.113, 1.91, 0.071);
    pins! {
        weighted_mean(&values, &sigma);
        weighted_mean_scaled(&values, &sigma);
        with(&vec![0.0; work_len_correlated(4)], |w| weighted_mean_correlated(&values, &cov, w));
        with(&[0.0; 4], |out| weights_of_mean(&sigma, out));
        agrees_within(10.31, 0.13, 10.47, 0.09, 0.21, 2.0);
        weighted_mean_of(&[va(), vb(), Uncertain::new(2.2, 0.31).unwrap()]).map(|(m, r)| (u(&m), r));
        work_len_correlated(4);
        ratio_interval(ratio.0, ratio.1, ratio.2, ratio.3, 0.17, 1.96);
        ratio_interval(ratio.0, ratio.1, 0.4, 0.31, 0.0, 1.96);
        ratio_interval_of(&va(), &vb(), 2.0);
    }
    .to_vec()
}

fn fit_calls() -> Vec<(&'static str, String)> {
    let design: Vec<f64> = X.iter().flat_map(|&x| [1.0, x]).collect();
    let mut cov_y = vec![0.0; 36];
    for i in 0..6 {
        cov_y[i * 7] = SY[i] * SY[i];
    }
    cov_y[1] = 0.003;
    cov_y[6] = 0.003;
    pins! {
        line(|p, c| text(&fit_line_weighted(&X, &Y, &SY, true, p, c)));
        line(|p, c| text(&fit_line_york(&X, &Y, &SX, &SY, Some(&RHO), true, p, c)));
        line(|p, c| text(&fit_line_york(&X, &Y, &SX, &SY, None, false, p, c)));
        {
            let (mut p, mut c, mut w) = ([0.0; 3], [0.0; 9], [0.0; 64]);
            (text(&fit_polynomial(&X, &Y, &SY, 2, false, &mut p, &mut c, &mut w[..work_len_normal(3)])), p, c)
        };
        {
            let (mut p, mut c, mut w) = ([0.0; 2], [0.0; 4], [0.0; 64]);
            (text(&fit_linear_model(&design, 2, &Y, &SY, true, &mut p, &mut c, &mut w[..work_len_normal(2)])), p, c)
        };
        {
            let (mut p, mut c, mut w) = ([0.0; 2], [0.0; 4], vec![0.0; work_len_gls(6, 2)]);
            (text(&fit_gls(&design, 2, &Y, &cov_y, false, &mut p, &mut c, &mut w)), p, c)
        };
        line_predict(&[1.31, 1.97], &[0.0411, -0.0113, -0.0113, 0.0089], 2.7181);
        fit_parameters(&[1.31, 1.97], &[0.0411, -0.0113, -0.0113, 0.0089])
            .map(|v| v.iter().map(u).collect::<Vec<_>>());
        work_len_normal(3);
        work_len_gls(6, 2);
    }
    .to_vec()
}

fn scatter_calls() -> Vec<(&'static str, String)> {
    let params = [1.29, 1.93];
    pins! {
        line(|p, c| text(&fit_line_bces(&X, &Y, &SX, &SY, Some(&RHO), BcesLine::YOnX, p, c)));
        line(|p, c| text(&fit_line_bces(&X, &Y, &SX, &SY, None, BcesLine::Orthogonal, p, c)));
        line_chi2(&X, &Y, &SX, &SY, Some(&RHO), &params, 0.31);
        line_ln_likelihood(&X, &Y, &SX, &SY, Some(&RHO), &params, 0.31);
        line(|p, c| text(&fit_line_scatter(&X, &Y, &SX, &SY, Some(&RHO), p, c)));
        line(|p, c| text(&line_scatter_at_chi2(&X, &Y, &SX, &SY, None, 4.0, p, c)));
        line(|p, c| text(&fit_line_scatter_ml(&X, &Y, &SX, &SY, None, p, c)));
    }
    .to_vec()
}

fn bayes_calls() -> Vec<(&'static str, String)> {
    let data = LineBayesData {
        x: &X,
        y: &Y,
        sx: &SX,
        sy: &SY,
        rho: None,
        upper_limit: None,
    };
    let options = LineBayesOptions {
        components: 1,
        burn_in: 20,
        samples: 40,
        thin: 1,
        seed: 20_261_230,
    };
    pins! {
        line_bayes_work_len(6, 1);
        {
            let (mut p, mut c) = ([0.0; 2], [0.0; 4]);
            let mut w = vec![0.0; line_bayes_work_len(6, 1)];
            (text(&fit_line_bayes(&data, &options, &mut w, None, &mut p, &mut c)), p, c)
        };
    }
    .to_vec()
}

fn format_calls() -> Vec<(&'static str, String)> {
    let o = FormatOptions::default();
    pins! {
        format_uncertain(1.234_567_8, 0.0234, &o);
        format_uncertain(-98_765.432_1, 123.456, &o);
        format_uncertain_f32(1.234_567_8, 0.0234, &o);
        parse_uncertain("1.234(56)", &ParseOptions::default());
        parse_uncertain("12.3+/-0.4", &ParseOptions::default());
    }
    .to_vec()
}

fn extra_calls() -> Vec<(&'static str, String)> {
    let x = UncertainN::<f64, 2>::input(0, 2.317, 0.0413).unwrap();
    let y = UncertainN::<f64, 2>::input(1, 1.173, 0.0291).unwrap();
    let n = |v: &UncertainN<f64, 2>| (v.nominal(), v.std_dev());
    let n1 = |v: &UncertainN<f64, 1>| (v.nominal(), v.std_dev());
    let x1 = UncertainN::<f64, 1>::input(0, 2.317, 0.0413).unwrap();
    pins! {
        UncertainN::propagate([&x, &y], |[a, b]| Ok::<_, ()>(a * b + a)).map(|v| n(&v));
        UncertainN::propagate_many([&x1], |[v]| Ok::<_, ()>([v, v * v])).map(|[a, b]| (n1(&a), n1(&b), a.covariance(&b)));
        Uncertain::propagate_numeric([&va()], Some([1e-5]), |[a]| Ok::<_, ()>(a * a + 0.37)).map(|v| u(&v)).map_err(|_| ());
        Uncertain::propagate_numeric([&va(), &vb()], None, |[a, b]| Ok::<_, ()>(a / b)).map(|v| u(&v)).map_err(|_| ());
        Uncertain::from_fraction(Fraction::new(1, 3).unwrap()).map(|v| u(&v));
        UncertainN::<f64, 1>::from_fraction(Fraction::new(22, 7).unwrap()).map(|v| n1(&v));
        ratio_interval_of_n(&x, &y, 1.96);
        {
            let mut s = String::new();
            let r = write_uncertain(&mut s, 12.3456, 0.0789, &FormatOptions::default());
            (r, s)
        };
    }
    .to_vec()
}

fn calls() -> String {
    let mut out = String::new();
    let all = [
        unary_calls(),
        binary_calls(),
        combine_calls(),
        fit_calls(),
        scatter_calls(),
        bayes_calls(),
        format_calls(),
        extra_calls(),
    ];
    for (call, result) in all.concat() {
        let call: Vec<&str> = call.split_whitespace().collect();
        out += &(call.join(" ") + "\t" + &result + "\n");
    }
    out
}

#[test]
fn the_plain_calls_and_their_bits_are_unchanged() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/plain_api.tsv");
    if std::env::var_os("WRITE_PINS").is_some() {
        std::fs::write(path, calls()).unwrap();
    }
    let changed = changes(&std::fs::read_to_string(path).unwrap(), &calls());
    assert!(changed.is_empty(), "{}", changed.join("\n"));
}

#[test]
fn a_changed_or_absent_call_is_named() {
    assert_eq!(
        changes("f(1.0)\t2.0\n", "f(1.0)\t2.0\ng(1.0)\t3.0\n"),
        [""; 0]
    );
    for new in ["f(1.0)\t2.0000000000000004\n", ""] {
        assert!(changes("f(1.0)\t2.0\n", new)[0].starts_with("f(1.0): was 2.0"));
    }
}

#[test]
fn the_version_of_libm_is_exact() {
    let cargo = include_str!("../Cargo.toml");
    assert!(
        cargo.contains("\"=0.2.16\""),
        "libm needs `=0.2.16` in Cargo.toml"
    );
}
