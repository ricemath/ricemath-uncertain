//! Observable outcomes next to the comparison guards of src/math.rs that the
//! mutation audit reports as equivalent (see docs/mutants/9-math.md).
//! Expected values are exact: signs, one, zero and undefined (NaN) slopes.

use ricemath_uncertain::UncertainN;

fn slope(x: UncertainN<f64, 1>) -> f64 {
    x.derivatives()[0]
}

#[test]
fn power_slope_on_both_sides_of_the_exponent_one_guard() {
    for x in [-2.0_f64, 0.0, -0.0, 3.0] {
        let input = UncertainN::<f64, 1>::input(0, x, 1.0).unwrap();
        // d/dx x^1 = 1 everywhere, also at zero.
        assert_eq!(slope(input.powf(1.0)), 1.0);
    }
    let zero = UncertainN::<f64, 1>::input(0, 0.0, 1.0).unwrap();
    // d/dx x^2 = 2x is exactly zero at zero: the guard admits exponents above one.
    assert_eq!(slope(zero.powf(2.0)), 0.0);
    // d/dx x^p is undefined at zero for 0 < p < 1.
    assert!(slope(zero.powf(0.5)).is_nan());
}

#[test]
fn absolute_value_slope_signs_at_the_smallest_magnitudes() {
    let tiny = f64::from_bits(1); // smallest positive subnormal
    for (x, expected) in [(tiny, 1.0), (-tiny, -1.0), (2.0, 1.0), (-2.0, -1.0)] {
        let input = UncertainN::<f64, 1>::input(0, x, 1.0).unwrap();
        assert_eq!(slope(input.abs()), expected, "abs slope at {x:e}");
    }
    for zero in [0.0_f64, -0.0] {
        let input = UncertainN::<f64, 1>::input(0, zero, 1.0).unwrap();
        assert!(slope(input.abs()).is_nan());
    }
}

#[test]
fn atan2_slopes_on_the_branch_cut_and_at_the_origin() {
    for y in [0.0_f64, -0.0] {
        let input = UncertainN::<f64, 1>::input(0, y, 1.0).unwrap();
        // On the negative real axis (branch cut) and at the origin: undefined.
        for x in [-1.0_f64, -f64::from_bits(1), 0.0, -0.0] {
            assert!(slope(input.atan2(UncertainN::exact(x))).is_nan());
        }
        // On the positive real axis d/dy atan2(y, x) = 1/x.
        assert_eq!(slope(input.atan2(UncertainN::exact(4.0))), 0.25);
    }
    // Off the axis, the slope in y on the negative side is defined: x/(x^2+y^2).
    let above = UncertainN::<f64, 1>::input(0, 1.0, 1.0).unwrap();
    let s = slope(above.atan2(UncertainN::exact(-1.0)));
    assert!(s.is_finite() && s < 0.0);
}

#[test]
fn gamma_slope_signs_and_poles_around_the_reflection_threshold() {
    // Gamma'(x) = Gamma(x) psi(x). Exact signs:
    // x = 0.5: Gamma > 0, psi(0.5) = -gamma_E - 2 ln 2 < 0, so the slope is negative.
    // x = -0.5: Gamma = -2 sqrt(pi) < 0, psi(-0.5) = psi(0.5) + 2 > 0, so negative.
    // x = 2.5: Gamma > 0 and psi(2.5) = psi(0.5) + 2 + 2/3 > 0, so positive.
    for (x, negative) in [(0.5_f64, true), (-0.5, true), (2.5, false)] {
        let input = UncertainN::<f64, 1>::input(0, x, 1.0).unwrap();
        let s = slope(input.gamma());
        assert!(s.is_finite(), "gamma slope at {x}");
        assert_eq!(s < 0.0, negative, "gamma slope sign at {x}");
    }
    // Integers at and around the reflection threshold are poles.
    for x in [-31.0_f64, -32.0, -33.0] {
        let input = UncertainN::<f64, 1>::input(0, x, 1.0).unwrap();
        assert!(slope(input.gamma()).is_nan(), "pole {x}");
    }
    // Next to the threshold the slope is finite on both sides.
    for x in [-31.5_f64, -32.5] {
        let input = UncertainN::<f64, 1>::input(0, x, 1.0).unwrap();
        assert!(slope(input.gamma()).is_finite(), "gamma slope at {x}");
    }
}
