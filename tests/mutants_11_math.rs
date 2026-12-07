//! Observable outcomes at the guards of src/math.rs that the mutation audit
//! reports as equivalent or as timeouts (see docs/mutants/11-math.md).
//! Expected values come from exact mathematics: the digamma recurrence
//! psi(x + 1) = psi(x) + 1/x, signs, zero and undefined (NaN) slopes.
//! The tolerance is the one in the header of `tests/fixtures/math_o.jsonl`.

use ricemath_uncertain::UncertainN;

fn tolerance() -> f64 {
    let header: serde_json::Value = serde_json::from_str(
        include_str!("fixtures/math_o.jsonl")
            .lines()
            .next()
            .unwrap(),
    )
    .unwrap();
    header["tolerance_rel"].as_f64().unwrap()
}

fn input(x: f64) -> UncertainN<f64, 1> {
    UncertainN::<f64, 1>::input(0, x, 1.0).unwrap()
}

/// psi(x) seen by a user: Gamma'(x) / Gamma(x) of the uncertain gamma.
fn psi(x: f64) -> f64 {
    let g = input(x).gamma();
    g.derivatives()[0] / g.nominal()
}

#[test]
fn digamma_recurrence_across_the_series_and_reflection_bounds() {
    let tol = tolerance();
    // Pairs that sit on both sides of the loop bound 16 (series region) and of
    // the reflection bound -32, and pairs fully inside each region.
    for x in [
        14.5_f64, 15.0, 15.5, 15.75, 16.0, 16.5, 40.25, -31.5, -32.5, -32.25, -33.5, -40.5, 0.5,
        -0.5,
    ] {
        let (low, high) = (psi(x), psi(x + 1.0));
        let expected = low + 1.0 / x;
        assert!(
            low.is_finite() && (high - expected).abs() <= tol * expected.abs().max(1.0),
            "psi({x} + 1) = {high:.17e}, psi({x}) + 1/{x} = {expected:.17e}"
        );
    }
}

#[test]
fn digamma_loop_ends_for_large_and_infinite_inputs() {
    // The loop runs only below 16; large inputs must return at once with a
    // finite, positive slope (psi(x) ~ ln x > 0 and Gamma(x) > 0).
    for x in [16.0_f64, 1.0e6, 1.0e15] {
        let g = input(x).gamma();
        let s = g.derivatives()[0];
        assert!(s > 0.0 || s.is_infinite(), "gamma slope at {x}: {s:e}");
    }
    // Gamma(+inf) is +inf; its slope is not finite and the call returns.
    assert!(!input(f64::INFINITY).gamma().derivatives()[0].is_finite());
}

#[test]
fn power_slope_on_both_sides_of_exponent_one_at_zero() {
    let zero = input(0.0);
    let above = 1.0_f64 + f64::EPSILON;
    let below = 1.0_f64 - f64::EPSILON / 2.0;
    // d/dx x^p = p x^(p-1) is zero at zero for p > 1.
    assert_eq!(zero.powf(above).derivatives()[0], 0.0);
    // It is undefined at zero for p < 1.
    assert!(zero.powf(below).derivatives()[0].is_nan());
    // It is one at p == 1, also at zero.
    assert_eq!(zero.powf(1.0).derivatives()[0], 1.0);
}

#[test]
fn atan2_slope_on_the_negative_axis_with_signed_zeros() {
    // Off the origin on the negative real axis the slope in y is undefined
    // for both zero signs of y; at x = -0.0 the point is the origin.
    for y in [0.0_f64, -0.0] {
        for x in [-0.0_f64, -f64::MIN_POSITIVE, -1.0e300] {
            let s = input(y).atan2(UncertainN::exact(x)).derivatives()[0];
            assert!(s.is_nan(), "atan2 slope at ({y}, {x})");
        }
    }
}
