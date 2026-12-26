//! Ratio interval through the C boundary: replay of `tests/fixtures/ratio.json` with the
//! tolerance of its header, absent limits as NaN, shared inputs, edge inputs and statuses.
use ricemath_uncertain_capi::*;
use serde_json::Value;

/// One C call per `unsafe` block.
macro_rules! c {
    ($e:expr) => {
        // SAFETY: each call site passes live handles, writable outputs, or null as the test intends.
        unsafe { $e }
    };
}

type Outcome<T> = Result<T, Box<dyn core::error::Error + Send + Sync>>;

const EMPTY: RmUncertainRatioInterval = RmUncertainRatioInterval {
    kind: -1,
    low: 0.0,
    high: 0.0,
};

fn fixture() -> Outcome<Value> {
    let path = format!(
        "{}/../tests/fixtures/ratio.json",
        env!("CARGO_MANIFEST_DIR")
    );
    Ok(serde_json::from_str(&std::fs::read_to_string(path)?)?)
}

fn num(case: &Value, key: &str) -> Outcome<f64> {
    Ok(case[key].as_str().ok_or(key.to_owned())?.parse::<f64>()?)
}

fn call(a: f64, ua: f64, b: f64, ub: f64, rho: f64, k: f64) -> (i32, RmUncertainRatioInterval) {
    let mut out = EMPTY;
    let status = c!(rm_uncertain_ratio_interval(
        a,
        ua,
        b,
        ub,
        rho,
        k,
        &raw mut out
    ));
    (status, out)
}

fn kind_code(name: &str) -> i32 {
    match name {
        "Bounded" => RM_UNCERTAIN_RATIO_BOUNDED,
        "Outside" => RM_UNCERTAIN_RATIO_OUTSIDE,
        "AtMost" => RM_UNCERTAIN_RATIO_AT_MOST,
        "AtLeast" => RM_UNCERTAIN_RATIO_AT_LEAST,
        _ => RM_UNCERTAIN_RATIO_UNLIMITED,
    }
}

/// The two expected limits (NaN for an absent one), in the order low, high.
fn want(case: &Value) -> Outcome<(f64, f64)> {
    Ok(match case["kind"].as_str().ok_or("kind")? {
        "Bounded" => (num(case, "lower")?, num(case, "upper")?),
        "Outside" => (num(case, "at_most")?, num(case, "at_least")?),
        "AtMost" => (f64::NAN, num(case, "x")?),
        "AtLeast" => (num(case, "x")?, f64::NAN),
        _ => (f64::NAN, f64::NAN),
    })
}

#[test]
fn given_each_oracle_case_when_replayed_through_c_then_kind_equal_and_limits_agree() -> Outcome<()>
{
    let fx = fixture()?;
    let tol = fx["header"]["tolerance_rel_f64"]
        .as_f64()
        .ok_or("tolerance")?;
    let cases = fx["cases"].as_array().ok_or("cases")?;
    for case in cases {
        let name = case["name"].as_str().ok_or("name")?;
        let (status, got) = call(
            num(case, "a")?,
            num(case, "u_a")?,
            num(case, "b")?,
            num(case, "u_b")?,
            num(case, "correlation")?,
            num(case, "k")?,
        );
        assert_eq!(status, RM_UNCERTAIN_OK, "{name}");
        assert_eq!(
            got.kind,
            kind_code(case["kind"].as_str().ok_or("kind")?),
            "{name}"
        );
        let (low, high) = want(case)?;
        let scale = [low, high]
            .iter()
            .filter(|v| !v.is_nan())
            .fold(0.0_f64, |m, v| m.max(v.abs()));
        for (g, w) in [(got.low, low), (got.high, high)] {
            if w.is_nan() {
                assert!(g.is_nan(), "{name}: absent limit is {g}");
            } else {
                assert!((g - w).abs() <= tol * scale, "{name}: {g} vs {w}");
            }
        }
    }
    assert!(cases.len() > 400);
    Ok(())
}

#[test]
fn given_b_interval_with_zero_when_called_then_kind_is_visible_and_absent_limits_are_nan() {
    // b is 1 sigma from 0 at k = 1.96: the interval of b includes 0.
    let (status, outside) = call(10.0, 0.5, 4.0, 2.4, 0.0, 1.96);
    assert_eq!(status, RM_UNCERTAIN_OK);
    assert_eq!(outside.kind, RM_UNCERTAIN_RATIO_OUTSIDE);
    assert!(outside.low < 0.0 && outside.high > 0.0);
    // Everything is within the noise: no limit at all.
    let (status, all) = call(0.0, 1.0, 0.0, 1.0, 0.0, 1.96);
    assert_eq!(status, RM_UNCERTAIN_OK);
    assert_eq!(all.kind, RM_UNCERTAIN_RATIO_UNLIMITED);
    assert!(all.low.is_nan() && all.high.is_nan());
}

#[test]
fn given_edge_inputs_when_called_then_status_and_kind_follow_the_core() {
    // u_a = 0 and u_b = 0 give a single point.
    let (status, point) = call(10.0, 0.0, 4.0, 0.0, 0.0, 2.0);
    assert_eq!(status, RM_UNCERTAIN_OK);
    assert_eq!(point.kind, RM_UNCERTAIN_RATIO_BOUNDED);
    assert!((point.low - 2.5).abs() < 1e-12 && (point.high - 2.5).abs() < 1e-12);
    // b = 0 with u_b > 0 is allowed; b = 0 with u_b = 0 is an error.
    let (status, zero_b) = call(10.0, 0.5, 0.0, 1.0, 0.0, 2.0);
    assert_eq!(status, RM_UNCERTAIN_OK);
    assert_ne!(zero_b.kind, RM_UNCERTAIN_RATIO_BOUNDED);
    let (status, untouched) = call(10.0, 0.5, 0.0, 0.0, 0.0, 2.0);
    assert_eq!(status, RM_UNCERTAIN_RATIO_ZERO_DENOMINATOR);
    assert_eq!(untouched, EMPTY);
    // Correlation at both limits is accepted.
    for rho in [-1.0, 1.0] {
        assert_eq!(call(10.0, 0.5, 4.0, 0.8, rho, 2.0).0, RM_UNCERTAIN_OK);
    }
}

#[test]
fn given_invalid_inputs_when_called_then_the_status_names_the_error_and_out_is_unchanged() {
    let cases = [
        (
            call(f64::NAN, 0.5, 4.0, 0.8, 0.0, 2.0),
            RM_UNCERTAIN_RATIO_NON_FINITE,
        ),
        (
            call(1.0, -0.5, 4.0, 0.8, 0.0, 2.0),
            RM_UNCERTAIN_RATIO_NEGATIVE_STD_DEV,
        ),
        (
            call(1.0, 0.5, 4.0, 0.8, 1.5, 2.0),
            RM_UNCERTAIN_RATIO_INVALID_CORRELATION,
        ),
        (
            call(1.0, 0.5, 4.0, 0.8, 0.0, 0.0),
            RM_UNCERTAIN_RATIO_INVALID_FACTOR,
        ),
    ];
    for ((status, out), want) in cases {
        assert_eq!(status, want);
        assert_eq!(out, EMPTY);
    }
    let null = c!(rm_uncertain_ratio_interval(
        1.0,
        0.5,
        4.0,
        0.8,
        0.0,
        2.0,
        core::ptr::null_mut()
    ));
    assert_eq!(null, RM_UNCERTAIN_NULL_POINTER);
}

#[test]
fn given_two_handles_that_share_an_input_when_called_then_it_equals_the_plain_call() -> Outcome<()>
{
    let (mut x, mut y, mut a, mut b) = (
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
    );
    assert_eq!(c!(rm_uncertain_new(10.0, 0.5, &raw mut x)), 0);
    assert_eq!(c!(rm_uncertain_new(4.0, 0.8, &raw mut y)), 0);
    // a = x + y and b = y share y.
    assert_eq!(c!(rm_uncertain_add(x, y, &raw mut a)), 0);
    assert_eq!(c!(rm_uncertain_clone(y, &raw mut b)), 0);
    let (mut na, mut ua, mut nb, mut ub, mut cov) = (0.0, 0.0, 0.0, 0.0, 0.0);
    assert_eq!(c!(rm_uncertain_nominal(a, &raw mut na)), 0);
    assert_eq!(c!(rm_uncertain_std_dev(a, &raw mut ua)), 0);
    assert_eq!(c!(rm_uncertain_nominal(b, &raw mut nb)), 0);
    assert_eq!(c!(rm_uncertain_std_dev(b, &raw mut ub)), 0);
    assert_eq!(c!(rm_uncertain_covariance(a, b, &raw mut cov)), 0);
    let mut of = EMPTY;
    assert_eq!(
        c!(rm_uncertain_ratio_interval_of(a, b, 1.96, &raw mut of)),
        0
    );
    let (status, plain) = call(na, ua, nb, ub, cov / ua / ub, 1.96);
    assert_eq!(status, 0);
    assert_eq!(of.kind, plain.kind);
    assert!((of.low - plain.low).abs() <= 1e-9 * plain.low.abs().max(plain.high.abs()));
    assert!((of.high - plain.high).abs() <= 1e-9 * plain.low.abs().max(plain.high.abs()));
    let null = c!(rm_uncertain_ratio_interval_of(
        core::ptr::null(),
        b,
        1.96,
        &raw mut of
    ));
    assert_eq!(null, RM_UNCERTAIN_NULL_POINTER);
    for handle in [x, y, a, b] {
        c!(rm_uncertain_free(handle));
    }
    Ok(())
}
