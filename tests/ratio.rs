//! Ratio interval: replay of `tests/fixtures/ratio.json` (made by `tools/oracle/gen_ratio.py`) in
//! `f64` and `f32`, the hand cases of the task, the properties, a seeded coverage check and
//! invalid inputs.
#![cfg(feature = "alloc")]
use ricemath_uncertain::ratio::{
    RatioError, RatioInterval, ratio_interval, ratio_interval_of, ratio_interval_of_n,
};
use ricemath_uncertain::{Uncertain, UncertainN};
use serde_json::Value;

fn fixture() -> Value {
    let path = format!("{}/tests/fixtures/ratio.json", env!("CARGO_MANIFEST_DIR"));
    serde_json::from_str(&std::fs::read_to_string(path).expect("fixture")).expect("json")
}

fn num(case: &Value, key: &str) -> f64 {
    case[key].as_str().unwrap().parse::<f64>().unwrap()
}

fn kind_of<T>(i: &RatioInterval<T>) -> &'static str {
    match i {
        RatioInterval::Bounded { .. } => "Bounded",
        RatioInterval::Outside { .. } => "Outside",
        RatioInterval::AtMost(_) => "AtMost",
        RatioInterval::AtLeast(_) => "AtLeast",
        RatioInterval::Unlimited => "Unlimited",
        _ => "other",
    }
}

fn limits(i: &RatioInterval<f64>) -> Vec<f64> {
    match *i {
        RatioInterval::Bounded { lower, upper } => vec![lower, upper],
        RatioInterval::Outside { at_most, at_least } => vec![at_most, at_least],
        RatioInterval::AtMost(x) | RatioInterval::AtLeast(x) => vec![x],
        _ => vec![],
    }
}

fn want_limits(case: &Value) -> Vec<f64> {
    let keys: &[&str] = match case["kind"].as_str().unwrap() {
        "Bounded" => &["lower", "upper"],
        "Outside" => &["at_most", "at_least"],
        "AtMost" | "AtLeast" => &["x"],
        _ => &[],
    };
    keys.iter().map(|k| num(case, k)).collect()
}

fn close(got: &[f64], want: &[f64], tol: f64, name: &str) {
    assert_eq!(got.len(), want.len(), "{name}");
    let scale = want.iter().fold(0.0_f64, |m, w| m.max(w.abs()));
    for (g, w) in got.iter().zip(want) {
        assert!((g - w).abs() <= tol * scale, "{name}: {g} vs {w}");
    }
}

#[test]
fn given_each_oracle_case_when_replayed_in_f64_and_f32_then_kind_and_limits_agree() {
    let fx = fixture();
    let tol64 = fx["header"]["tolerance_rel_f64"].as_f64().unwrap();
    let tol32 = fx["header"]["tolerance_rel_f32"].as_f64().unwrap();
    let mut n32 = 0;
    for case in fx["cases"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let kind = case["kind"].as_str().unwrap();
        let (a, ua, b, ub) = (
            num(case, "a"),
            num(case, "u_a"),
            num(case, "b"),
            num(case, "u_b"),
        );
        let (c, k) = (num(case, "correlation"), num(case, "k"));
        let got = ratio_interval(a, ua, b, ub, c, k).unwrap();
        assert_eq!(kind_of(&got), kind, "{name}");
        close(&limits(&got), &want_limits(case), tol64, name);
        if case["f32"].as_bool().unwrap() {
            n32 += 1;
            let n32 = |key: &str| case[key].as_str().unwrap().parse::<f32>().unwrap();
            let g32 = ratio_interval(
                n32("a"),
                n32("u_a"),
                n32("b"),
                n32("u_b"),
                n32("correlation"),
                n32("k"),
            )
            .unwrap();
            assert_eq!(kind_of(&g32), kind, "{name} f32");
            let l32: Vec<f64> = match g32 {
                RatioInterval::Bounded { lower, upper } => vec![f64::from(lower), f64::from(upper)],
                RatioInterval::Outside { at_most, at_least } => {
                    vec![f64::from(at_most), f64::from(at_least)]
                }
                RatioInterval::AtMost(x) | RatioInterval::AtLeast(x) => vec![f64::from(x)],
                _ => vec![],
            };
            close(&l32, &want_limits(case), tol32, &format!("{name} f32"));
        }
    }
    assert!(n32 > 100, "f32 cases: {n32}");
}

#[test]
fn given_10_over_4_when_b_is_small_uncertain_then_bounded_1_7657_to_4_1421() {
    let i = ratio_interval(10.0_f64, 0.5, 4.0, 0.8, 0.0, 1.96).unwrap();
    let RatioInterval::Bounded { lower, upper } = i else {
        panic!("{i:?}")
    };
    assert!((lower - 1.7657).abs() < 5e-5, "{lower}");
    assert!((upper - 4.1421).abs() < 5e-5, "{upper}");
}

#[test]
fn given_b_uncertainty_2_4_when_calculated_then_outside_with_the_edge_1_1387() {
    // Every r <= at_most or r >= at_least; the edge 1.1387 of the task text is `at_least`
    // (the data stay on the side of 2.5), and the other part ends far below 0.
    let i = ratio_interval(10.0_f64, 0.5, 4.0, 2.4, 0.0, 1.96).unwrap();
    let RatioInterval::Outside { at_most, at_least } = i else {
        panic!("{i:?}")
    };
    assert!((at_least - 1.1387).abs() < 5e-5, "{at_least}");
    assert!(at_most < 0.0);
    assert!(i.contains(2.5) && i.contains(100.0) && i.contains(-20.0) && !i.contains(0.0));
}

#[test]
fn given_two_independent_ones_with_std_dev_1_when_calculated_then_unlimited() {
    let i = ratio_interval(1.0, 1.0, 1.0, 1.0, 0.0, 1.96).unwrap();
    assert_eq!(i, RatioInterval::Unlimited);
    assert!(i.contains(-1e30) && !i.contains(f64::NAN));
}

#[test]
fn given_a_value_over_itself_when_b_is_more_than_k_sigma_from_0_then_both_limits_are_1() {
    let x = Uncertain::new(10.0, 0.5).unwrap();
    let RatioInterval::Bounded { lower, upper } = ratio_interval_of(&x, &x, 1.96).unwrap() else {
        panic!("not bounded")
    };
    assert!(
        (lower - 1.0).abs() < 1e-12 && (upper - 1.0).abs() < 1e-12,
        "{lower} {upper}"
    );
    let y = UncertainN::<f64, 1>::input(0, 10.0, 0.5).unwrap();
    let RatioInterval::Bounded { lower, upper } = ratio_interval_of_n(&y, &y, 1.96).unwrap() else {
        panic!("not bounded")
    };
    assert!((lower - 1.0).abs() < 1e-12 && (upper - 1.0).abs() < 1e-12);
    let z = UncertainN::<f32, 1>::input(0, 10.0, 0.5).unwrap();
    assert!(ratio_interval_of_n(&z, &z, 1.96).unwrap().contains(1.0));
}

#[test]
fn given_independent_values_of_the_crate_when_of_is_used_then_it_equals_the_plain_form() {
    let a = Uncertain::new(10.0, 0.5).unwrap();
    let b = Uncertain::new(4.0, 0.8).unwrap();
    assert_eq!(
        ratio_interval_of(&a, &b, 1.96).unwrap(),
        ratio_interval(10.0, 0.5, 4.0, 0.8, 0.0, 1.96).unwrap()
    );
}

#[test]
fn given_a_denominator_edge_when_calculated_then_at_most_or_at_least_and_exact_inputs_collapse() {
    // b = k u_b exactly: A = 0.
    let i = ratio_interval(6.0, 0.25, 1.0, 0.5, 0.0, 2.0).unwrap();
    assert!(matches!(i, RatioInterval::AtLeast(_)), "{i:?}");
    let j = ratio_interval(6.0, 0.25, -1.0, 0.5, 0.0, 2.0).unwrap();
    assert!(matches!(j, RatioInterval::AtMost(_)), "{j:?}");
    // no uncertainty: a single ratio.
    let RatioInterval::Bounded { lower, upper } =
        ratio_interval(9.0, 0.0, 3.0, 0.0, 0.0, 2.0).unwrap()
    else {
        panic!("not bounded")
    };
    assert_eq!((lower, upper), (3.0, 3.0));
}

#[test]
fn given_invalid_inputs_when_calculated_then_the_matching_error() {
    let e = |a: f64, ua: f64, b: f64, ub: f64, c: f64, k: f64| ratio_interval(a, ua, b, ub, c, k);
    assert_eq!(
        e(f64::NAN, 1.0, 1.0, 1.0, 0.0, 2.0),
        Err(RatioError::NonFinite)
    );
    assert_eq!(
        e(1.0, 1.0, f64::INFINITY, 1.0, 0.0, 2.0),
        Err(RatioError::NonFinite)
    );
    assert_eq!(
        e(1.0, 1.0, 1.0, 1.0, 0.0, f64::NAN),
        Err(RatioError::NonFinite)
    );
    assert_eq!(
        e(1.0, -1.0, 1.0, 1.0, 0.0, 2.0),
        Err(RatioError::NegativeStdDev)
    );
    assert_eq!(
        e(1.0, 1.0, 1.0, -0.5, 0.0, 2.0),
        Err(RatioError::NegativeStdDev)
    );
    assert_eq!(
        e(1.0, 1.0, 1.0, 1.0, 1.5, 2.0),
        Err(RatioError::InvalidCorrelation)
    );
    assert_eq!(
        e(1.0, 1.0, 1.0, 1.0, -1.5, 2.0),
        Err(RatioError::InvalidCorrelation)
    );
    assert_eq!(
        e(1.0, 1.0, 1.0, 1.0, 0.0, 0.0),
        Err(RatioError::InvalidFactor)
    );
    assert_eq!(
        e(1.0, 1.0, 1.0, 1.0, 0.0, -2.0),
        Err(RatioError::InvalidFactor)
    );
    assert_eq!(
        e(1.0, 1.0, 0.0, 0.0, 0.0, 2.0),
        Err(RatioError::ZeroDenominator)
    );
    assert!(e(1.0, 1.0, 0.0, 1.0, 0.0, 2.0).is_ok());
    assert_ne!(RatioError::NonFinite.to_string(), "");
}

#[test]
fn given_a_simulation_with_a_seeded_generator_when_b_is_60_percent_uncertain_then_coverage_is_near_95()
 {
    // xorshift64* and Box-Muller; the library is not used to make the data.
    let mut s: u64 = 0x2545_F491_4F6C_DD1D;
    let mut uni = || {
        s ^= s >> 12;
        s ^= s << 25;
        s ^= s >> 27;
        (f64::from(u32::try_from(s.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 32).unwrap()) + 0.5)
            / 4_294_967_296.0
    };
    let mut normal = || (-2.0 * uni().ln()).sqrt() * (2.0 * core::f64::consts::PI * uni()).cos();
    let (ta, tb, ua, ub) = (10.0, 4.0, 1.0, 2.4);
    let n = 20_000;
    let mut inside = 0;
    for _ in 0..n {
        let (a, b) = (ta + ua * normal(), tb + ub * normal());
        if ratio_interval(a, ua, b, ub, 0.0, 1.96)
            .unwrap()
            .contains(ta / tb)
        {
            inside += 1;
        }
    }
    let rate = f64::from(inside) / f64::from(n);
    assert!((rate - 0.95).abs() < 0.01, "coverage {rate}");
}
